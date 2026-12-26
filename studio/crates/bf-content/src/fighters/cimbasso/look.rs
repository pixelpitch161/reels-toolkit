//! CIMBASSO's look. The ball is its model; everything it throws is painted scenery, put up by `fronts.rs`, `glass.rs`,
//! `doors.rs` and `theatre.rs` with the one board tool in `flat.rs`.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx, Look, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::to_world;

use super::bits::Bits;
use super::doors::Doors;
use super::flat::{INK, WOOD};
use super::fronts::{self, Fronts};
use super::glass::{self, Glass};
use super::theatre::Theatre;

/// Its light: limelight.
pub(super) const LIME: V3 = [206.0, 255.0, 150.0];

/// What an item draws.
enum Part {
    Lying,
    Standing,
    Shutters,
    Glass(glass::Part),
    Door(usize),
    Theatre,
    Pot,
}

/// CIMBASSO's look.
#[derive(Clone, Debug, Default)]
pub struct CimbassoLook {
    /// Its side.
    k: usize,
    fronts: Fronts,
    glass: Glass,
    doors: Doors,
    theatre: Theatre,
}

impl Look for CimbassoLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::cimbasso`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::cimbasso(base);
    }

    /// Its shatter parts: what a stage is made of (planks, panes, tiles) and its own rotary valves.
    fn shards(&self) -> Vec<String> {
        [("plank", 7), ("pane", 3), ("tile", 5), ("valve", 3)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.fronts = Fronts::new(p.show.grid.beat);
        self.glass = Glass::new(p.show.grid.beat);
        self.doors = Doors::new(p.show.grid.beat);
        self.theatre = Theatre::new(p.show.grid.beat);
        for e in &p.rec.events {
            if e.t <= p.t_ko + 0.01 && e.who() == Some(k) {
                self.fronts.read(e);
                self.glass.read(e);
                self.doors.read(e);
                self.theatre.read(e);
            }
        }
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase != Phase::Fight || t >= p.t_ko {
            return;
        }
        st.lift += self.fronts.under(t, st.p);
        self.glass.state(kk == self.k, st, t);
        self.theatre.state(kk == self.k, st, t);
        if kk != self.k {
            self.doors.state(st, t);
        }
        if kk == self.k {
            if let Some(b) = self.fronts.blowing(t) {
                // it swells and gives as it blows, and draws itself up as it breathes in
                let x = (b.age / 0.5).clamp(0.0, 1.0);
                let s =
                    if b.inward { -0.13 } else { 0.16 } * bf_core::dmath::sin(bf_core::dmath::PI * x) * (1.0 - 0.4 * x);
                st.sx = Some(1.0 + s);
                st.sy = Some(1.0 - 0.7 * s);
            }
            return;
        }
        if let Some(age) = self.fronts.thrown(t) {
            let x = age / 0.42;
            st.lift += 1.5 * 4.0 * x * (1.0 - x);
            st.air_bias = st.air_bias.max(0.6);
        }
        if let Some(age) = self.fronts.clapped(t) {
            let x = 1.0 - age / 0.3;
            st.sx = Some(1.0 - 0.3 * x);
            st.sy = Some(1.0 + 0.22 * x);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "cs_slam" => Some(if e.i(3) == 1 { 1.7 } else { 1.0 }),
            "cg_crash" => Some(1.6),
            "cg_rope" => Some(1.0),
            "cg_twang" => Some(0.8),
            "cd_in" => Some(0.6),
            "cd_out" => Some(0.5),
            "cd_slam" => Some(2.0),
            "cd_clack" => Some(0.5),
            "ch_storey" => Some(1.0),
            "ch_slam" => Some(3.4),
            "ch_burst" => Some(1.2),
            _ => None,
        }
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cs_slam" => Some(0.7),
            "cg_twang" => Some(1.6),
            "ch_slam" => Some(2.2),
            _ => None,
        }
    }

    fn canvas(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            self.fronts.canvas(c.fs[self.k].p, ic, c);
            self.glass.canvas(ic, c);
            self.theatre.canvas(ic, c);
        }
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        if c.in_fight && c.t < p.t_ko {
            self.fronts.paint(c.fs[self.k].p, col, c);
            self.doors.paint(col, c);
            self.theatre.paint(col, c);
        }
    }

    /// MIND THE GLASS: the ropes stretch round the enemy pressed into them.
    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        let (a, b) = p.side_ends(s);
        let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let l = bf_core::dmath::hypot(mid[0], mid[1]).max(1e-9);
        if t >= p.t_ko {
            return;
        }
        let Some((give, at)) = self.glass.give(t, [mid[0] / l, mid[1] / l]) else {
            return;
        };
        let ab = [b[0] - a[0], b[1] - a[1]];
        let uc = ((at[0] - a[0]) * ab[0] + (at[1] - a[1]) * ab[1]) / (ab[0] * ab[0] + ab[1] * ab[1]);
        let lift = 1.0 - (y - 0.6).abs() * 0.25;
        for (dv, &uv) in disp.iter_mut().zip(u) {
            // two straight pulls from the posts to the ball, round where it lies
            let v = if uv < uc { uv / uc } else { (1.0 - uv) / (1.0 - uc) };
            *dv += give * bf_core::dmath::pow(v.clamp(0.0, 1.0), 0.85) * lift;
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = Vec::new();
        if !f.in_fight {
            return out;
        }
        let [lies, stands] = self.fronts.draws(f.t);
        if lies {
            out.push((1e3, Box::new(Part::Lying)));
        }
        if f.t >= p.t_ko {
            // the scenery that did it still lies there
            if self.theatre.draws(f.t)[0] {
                out.push((1e3, Box::new(Part::Theatre)));
            }
            return out;
        }
        if stands {
            out.push((-1.0, Box::new(Part::Standing)));
        }
        if fronts::has_shutters(&self.fronts, f.t) {
            out.push((-2.0, Box::new(Part::Shutters)));
        }
        for (dz, part) in self.glass.items(f) {
            out.push((dz, Box::new(Part::Glass(part))));
        }
        for (dz, i) in self.doors.items(f) {
            out.push((dz, Box::new(Part::Door(i))));
        }
        let [lies, stands] = self.theatre.draws(f.t);
        if lies || stands {
            out.push((if lies { 1e3 } else { -3.0 }, Box::new(Part::Theatre)));
        }
        if let Some(dz) = self.theatre.pot(f) {
            out.push((dz, Box::new(Part::Pot)));
        }
        out
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let own = f.fs[self.k].p;
        match payload.downcast_ref::<Part>() {
            Some(Part::Lying) => self.fronts.draw(p, own, f, fr, true),
            Some(Part::Standing) => self.fronts.draw(p, own, f, fr, false),
            Some(Part::Shutters) => fronts::draw_shutters(&self.fronts, f, fr),
            Some(Part::Glass(part)) => self.glass.draw(part, own, f, fr),
            Some(Part::Door(i)) => self.doors.draw(*i, f, fr),
            Some(Part::Theatre) => self.theatre.draw(f, fr, f.fs[1 - self.k].p),
            Some(Part::Pot) => self.theatre.draw_pot(f, fr),
            None => {}
        }
    }

    fn over_ring(&self, _p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if !f.in_fight {
            return;
        }
        let mut bits = Bits::default();
        self.theatre.flash(arr, f.t);
        self.fronts.bits(f.t, &mut bits);
        self.doors.bits(f.t, &mut bits);
        self.theatre.bits(f.t, &mut bits);
        bits.draw(f, arr, depth);
        self.glass.over(f, arr, depth);
        let own = f.fs[self.k].p;
        if let Some(b) = self.fronts.blowing(f.t) {
            fronts::rings(arr, f, own, b.age, b.u, if b.toot { 2 } else { 4 }, b.inward, LIME);
        }
        if let Some((age, u)) = self.theatre.blowing(f.t) {
            fronts::rings(arr, f, own, age, u, 8, false, LIME);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shard(
        &self,
        _p: &PictureCtx,
        arr: &mut Img<f32>,
        cam: &Cam,
        kind: &str,
        pos: V3,
        rot: f64,
        size: f64,
        _curl: f64,
    ) {
        let (d, k) = ([dmath::cos(rot), dmath::sin(rot)], size / 0.1);
        let shade = 0.8 + 0.2 * dmath::cos(rot * 2.0);
        let mut slab = |half: f64, wide: f64, col: V3, al: f64| {
            let q4: Vec<V3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .iter()
                .map(|&(a, b)| {
                    let (a, b) = (a * half * k, b * wide * k);
                    to_world(pos[0] + d[0] * a - d[1] * b, pos[2] + d[1] * a + d[0] * b, pos[1])
                })
                .collect();
            let sp = ring::screen(cam, &q4);
            ring::layer_blend(arr, &[sp], col.map(|c| (c * shade).clamp(0.0, 255.0)), al, None);
        };
        match kind {
            "plank" => {
                slab(0.17, 0.055, INK, 1.0);
                slab(0.15, 0.035, WOOD, 1.0);
            }
            "pane" => {
                slab(0.1, 0.1, [250.0, 244.0, 230.0], 1.0);
                slab(0.07, 0.07, [120.0, 190.0, 236.0], 1.0);
            }
            "tile" => {
                slab(0.085, 0.07, INK, 1.0);
                slab(0.065, 0.05, [226.0, 72.0, 60.0], 1.0);
            }
            _ => {
                slab(0.07, 0.07, [120.0, 74.0, 34.0], 1.0);
                slab(0.05, 0.05, [240.0, 186.0, 110.0], 1.0);
            }
        }
    }
}
