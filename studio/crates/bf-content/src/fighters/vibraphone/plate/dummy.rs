//! The crash-test sheep: it stands off the line every time, chewing, and flies every time, so that nobody needs the rule
//! explained. It has the crash tests' sign on its wool.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::config::W;
use bf_picture::img::Img;

use super::super::act::Scene;
use super::super::draw::{
    CREAM, INK, P2, Put, W2, dist, dust_ring, lerp_p, lerp2, line, oval, polar, put, px, round, shadow, sprite,
};
use super::metal::SAND;
use super::run::Run;

/// Half as high as it is, to its feet (pixels), and how many pixels a unit of height is.
const TALL: f64 = 18.0;
/// How high the plate throws it (ring units: some 62 pixels).
const THROWN: f64 = 3.2;
/// Beats a flight takes.
const FLIGHT: f64 = 0.92;
/// The crash tests' yellow.
const SIGN: [f64; 3] = [255.0, 206.0, 40.0];

/// It, at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sheep {
    /// Where on the floor (or over which place of it), and how high (ring units).
    pub(super) p: W2,
    pub(super) h: f64,
    /// Where it really is on the picture, once it leaves the ring.
    gone: Option<P2>,
    th: f64,
    k: P2,
    scared: bool,
    left: bool,
    /// When it last came down.
    landed: Option<f64>,
}

impl Run {
    /// Where the crash-test sheep is at `t`.
    pub(super) fn sheep(&self, s: &Scene<'_>, t: f64) -> Option<Sheep> {
        let first = self.bows.first()?;
        let beat = self.beat;
        let foe = |t: f64| s.was(1 - s.k, t);
        let faces = |p: W2, t: f64| {
            let q = foe(t);
            (q[0] - q[1]) < (p[0] - p[1])
        };
        let mut it = Sheep {
            p: first.sheep,
            h: 0.0,
            gone: None,
            th: 0.0,
            k: (1.0, 1.0),
            scared: false,
            left: faces(first.sheep, first.t),
            landed: None,
        };
        let come = first.t - 0.62 * beat;
        if t < come {
            return None;
        }
        if t < first.t {
            // over the ropes at the back on the right
            let u = (t - come) / (first.t - come);
            it.p = lerp2([first.sheep[0].max(0.2), -4.6], first.sheep, u);
            it.h = 4.0 * u * (1.0 - u) * 1.9;
            it.left = true;
            it.th = -0.35 * (1.0 - 2.0 * u);
            return Some(it);
        }
        it.landed = Some(first.t);
        // every heave, and where it comes down
        for (i, b) in self.bows.iter().enumerate() {
            if t < b.t {
                break;
            }
            it.p = b.sheep;
            it.left = faces(b.sheep, b.t);
            let Some(h) = self.heaves.get(i).filter(|h| t >= h.t) else {
                break;
            };
            let real = h.how != 3;
            let next = self.bows.get(i + 1);
            if real && let Some(n) = next {
                let u = (t - h.t) / (FLIGHT * beat);
                if u < 1.0 {
                    return Some(self.up(it, n.sheep, u));
                }
                it.p = n.sheep;
                it.left = faces(n.sheep, n.t);
                it.landed = Some(h.t + FLIGHT * beat);
            } else if !real && let Some(n) = next {
                // the plate has only shrugged: it walks on, in two hops
                let u = (t - n.t) / (0.55 * beat);
                if (0.0..1.0).contains(&u) {
                    it.p = lerp2(b.sheep, n.sheep, u);
                    it.h = 0.7 * dmath::sin(TAU * u).abs();
                    return Some(it);
                }
            } else if real {
                let u = (t - h.t) / (1.5 * beat);
                return (u < 1.0).then(|| Self::out(s, it, b.sheep, u, 74.0, true));
            }
        }
        // nobody has thrown it out: it goes by itself
        let bye = self.b(8.3).min(self.out);
        if t >= bye {
            let u = (t - bye) / (1.3 * beat);
            return (u < 1.0).then(|| Self::out(s, it, it.p, u, 52.0, false));
        }
        // it shivers with the metal it stands on
        if let Some((i, u)) = self.bowing(t)
            && self.bows[i].heave - t < 0.6 * beat
            && u > 0.0
        {
            let d = 0.02 * dmath::sin(TAU * 7.5 * (t - self.bows[i].t)).signum();
            it.p = [it.p[0] + d, it.p[1] - d];
        }
        if let Some(l) = it.landed {
            let g = 0.24 * dmath::exp(-9.0 * (t - l)) * dmath::cos(TAU * 3.4 * (t - l));
            it.k = (1.0 + 0.7 * g, 1.0 - g);
        }
        Some(it)
    }

    /// Thrown up by the plate, `u` of the way to where it comes down.
    fn up(&self, mut it: Sheep, to: W2, u: f64) -> Sheep {
        let from = it.p;
        it.p = lerp2(from, to, u);
        // (it goes up faster than it comes down)
        let v = u.sqrt() * 0.35 + 0.65 * u;
        it.h = THROWN * 4.0 * v * (1.0 - v);
        let way = if to[0] - to[1] < from[0] - from[1] { -1.0 } else { 1.0 };
        it.th = way * 0.5 * dmath::sin(TAU * u) * (1.0 - 0.4 * u);
        it.k = {
            let g = 0.3 * (1.0 - u * 5.0).max(0.0);
            (1.0 - 0.6 * g, 1.0 + g)
        };
        it.scared = true;
        it
    }

    /// Out of the ring over the ropes on the right, `lift` pixels over the straight way.
    fn out(s: &Scene<'_>, mut it: Sheep, from: W2, u: f64, lift: f64, thrown: bool) -> Sheep {
        let a = px(s.cam(), from, 0.0);
        let a = (a.0, a.1 - TALL);
        let b = (W as f64 + 46.0, a.1.min(330.0) - 8.0);
        let v = if thrown { u.sqrt() * 0.25 + 0.75 * u } else { u };
        let c = lerp_p(a, b, u);
        it.gone = Some((c.0, c.1 - 4.0 * lift * v * (1.0 - v)));
        it.h = 1.0;
        it.scared = thrown;
        it.left = thrown && it.left;
        it.th = if thrown { TAU * 1.2 * u } else { 0.5 * (u - 0.4) };
        it.p = lerp2(from, [from[0] + 3.4, from[1] - 3.4], u);
        it
    }
}

impl Sheep {
    /// Whether it is in the air, over everything.
    pub(super) fn flies(&self) -> bool {
        self.h > 0.05
    }

    /// Its middle on the picture.
    fn c(&self, s: &Scene<'_>) -> P2 {
        self.gone.unwrap_or_else(|| {
            let c = px(s.cam(), self.p, self.h);
            (c.0, c.1 - TALL * self.k.1 + 2.0)
        })
    }

    /// Its shadow, and the dust where it comes down.
    pub(super) fn draw_below(&self, s: &Scene<'_>, arr: &mut Img<f32>, t: f64) {
        let q = self.p;
        if q[0].abs() < 3.1 && q[1].abs() < 3.1 {
            let c = px(s.cam(), q, 0.0);
            let k = 1.0 - 0.16 * self.h.min(3.0);
            shadow(arr, (c.0, c.1 + 1.0), 23.0 * k, 9.0 * k, 0.5);
        }
        if let Some(l) = self.landed {
            dust_ring(arr, s.cam(), self.p, t - l, 0.4, 8, 0.75, 6200);
        }
    }

    pub(super) fn draw(&self, s: &Scene<'_>, arr: &mut Img<f32>, t: f64) {
        let c = self.c(s);
        // the way it has come up
        if self.scared && self.gone.is_none() {
            let floor = px(s.cam(), self.p, 0.0);
            let far = floor.1 - c.1 - TALL;
            for (i, x) in [-13.0, 0.0, 13.0].into_iter().enumerate() {
                let y = c.1 + TALL + 5.0 + 3.0 * ((i + 1) % 2) as f64;
                let l = (0.4 * far).min(16.0);
                if l > 3.0 {
                    line(arr, (c.0 + x, y), (c.0 + x, y + l), 3.6, INK, 0.55);
                    line(arr, (c.0 + x, y), (c.0 + x, y + l), 1.8, CREAM, 1.0);
                }
            }
        }
        let name = if self.scared { "SHEEP_52S" } else { "SHEEP_52" };
        sprite(name).draw(
            arr,
            c,
            &Put {
                k: self.k,
                left: self.left,
                th: self.th,
                pale: true,
                ..Put::default()
            },
        );
        let way = if self.left { -1.0 } else { 1.0 };
        // a place on it, from its middle as it stands
        let (co, si) = (dmath::cos(self.th), dmath::sin(self.th));
        let on = |x: f64, y: f64| {
            let (x, y) = (x * way * self.k.0, y * self.k.1);
            (c.0 + x * co - y * si, c.1 + x * si + y * co)
        };
        // the sign on its flank: black and yellow quarters
        let m = on(-7.0, -2.5);
        round(m, 8.0, 8.0, |x, y, _| put(arr, x, y, INK, 1.0));
        round(m, 6.6, 6.6, |x, y, _| {
            let (dx, dy) = (x as f64 + 0.5 - m.0, y as f64 + 0.5 - m.1);
            let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
            if (u > 0.0) ^ (v > 0.0) {
                put(arr, x, y, SIGN, 1.0);
            }
        });
        if !self.scared && !self.flies() {
            // it chews a straw, twice a beat
            let bite = dmath::sin(TAU * 2.0 * (t - s.p.show.grid.t_fight) / s.beat);
            let a = on(20.0, -1.0 + 1.2 * bite.signum());
            let b = polar(a, if self.left { PI - 0.3 } else { 0.3 } - 0.28 * bite * way, 10.0);
            if dist(a, b) > 1.0 {
                line(arr, a, b, 3.6, INK, 1.0);
                line(arr, a, b, 1.7, SAND[0], 1.0);
                oval(arr, b, 2.6, 2.2, INK, 1.0);
                oval(arr, b, 1.6, 1.2, SIGN, 1.0);
            }
        }
    }
}
