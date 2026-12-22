//! ALTO CLARINET's look. The ball is its model; `lab.rs` says where its seats are on every frame, and here they are painted
//! once a frame ([`Sheet`]) and laid on the picture between the balls and whatever stands in front, with their shadows.
//! It shatters into bits of chair.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::bold::px::Surface;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Payload, Phase, Pic};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::shadows;

use super::lab::{Lab, Mark, NO_RING, Stage};
use super::mesh::{INK, Pose, Sheet};
use super::{paint, scenes, seats};

/// Its green where its name has to be read.
const HUD: V3 = [92.0, 214.0, 152.0];

/// What it queues among the balls: what goes behind them, and the seats.
enum Item {
    Under,
    Seats,
}

/// ALTO CLARINET's look.
#[derive(Clone, Debug, Default)]
pub struct AltoClarinetLook {
    /// Its side.
    k: usize,
    /// The seats, read off the fight's events.
    lab: Lab,
}

impl AltoClarinetLook {
    /// The frame's stage, worked out once.
    fn stage<'a>(&self, p: &PictureCtx, f: &'a FrameCtx<'_>) -> &'a Stage {
        f.memo[self.k]
            .get_or_init(|| Box::new(self.lab.stage(p, f.t)))
            .downcast_ref::<Stage>()
            .expect("the stage is this look's")
    }
}

impl Look for AltoClarinetLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::alto_clarinet`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::alto_clarinet(base);
    }

    /// Bottle green cannot be read on the HUD's dark plate: its name, HP bar and pips are the green of a lit exit there.
    fn hud_colour(&self) -> Option<[f64; 3]> {
        Some(HUD)
    }

    /// Nor over the crowd: ALTO CLARINET WINS!
    fn wins_colour(&self) -> Option<[f64; 3]> {
        Some(HUD)
    }

    /// Its shatter parts: bits of chrome tube, of green leather, brass studs.
    fn shards(&self) -> Vec<String> {
        [("tube", 6), ("leather", 6), ("stud", 4)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.lab = Lab::read(p, k);
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase == Phase::Rev {
            return;
        }
        let hold = if kk == self.k {
            self.lab.me(p, t)
        } else {
            self.lab.foe(p, t)
        };
        if let Some(h) = hold {
            h.put(st);
        }
        if st.vis && st.air_bias < 2.0 && t >= p.show.grid.t_fight && t < p.t_hs {
            let c = to_world(st.p[0], st.p[1], R + st.lift);
            if self.lab.stage(p, t).covers(c) {
                st.scale = st.scale.min(NO_RING);
            }
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "ac_whack" if e.i(8) != 0 => Some(0.8),
            "ac_out" => Some(if e.i(3) == 3 { 0.9 } else { 0.45 }),
            _ => None,
        }
    }

    fn spark_big(&self) -> &[&str] {
        &["whack", "clang", "crash", "fold"]
    }

    fn canvas_after(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.t < p.t_hs {
            for g in &self.lab.giants {
                g.dim(ic, c.sxp, c.szp, self.lab.floor_time(p, c.t));
            }
        }
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        for m in &self.lab.musicals {
            m.paint(col, ic, c, self.lab.floor_time(p, c.t));
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let t = self.lab.floor_time(p, f.t);
        for m in &self.lab.musicals {
            m.overlay(arr, f.cam, t);
        }
        for r in &self.lab.rows {
            r.overlay(arr, f.cam, t);
        }
        for g in &self.lab.giants {
            g.overlay(arr, f.cam, t);
        }
        paint::floor(arr, f.cam, &self.stage(p, f).marks);
    }

    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        self.stage(p, f)
            .pieces
            .iter()
            .filter(|q| q.shadow && q.mesh.corners().all(|c| q.pose.of(c)[1] < 0.75 * spot[1]))
            .map(|q| {
                let pts: Vec<V3> = q
                    .mesh
                    .corners()
                    .map(|c| q.pose.of(c))
                    .map(|c| [c[0], c[1].max(0.0), c[2]])
                    .collect();
                shadows::proj_point(&pts, spot, 0.93)
            })
            .collect()
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        if self.stage(p, f).is_empty() {
            return Vec::new();
        }
        // behind the balls, and right after the nearer one
        let (mut far, mut near) = (f64::NEG_INFINITY, f64::INFINITY);
        for st in f.fs.iter().filter(|s| s.vis && s.scale >= 0.05) {
            let h = st.paint_h.unwrap_or(R + st.lift);
            let z = f.cam.depth(&[to_world(st.p[0], st.p[1], h)])[0] - st.air_bias;
            (far, near) = (far.max(z), near.min(z));
        }
        if far < near {
            (far, near) = (22.0, 22.0);
        }
        vec![
            (far + 0.01, Box::new(Item::Under)),
            (near - 0.01, Box::new(Item::Seats)),
        ]
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let stage = self.stage(p, f);
        match payload.downcast_ref::<Item>() {
            Some(Item::Under) => {
                paint::under(fr, f.cam, &stage.marks);
                for m in &stage.marks {
                    if let Mark::Ghost { at, turn, scale, a } = m {
                        paint::ghost(fr, f.cam, &Pose::new(*at, *turn, *scale), *a);
                    }
                }
            }
            Some(Item::Seats) => {
                let mut sheet = Sheet::new();
                for q in &stage.pieces {
                    sheet.draw(f.cam, &q.mesh, &q.pose, q.line, q.tint);
                }
                sheet.lay(fr);
                paint::over(fr, f.cam, &stage.marks);
            }
            None => {}
        }
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        if let Some((what, c, u)) = scenes::plate(p, self.k, f.t) {
            paint::plate(img, what, c, 2, u);
        }
        if f.t < p.show.grid.t_fight || f.t >= p.t_hs {
            return;
        }
        if let Some((what, u)) = self.lab.tag(f.t) {
            // over its head, hung on two short chains
            let st = &f.fs[self.k];
            let (c, _) = paint::on(f.cam, to_world(st.p[0], st.p[1], R + st.lift));
            let c = (c.0, c.1 - 62.0);
            plate_with_chains(img, what, c, u);
        }
    }

    fn after_post(
        &self,
        p: &PictureCtx,
        img: &mut Img<u8>,
        _log: &mut bf_picture::ui::DrawLog,
        f: &FrameCtx<'_>,
        _drawn: &[DrawnBall],
    ) {
        if f.t < p.t_hs {
            for g in &self.lab.giants {
                let t = self.lab.floor_time(p, f.t);
                g.lights(img, t);
                g.glass(img, t);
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
        let (ln, wd, col) = match kind {
            "tube" => (0.16, 0.035, [226.0, 236.0, 244.0]),
            "leather" => (0.12, 0.10, seats::LEATHER),
            _ => (0.05, 0.05, seats::BRASS),
        };
        let q4: Vec<V3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(a, b)| {
                to_world(
                    sx + d[0] * ln * a * size / 0.1 + nn[0] * wd * b,
                    sz + d[1] * ln * a * size / 0.1 + nn[1] * wd * b,
                    pos[1],
                )
            })
            .collect();
        let sp = ring::screen(cam, &q4);
        let k = 0.75 + 0.25 * dmath::cos(rot * 2.0);
        ring::layer_blend(arr, &[sp], col.map(|c| np::clip(c * k, 0.0, 255.0)), 1.0, None);
    }
}

/// The rank's brass plate hanging from two chains.
fn plate_with_chains<S: Surface + ?Sized>(s: &mut S, what: &str, c: (f64, f64), u: f64) {
    let hw = paint::wide(what, 2) / 2.0 - 6.0;
    for x in [-hw, hw] {
        for i in 0..4 {
            let y = c.1 + 12.0 + f64::from(i) * 4.0;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                s.mix(
                    (c.0 + x) as i32 + dx,
                    y as i32 + dy,
                    if i % 2 == 0 { seats::BRASS } else { INK },
                    1.0,
                );
            }
        }
    }
    paint::plate(s, what, c, 2, u);
}
