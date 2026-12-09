//! SUB-CONTRABASS SAX's look while it is on the try-out workbench. The ball is its model (the black-lacquer
//! full-size horn with gold keys); everything its try-outs do is drawn by `lab.rs` from the workbench's events. It
//! shatters into lacquered tube, gold keys and pads.

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_core::roster::FighterCfg;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Look, Phase, Pic};
use bf_picture::np;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::to_world;

/// Its black lacquer.
pub(super) const LACQUER: V3 = [30.0, 27.0, 36.0];
/// Its gold keywork.
pub(super) const KEYS: V3 = [236.0, 190.0, 84.0];
/// A pad's leather.
const PAD: V3 = [196.0, 160.0, 120.0];

/// SUB-CONTRABASS SAX's look.
#[derive(Clone, Debug, Default)]
pub struct SubContrabassSaxLook {
    /// Its side.
    pub(super) k: usize,
    /// The look picked for each attack on the second page's workbench (pair rule `lab`, codes `YA1` to `YY3`):
    /// 26 HERTZ, TIMBER, the footfalls, the ropes' hum, 13 METRES, WORLD RECORD, 164 YEARS. 0: the plain one.
    pub(super) looks: [u8; 7],
}

impl Look for SubContrabassSaxLook {
    /// Its shatter parts: lengths of lacquered tube, gold keys and pads.
    fn shards(&self) -> Vec<String> {
        [("tube", 6), ("key", 6), ("pad", 3)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.looks = [0; 7];
        if let Some(Value::List(codes)) = p.rec.rules.get("lab") {
            for code in codes {
                let Value::Str(code) = code else { continue };
                let b = code.as_bytes();
                if b.len() == 3 && b[0] == b'Y' {
                    if let Some(g) = b"ATSRMWY".iter().position(|c| *c == b[1]) {
                        self.looks[g] = b[2].wrapping_sub(b'0');
                    }
                }
            }
        }
    }

    /// The biggest ball and the record breaker: the ball is drawn as big as it is.
    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if kk == self.k && phase == Phase::Fight {
            st.scale *= self.scale_at(p, t);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        let lk = self.looks;
        match e.kind.as_str() {
            "fx_front" if lk[0] == 1 => Some(0.35),
            "timber" if lk[1] == 1 => Some(2.2),
            "fx_tick" if lk[4] == 1 => Some(0.45),
            "fx_step" if e.f(6) > 1.4 && lk[5] == 2 => Some(1.2),
            "built" => Some(2.2),
            "timber" => Some(1.5),
            "erupt" => Some(0.9),
            "patent_built" => Some(0.6),
            "fx_step" if e.f(6) > 1.4 => Some(0.7),
            "fx_step" => Some(0.25),
            _ => None,
        }
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if c.in_fight {
            self.lab_canvas(p, ic, c);
        }
    }

    fn after_grade(&self, p: &PictureCtx, img: &mut Pic, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.in_fight {
            self.lab_ink(p, img, f, drawn);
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
            "tube" => (0.16, 0.05, LACQUER),
            "key" => (0.07, 0.05, KEYS),
            _ => (0.06, 0.06, PAD),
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
