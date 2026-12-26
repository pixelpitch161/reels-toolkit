//! What a move shows on the LED wall ([`Lamps`]): a colour over all of it, shapes, fighters, a crack, and the big sun that
//! comes up behind it.
//!
//! Of the wall only a strip can be seen, between the top bar and the stage, and while a special's name stands there about
//! half of that. Shapes are given on what is left of it, wherever the camera has it: its middle is (0, 0), its upper edge is
//! at 1, its lower one at -1, and it goes from about -6 to 6 across, beside a name from -3 to 3. They are drawn finer than
//! the lamps, over the music's bars.

use bf_core::dmath;

use super::super::banner::TOP_BAR;
use super::super::fx::{Fx, WHITE, lerp};
use super::super::geo::Geo;
use super::super::hud::cut_out;
use super::super::led::Led;
use super::super::numbers::NameAt;
use super::super::pen::{INK, Rgba, mix};
use super::super::runs;
use super::Pictures;
use super::whole::star;
use crate::bold::px::{self, Surface};
use crate::boxlook::{BallOn, View};
use crate::camera::V3;
use crate::img::Img;

/// One thing on the wall.
#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Fill(V3),
    Poly(Vec<(f64, f64)>, V3),
    Disc((f64, f64), f64, V3),
    Ring((f64, f64), f64, f64, V3),
    Line((f64, f64), (f64, f64), f64, V3),
    Fighter(usize, (f64, f64), f64),
    /// Where on the wall it was struck (along the stage's back edge, and how high), how far it goes (floor units), how far
    /// it has run and its seed.
    Crack((f64, f64), f64, f64, u32),
    Sun(f64, V3),
}

/// What a move shows on the LED wall, one thing over the other: see [`Fx::lamps`]. Each method's last number is how much of
/// the thing shows, 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lamps {
    shapes: Vec<(Shape, f64)>,
}

impl Lamps {
    fn put(&mut self, shape: Shape, a: f64) -> &mut Lamps {
        if a > 0.0 {
            self.shapes.push((shape, a.min(1.0)));
        }
        self
    }

    /// Every lamp of the wall turns to `col`, and lights the back of the stage in it.
    pub fn fill(&mut self, col: V3, a: f64) -> &mut Lamps {
        self.put(Shape::Fill(col), a)
    }

    /// A shape with these corners.
    pub fn slab(&mut self, pts: &[(f64, f64)], col: V3, a: f64) -> &mut Lamps {
        self.put(Shape::Poly(pts.to_vec(), col), a)
    }

    /// A round `r` in radius.
    pub fn disc(&mut self, c: (f64, f64), r: f64, col: V3, a: f64) -> &mut Lamps {
        self.put(Shape::Disc(c, r, col), a)
    }

    /// A ring `r` in radius and `w` wide.
    pub fn ring(&mut self, c: (f64, f64), r: f64, w: f64, col: V3, a: f64) -> &mut Lamps {
        self.put(Shape::Ring(c, r, w, col), a)
    }

    /// A line `w` wide.
    pub fn line(&mut self, p: (f64, f64), q: (f64, f64), w: f64, col: V3, a: f64) -> &mut Lamps {
        self.put(Shape::Line(p, q, w, col), a)
    }

    /// A heart, `r` from its middle to its tip, lit inside with a pale edge.
    pub fn heart(&mut self, c: (f64, f64), r: f64, col: V3, a: f64) -> &mut Lamps {
        let line = |k: f64| -> Vec<(f64, f64)> {
            (0..36)
                .map(|i| {
                    let t = f64::from(i) * dmath::TAU / 36.0;
                    let s = dmath::sin(t);
                    let y = 13.0 * dmath::cos(t)
                        - 5.0 * dmath::cos(2.0 * t)
                        - 2.0 * dmath::cos(3.0 * t)
                        - dmath::cos(4.0 * t);
                    (c.0 + k * r * s * s * s * 1.12, c.1 + k * r * (y + 2.5) / 14.5)
                })
                .collect()
        };
        self.slab(&line(1.0), mix(col, WHITE, 0.72), a);
        self.slab(&line(0.86), col, a)
    }

    /// Fighter `who`'s ball, `r` in radius.
    pub fn fighter(&mut self, who: usize, c: (f64, f64), r: f64, a: f64) -> &mut Lamps {
        self.put(Shape::Fighter(who, c, r), a)
    }

    /// A crack like a star in the wall itself, where something hit it: `at` is the floor's x there and the height, `far` how
    /// long it is in floor units, `u` how far it has run, 0 to 1.
    pub fn crack(&mut self, at: (f64, f64), far: f64, u: f64, seed: u32, a: f64) -> &mut Lamps {
        self.put(Shape::Crack(at, far, u, seed), a)
    }

    /// The sun behind the wall, as wide as the stage: `rise` is how far it is up, from 0 (behind the stage) to 1 (it fills the
    /// strip). In front of it the wall is see-through, `a` of the way. It lights the back of the stage in `col`.
    pub fn sun(&mut self, rise: f64, col: V3, a: f64) -> &mut Lamps {
        self.put(Shape::Sun(rise, col), a)
    }

    pub(super) fn join(&mut self, o: Lamps) {
        self.shapes.extend(o.shapes);
    }

    /// Turns the lamps of `led` to the colours that are over all of it: what they light the stage with.
    pub(in super::super) fn light(&self, led: &mut Led) {
        let (w, h) = led.size();
        let mut pen = led.pen();
        for (shape, a) in &self.shapes {
            match *shape {
                Shape::Fill(col) => pen.rect(0.0, 0.0, w, h, col, *a),
                Shape::Sun(rise, col) => {
                    // the evening sky through the wall, and as much of the sun's light as is up
                    let up = rise.clamp(0.0, 1.0);
                    let sky = mix(DUSK, col, 0.25 + 0.6 * up);
                    pen.rect(0.0, 0.0, w, h, sky, *a);
                }
                _ => {}
            }
        }
    }

    /// Draws the rest on a page of its own that `led` shows where the camera of `view` has its strip, beside a special's
    /// `name`.
    pub(in super::super) fn page(&self, led: &mut Led, view: &View, geo: &Geo, pics: &Pictures, name: Option<NameAt>) {
        if self.shapes.iter().all(|s| matches!(s.0, Shape::Fill(_))) {
            return;
        }
        let (x0, y0, x1, y1) = geo.wall_box(view);
        if ![x0, y0, x1, y1].iter().all(|v| v.is_finite()) {
            return;
        }
        let (w, _) = (crate::config::W as f64, crate::config::H);
        let (top, foot) = (y0.max(TOP_BAR), y1);
        let (left, right) = (x0.max(-2.0).floor(), x1.min(w + 2.0).ceil());
        if foot - top < 8.0 || right - left < 8.0 {
            return;
        }
        // (a little past the strip on every side: what stands before it hides that)
        let (px0, py0) = (left as i32, y0.max(TOP_BAR - 6.0).floor() as i32);
        let (pw, ph) = (
            (right - left) as usize + 1,
            (foot.ceil() as i32 - py0).max(1) as usize + 2,
        );
        let half = 0.5 * (foot - top);
        // (it slides aside as the name's ribbon flies in)
        let (mut free0, mut free1) = (x0.max(0.0), x1.min(w));
        if let Some(((nx0, _, nx1, _), k)) = name {
            if nx0 + nx1 < w {
                free0 = free0.max(lerp(free0, nx1, k));
            } else {
                free1 = free1.min(lerp(free1, nx0, k));
            }
        }
        let mid = (
            0.5 * (free0 + free1) - f64::from(px0),
            0.5 * (top + foot) - f64::from(py0),
        );
        let on = |p: (f64, f64)| (mid.0 + half * p.0, mid.1 - half * p.1);
        let mut page: Img<u8> = Img::new(pw, ph, 4);
        for (shape, a) in &self.shapes {
            let (s, a) = (&mut Rgba(&mut page), *a);
            match shape {
                Shape::Fill(_) => {}
                Shape::Poly(pts, col) => {
                    let pts: Vec<(f64, f64)> = pts.iter().map(|&p| on(p)).collect();
                    runs::poly(s, &pts, *col, a);
                }
                Shape::Disc(c, r, col) => px::disc(s, on(*c), r * half, *col, a),
                Shape::Ring(c, r, w, col) => px::ring(s, on(*c), r * half, (w * half).max(1.0), *col, a),
                Shape::Line(p, q, w, col) => px::line(s, on(*p), on(*q), (w * half).max(1.0), *col, a),
                Shape::Fighter(who, c, r) => {
                    let (at, r) = (on(*c), r * half);
                    px::disc(s, at, r + 1.5, INK, a);
                    if let Some((bx, by, ball)) = cut_out(pics.kit, pics.art(*who), at, r, &BallOn::default()) {
                        for y in 0..ball.h {
                            for x in 0..ball.w {
                                let p = ball.px(x, y);
                                if p[3] > 0 {
                                    let own = [p[0], p[1], p[2]].map(f64::from);
                                    let cover = f64::from(p[3]) / 255.0;
                                    // (lamps are light: what is dark in it is lifted)
                                    s.mix(bx + x as i32, by + y as i32, mix(own, WHITE, 0.10), cover * a);
                                }
                            }
                        }
                    }
                }
                Shape::Crack((x, h), far, u, seed) => {
                    let wall = geo.wall();
                    let c = view.to_screen(*x, wall.y, *h);
                    let k = view.px_per_unit(*x, wall.y, *h);
                    let c = (c.0 - f64::from(px0), c.1 - f64::from(py0));
                    // dead lamps round where it was struck
                    for i in 0..9u32 {
                        let r = |n: u64| px::rnd(u64::from(*seed) * 41 + u64::from(i), n);
                        let (ang, d) = (r(1) * dmath::TAU, 0.42 * far * k * u * r(2));
                        let cell = (4.0 + 7.0 * r(3)) * k / 0.4;
                        let p = (c.0 + d * dmath::cos(ang), c.1 + d * dmath::sin(ang));
                        px::disc(s, p, cell, [7.0, 6.0, 14.0], 0.9 * a);
                    }
                    star(s, c, far * k, *u, a, *seed, 0.8);
                }
                Shape::Sun(rise, col) => sun(s, (left, x0, x1), (mid, half), *rise, *col, a),
            }
        }
        // the lamps' own grid over what shows them
        for y in 0..ph {
            for x in 0..pw {
                let p = page.px_mut(x, y);
                if p[3] > 0 && ((px0 + x as i32).rem_euclid(3) == 0 || (py0 + y as i32).rem_euclid(3) == 0) {
                    (0..3).for_each(|c| p[c] = (f64::from(p[c]) * 0.80) as u8);
                }
            }
        }
        led.show(((px0, py0), page));
    }
}

/// The evening sky low behind the stage.
const DUSK: V3 = [70.0, 26.0, 74.0];

/// The sun on a page that begins at column `left` of the screen, the wall from `x0` to `x1` there.
fn sun(s: &mut Rgba, (left, x0, x1): (f64, f64, f64), (mid, half): ((f64, f64), f64), rise: f64, col: V3, a: f64) {
    let r = 0.5 * (x1 - x0);
    let c = (0.5 * (x0 + x1) - left, mid.1 - half * lerp(-1.25, 2.1, rise) + r);
    let (w, h) = s.size();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let d = dmath::hypot(f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1) - r;
            // white hot, its rim in its colour, two steps of light round it, and the sky
            let own = if d < -0.55 * half {
                mix(col, WHITE, 0.80)
            } else if d < -0.16 * half {
                mix(col, WHITE, 0.45)
            } else if d < 0.0 {
                col
            } else if d < 0.35 * half {
                mix(DUSK, col, 0.62)
            } else if d < 0.8 * half {
                mix(DUSK, col, 0.36)
            } else {
                mix(DUSK, col, 0.12)
            };
            s.mix(x, y, own, a);
        }
    }
}

impl Fx<'_> {
    /// What this move shows on the LED wall: `fx.lamps().fill(PINK, 1.0).heart((0.0, 0.0), 0.95, RED, 1.0)`.
    pub fn lamps(&mut self) -> &mut Lamps {
        &mut self.out.tricks.lamps
    }
}
