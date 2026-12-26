//! Solid things ([`Tool`]) and how they stand over the page ([`Place`]).

use bf_core::dmath::{TAU, atan2, cos, sin};

use super::air::{Finish, Form, INK, P3, Part, WHITE, grow, hex, mix};
use super::geom::{P, lerp};
use crate::camera::V3;

/// Where a thing drawn flat stands: the page point its own page's middle lies at, its height, and which ways its page's
/// right and up run over the page. Its own page has x to the right and **y up**, in balls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Where its middle is, and how high.
    pub at: P3,
    /// One ball to its right.
    pub x: P,
    /// One ball up it.
    pub y: P,
}

impl Place {
    /// Pointing at the angle `ang` over the page, its up the side that looks up the screen: a thing seen from the side
    /// is never upside down.
    pub fn along(at: P3, ang: f64) -> Place {
        let (c, s) = (cos(ang), sin(ang));
        let y = if c >= 0.0 { (s, -c) } else { (-s, c) };
        Place { at, x: (c, s), y }
    }

    /// Upright on the screen, turned by `roll` (radians, clockwise).
    pub fn facing(at: P3, roll: f64) -> Place {
        let (c, s) = (cos(roll), sin(roll));
        Place {
            at,
            x: (c, s),
            y: (s, -c),
        }
    }

    /// The page itself at the height `h`: its own points are page points, y down. For a thing cut along a path over the
    /// page (a tongue, a ribbon, a river).
    pub fn page(h: f64) -> Place {
        let k = 1.0 / grow(h);
        Place {
            at: (0.0, 0.0, h),
            x: (k, 0.0),
            y: (0.0, k),
        }
    }

    /// Itself drawn `sx` times as wide along its right and `sy` times along its up: a negative one mirrors it, one near
    /// 0 turns it edge-on (a spinning coin, a door).
    pub fn scaled(mut self, sx: f64, sy: f64) -> Place {
        self.x = (self.x.0 * sx, self.x.1 * sx);
        self.y = (self.y.0 * sy, self.y.1 * sy);
        self
    }

    /// The page point of its own point `p`, as it is drawn (a thing high up is drawn bigger).
    pub fn point(&self, p: P) -> P {
        let k = grow(self.at.2);
        (
            self.at.0 + (self.x.0 * p.0 + self.y.0 * p.1) * k,
            self.at.1 + (self.x.1 * p.0 + self.y.1 * p.1) * k,
        )
    }

    /// The angle its right runs at over the page.
    pub fn angle(&self) -> f64 {
        atan2(self.x.1, self.x.0)
    }
}

/// A solid thing built of parts on its own page (balls; x to the right, y up), stood over the page by its [`Place`]: a
/// piston, a bell, a tongue, a mug. One dark outline goes round all of it, and each part is lit from above. Later parts
/// lie over earlier ones.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub(super) place: Place,
    pub(super) parts: Vec<Part>,
}

impl Tool {
    /// Nothing yet, at `place`.
    pub fn new(place: Place) -> Tool {
        Tool {
            place,
            parts: Vec::new(),
        }
    }

    /// Where it stands.
    pub fn place(&self) -> Place {
        self.place
    }

    fn part(&mut self, form: Form, col: V3) -> &mut Tool {
        self.parts.push(Part {
            form,
            col,
            finish: Finish::Plain,
            cover: 1.0,
        });
        self
    }

    /// A flat plate with these corners.
    pub fn slab(&mut self, pts: &[P], col: V3) -> &mut Tool {
        let pts = pts.iter().map(|&p| self.place.point(p)).collect();
        self.part(Form::Poly(pts), col)
    }

    /// An upright box from (`x0`, `y0`) to (`x1`, `y1`).
    pub fn bar(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, col: V3) -> &mut Tool {
        self.slab(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col)
    }

    /// An ellipse round `c`, `rx` by `ry`.
    pub fn oval(&mut self, c: P, rx: f64, ry: f64, col: V3) -> &mut Tool {
        let pts: Vec<P> = (0..28)
            .map(|i| {
                let a = f64::from(i) * TAU / 28.0;
                (c.0 + rx * cos(a), c.1 + ry * sin(a))
            })
            .collect();
        self.slab(&pts, col)
    }

    /// A round rod from `p` to `q`, `r` in radius.
    pub fn rod(&mut self, p: P, q: P, r: f64, col: V3) -> &mut Tool {
        self.taper(&[p, q], r, r, col)
    }

    /// A round rod through `pts`, its radius `r0` at the first and `r1` at the last.
    pub fn taper(&mut self, pts: &[P], r0: f64, r1: f64, col: V3) -> &mut Tool {
        let k = grow(self.place.at.2);
        let pts = pts.iter().map(|&p| self.place.point(p)).collect();
        self.part(Form::Rod(pts, r0 * k, r1 * k), col)
    }

    /// A ball of radius `r` at `c`.
    pub fn dot(&mut self, c: P, r: f64, col: V3) -> &mut Tool {
        let c = self.place.point(c);
        self.part(Form::Dot(c, r * grow(self.place.at.2)), col)
    }

    /// A horn's bell lying along its page: from its throat at `x0`, `r0` in radius, flaring to its mouth at `x1`, `r1` in
    /// radius, its dark mouth turned toward the eye by `open` (0 edge-on, 1 wide open). For everything of brass.
    pub fn bell(&mut self, x0: f64, x1: f64, r0: f64, r1: f64, open: f64, col: V3) -> &mut Tool {
        const N: i32 = 9;
        let side = |up: f64| {
            move |i: i32| {
                let u = f64::from(i) / f64::from(N);
                let flare = 0.16 * u + 0.84 * u * u * u;
                (lerp(x0, x1, u), up * lerp(r0, r1, flare))
            }
        };
        let mut pts: Vec<P> = (0..=N).map(side(1.0)).collect();
        pts.extend((0..=N).rev().map(side(-1.0)));
        let turned = (0.16 + 0.44 * open.clamp(0.0, 1.0)) * r1;
        let deep = mix(col, INK, 0.45);
        self.slab(&pts, col)
            .metal()
            // its rolled lip, its throat lit at the far side, its dark mouth
            .oval((x1, 0.0), turned, 1.06 * r1, mix(col, WHITE, 0.35))
            .oval((x1 + 0.06 * r1, 0.0), 0.8 * turned, 0.9 * r1, deep)
            .flat()
            .oval((x1 - 0.12 * turned, 0.0), 0.62 * turned, 0.72 * r1, hex(0x2a1016))
            .flat()
    }

    /// The last part is polished metal.
    pub fn metal(&mut self) -> &mut Tool {
        self.finish(Finish::Metal)
    }

    /// The last part is white hot.
    pub fn hot(&mut self) -> &mut Tool {
        self.finish(Finish::Hot)
    }

    /// The last part is its own colour all over, and casts no shadow: a layer of a flame, a painted stripe.
    pub fn flat(&mut self) -> &mut Tool {
        self.finish(Finish::Flat)
    }

    /// The last part is glass one can see through, covering `a` (0 to 1) of what lies behind it. All of a tool's glass
    /// lies over all of its solid parts.
    pub fn glass(&mut self, a: f64) -> &mut Tool {
        if let Some(p) = self.parts.last_mut() {
            p.cover = a.clamp(0.0, 0.99);
        }
        self
    }

    /// All of it `k` of its size, round its place; a thing cut along the page ([`Place::page`]), whose place is the
    /// page's corner, round the middle of its own points.
    pub fn shrink(&mut self, k: f64) -> &mut Tool {
        let c = if (self.place.at.0, self.place.at.1) == (0.0, 0.0) {
            self.middle()
        } else {
            (self.place.at.0, self.place.at.1)
        };
        let to = |p: &mut P| *p = (lerp(c.0, p.0, k), lerp(c.1, p.1, k));
        for part in &mut self.parts {
            match &mut part.form {
                Form::Poly(pts) => pts.iter_mut().for_each(to),
                Form::Rod(pts, r0, r1) => {
                    pts.iter_mut().for_each(to);
                    (*r0, *r1) = (*r0 * k, *r1 * k);
                }
                Form::Dot(p, r) => {
                    to(p);
                    *r *= k;
                }
            }
        }
        self
    }

    /// The middle of all its parts' points.
    fn middle(&self) -> P {
        let (mut sum, mut n) = ((0.0, 0.0), 0.0);
        for part in &self.parts {
            let pts = match &part.form {
                Form::Poly(pts) | Form::Rod(pts, ..) => pts.as_slice(),
                Form::Dot(p, _) => std::slice::from_ref(p),
            };
            for p in pts {
                (sum, n) = ((sum.0 + p.0, sum.1 + p.1), n + 1.0);
            }
        }
        (sum.0 / f64::max(n, 1.0), sum.1 / f64::max(n, 1.0))
    }

    /// Every part mixed toward `col` by `k`: a thing that glows, reddens or whitens as a whole.
    pub fn tint(&mut self, col: V3, k: f64) -> &mut Tool {
        for part in &mut self.parts {
            part.col = mix(part.col, col, k);
        }
        self
    }

    fn finish(&mut self, finish: Finish) -> &mut Tool {
        if let Some(p) = self.parts.last_mut() {
            p.finish = finish;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::strike::air::{HIGH, MID};

    #[test]
    fn a_thing_seen_from_the_side_is_never_upside_down() {
        for i in 0..24 {
            let p = Place::along((3.0, 4.0, MID), f64::from(i) * TAU / 24.0);
            assert!(p.y.1 <= 1e-9, "its up looks down the screen at {i}");
            assert!(
                (p.x.0 * p.y.0 + p.x.1 * p.y.1).abs() < 1e-9,
                "a page's sides are square"
            );
        }
        assert_eq!(Place::facing((0.0, 0.0, MID), 0.0).point((1.0, 2.0)), (1.0, -2.0));
        let p = Place::page(HIGH).point((7.0, -2.0));
        assert!((p.0 - 7.0).abs() < 1e-9 && (p.1 + 2.0).abs() < 1e-9);
    }

    #[test]
    fn a_thing_high_up_is_drawn_bigger() {
        let wide = |h: f64| Place::facing((0.0, 0.0, h), 0.0).point((1.0, 0.0)).0;
        assert_eq!(wide(0.0), 1.0);
        assert_eq!(wide(MID), 1.0);
        assert!(wide(HIGH) > 1.3);
    }
}
