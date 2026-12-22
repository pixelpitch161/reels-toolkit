//! GLOCKENSPIEL's look: a mallet's head with its striped stick behind it ([`super::stick`]), the steel bars of its RICOCHET
//! ([`super::ricochet`]) and its specials MAGIC BELLS ([`super::bells`]), JOUST ([`super::joust`]) and RING THE BELL
//! ([`super::tower`]), each read off the fight's events. It shatters into steel bars, bits of its case and brass corners.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};

use super::bells::Bells;
use super::joust::Joust;
use super::ricochet::Ricochet;
use super::scene::{Scene, StickAt};
use super::steel::{BRASS, SKY, world};
use super::stick::Stick;
use super::tower::Tower;

/// The dark wood of its case, and the steel of its bars.
const WOOD: V3 = [92.0, 52.0, 34.0];
const BAR: V3 = [210.0, 222.0, 234.0];

/// Its things among the balls.
enum Item {
    /// A bar of its ricochet (its place in the list).
    Bar(usize),
    /// The stick, this deep.
    Stick(f64),
    /// A thing of one of its specials.
    Scene(usize, u32),
}

/// GLOCKENSPIEL's look.
#[derive(Clone, Debug, Default)]
pub struct GlockenspielLook {
    /// Its side.
    k: usize,
    rico: Ricochet,
    stick: Stick,
    bells: Bells,
    joust: Joust,
    tower: Tower,
}

impl GlockenspielLook {
    /// Its specials, in the order they are asked.
    fn scenes(&self) -> [&dyn Scene; 3] {
        [&self.bells, &self.joust, &self.tower]
    }

    /// Whether its stick is on the ball at `t`.
    fn has_stick(&self, t: f64) -> bool {
        !(self.scenes().iter()).any(|s| matches!(s.stick(t), Some(StickAt::Gone)))
    }
}

impl Look for GlockenspielLook {
    /// Its shatter parts: steel bars, splinters of the case, brass corners.
    fn shards(&self) -> Vec<String> {
        [("bar", 7), ("wood", 5), ("brass", 3)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.rico = Ricochet::read(p, k);
        self.bells = Bells::read(p, k);
        self.joust = Joust::read(p, k);
        self.tower = Tower::read(p, k);
        self.stick = Stick::read(p, k, &self.rico, |t| self.scenes().iter().find_map(|s| s.stick(t)));
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        let mine = kk == self.k;
        match phase {
            Phase::Rev => {
                if mine {
                    let b = p.show.grid.beat_pulse(t, 0.1, 0.12);
                    st.sx = Some(1.0 + 0.05 * b);
                    st.sy = Some(1.0 - 0.06 * b);
                }
            }
            Phase::Fight => {
                let t = p.fx_clock(t);
                if mine && !self.scenes().iter().any(|s| s.on(t)) {
                    let (lift, sx, sy) = self.rico.pose(t);
                    st.lift = lift;
                    st.sx = Some(sx);
                    st.sy = Some(sy);
                    st.paint_h = Some(R);
                }
                for s in self.scenes() {
                    s.state(mine, st, t);
                }
            }
            Phase::Tail => {}
        }
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        let t = p.fx_clock(t);
        self.scenes().iter().any(|s| s.hides_hp(kk == self.k, t))
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        Ricochet::shake(e).or_else(|| self.scenes().iter().find_map(|s| s.shake(e)))
    }

    fn rope(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.kind == "slam" {
            return Some(0.9);
        }
        self.scenes().iter().find_map(|s| s.rope(e))
    }

    fn light(&self, p: &PictureCtx, l: &mut Lights, t: f64) {
        if t < p.show.grid.t_fight {
            return;
        }
        let t = p.fx_clock(t);
        for (q, k) in self.rico.flashes(t) {
            l.point(world(q, 0.5), SKY.map(|c| c / 255.0 * 1.5 * k), 1.0);
        }
        for s in self.scenes() {
            s.light(p, l, t);
        }
    }

    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        let t = p.fx_clock(f.t);
        let mut out = Vec::new();
        let st = &f.fs[self.k];
        if st.vis && !st.shattered && self.has_stick(t) {
            out.push(self.stick.shadow(st, spot, t));
        }
        if f.t >= p.show.grid.t_fight {
            out.extend(
                self.rico
                    .plates(t)
                    .iter()
                    .filter(|q| q.1.up > 0.9)
                    .map(|q| q.1.shadow(spot)),
            );
            for s in self.scenes() {
                out.extend(s.shadows(p, f, spot, t));
            }
        }
        out
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.t >= p.show.grid.t_fight {
            let t = p.fx_clock(c.t);
            self.rico.canvas(ic, c, t);
            for s in self.scenes() {
                s.canvas(p, ic, c, t);
            }
        }
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        if c.t >= p.show.grid.t_fight {
            let t = p.fx_clock(c.t);
            self.rico.paint(p, col, c, t);
            for s in self.scenes() {
                s.paint(p, col, c, t);
            }
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.in_fight {
            let t = p.fx_clock(f.t);
            let st = &f.fs[self.k];
            self.rico.overlay(f, arr, t, st.p, st.lift);
            for s in self.scenes() {
                s.overlay(p, f, arr, t);
            }
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let t = p.fx_clock(f.t);
        let mut out: Vec<(f64, Payload)> = Vec::new();
        let st = &f.fs[self.k];
        if st.vis && !st.shattered && self.has_stick(t) {
            // right behind its own ball
            let h = st.paint_h.unwrap_or(R + st.lift);
            let z = f.cam.depth(&[to_world(st.p[0], st.p[1], h)])[0] - st.air_bias + 0.02;
            out.push((z, Box::new(Item::Stick(z))));
        }
        if f.t >= p.show.grid.t_fight {
            for (i, q) in self.rico.plates(t) {
                out.push((q.depth(f.cam), Box::new(Item::Bar(i))));
            }
            for (j, s) in self.scenes().iter().enumerate() {
                for (z, id) in s.items(p, f, t) {
                    out.push((z, Box::new(Item::Scene(j, id))));
                }
            }
        }
        out
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let t = p.fx_clock(f.t);
        match payload.downcast_ref::<Item>() {
            Some(Item::Bar(i)) => {
                if let Some((_, q)) = self.rico.plates(t).into_iter().find(|q| q.0 == *i) {
                    q.draw(p, f, fr);
                }
            }
            Some(Item::Stick(z)) => self.stick.draw(p, f, fr, &f.fs[self.k], *z, t),
            Some(Item::Scene(j, id)) => self.scenes()[*j].draw(p, f, fr, *id, t),
            None => {}
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if f.in_fight {
            let t = p.fx_clock(f.t);
            self.rico.over(f, fr, arr, t);
            for s in self.scenes() {
                s.over(p, f, fr, arr, depth, t);
            }
        }
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.in_fight {
            let t = p.fx_clock(f.t);
            let foe = drawn.iter().find(|d| d.k != self.k).map(|d| d.s);
            self.rico.words(img, foe, t);
            for s in self.scenes() {
                s.after(p, f, img, drawn, t);
            }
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
        let (sx, sz) = (pos[0], pos[2]);
        let d = [dmath::cos(rot), dmath::sin(rot)];
        let nn = [-d[1], d[0]];
        let at = |q: [f64; 2]| to_world(q[0], q[1], pos[1]);
        let (ln, wd, col) = match kind {
            "bar" => (0.2, 0.055, BAR),
            "wood" => (0.13, 0.05, WOOD),
            _ => (0.05, 0.05, BRASS),
        };
        let q4: Vec<V3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(a1, a2)| {
                at([
                    sx + d[0] * ln * a1 * size / 0.1 + nn[0] * wd * a2,
                    sz + d[1] * ln * a1 * size / 0.1 + nn[1] * wd * a2,
                ])
            })
            .collect();
        let sp = ring::screen(cam, &q4);
        let shade_k = 0.75 + 0.25 * dmath::cos(rot * 2.0);
        ring::layer_blend(arr, &[sp], col.map(|c| np::clip(c * shade_k, 0.0, 255.0)), 1.0, None);
    }
}
