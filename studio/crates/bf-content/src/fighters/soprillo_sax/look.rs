//! SOPRILLO SAX's look. The ball is its model (the gold-lacquer soprillo with its black mouthpiece and keys as big
//! as its body). `attacks.rs` draws the teleport and the rope that throws it back, `wire.rs` RUN RINGS and YOUR OWN
//! SIZE, `world.rs` SMALL WORLD and `specials.rs` 33 CENTIMETRES, all from the events of its brain file
//! (`bf_sim::brain::soprillo`). It
//! shatters into bits of gold tube, keys and pearls.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Phase, Pic};
use bf_picture::np;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::to_world;

/// Its gold lacquer.
pub(super) const GOLD: V3 = [232.0, 186.0, 92.0];
/// Its own colour, the canary yellow of its marks.
pub(super) const CANARY: V3 = [255.0, 236.0, 0.0];
/// A pearl.
const PEARL: V3 = [252.0, 242.0, 240.0];

/// SOPRILLO SAX's look.
#[derive(Clone, Debug, Default)]
pub struct SoprilloSaxLook {
    /// Its side.
    pub(super) k: usize,
}

impl Look for SoprilloSaxLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::soprillo_sax`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::soprillo_sax(base);
    }

    /// QC17: on the bold card its rings are live wires, a bolt and a speck running round each (12 pictures, 0.8 s
    /// round).
    fn title_pattern_frames(&self) -> usize {
        12
    }

    fn title_pattern_frame(
        &self,
        base: &mut bf_picture::img::RgbF,
        _card: &bf_picture::title::layout::Layout,
        i: usize,
        n: usize,
    ) {
        crate::fighters::shared::panels::soprillo_sax_live(base, i, n);
    }

    /// Its shatter parts: short lengths of gold tube, keys and pearls.
    fn shards(&self) -> Vec<String> {
        [("tube", 4), ("key", 7), ("pearl", 4)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, _p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
    }

    /// Both balls as its moves leave them: the shrunk enemy, the speck, and the squash of its two big hits.
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase != Phase::Fight {
            return;
        }
        let k = self.k;
        let t = t.min(p.t_ko);
        if kk != k {
            for e in super::attacks::recent(p, k, t, 12.0) {
                let age = t - e.t;
                match e.kind.as_str() {
                    "shrink" if e.i(3) == 1 => {
                        let (secs, x) = (e.f(4), e.f(5));
                        let over = super::attacks::recent(p, k, t, age).any(|o| o.kind == "shrink_end" && o.t > e.t);
                        if !over && age < secs + 0.05 {
                            // squeezed down as the lasso cinches round it (wire.rs)
                            st.scale *= 1.0 + (x - 1.0) * super::wire::cinch(age);
                        }
                    }
                    "shrink_end" if age < 0.25 => {
                        // it grows back as the collar bursts, overshooting
                        let x = super::attacks::recent(p, k, t, 12.0)
                            .filter(|o| o.kind == "shrink" && o.i(3) == 1 && o.t < e.t)
                            .last()
                            .map_or(1.0, |o| o.f(5));
                        st.scale *= x + (1.0 - x) * super::wire::back(age / 0.18);
                    }
                    "marks_pop" if age < 0.25 => {
                        let q = dmath::sin(PI * age / 0.25);
                        st.sx = Some(1.0 + 0.3 * q);
                        st.sy = Some(1.0 - 0.25 * q);
                    }
                    "ring_snap" if e.i(6) == 1 && age < 0.3 => {
                        let q = dmath::sin(PI * age / 0.3);
                        st.sx = Some(1.0 - 0.3 * q);
                        st.sy = Some(1.0 + 0.22 * q);
                    }
                    _ => {}
                }
            }
            return;
        }
        let mut small = 1.0;
        for e in super::attacks::recent(p, k, t, 1e9) {
            let age = t - e.t;
            match e.kind.as_str() {
                "tiny" => small = 1.0 + (e.f(4) - 1.0) * bold::ease_out((age / 0.2).min(1.0)),
                "tiny_end" => small = small + (1.0 - small) * bold::ease_out((age / 0.2).min(1.0)),
                _ => {}
            }
        }
        st.scale *= small;
        // QC4: a hop on every beat, squashing as it lands (the drawn ball only)
        if let Some((f, on)) = super::attacks::toes(p, k, t) {
            let (lift, sq) = super::attacks::toe_hop(f, on);
            st.lift += lift;
            st.sx = Some(st.sx.unwrap_or(1.0) * (1.0 + sq));
            st.sy = Some(st.sy.unwrap_or(1.0) * (1.0 - sq));
        }
        // QC9: pulled out with the rope while it is held, before it is fired back
        for sl in super::attacks::slings(p, k, t) {
            let push = sl.push(t);
            st.p[0] += sl.outn[0] * push;
            st.p[1] += sl.outn[1] * push;
        }
    }

    /// 33 CENTIMETRES' tally is named on its number (the rope slam it throws the enemy into lands with it).
    fn hit_name(&self, _p: &PictureCtx, e: &Event) -> Option<&'static str> {
        (e.s(7) == "tally").then_some("33 CENTIMETRES")
    }

    /// QC19: its move banners drawn by a live wire.
    fn bold_banner_over(&self, _p: &PictureCtx, img: &mut Img<u8>, at: &bf_picture::bold::BannerAt<'_>) {
        super::wire::banner(img, at, at.u);
    }

    /// QC9: COMES RIGHT BACK's rope pulled back into a slingshot.
    fn rope_give(&self, p: &PictureCtx, s: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        super::attacks::sling_give(p, self.k, s, y, t, u, disp);
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "ring_snap" if e.i(6) == 1 => Some(1.1),
            "spring" => Some(0.5),
            _ => None,
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            super::attacks::canvas(self.k, p, ic, c);
        }
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.in_fight {
            super::attacks::ink(self.k, p, img, f, drawn);
        }
    }

    /// RUN RINGS' try-out looks draw their catch over the hit flash and the numbers.
    fn after_post(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        _log: &mut bf_picture::ui::DrawLog,
        f: &FrameCtx<'_>,
        drawn: &[DrawnBall],
    ) {
        if f.in_fight {
            super::attacks::post(self.k, p, img, f, drawn);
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
            "tube" => (0.1, 0.04, GOLD),
            "key" => (0.05, 0.05, [255.0, 222.0, 150.0]),
            _ => (0.035, 0.035, PEARL),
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
