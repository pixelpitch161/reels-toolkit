//! The engine every strike draws with ([`Fx`]).
//!
//! A strike is one function of its age: `fn my_strike(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look,
//! age: f64, t: f64)`, called once a frame, `age` seconds after the strike lands (below 0: its lead-in). It says side by
//! side what lies on the floor, what flies in the air and what light it throws, all in floor units (a square is 100, a
//! ball's radius [`Geo::BALL_R`], its middle at height [`MID`]), and the frame puts each where it belongs:
//!
//! - **On the boards** ([`Fx::floor`] a pen the show's light falls on, [`Fx::light`] a pen that adds light of its own,
//!   and [`Fx::square`], [`Fx::pool`], [`Fx::lane`], [`Fx::shock`], [`Fx::scorch`]): under the fighters and under their
//!   rings: nothing of it is seen inside a ring.
//! - **In the air** ([`Fx::tool`], [`Fx::blade`], [`Fx::beam`], [`Fx::bolt`], [`Fx::shot`], [`Fx::star`], [`Fx::puff`],
//!   [`Fx::chips`], [`Fx::ring3`], [`Fx::note`], [`Fx::streaks`]): outlined shapes at points with a height, each hidden
//!   by the balls nearer the camera. The rings behind them show through all but the solid things (tools, chips, notes),
//!   and those cast a shadow on the boards under them.
//! - **Light** ([`Fx::glow`] blooms on the picture, [`Fx::flash`] and [`Fx::lit`] light the boards, the balls and the
//!   front rows, [`Fx::sparks`], [`Fx::embers`]).
//!
//! The contact, the skid, the dust and the streaks of whoever it pushes are drawn for every
//! strike ([`super::push`]): a strike draws only what is its own. Lead-ins start no earlier than [`super::shapes::lead`]
//! says. The hit stop holds the frame a strike lands on (age 0): what strikes has to be there on it. An example, a thing
//! thrown at the first one it hits (`touch` is [`super::push::touch`]):
//!
//! ```ignore
//! let (me, to) = (scene.at(s.from), scene.at(s.hits[0].at));
//! let way = angle(me, to);
//! let blow = touch(to, way);                                     // beside the ball, not on its middle
//! if (-0.3..0.15).contains(&age) {
//!     // it flies out, is at the ball as the strike lands (the frame the picture holds) and springs back a little
//!     let u = eo(seg(age, -0.3, 0.0)) - 0.4 * eo(seg(age, 0.0, 0.15));
//!     let at = along(me, (blow.0, blow.1), u);
//!     let mut mallet = Tool::new(Place::along(up(at, MID), way + age * 24.0)); // spinning, in full view
//!     mallet
//!         .rod((-40.0, 0.0), (0.0, 0.0), 3.5, look.hi)
//!         .slab(&[(-6.0, -18.0), (14.0, -18.0), (14.0, 18.0), (-6.0, 18.0)], look.col);
//!     fx.tool(mallet);
//!     if age < 0.0 {
//!         fx.streaks(up(at, MID), way, 60.0, 14.0, look.hi, 1.0); // it is fast
//!     }
//! }
//! fx.shock(to, 130.0, seg(age, 0.0, 0.4), look.col);             // a ring of light over the boards
//! fx.flash(blow, look.col, 1.2, 100.0, age);                     // and the light it throws
//! ```

use std::sync::Arc;

use bf_core::dmath;
use bf_dive::stage::Sq;

use super::air::{Air, Band, Dome, Finish, Form, P3, Panes, Part, RingAt, What, shadows};
use super::geo::Geo;
use super::pen::{INK, Pen, mix};
use super::sheet::Sheet;
use super::show::ShowNow;
use super::tricks::piece::Parts;
use super::tricks::{Pictures, Tricks};
use crate::bold::px::rnd;
use crate::boxlook::{Ball, DrawnBall, Rig, Solid, View, fx::Spray};
use crate::camera::V3;
use crate::img::Img;
use crate::raster;

/// White.
pub const WHITE: V3 = [255.0, 255.0, 255.0];

/// The height of a standing ball's middle.
pub const MID: f64 = Geo::BALL_R;

/// How long a strike's light takes to go, seconds.
pub const FLASH_S: f64 = 0.4;

/// The most lights the strikes throw at once: the strongest are kept.
const MOST_LIGHTS: usize = 6;

/// How things thrown fall, floor units a second a second.
const FALL: f64 = 900.0;

/// How bright to the eye a light on the boards is at most (its colour's luminance, of 255): a yellow or a white one is
/// held to it, or it would bleach the boards.
const FULL_LIGHT: f64 = 175.0;

/// How bright `col` is to the eye, of 255.
fn luminance(col: V3) -> f64 {
    0.30 * col[0] + 0.59 * col[1] + 0.11 * col[2]
}

/// `col` as it lies on the boards when they are lit in it: a white one silver, or it would hide them.
fn lying(col: V3) -> V3 {
    let white = col[0].min(col[1]).min(col[2]) / 255.0;
    col.map(|c| c * (1.0 - 0.38 * white))
}

/// How much of its strength a light in `col` adds to the boards.
fn tame(col: V3) -> f64 {
    (FULL_LIGHT / luminance(col).max(1.0)).min(1.0)
}

/// `u` eased out (the kit's `eo`).
pub fn eo(u: f64) -> f64 {
    let v = 1.0 - u.clamp(0.0, 1.0);
    1.0 - v * v * v
}

/// `u` eased in (the kit's `ei`).
pub fn ei(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * u
}

/// Up and down again as `u` goes from 0 to 1 (the kit's `bump`).
pub fn bump(u: f64) -> f64 {
    dmath::sin(dmath::PI * u.clamp(0.0, 1.0))
}

/// How far `t` is from `a` to `b`, 0 to 1 (the kit's `seg`).
pub fn seg(t: f64, a: f64, b: f64) -> f64 {
    super::fighters::seg(t, a, b)
}

/// `a` to `b` by `u`.
pub fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// The point `u` of the way from `p` to `q`.
pub fn along(p: (f64, f64), q: (f64, f64), u: f64) -> (f64, f64) {
    (lerp(p.0, q.0, u), lerp(p.1, q.1, u))
}

/// The point `d` from `p` at angle `ang`.
pub fn polar(p: (f64, f64), ang: f64, d: f64) -> (f64, f64) {
    (p.0 + dmath::cos(ang) * d, p.1 + dmath::sin(ang) * d)
}

/// The angle from `p` to `q`.
pub fn angle(p: (f64, f64), q: (f64, f64)) -> f64 {
    dmath::atan2(q.1 - p.1, q.0 - p.0)
}

/// The distance from `p` to `q`.
pub fn dist(p: (f64, f64), q: (f64, f64)) -> f64 {
    dmath::hypot(q.0 - p.0, q.1 - p.1)
}

/// Floor point `p` at height `h`.
pub fn up(p: (f64, f64), h: f64) -> P3 {
    (p.0, p.1, h)
}

/// The point `by` farther from the camera than `at`, over floor and height each, at about the same place on the screen
/// (the camera looks down at 45 degrees): what is set there breaks out round whoever stands before it.
pub fn behind(at: P3, by: f64) -> P3 {
    (at.0, at.1 - by, at.2 - by)
}

/// The point `u` of the way along the line through `pts`, and the line's angle there.
pub fn along_path(pts: &[(f64, f64)], u: f64) -> ((f64, f64), f64) {
    let total: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let mut left = total * u.clamp(0.0, 1.0);
    for w in pts.windows(2) {
        let l = dist(w[0], w[1]);
        if left <= l || l <= 0.0 {
            let q = if l > 0.0 { left / l } else { 0.0 };
            return (along(w[0], w[1], q), angle(w[0], w[1]));
        }
        left -= l;
    }
    match pts {
        [.., a, b] => (*b, angle(*a, *b)),
        [a] => (*a, 0.0),
        [] => ((0.0, 0.0), 0.0),
    }
}

/// Where a thing drawn flat stands in the world: its page's middle and which ways its page's right and up go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The page's middle.
    pub at: P3,
    /// One unit to the page's right.
    pub x: P3,
    /// One unit up the page.
    pub y: P3,
}

impl Place {
    /// Pointing along the way `dir` in the world, turned about it to show the camera its broad side; up the page is up
    /// the screen.
    pub fn axis(at: P3, dir: P3) -> Place {
        let l = (dir.0 * dir.0 + dir.1 * dir.1 + dir.2 * dir.2).sqrt().max(1e-9);
        let x = (dir.0 / l, dir.1 / l, dir.2 / l);
        // across it and across the way to the camera, which looks down at 45 degrees from the front
        let y = (x.1 - x.2, -x.0, x.0);
        let ly = (y.0 * y.0 + y.1 * y.1 + y.2 * y.2).sqrt();
        let y = if ly < 1e-6 {
            (1.0, 0.0, 0.0)
        } else {
            (y.0 / ly, y.1 / ly, y.2 / ly)
        };
        let y = if y.2 < 0.0 { (-y.0, -y.1, -y.2) } else { y };
        Place { at, x, y }
    }

    /// Pointing at angle `ang` over the floor, showing the camera its broad side.
    pub fn along(at: P3, ang: f64) -> Place {
        Place::axis(at, (dmath::cos(ang), dmath::sin(ang), 0.0))
    }

    /// Facing the camera, turned by `roll` (radians, clockwise on the screen).
    pub fn facing(at: P3, roll: f64) -> Place {
        let (c, s) = (dmath::cos(roll), dmath::sin(roll));
        const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
        // right is (1, 0, 0), up the screen (0, -H, H)
        Place {
            at,
            x: (c, s * H, -s * H),
            y: (s, -c * H, c * H),
        }
    }

    /// The same page moved to `at`.
    pub fn moved(self, at: P3) -> Place {
        Place { at, ..self }
    }

    /// The same page turned by `ang` about its own upright: a card seen narrower and narrower, up to PI / 2, then from
    /// behind.
    pub fn turned(self, ang: f64) -> Place {
        let ((ax, ay, ah), (bx, by, bh)) = (self.x, self.y);
        // (its normal, toward whoever looks at it)
        let n = (ay * bh - ah * by, ah * bx - ax * bh, ax * by - ay * bx);
        let (c, s) = (dmath::cos(ang), dmath::sin(ang));
        Place {
            x: (ax * c + n.0 * s, ay * c + n.1 * s, ah * c + n.2 * s),
            ..self
        }
    }

    /// Lying level (a record, a drumhead), its page's right at angle `ang` over the floor.
    pub fn level(at: P3, ang: f64) -> Place {
        let (c, s) = (dmath::cos(ang), dmath::sin(ang));
        Place {
            at,
            x: (c, s, 0.0),
            y: (s, -c, 0.0),
        }
    }

    /// The world point of page point `p`.
    pub fn point(&self, p: (f64, f64)) -> P3 {
        (
            self.at.0 + self.x.0 * p.0 + self.y.0 * p.1,
            self.at.1 + self.x.1 * p.0 + self.y.1 * p.1,
            self.at.2 + self.x.2 * p.0 + self.y.2 * p.1,
        )
    }
}

/// A solid thing built of parts on a page (floor units, x along it, y up the page), stood in the world by its
/// [`Place`]: a slide, a mallet, a bell, a hook. One dark outline goes round all of it, and each part is lit from above.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    place: Place,
    /// Everything on its page is this much of the size it is given in.
    size: f64,
    parts: Vec<Part>,
}

impl Tool {
    /// Nothing yet, at `place`.
    pub fn new(place: Place) -> Tool {
        Tool::sized(place, 1.0)
    }

    /// Nothing yet, at `place`, and `size` times as big as what is drawn on its page, round the page's middle.
    pub fn sized(place: Place, size: f64) -> Tool {
        Tool {
            place,
            size,
            parts: Vec::new(),
        }
    }

    /// The world point of page point `p`.
    fn point(&self, p: (f64, f64)) -> P3 {
        self.place.point((self.size * p.0, self.size * p.1))
    }

    fn part(&mut self, form: Form, col: V3) -> &mut Tool {
        self.parts.push(Part {
            form,
            col,
            finish: Finish::Plain,
        });
        self
    }

    /// A flat plate with these corners.
    pub fn slab(&mut self, pts: &[(f64, f64)], col: V3) -> &mut Tool {
        let pts = pts.iter().map(|&p| self.point(p)).collect();
        self.part(Form::Poly(pts), col)
    }

    /// A flat plate with these corners in the world, whichever way it stands: one side of a box.
    pub fn side(&mut self, pts: &[P3], col: V3) -> &mut Tool {
        self.part(Form::Poly(pts.to_vec()), col)
    }

    /// An ellipse round `c`, `rx` by `ry`.
    pub fn oval(&mut self, c: (f64, f64), rx: f64, ry: f64, col: V3) -> &mut Tool {
        let pts: Vec<(f64, f64)> = (0..20)
            .map(|i| {
                let a = f64::from(i) * dmath::TAU / 20.0;
                (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
            })
            .collect();
        self.slab(&pts, col)
    }

    /// A round rod from `p` to `q`, `r` in radius.
    pub fn rod(&mut self, p: (f64, f64), q: (f64, f64), r: f64, col: V3) -> &mut Tool {
        self.taper(&[p, q], r, r, col)
    }

    /// A round rod through `pts`, its radius `r0` at the first and `r1` at the last.
    pub fn taper(&mut self, pts: &[(f64, f64)], r0: f64, r1: f64, col: V3) -> &mut Tool {
        let pts = pts.iter().map(|&p| self.point(p)).collect();
        self.part(Form::Rod(pts, r0 * self.size, r1 * self.size), col)
    }

    /// A ball of radius `r` at `c`.
    pub fn dot(&mut self, c: (f64, f64), r: f64, col: V3) -> &mut Tool {
        let c = self.point(c);
        self.part(Form::Dot(c, r * self.size), col)
    }

    /// The last part is polished metal.
    pub fn metal(&mut self) -> &mut Tool {
        self.finish(Finish::Metal)
    }

    /// The last part is white hot.
    pub fn hot(&mut self) -> &mut Tool {
        self.finish(Finish::Hot)
    }

    /// The last part is its own colour all over, and casts no shadow: a layer of a flame.
    pub fn flat(&mut self) -> &mut Tool {
        self.finish(Finish::Flat)
    }

    /// Its page's middle, and its parts.
    pub(super) fn taken(self) -> (P3, Vec<Part>) {
        (self.place.at, self.parts)
    }

    /// All of it `k` of its size, round its page's middle.
    fn shrink(&mut self, k: f64) {
        let c = self.place.at;
        let to = |p: &mut P3| *p = (lerp(c.0, p.0, k), lerp(c.1, p.1, k), lerp(c.2, p.2, k));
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
    }

    fn finish(&mut self, finish: Finish) -> &mut Tool {
        if let Some(p) = self.parts.last_mut() {
            p.finish = finish;
        }
        self
    }
}

/// Additive light for the bloom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    /// Where.
    pub at: P3,
    /// How far it reaches, floor units (60 px on the screen at most).
    pub r: f64,
    /// Its colour.
    pub col: V3,
    /// How strong, about 0 to 1.
    pub k: f64,
}

/// Light thrown on the boards, the fighters and the front rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// Where it shines from.
    pub at: P3,
    /// Its colour.
    pub col: V3,
    /// How strong (the sides' lamps: about 2.5).
    pub k: f64,
    /// How far it reaches, floor units.
    pub r: f64,
}

/// What the strikes of a frame draw off the boards, made before the world is drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Struck {
    /// Shapes in the air, drawn among the balls each at its own point.
    pub air: Vec<Air>,
    /// Additive light for the bloom.
    pub glows: Vec<Glow>,
    /// Light thrown on what stands about.
    pub lights: Vec<Light>,
    /// The kit's sparks.
    pub sprays: Vec<Spray>,
    /// How far the show's own lights are down, 0 to 1 (LIGHTS OUT).
    pub dark: f64,
    /// More glass balls beside the fighters': doubles of somebody, or small ones.
    pub balls: Vec<Ball>,
    /// Blocks and panels that stand in the world with the light and the shadows of the stage's own.
    pub solids: Vec<Solid>,
    /// What is done to the picture as a whole ([`super::tricks`]).
    pub tricks: Tricks,
}

impl Struck {
    /// Adds what another part drew.
    pub fn join(&mut self, other: Struck) {
        self.air.extend(other.air);
        self.glows.extend(other.glows);
        self.lights.extend(other.lights);
        self.sprays.extend(other.sprays);
        self.dark = self.dark.max(other.dark);
        self.balls.extend(other.balls);
        self.solids.extend(other.solids);
        self.tricks.join(other.tricks);
    }

    /// The show's rig with the strikes' strongest lights in it.
    pub fn rig(&self, show: &ShowNow) -> Rig {
        let mut lights = self.lights.clone();
        lights.sort_by(|a, b| (b.k * b.r).total_cmp(&(a.k * a.r)));
        let mut show = show.clone();
        if self.dark > 0.0 {
            let (rig, k) = (&mut show.rig, 1.0 - self.dark.min(1.0));
            for c in [&mut rig.amb, &mut rig.sky, &mut rig.spot.rgb] {
                *c = c.map(|v| v * k);
            }
            for p in &mut rig.points {
                p.1 = p.1.map(|v| v * k);
            }
        }
        for l in lights.iter().take(MOST_LIGHTS) {
            show.lit(l.at, l.col, l.k, l.r);
        }
        show.rig
    }

    /// Adds the glows to the painted world `arr`, `depth` deep, on which the balls in `drawn` stand: each is kept off their
    /// middles, where it would bleach who stands there (one beside a ball ends at its middle, and one set on a ball goes
    /// round it instead), and little of it falls on the `rings` where they show, which say whose side that one is on.
    /// (`parts` are the cameras of a stage that has moved.)
    pub(super) fn draw_glows(
        &self,
        arr: &mut Img<f32>,
        depth: &Img<f32>,
        view: &View,
        parts: Option<&Parts>,
        drawn: &[DrawnBall],
        rings: &[RingAt],
    ) {
        if self.glows.is_empty() {
            return;
        }
        let bare: Vec<((usize, usize), V3)> = rings
            .iter()
            .flat_map(|ring| ring.pixels(depth))
            .map(|(x, y)| ((x, y), std::array::from_fn(|c| f64::from(arr.px(x, y)[c]))))
            .collect();
        for g in &self.glows {
            let view = parts.and_then(|p| p.air(g.at)).unwrap_or(view);
            let k = view.px_per_unit(g.at.0, g.at.1, g.at.2);
            let s = view.to_screen(g.at.0, g.at.1, g.at.2);
            if g.k > 0.0 && k > 0.0 && s.0.is_finite() && s.1.is_finite() {
                for (at, r, k) in kept_off(s, (g.r * k).max(1.0), g.k, drawn) {
                    raster::add_glow(arr, at.0, at.1, r, g.col, k);
                }
            }
        }
        for ((x, y), was) in bare {
            for (v, was) in arr.px_mut(x, y).iter_mut().zip(was) {
                *v = lerp(was, f64::from(*v), GLOW_ON_RING) as f32;
            }
        }
    }
}

/// How much of a glow falls on a fighter's ring.
const GLOW_ON_RING: f64 = 0.15;

/// The glow at screen point `s`, `r` pixels in radius and `k` strong, kept off the middles of the balls in `drawn`: the
/// glows to draw for it (where, radius, strength).
fn kept_off(s: (f64, f64), r: f64, k: f64, drawn: &[DrawnBall]) -> Vec<((f64, f64), f64, f64)> {
    let on = drawn
        .iter()
        .map(|b| (dist(b.s, s), b))
        .filter(|(d, b)| *d < 0.5 * b.rp)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = match on {
        // round its rim, reaching out as far as the one would, within reason
        Some((_, b)) if r > b.rp => {
            let small = (r - 0.6 * b.rp).min(0.8 * b.rp);
            (0..12)
                .map(|i| {
                    (
                        polar(b.s, f64::from(i) * dmath::TAU / 12.0, 1.15 * b.rp),
                        small,
                        0.35 * k,
                    )
                })
                .collect()
        }
        Some(_) => vec![(s, r, k.min(0.25))],
        None => vec![(s, r, k)],
    };
    for (at, r, _) in &mut out {
        *r = drawn.iter().fold(*r, |r, b| r.min(dist(b.s, *at).max(0.5 * b.rp)));
    }
    out
}

/// What a strike draws with: see the module.
pub struct Fx<'a> {
    sheet: &'a mut Sheet,
    /// What it has drawn off the boards so far.
    pub out: Struck,
    /// Where what is thrown can land.
    ground: Ground,
    /// How much of their size solid things ([`Fx::tool`], [`Fx::pipe`]) have, 1 to 0: those of a strike whose play is
    /// already winding up for its next one shrink away ([`super::shapes::draw_strike`]).
    pub solid: f64,
    /// The fighters' balls on the stage (floor point under the middle, radius).
    pub clear: Vec<((f64, f64), f64)>,
    /// What shows the fighters' pictures, for those who draw on the boards with them.
    pub(super) pics: Option<Pictures<'a>>,
}

impl<'a> Fx<'a> {
    /// Draws on the stage's top `sheet`; `clear` the fighters' balls standing on it.
    pub fn new(sheet: &'a mut Sheet, geo: &Geo, clear: Vec<((f64, f64), f64)>) -> Fx<'a> {
        Fx {
            out: Struck::default(),
            ground: Ground {
                geo: *geo,
                open: sheet.open.clone(),
            },
            solid: 1.0,
            sheet,
            clear,
            pics: None,
        }
    }

    /// All is drawn: the solid things cast their shadows on the boards, and what is off them is handed over.
    pub fn done(self) -> Struck {
        shadows(&self.out.air, self.sheet);
        self.out
    }

    /// The stage's measures.
    pub(super) fn geo(&self) -> &Geo {
        &self.ground.geo
    }

    /// Whether there are boards at floor point `p`: no gap, and not past the stage's edge.
    pub fn over_boards(&self, p: (f64, f64)) -> bool {
        self.ground.boards(p)
    }

    // ---- on the boards

    /// A pen on the boards' colour, which the show's light falls on: dust, cracks, scrapes, painted shapes.
    pub fn floor(&mut self) -> Pen<'_> {
        self.sheet.paint()
    }

    /// A pen that adds light of the boards' own: what glows on them.
    pub fn light(&mut self) -> Pen<'_> {
        self.sheet.light()
    }

    /// Square `q` lit up in `col`, `k` strong (0 to 1): soft at its edges, brighter in the middle.
    pub fn square(&mut self, q: Sq, col: V3, k: f64) {
        let (x, y, ..) = self.ground.geo.sq_rect(f64::from(q.c), f64::from(q.r), 0.0);
        // (the boards take the colour first, as it is under any light: light alone would only bleach them)
        let col = lying(col);
        let mut pen = self.sheet.lit();
        for (ins, a) in [(3.0, 0.32), (8.0, 0.28), (15.0, 0.2), (27.0, 0.12)] {
            let side = Geo::SQ - 2.0 * ins;
            pen.rrect(x + ins, y + ins, side, side, 4.0 + ins * 0.6, col, a * k.min(1.0));
        }
        let k = k * tame(col);
        let mut pen = self.light();
        for (ins, a) in [(9.0, 0.03), (17.0, 0.04), (27.0, 0.05), (38.0, 0.07)] {
            let side = Geo::SQ - 2.0 * ins;
            pen.rrect(x + ins, y + ins, side, side, 4.0 + ins * 0.6, col, a * k);
        }
    }

    /// A pool of light on the boards round `at`, `r` in radius.
    pub fn pool(&mut self, at: (f64, f64), r: f64, col: V3, k: f64) {
        if k <= 0.0 {
            return;
        }
        // (many thin steps, so no edge shows; the boards take the colour, as in a square)
        const N: u32 = 14;
        let col = lying(col);
        let step = |i: u32| r * (1.0 - f64::from(i) / f64::from(N));
        let mut pen = self.sheet.lit();
        for i in 0..N {
            pen.disc(at, step(i), col, 0.07 * k.min(1.5));
        }
        let mut pen = self.light();
        for i in 0..N {
            pen.disc(at, step(i), col, 0.014 * k * tame(col));
        }
    }

    /// A skid of light on the boards from `p` to `q`, `w` wide at `q` and running out toward `p`.
    pub fn lane(&mut self, p: (f64, f64), q: (f64, f64), w: f64, col: V3, k: f64) {
        let l = dist(p, q);
        if l < 1.0 || k <= 0.0 {
            return;
        }
        let col = lying(col);
        let k = k * tame(col);
        let n = ((q.1 - p.1) / l, (p.0 - q.0) / l);
        let mut pen = self.light();
        for (s, a, from) in [(1.0, 0.16, 0.0), (0.62, 0.22, 0.12), (0.26, 0.34, 0.3)] {
            let (h, p) = (w * s / 2.0, along(p, q, from));
            pen.poly(
                &[
                    (p.0 + n.0 * h * 0.25, p.1 + n.1 * h * 0.25),
                    (q.0 + n.0 * h, q.1 + n.1 * h),
                    (q.0 - n.0 * h, q.1 - n.1 * h),
                    (p.0 - n.0 * h * 0.25, p.1 - n.1 * h * 0.25),
                ],
                if s < 0.3 { mix(col, WHITE, 0.5) } else { col },
                a * k,
            );
        }
    }

    /// A shock going out over the boards round `at` to radius `r` as `u` goes from 0 to 1: a hard bright ring with a
    /// white front, a wake of light inside it and a dark line in front.
    pub fn shock(&mut self, at: (f64, f64), r: f64, u: f64, col: V3) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let (now, left) = (r * eo(u), 1.0 - u);
        let w = 3.0 + 13.0 * left;
        let on = (left * 2.2).min(1.0);
        self.floor().ring(at, now + w / 2.0 + 2.5, 5.0, INK, 0.7 * on);
        self.floor().ring(at, now, w, col, 0.9 * on);
        let mut pen = self.light();
        pen.ring(at, now, w, col, 0.5 * on);
        pen.ring(at, now + w * 0.22, (w * 0.34).max(2.2), WHITE, 0.5 * on);
        // the wake
        let wake = (now * 0.45).min(60.0);
        for i in 0..3 {
            let q = (f64::from(i) + 0.5) / 3.0;
            pen.ring(
                at,
                (now - w / 2.0 - wake * q).max(1.0),
                wake / 3.0,
                col,
                0.20 * (1.0 - q) * on,
            );
        }
    }

    /// Soot and dust blown out over the boards round `at`, `r` in radius, `a` dark: ragged, from `seed`.
    pub fn scorch(&mut self, at: (f64, f64), r: f64, a: f64, seed: u64) {
        if a <= 0.0 {
            return;
        }
        let ragged = |k: f64| -> Vec<(f64, f64)> {
            (0..26u64)
                .map(|i| {
                    let long = if i % 2 == 0 {
                        0.72 + 0.28 * rnd(seed, i)
                    } else {
                        0.42 + 0.2 * rnd(seed, i)
                    };
                    polar(at, i as f64 * dmath::TAU / 26.0, r * long * k)
                })
                .collect()
        };
        let mut pen = self.floor();
        for (k, w) in [(1.0, 0.22), (0.75, 0.24), (0.5, 0.26)] {
            pen.poly(&ragged(k), [18.0, 13.0, 24.0], w * a);
        }
    }

    // ---- in the air

    /// Files a shape at `at`.
    pub fn air(&mut self, at: P3, what: What) {
        self.out.air.push(Air { at, what });
    }

    /// A solid thing: see [`Tool`]. It is sorted at its place, but before the star of the blow it strikes, and casts a
    /// shadow on the boards under it ([`Fx::done`]).
    pub fn tool(&mut self, mut tool: Tool) {
        if self.solid < 0.1 {
            return;
        }
        if self.solid < 1.0 {
            tool.shrink(self.solid);
        }
        self.loose(tool);
    }

    /// A solid thing already on its way: drawn whatever its strike does.
    fn loose(&mut self, tool: Tool) {
        let at = behind(tool.place.at, -8.0);
        self.air(at, What::Body(tool.parts));
    }

    /// The band along `pts`, filed in short stretches, so the balls it runs between hide it and are hidden by it rightly.
    pub fn band(&mut self, band: Band, step: usize) {
        let n = band.pts.len().saturating_sub(1);
        for i0 in (0..n).step_by(step.max(1)) {
            let i1 = (i0 + step.max(1)).min(n);
            let (a, b) = (band.pts[i0].0, band.pts[i1].0);
            let at = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, (a.2 + b.2) / 2.0);
            self.air(at, What::Band(band.clone(), i0, i1));
        }
    }

    /// A crescent sweeping round `c` (a floor point, at its height): `r` out, from angle `a0` to `a1`, `w` wide at its
    /// middle, thinning to its ends. Give it a growing `a1` to swing it.
    #[allow(clippy::too_many_arguments)]
    pub fn blade(&mut self, c: P3, r: f64, a0: f64, a1: f64, w: f64, col: V3, a: f64) {
        const N: u32 = 18;
        let pts: Vec<(P3, f64)> = (0..=N)
            .map(|i| {
                let u = f64::from(i) / f64::from(N);
                let at = polar((c.0, c.1), lerp(a0, a1, u), r);
                // fullest near the edge that leads
                let full = bump(dmath::pow(u, 1.7));
                (up(at, c.2), w / 2.0 * full)
            })
            .collect();
        self.band(
            Band {
                pts: pts.into(),
                col,
                core: 0.42,
                ink: true,
                a,
            },
            3,
        );
    }

    /// A beam from `p` to `q`, `w` wide: its outline, its body and a white core, with light along it. `a` its strength.
    pub fn beam(&mut self, p: P3, q: P3, w: f64, col: V3, a: f64) {
        let l = dist((p.0, p.1), (q.0, q.1)).max((q.2 - p.2).abs());
        let n = (l / 50.0).ceil().clamp(1.0, 24.0) as usize;
        let at = |i: usize| {
            let u = i as f64 / n as f64;
            (lerp(p.0, q.0, u), lerp(p.1, q.1, u), lerp(p.2, q.2, u))
        };
        let pts: Vec<(P3, f64)> = (0..=n).map(|i| (at(i), w / 2.0)).collect();
        self.band(
            Band {
                pts: pts.into(),
                col,
                core: 0.45,
                ink: true,
                a,
            },
            1,
        );
        for i in (0..=n).step_by(2) {
            self.glow(at(i), w * 1.8, col, 0.35 * a);
        }
    }

    /// Lightning along `pts`, `w` wide, jumping to a new way each time `flick` changes.
    pub fn bolt(&mut self, pts: &[P3], w: f64, col: V3, a: f64, flick: u64) {
        let mut line: Vec<(P3, f64)> = Vec::new();
        for (i, q) in pts.windows(2).enumerate() {
            let l = dist((q[0].0, q[0].1), (q[1].0, q[1].1));
            let n = (l / 22.0).ceil().clamp(3.0, 14.0) as u64;
            for j in 0..n {
                let u = j as f64 / n as f64;
                let off = if j == 0 { 0.0 } else { 26.0 };
                let r = |k: u64| off * (rnd(flick * 131 + i as u64 * 17 + k, j) - 0.5);
                line.push((
                    (
                        lerp(q[0].0, q[1].0, u) + r(1),
                        lerp(q[0].1, q[1].1, u) + r(2),
                        lerp(q[0].2, q[1].2, u) + 1.4 * r(3),
                    ),
                    w / 2.0 * (0.7 + 0.6 * rnd(flick + 5, j)),
                ));
            }
        }
        if let Some(&last) = pts.last() {
            line.push((last, w / 2.0));
        }
        for (p, _) in line.iter().step_by(3) {
            self.glow(*p, w * 4.0, col, 0.5 * a);
        }
        self.band(
            Band {
                pts: line.into(),
                col,
                core: 0.5,
                ink: true,
                a,
            },
            2,
        );
    }

    /// A line of light through `pts` (oldest first), `w` wide at the last and running out to the first: a trail.
    pub fn trail(&mut self, pts: &[P3], w: f64, col: V3, a: f64) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let pts: Arc<[(P3, f64)]> = pts
            .iter()
            .enumerate()
            .map(|(i, &p)| (p, w / 2.0 * (0.12 + 0.88 * i as f64 / (n - 1) as f64)))
            .collect();
        self.band(
            Band {
                pts,
                col,
                core: 0.35,
                ink: false,
                a,
            },
            2,
        );
    }

    /// A ball of stuff flying: at the last of `path` (oldest first) with its trail behind it, `r` in radius.
    pub fn shot(&mut self, path: &[P3], r: f64, col: V3) {
        let Some(&at) = path.last() else { return };
        self.trail(path, 1.7 * r, col, 0.55);
        let mut ball = Tool::new(Place::facing(at, 0.0));
        ball.dot((0.0, 0.0), r, col)
            .dot((-0.28 * r, 0.30 * r), 0.34 * r, mix(col, WHITE, 0.85));
        self.tool(ball);
        self.glow(at, 3.0 * r, col, 0.5);
    }

    /// An impact star at `at`, `r` out to its spikes: big and white hot for two frames, broken open for one more, gone
    /// after a tenth of a second. The hit stop holds its first frame, so set it beside the ball it strikes, not on its
    /// middle.
    pub fn star(&mut self, at: P3, r: f64, col: V3, age: f64, seed: u64) {
        if (0.0..STAR_S).contains(&age) {
            // (a pale one is deepened, so its white middle still stands out)
            let col = mix(INK, col, (190.0 / luminance(col).max(1.0)).min(1.0));
            self.air(at, What::Star(r, col, age / STAR_S, seed));
        }
    }

    /// A puff of dust or smoke, `r` in radius at its fullest, swelling and thinning as `u` goes from 0 to 1 (at 0 it is not
    /// there yet).
    pub fn puff(&mut self, at: P3, r: f64, col: V3, u: f64, seed: u64) {
        if u > 0.0 && u < 1.0 {
            self.air(at, What::Puff(r, col, u, seed));
        }
    }

    /// `n` splinters thrown from `at`, `age` seconds ago, `speed` hard: they fly, fall, bounce once off the boards and lie
    /// a moment, gone after `life`. `way` throws them mostly that way over the floor.
    #[allow(clippy::too_many_arguments)]
    pub fn chips(&mut self, at: P3, way: Option<f64>, age: f64, life: f64, n: u64, speed: f64, col: V3, seed: u64) {
        if !(0.0..life).contains(&age) {
            return;
        }
        for i in 0..n {
            let ends = life * (0.65 + 0.35 * rnd(seed, 60 + i));
            if age >= ends {
                continue;
            }
            let Some((p, spin)) = thrown(at, way, age, speed, seed.wrapping_mul(31) + i, &self.ground) else {
                continue;
            };
            let long = (5.0 + 7.0 * rnd(seed, 80 + i)) * (1.0 - 0.6 * seg(age, 0.7 * ends, ends));
            let tone = [col, mix(col, WHITE, 0.35), mix(col, INK, 0.35)][(i % 3) as usize];
            let mut chip = Tool::new(Place::facing(p, spin));
            chip.slab(
                &[(-long, -2.0), (long * 0.6, -3.0), (long, 0.5), (-long * 0.4, 3.0)],
                tone,
            );
            self.loose(chip);
        }
    }

    /// `n` drops of water thrown up from `at`, `age` seconds ago, as [`Fx::chips`] are; each is gone where it lands.
    #[allow(clippy::too_many_arguments)]
    pub fn splash(&mut self, at: P3, age: f64, life: f64, n: u64, speed: f64, col: V3, seed: u64) {
        if !(0.0..life).contains(&age) {
            return;
        }
        for i in 0..n {
            let fly = |age: f64| thrown(at, None, age, speed, seed.wrapping_mul(43) + i, &self.ground);
            let (Some((p, _)), Some((q, _))) = (fly(age), fly((age - 0.03).max(0.0))) else {
                continue;
            };
            if p.2 <= 3.5 {
                continue;
            }
            let r = (3.4 + 3.6 * rnd(seed, 70 + i)) * (1.0 - 0.5 * seg(age, 0.6 * life, life));
            let mut drop = Tool::new(Place::axis(p, (p.0 - q.0, p.1 - q.1, p.2 - q.2 + 0.01)));
            // a round drop with its tail behind it
            drop.taper(&[(-2.6 * r, 0.0), (0.0, 0.0)], 0.3 * r, r, col)
                .dot((0.0, 0.0), r, col)
                .dot((0.1 * r, 0.35 * r), 0.42 * r, WHITE)
                .hot();
            self.loose(drop);
        }
    }

    /// A shock ring at height `at.2` round `at`, `r` in radius and `w` thick, thicker toward the camera. `a` its
    /// strength.
    pub fn ring3(&mut self, at: P3, r: f64, w: f64, col: V3, a: f64) {
        const N: u32 = 36;
        if r <= 0.0 || a <= 0.0 {
            return;
        }
        let pts: Vec<(P3, f64)> = (0..=N)
            .map(|i| {
                let an = f64::from(i % N) * dmath::TAU / f64::from(N);
                let near = (dmath::sin(an) + 1.0) / 2.0;
                (up(polar((at.0, at.1), an, r), at.2), w / 2.0 * (0.55 + 0.75 * near))
            })
            .collect();
        self.band(
            Band {
                pts: pts.into(),
                col,
                core: 0.38,
                ink: true,
                a,
            },
            2,
        );
    }

    /// An arc of a [`Fx::ring3`] from angle `a0` to `a1`, thinning to its ends: a wave of sound.
    #[allow(clippy::too_many_arguments)]
    pub fn arc3(&mut self, at: P3, r: f64, a0: f64, a1: f64, w: f64, col: V3, a: f64) {
        let n = ((a1 - a0).abs() * r / 16.0).ceil().clamp(6.0, 30.0) as u32;
        let pts: Vec<(P3, f64)> = (0..=n)
            .map(|i| {
                let u = f64::from(i) / f64::from(n);
                (
                    up(polar((at.0, at.1), lerp(a0, a1, u), r), at.2),
                    w / 2.0 * dmath::pow(bump(0.06 + 0.88 * u), 0.7),
                )
            })
            .collect();
        self.band(
            Band {
                pts: pts.into(),
                col,
                core: 0.36,
                ink: true,
                a,
            },
            2,
        );
    }

    /// A blast of sound out of `at` toward `ang`: `n` waves `spread` either side travelling `len` as `u` goes from 0 to 1,
    /// with their light.
    #[allow(clippy::too_many_arguments)]
    pub fn blast(&mut self, at: P3, ang: f64, len: f64, spread: f64, col: V3, u: f64, n: u32) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        for i in 0..n {
            let q = u * (1.0 + 0.17 * f64::from(n - 1)) - 0.17 * f64::from(i);
            if q <= 0.04 || q >= 1.0 {
                continue;
            }
            let w = 7.0 + 11.0 * (1.0 - q);
            let c = if i % 2 == 0 { col } else { mix(col, WHITE, 0.45) };
            self.arc3(
                at,
                len * q,
                ang - spread,
                ang + spread,
                w,
                c,
                ((1.0 - q) * 2.4).min(1.0),
            );
            self.glow(up(polar((at.0, at.1), ang, len * q), at.2), 34.0, col, 0.3 * (1.0 - q));
        }
    }

    /// A music note, `size` high, leaning by `tilt`.
    pub fn note(&mut self, at: P3, size: f64, col: V3, tilt: f64) {
        let s = size / 10.0;
        let mut n = Tool::new(Place::facing(at, tilt));
        n.rod((1.2 * s, -3.0 * s), (1.2 * s, 6.0 * s), 0.75 * s, col)
            .taper(
                &[(1.2 * s, 6.0 * s), (4.4 * s, 3.6 * s), (4.6 * s, 0.8 * s)],
                1.1 * s,
                0.6 * s,
                col,
            )
            .oval((-0.9 * s, -3.4 * s), 2.7 * s, 2.0 * s, col);
        self.tool(n);
    }

    /// Speed lines trailing a fast thing at `at` that moves toward `ang`: up to `len` long, over a width of `wide`
    /// either side.
    pub fn streaks(&mut self, at: P3, ang: f64, len: f64, wide: f64, col: V3, a: f64) {
        if len < 4.0 || a <= 0.0 {
            return;
        }
        const N: u32 = 7;
        for i in 0..N {
            let v = f64::from(i) / f64::from(N - 1) * 2.0 - 1.0;
            let place = Place::along(at, ang);
            let (h, long) = (v * wide, len * (0.55 + 0.45 * rnd(9, u64::from(i) + 3)));
            let start = -wide * 0.9 * (1.0 - v * v).max(0.0).sqrt() - 5.0 * f64::from(i % 3);
            let pts = [
                (place.point((start - long, h)), 0.6),
                (place.point((start - long * 0.4, h)), 1.6),
                (place.point((start, h)), 1.0),
            ];
            self.band(
                Band {
                    pts: pts.into(),
                    col: mix(col, WHITE, if i % 2 == 0 { 0.7 } else { 0.3 }),
                    core: 0.0,
                    ink: false,
                    a: a * (0.55 + 0.35 * rnd(4, u64::from(i))),
                },
                2,
            );
        }
    }

    /// Dust thrown up in a ring round the foot at `at`: `r` out at the end, as `u` goes from 0 to 1.
    pub fn dust(&mut self, at: (f64, f64), r: f64, u: f64, seed: u64) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        for i in 0..9u64 {
            let an = (i as f64 + 0.6 * rnd(seed, i)) * dmath::TAU / 9.0;
            let out = r * (0.55 + 0.45 * eo(u)) * (0.85 + 0.3 * rnd(seed, 30 + i));
            let size = r * (0.24 + 0.14 * rnd(seed, 50 + i));
            self.puff(up(polar(at, an, out), 6.0 + 10.0 * u), size, DUST, u, seed * 13 + i);
        }
    }

    /// One more glass ball: `Ball { scale: 0.4, ..Ball::new(who, at) }` is a small double of fighter `who` with its middle at
    /// `at`. It takes the light and casts a shadow as the fighters do.
    pub fn ball(&mut self, ball: Ball) {
        self.out.balls.push(ball);
    }

    /// A block or a panel that stands in the world as the stage does, with its light on every face and its shadow. (A
    /// [`Tool`] has the dark outline of the strikes instead.)
    pub fn block(&mut self, block: Solid) {
        self.out.solids.push(block);
    }

    /// A blow that lands at `at`, `age` seconds ago, going `way` over the floor (nothing: from above, every way), in `col`:
    /// its star, its white hot point, its sparks, its light on whoever stands there and on the boards, and the dust under it.
    /// `size` is 1 for a hit of usual strength.
    pub fn blow(&mut self, at: P3, way: Option<f64>, col: V3, size: f64, age: f64, seed: u64) {
        if !(0.0..1.0).contains(&age) {
            return;
        }
        self.star(at, 50.0 * size, col, age, seed);
        let hot = 1.0 - seg(age, 0.03, 0.22);
        if hot > 0.0 {
            self.glow(at, 26.0 * size, WHITE, 0.28 * hot * hot);
            self.glow(at, 46.0 * size, col, 0.30 * hot);
        }
        self.flash(at, col, 1.2 * size, 84.0, age);
        let ember = mix(col, [255.0, 214.0, 120.0], 0.45);
        let n = (15.0 * size).round() as u64;
        match way {
            Some(way) => self.embers(at, way, age, 0.55, n, 330.0, ember, seed),
            None => (0..3u64).for_each(|i| {
                let way = (i as f64 + rnd(seed, i)) * dmath::TAU / 3.0;
                self.embers(at, way, age, 0.55, n.div_ceil(3), 300.0, ember, seed + i);
            }),
        }
        let foot = (at.0, at.1);
        self.pool(foot, 104.0 * size, col, 0.9 * (1.0 - seg(age, 0.02, 0.34)));
        self.dust(foot, 62.0 * size, seg(age, 0.02, 0.55), seed);
    }

    // ---- light

    /// Light added to the picture round `at`, `r` across the floor, for the bloom. It stops short of the balls' middles,
    /// and set on a ball it goes round it ([`Struck::draw_glows`]).
    pub fn glow(&mut self, at: P3, r: f64, col: V3, k: f64) {
        if k > 0.0 {
            self.out.glows.push(Glow { at, r, col, k });
        }
    }

    /// Light thrown from `at` on the boards, the balls and the front rows, `k` strong (the sides' lamps: about 2.5),
    /// reaching about `r`.
    pub fn lit(&mut self, at: P3, col: V3, k: f64, r: f64) {
        if k > 0.0 {
            self.out.lights.push(Light { at, col, k, r });
        }
    }

    /// A strike's light: up at once as it lands, gone after [`FLASH_S`].
    pub fn flash(&mut self, at: P3, col: V3, k: f64, r: f64, age: f64) {
        if (0.0..FLASH_S).contains(&age) {
            let left = 1.0 - age / FLASH_S;
            self.lit((at.0, at.1, at.2.max(60.0)), col, k * left * left, r);
        }
    }

    /// The kit's sparks flung every way from `at`, `n` of them.
    pub fn sparks(&mut self, at: P3, col: V3, n: usize, age: f64, seed: u64) {
        const LIFE: f64 = 0.45;
        if (0.0..LIFE).contains(&age) {
            self.out.sprays.push(Spray {
                at,
                dt: age,
                seed,
                spark: (col, n, 4.2, LIFE),
                flash: false,
            });
        }
    }

    /// Glowing sparks thrown from `at` mostly toward `way`, `age` seconds ago: short streaks of light that fall and bounce
    /// once, white hot at first.
    #[allow(clippy::too_many_arguments)]
    pub fn embers(&mut self, at: P3, way: f64, age: f64, life: f64, n: u64, speed: f64, col: V3, seed: u64) {
        if !(0.0..life).contains(&age) {
            return;
        }
        for i in 0..n {
            let ends = life * (0.5 + 0.5 * rnd(seed, 90 + i));
            if age >= ends {
                continue;
            }
            let one = seed.wrapping_mul(97) + i;
            let fly = |age: f64| thrown(at, Some(way), age, speed, one, &self.ground);
            let (Some((p, _)), Some((q, _))) = (fly(age), fly((age - 0.035).max(0.0))) else {
                continue;
            };
            let left = 1.0 - age / ends;
            let hot = mix(col, WHITE, left * left * left);
            let mid = |a: f64, b: f64| (a + b) / 2.0;
            let pts: Arc<[(P3, f64)]> = [(q, 0.6), (p, 1.6)].into();
            self.air(
                (mid(p.0, q.0), mid(p.1, q.1), mid(p.2, q.2)),
                What::Band(
                    Band {
                        pts,
                        col: hot,
                        core: 0.0,
                        ink: false,
                        a: 0.45 + 0.55 * left,
                    },
                    0,
                    1,
                ),
            );
        }
    }

    // ---- solid tubes

    /// A solid tube along `pts`, each with its radius there: a cable, a snake, a bent pipe. Filed in short stretches as a
    /// [`Fx::band`] is, so it winds round a ball; no ring shows through it and it casts a shadow. `shine` is how much of
    /// its width is a white streak, 0 for wood or rubber.
    pub fn pipe(&mut self, pts: &[(P3, f64)], col: V3, shine: f64) {
        if self.solid < 0.1 {
            return;
        }
        let band = Band {
            pts: pts.iter().map(|&(p, r)| (p, r * self.solid)).collect(),
            col,
            core: shine,
            ink: true,
            a: 1.0,
        };
        for i in 0..pts.len().saturating_sub(1) {
            let (a, b) = (pts[i].0, pts[i + 1].0);
            let at = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, (a.2 + b.2) / 2.0);
            self.air(at, What::Pipe(band.clone(), i, i + 1));
        }
    }
}

// ---- see-through things, for the specials
impl Fx<'_> {
    /// A dome of glass `r` in radius over the fighter at floor point `foot`: before it, but behind whoever stands nearer.
    pub fn dome(&mut self, dome: Dome) {
        self.air((dome.foot.0, dome.foot.1 + 0.55 * dome.r, 30.0), What::Dome(dome));
    }

    /// See-through panes in one outline, sorted at `at`.
    pub fn panes(&mut self, at: P3, panes: Panes) {
        self.air(at, What::Panes(panes));
    }

    /// A see-through picture of fighter `who`'s own ball with its middle at `at`, `r` in radius, in the light of `col`.
    pub fn ghost(&mut self, at: P3, who: usize, r: f64, col: V3, a: f64) {
        if a > 0.0 && r > 0.0 {
            self.air(at, What::Ghost(who, r, col, a));
        }
    }

    /// A wave of sound standing on the boards: a wall of light curved round floor point `at`, `r` out, from angle `a0` to
    /// `a1`, `h` high in its middle and running out to its ends, its crest burning. `a` its strength.
    #[allow(clippy::too_many_arguments)]
    pub fn standing(&mut self, at: (f64, f64), r: f64, (a0, a1): (f64, f64), h: f64, col: V3, a: f64) {
        const N: usize = 8;
        if a <= 0.0 || r <= 0.0 {
            return;
        }
        let u = |i: usize| i as f64 / N as f64;
        let foot = |i: usize| polar(at, lerp(a0, a1, u(i)), r);
        let top = |i: usize| up(foot(i), h * (0.62 + 0.38 * bump(u(i))));
        for i in (0..N).step_by(2) {
            let mid = foot(i + 1);
            let panes = (i..i + 2)
                .flat_map(|j| {
                    let half = |i: usize| {
                        let (p, q) = (foot(i), top(i));
                        up(p, 0.5 * q.2)
                    };
                    [
                        (
                            vec![up(foot(j), 0.0), up(foot(j + 1), 0.0), half(j + 1), half(j)],
                            col,
                            0.40 * a,
                        ),
                        (
                            vec![half(j), half(j + 1), top(j + 1), top(j)],
                            mix(col, WHITE, 0.25),
                            0.55 * a,
                        ),
                    ]
                })
                .collect();
            self.panes(
                up(mid, 10.0),
                Panes {
                    edge: Vec::new(),
                    panes,
                    glint: 0.0,
                },
            );
        }
        let crest: Arc<[(P3, f64)]> = (0..=N).map(|i| (top(i), 2.0 + 4.0 * bump(u(i)))).collect();
        self.band(
            Band {
                pts: crest,
                col,
                core: 0.3,
                ink: true,
                a: (1.5 * a).min(1.0),
            },
            2,
        );
    }
}

/// How long an impact star lives, seconds.
pub const STAR_S: f64 = 0.1;

/// The stage dust's colour.
pub const DUST: V3 = [194.0, 176.0, 202.0];

/// Where what is thrown can land: the stage, but not its open squares.
struct Ground {
    geo: Geo,
    /// The open squares' back-left corners.
    open: Vec<(f64, f64)>,
}

impl Ground {
    /// Whether floor point `p` is over an open square.
    fn hole(&self, p: (f64, f64)) -> bool {
        let over = |v: f64, from: f64| (from..from + Geo::SQ).contains(&v);
        self.open.iter().any(|q| over(p.0, q.0) && over(p.1, q.1))
    }

    /// Whether something lands on boards at floor point `p`. (What flies behind the stage lands at the LED wall's foot.)
    fn boards(&self, p: (f64, f64)) -> bool {
        self.geo.holds((p.0, p.1.max(self.geo.y0)))
    }

    /// `to`, or where a thing that slides there from `from` stops at the edge of the boards.
    fn kept(&self, from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
        if self.boards(to) {
            return to;
        }
        let (mut on, mut off) = (0.0, 1.0);
        for _ in 0..12 {
            let u = 0.5 * (on + off);
            if self.boards(along(from, to, u)) {
                on = u
            } else {
                off = u
            }
        }
        along(from, to, on)
    }
}

/// Where thing `one` thrown from `at` is `age` seconds later and how far it has turned: out over the floor (mostly toward
/// `way`), up, down, one bounce, and still. What flies past the side or the front of the stage falls on, to the field, and
/// is gone there: None. So is what comes down in an open hole, as it goes into it.
fn thrown(at: P3, way: Option<f64>, age: f64, speed: f64, one: u64, ground: &Ground) -> Option<(P3, f64)> {
    let r = |i: u64| rnd(one, i);
    let ang = match way {
        Some(w) => w + (r(1) - 0.5) * 1.5,
        None => r(1) * dmath::TAU,
    };
    let (vf, vh) = (speed * (0.35 + 0.65 * r(2)), speed * (0.35 + 0.75 * r(3)));
    // out over the floor: fast at first, the air slowing it
    let gone = |t: f64| 2.0 * vf * (1.0 - dmath::exp(-4.5 * t)) / 4.5;
    let h0 = at.2.max(3.0);
    // when it first lands, and what is left of its way after the bounce
    let land = (vh + (vh * vh + 2.0 * FALL * (h0 - 3.0)).sqrt()) / FALL;
    let vb = 0.35 * (FALL * land - vh);
    let again = 2.0 * vb / FALL;
    let first = polar((at.0, at.1), ang, gone(land));
    let boards = ground.boards(first);
    if ground.hole(first) && age >= land {
        return None;
    }
    let (h, out) = if age < land || !boards {
        (h0 + vh * age - FALL * age * age / 2.0, gone(age))
    } else {
        let b = (age - land).min(again);
        (
            3.0 + vb * b - FALL * b * b / 2.0,
            gone(land) + 0.4 * (gone(land + b) - gone(land)),
        )
    };
    let mut p = polar((at.0, at.1), ang, out);
    if boards && age >= land {
        // (what bounces on the boards comes to rest on them)
        p = ground.kept(first, p);
        if ground.hole(p) {
            // (its bounce takes it into a hole)
            return None;
        }
    }
    let (rests, low) = if boards {
        (land + again, 3.0)
    } else {
        (f64::INFINITY, Geo::FIELD_H)
    };
    let spin = r(4) * dmath::TAU + (r(5) - 0.5) * 40.0 * age.min(rests);
    (h >= low - 1e-6 || boards).then(|| (up(p, h.max(low)), spin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_easings_run_from_0_to_1() {
        for f in [eo, ei] {
            assert_eq!(f(0.0), 0.0);
            assert_eq!(f(1.0), 1.0);
            assert_eq!(f(2.0), 1.0);
        }
        assert!(bump(0.5) > 0.99 && bump(0.0).abs() < 1e-12);
    }

    /// A page shows the camera its broad side whichever way it points, and its up is never down.
    #[test]
    fn a_place_always_shows_its_broad_side() {
        const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
        for i in 0..24 {
            let p = Place::along((0.0, 0.0, 42.0), f64::from(i) * dmath::TAU / 24.0);
            let dot = |a: P3, b: P3| a.0 * b.0 + a.1 * b.1 + a.2 * b.2;
            assert!(dot(p.x, p.y).abs() < 1e-9 && (dot(p.y, p.y) - 1.0).abs() < 1e-9);
            assert!(
                dot(p.y, (0.0, H, H)).abs() < 1e-9,
                "its up lies across the way to the camera"
            );
            assert!(p.y.2 >= 0.0);
        }
    }

    /// A solid thing darkens the boards right under it: as one, however many parts it has, less from higher up; what is
    /// hot casts no shadow.
    #[test]
    fn a_solid_thing_casts_one_shadow() {
        let geo = Geo::new(7);
        let bare = Sheet::boards(&geo);
        let light = |s: &Sheet| {
            let spots = (340..360).flat_map(|y| (340..360).map(move |x| (x, y)));
            spots
                .map(|(x, y)| s.shown(x, y).iter().map(|&c| f64::from(c)).sum::<f64>())
                .sum::<f64>()
        };
        // how light the boards stay under a round thing of `parts` alike at height `h`
        let under = |h: f64, parts: usize, hot: bool| {
            let mut sheet = bare.clone();
            let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
            let mut tool = Tool::new(Place::facing((350.0, 350.0, h), 0.0));
            for _ in 0..parts {
                tool.dot((0.0, 0.0), 20.0, WHITE);
                if hot {
                    tool.hot();
                }
            }
            fx.tool(tool);
            fx.done();
            light(&sheet) / light(&bare)
        };
        let low = under(MID, 1, false);
        assert!(low < 0.6, "{low}");
        assert_eq!(under(MID, 3, false), low, "one shadow");
        assert!(under(200.0, 1, false) > low + 0.15, "less from higher up");
        assert_eq!(under(MID, 1, true), 1.0, "what is hot casts none");
        // a tube casts one as a tool does
        let mut sheet = bare.clone();
        let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
        fx.pipe(&[((300.0, 350.0, MID), 20.0), ((400.0, 350.0, MID), 20.0)], WHITE, 0.0);
        fx.done();
        assert!(light(&sheet) / light(&bare) < 0.6, "a tube's shadow");
    }

    /// A stage of five squares a side with these ones open.
    fn stage(open: &[(f64, f64)]) -> Ground {
        Ground {
            geo: Geo::new(5),
            open: open.to_vec(),
        }
    }

    /// What comes down in an open square goes into it: nothing lies or bounces over a hole.
    #[test]
    fn nothing_thrown_rests_over_a_hole() {
        let ground = stage(&[(200.0, 200.0), (300.0, 200.0)]);
        let mut into = 0;
        for one in 0..80 {
            let at = |age: f64| thrown((190.0, 250.0, 42.0), Some(0.0), age, 260.0, one, &ground);
            for i in 0..100 {
                if let Some((p, _)) = at(f64::from(i) * 0.02) {
                    assert!(p.2 > 3.0 || !ground.hole((p.0, p.1)), "{p:?} lies over a hole");
                }
            }
            into += usize::from(at(3.0).is_none());
        }
        assert!(into > 20, "{into} went into it");
    }

    /// What is thrown falls, bounces and comes to rest on the boards, never under them.
    #[test]
    fn what_is_thrown_comes_to_rest() {
        for one in 0..40 {
            let at = |age: f64| {
                thrown((250.0, 250.0, 42.0), None, age, 260.0, one, &stage(&[]))
                    .expect("on the boards")
                    .0
            };
            assert!((0..200).all(|i| at(f64::from(i) * 0.02).2 >= 3.0));
            assert_eq!(at(3.0), at(4.0));
        }
    }

    /// What is thrown past the stage's sides or front never lies in the air there: it falls to the field and is gone.
    #[test]
    fn nothing_thrown_rests_in_the_air_beside_the_stage() {
        let mut past = 0;
        for one in 0..80 {
            let way = if one % 2 == 0 { 0.0 } else { dmath::PI / 2.0 };
            let at = |age: f64| thrown((450.0, 450.0, 42.0), Some(way), age, 260.0, one, &stage(&[]));
            if let Some((p, _)) = at(3.0) {
                assert!(p.0 <= 500.0 && p.1 <= 500.0 && p.2 <= 3.0, "{p:?}");
            } else {
                past += 1;
            }
        }
        assert!(past > 20, "{past} went over the edge");
    }

    /// No glow bleaches a ball's middle, wherever it is set and however big it is; one set on a ball still shows round it.
    #[test]
    fn glows_keep_off_the_balls_middles() {
        let (c, rp) = ((100.0, 100.0), 24.0);
        let ball = |k: usize, s: (f64, f64)| DrawnBall { k, s, rp };
        let drawn = [ball(0, c), ball(1, (140.0, 118.0))];
        // how much of the glows lies at a point (the kit's kernel, about)
        let light = |glows: &[((f64, f64), f64, f64)], p: (f64, f64)| -> f64 {
            let one = |&(at, r, k): &((f64, f64), f64, f64)| k * (1.0 - dist(at, p) / r).max(0.0);
            glows.iter().map(|g| one(g) * one(g) / g.2).sum()
        };
        for d in 0..40 {
            for r in [8.0, 30.0, 60.0] {
                let s = polar(c, 0.7 * f64::from(d), f64::from(d) * 1.5);
                let glows = kept_off(s, r, 0.8, &drawn);
                for b in &drawn {
                    let on = light(&glows, b.s);
                    assert!(on <= 0.26, "{on:.2} on a ball's middle, {d} off, {r} px");
                }
                if d == 0 && r > rp {
                    assert!(light(&glows, (c.0 - 1.2 * rp, c.1)) > 0.2, "it shows round the ball");
                }
            }
        }
        assert_eq!(kept_off((10.0, 10.0), 30.0, 0.8, &drawn), [((10.0, 10.0), 30.0, 0.8)]);
    }

    /// A glow set right on a fighter's ring lights the boards round it, but leaves the ring its colour.
    #[test]
    fn a_ring_keeps_its_colour_under_a_glow() {
        let geo = Geo::new(7);
        let whole = geo.whole();
        let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
        let foot = (350.0, 350.0);
        let ring = RingAt::new(&view, foot);
        let near = |out: f64| {
            let (x, y) = view.to_screen(foot.0, foot.1 + out * Geo::BALL_R, 0.0);
            (x as usize, y as usize)
        };
        let glow = Glow {
            at: up((foot.0, foot.1 + 1.08 * Geo::BALL_R), 0.0),
            r: 70.0,
            col: WHITE,
            k: 0.6,
        };
        let struck = Struck {
            glows: vec![glow],
            ..Struck::default()
        };
        let side = [160.0, 40.0, 220.0];
        let mut arr = Img::filled(360, 640, &side);
        let depth = Img::filled(360, 640, &[1e6]);
        struck.draw_glows(&mut arr, &depth, &view, None, &[], &[ring]);
        let brighter = |(x, y): (usize, usize)| arr.px(x, y)[1] - side[1];
        assert!(brighter(near(1.08)) < 30.0, "{} on the ring", brighter(near(1.08)));
        assert!(brighter(near(1.4)) > 60.0, "{} beside it", brighter(near(1.4)));
    }

    /// A strike's light is up as it lands and gone in 0.4 s.
    #[test]
    fn a_flash_goes_in_time() {
        let geo = Geo::new(5);
        let mut sheet = Sheet::boards(&geo);
        let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
        for age in [-0.01, 0.0, 0.2, 0.4] {
            fx.flash((100.0, 100.0, 42.0), WHITE, 2.0, 100.0, age);
        }
        let k: Vec<f64> = fx.out.lights.iter().map(|l| l.k).collect();
        assert_eq!(k, vec![2.0, 0.5]);
    }
}
