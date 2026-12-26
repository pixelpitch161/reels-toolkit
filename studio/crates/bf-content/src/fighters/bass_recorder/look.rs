//! BASS RECORDER's look. The ball is its model, a pearwood bass recorder; a reel rides on its left shoulder like a hat and turns as tape
//! runs in, a red lamp on its right shoulder blinks while it records. `playback.rs` draws its standard attack and the
//! specials' files theirs, all of it out of the tape of `tape.rs`. It shatters into curls of tape, chips of pearwood and brass keys.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;

use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Look, Payload, Phase};
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::ring::{self, PictureCtx};
use bf_picture::scene::to_world;
use bf_picture::ui::DrawLog;

use super::edit;
use super::end;
use super::hits;
use super::playback::Playback;
use super::stuck;
use super::tape::{self, Sprites};
use super::vfx;

/// One of its painter items.
enum Item {
    /// A double, by its id.
    Double(i64),
    /// STUCK ON REPEAT's double on the belt.
    Belt,
    /// GREATEST HITS's double.
    Chart,
    /// The replay's doubles, after it has won.
    Again,
}

/// BASS RECORDER's look.
#[derive(Clone, Debug, Default)]
pub struct BassRecorderLook {
    /// Its side.
    k: usize,
    play: Playback,
    stuck: Vec<stuck::Run>,
    edit: Vec<edit::Run>,
    hits: Vec<hits::Run>,
    /// The enemy's model in sepia, drawn so far.
    sprites: Sprites,
}

impl BassRecorderLook {
    /// Whether the REC in its name is lit: it blinks while it records.
    fn rec_lit(&self, p: &PictureCtx, t: f64) -> bool {
        let grid = &p.show.grid;
        let on = t < p.t_ko && (hits::on(&self.hits, t) || self.play.recording(p, t));
        on && (0.5 * (t - grid.t_fight) / grid.beat).rem_euclid(1.0) < 0.72
    }

    /// The reel and the lamp, on its shoulders: outside the HP dial, so after the post.
    fn hat(&self, p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>, b: &DrawnBall) {
        let t = f.t;
        // the dial stands round the ball
        let out = b.rp + 8.0 - 7.0 * tape::ss(p.t_ko, p.t_hs + 0.2, t);
        let at = |a: f64, r: f64| (b.s.0 + r * dmath::cos(a), b.s.1 - r * dmath::sin(a));
        let grid = &p.show.grid;
        let jam = hits::jammed(&self.hits, t);
        let nod = 1.0 * grid.beat_pulse(t, 0.05, 0.12) + 2.5 * jam * dmath::sin(83.0 * t);
        let q = at(2.32 + 0.05 * jam * dmath::sin(61.0 * t), out + 2.5 + nod);
        tape::reel(
            img,
            &tape::Reel {
                c: q,
                rx: 11.5,
                ry: 11.0,
                rot: self.play.turned(p, t),
                tape: 0.72,
                a: 1.0,
            },
            &|_, _| true,
        );
        // the lamp: on while it records, off with a wink every second beat
        let lamp = at(0.72, out + 1.5);
        let on = hits::on(&self.hits, t)
            || self.play.recording(p, t) && (0.5 * (t - grid.t_fight) / grid.beat).rem_euclid(1.0) < 0.72;
        tape::lamp(img, lamp, on);
    }
}

impl Look for BassRecorderLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::bass_recorder`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::bass_recorder(base);
    }

    /// A long thin instrument: it fills its glass from edge to edge.
    fn sprite_k(&self) -> f64 {
        0.98
    }

    /// Its shatter parts: curls of tape, chips of pearwood, brass keys.
    fn shards(&self) -> Vec<String> {
        [("curl", 8), ("wood", 6), ("key", 3)]
            .iter()
            .flat_map(|&(kind, n)| std::iter::repeat_n(kind.to_string(), n))
            .collect()
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        self.play = Playback::read(p, k);
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            if e.kind.starts_with("bl_") {
                stuck::read(&mut self.stuck, e);
            } else if e.kind.starts_with("be_") {
                edit::read(&mut self.edit, p, k, e);
            } else if e.kind.starts_with("bg_") || (e.kind == "hit" && e.s(7) == "greatest") {
                hits::read(&mut self.hits, e, p.hp_x);
            }
        }
    }

    fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if kk != self.k && phase == Phase::Fight && t < p.t_ko {
            st.lift = st.lift.max(stuck::foe_lift(&self.stuck, t));
        }
        if kk == self.k && phase == Phase::Rev {
            // it nods to the count, already recording
            let b = p.show.grid.beat_pulse(t, 0.1, 0.12);
            st.sx = Some(1.0 + 0.05 * b);
            st.sy = Some(1.0 - 0.06 * b);
        }
    }

    fn hides_hp(&self, p: &PictureCtx, kk: usize, t: f64) -> bool {
        kk != self.k && edit::hides_hp(&self.edit, p, t)
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "slam" => Some(1.6),
            "bl_hit" => Some(0.9),
            "bl_snap" => Some(2.4),
            "be_snip" => Some(1.6),
            "be_bonk" => Some(0.7),
            "be_tape" => Some(1.8),
            "bg_pencil" => Some(1.8),
            "bg_turn" => Some(0.4),
            "bg_hit" => Some([3.2, 2.2, 1.6][(e.i(3) - 1).clamp(0, 2) as usize]),
            "br_hit" => Some(match e.i(9) {
                3 => 1.6,
                0 | 2 => 0.8,
                _ => return None,
            }),
            _ => None,
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.in_fight {
            stuck::overlay(&self.stuck, p, f, arr);
            hits::overlay(&self.hits, p, self.k, f, arr);
            self.play.overlay(p, self.k, f, arr);
            edit::overlay(&self.edit, p, f, arr);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        if let Some(z) = end::item(p, self.k, f) {
            return vec![(z, Box::new(Item::Again))];
        }
        if !f.in_fight {
            return Vec::new();
        }
        let mut out: Vec<(f64, Payload)> = self
            .play
            .items(p, self.k, f)
            .into_iter()
            .map(|(z, id)| (z, Box::new(Item::Double(id)) as Payload))
            .collect();
        if let Some(z) = stuck::item(&self.stuck, p, f) {
            out.push((z, Box::new(Item::Belt)));
        }
        if let Some(z) = hits::item(&self.hits, p, f) {
            out.push((z, Box::new(Item::Chart)));
        }
        out
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        match payload.downcast_ref::<Item>() {
            Some(Item::Double(id)) => self.play.draw(p, self.k, &self.sprites, f, fr, *id),
            Some(Item::Belt) => stuck::draw(&self.stuck, p, self.k, &self.sprites, f, fr),
            Some(Item::Chart) => hits::draw(&self.hits, p, self.k, &self.sprites, f, fr),
            Some(Item::Again) => end::draw(p, self.k, &self.sprites, f, fr),
            None => {}
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        if f.in_fight {
            self.play.over(self.k, f, fr, arr, depth);
            stuck::over(&self.stuck, f, fr, arr, depth);
            edit::over(&self.edit, p, self.k, &self.sprites, f, arr, depth);
            hits::over(&self.hits, p, self.k, f, fr, arr, depth);
        } else {
            end::over(p, self.k, f, arr, depth);
            end::stars(p, self.k, f, fr, arr, depth);
        }
    }

    /// While it records, the REC in its name lights up on the HUD.
    fn hud_name(&self, p: &PictureCtx, img: &mut Img<u8>, at: (i32, i32), t: f64) {
        if self.rec_lit(p, t) {
            let x = at.0 + 5 * bf_picture::font::ADV;
            let c = (f64::from(x + 8), f64::from(at.1 + 3));
            tape::letters(img, "REC", c, 1, tape::REC, 1.0);
        }
    }

    fn hud_name_lit(&self, p: &PictureCtx, t: f64) -> Option<(usize, usize, [u8; 3])> {
        self.rec_lit(p, t).then_some((5, 8, tape::REC.map(|v| v as u8)))
    }

    fn after_post(&self, p: &PictureCtx, img: &mut Img<u8>, _log: &mut DrawLog, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
        if f.in_fight {
            self.play.after(p, self.k, img, f, drawn);
            stuck::after(&self.stuck, p, img, f);
            edit::after(&self.edit, p, self.k, img, f, drawn);
            hits::after(&self.hits, p, self.k, img, f, drawn);
        } else {
            hits::after_ko(&self.hits, img, f.t);
            end::after(p, self.k, img, f);
        }
        if (f.t < p.t_ko || p.win == self.k)
            && let Some(b) = drawn.iter().find(|d| d.k == self.k && d.rp > 6.0)
        {
            self.hat(p, img, f, b);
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
        if kind == "curl" {
            let c = vfx::at(cam, sx, sz, pos[1]);
            let far = Img {
                w: arr.w,
                h: arr.h,
                c: 1,
                data: vec![f32::MAX; arr.w * arr.h],
            };
            tape::curl(arr, &far, c.s, c.z, 6.0 * size / 0.1, rot, 0.85);
            return;
        }
        let d = [dmath::cos(rot), dmath::sin(rot)];
        let nn = [-d[1], d[0]];
        let (ln, wd, col) = match kind {
            "wood" => (0.13, 0.05, tape::PEAR),
            _ => (0.06, 0.06, tape::BRASS),
        };
        let q4: Vec<V3> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(a1, a2)| {
                to_world(
                    sx + d[0] * ln * a1 * size / 0.1 + nn[0] * wd * a2,
                    sz + d[1] * ln * a1 * size / 0.1 + nn[1] * wd * a2,
                    pos[1],
                )
            })
            .collect();
        let sp = ring::screen(cam, &q4);
        let shade_k = 0.75 + 0.25 * dmath::cos(rot * 2.0);
        ring::layer_blend(arr, &[sp], col.map(|c| np::clip(c * shade_k, 0.0, 255.0)), 1.0, None);
    }
}
