//! Stage Dive's picture: a recorded [`Match`] drawn as the 61 s video, 360 x 640, a pure function of the frame
//! number (design section 6). The look ports the sketch kit `kit14.js`: the sunset festival stage ([`stage`]), the
//! camera and the hit stop ([`camera`]), where every fighter stands ([`places`]) and the art made outside the
//! picture ([`sprites`]).
//!
//! A frame is laid in this order, the world through the camera first and the screen after: the static stage, the
//! LED wall's bars, the floor marks, the fighters, the crowd, the crowd's hands and the fallen, the lights; then on
//! the screen the top bar, the beat dots and the cards.

pub mod camera;
pub mod pen;
pub mod places;
pub mod sprites;
pub mod stage;

use std::sync::Arc;

use bf_core::dmath;
use bf_stagedive::record::Match;
use bf_stagedive::time::VIDEO;

pub use self::camera::{CamKey, cam_at, cam_plan, picture_time};
pub use self::sprites::{BallSprites, RequestArt};

use self::pen::{Pen, View};
use self::places::Places;
use self::stage::{Geo, Layers};
use crate::camera::V3;
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::ui::DrawLog;

/// What the picture needs beside the match, made outside it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiveArt {
    /// Each fighter's name as the video writes it, in the match's fighter order.
    pub names: Vec<String>,
    /// Each fighter's colour.
    pub colors: Vec<[u8; 3]>,
    /// Each side's ring colour.
    pub rings: Vec<[u8; 3]>,
    /// Each fighter's ball pictures.
    pub sprites: Vec<BallSprites>,
    /// The request's texts, if the fight was asked for.
    pub request: Option<RequestArt>,
    /// Frames a second: 30 or 60.
    pub fps: u32,
}

/// One Stage Dive video: the match, its art, and what is worked out from them once.
#[derive(Clone, Debug)]
pub struct DivePicture {
    m: Arc<Match>,
    art: DiveArt,
    geo: Geo,
    layers: Layers,
    cam: Vec<CamKey>,
    places: Places,
}

/// A colour as the shapes take it.
fn v3(c: [u8; 3]) -> V3 {
    c.map(f64::from)
}

/// The grey of a fighter or side without a colour.
const GREY: [u8; 3] = [200, 200, 210];

impl DivePicture {
    /// The video of the recorded match `m` with `art`.
    pub fn new(m: Arc<Match>, art: DiveArt) -> DivePicture {
        let geo = Geo::new(m.stage);
        DivePicture {
            layers: Layers::new(&geo),
            cam: cam_plan(&m),
            places: Places::new(&m),
            geo,
            m,
            art,
        }
    }

    /// The number of frames: 61 s at the art's frame rate.
    pub fn nf(&self) -> usize {
        (VIDEO * f64::from(self.fps())).round() as usize
    }

    fn fps(&self) -> u32 {
        self.art.fps.max(1)
    }

    /// Frame `f`, 360 x 640; a number at or past [`DivePicture::nf`] gives the last frame.
    pub fn frame(&self, f: usize) -> Rgb8 {
        self.frame_logged(f).0
    }

    /// Frame `f` with its draw log: every label and panel box drawn on the screen, for the safe-zone check.
    pub fn frame_logged(&self, f: usize) -> (Rgb8, DrawLog) {
        let f = f.min(self.nf() - 1);
        let t = f as f64 / f64::from(self.fps());
        let tp = picture_time(&self.m, t);
        let (cx, cy, z) = cam_at(&self.cam, t);
        let view = View::frame(cx, cy, z);
        let beat = self.m.clock.bar / 4.0;
        let mut img: Rgb8 = Img::new(W, H, 3);
        let log = DrawLog::new();
        // the world, through the camera
        stage::lay(&mut img, &self.layers.back, &view, 0.0);
        stage::led_bars(&mut Pen::light(&mut img, view), &self.geo, t, beat);
        // (Task 15 lays the floor marks here, under the fighters, and the powers round them.)
        self.fighters(&mut Pen::new(&mut img, view), tp);
        stage::lay(&mut img, &self.layers.crowd, &view, self.crowd_jump(tp));
        // (Task 15 draws the crowd's hands, the catches, the surfing and the fallen here, over the crowd.)
        stage::lights(&mut Pen::light(&mut img, view), t, self.spot(t, tp));
        // (Task 16 draws the screen here: the top bar, the beat dots, the banners and the cards, into the log.)
        (img, log)
    }

    /// The cover: the line-up card, in the middle of bar 1.
    pub fn cover_frame(&self) -> Rgb8 {
        let f = (self.m.clock.bar / 2.0 * f64::from(self.fps())).round() as usize;
        self.frame(f)
    }

    /// A fighter's colour and its side's ring colour.
    fn colours(&self, f: usize) -> (V3, V3) {
        let side = self.m.fighters.get(f).map_or(0, |i| usize::from(i.side));
        (
            v3(self.art.colors.get(f).copied().unwrap_or(GREY)),
            v3(self.art.rings.get(side).copied().unwrap_or(GREY)),
        )
    }

    /// The fighters on the stage as plain balls in their colours and rings, the back row first (Task 15 draws them
    /// in their own looks and moving).
    fn fighters(&self, pen: &mut Pen, tp: f64) {
        let mut on = self.places.on_stage(tp);
        on.sort_by_key(|&(f, s)| (s.r, f));
        let (r, k) = (self.geo.ball_r(), self.geo.k());
        for (f, s) in on {
            let (c, row) = (f64::from(s.c), f64::from(s.r));
            let (sx, sy) = self.geo.tc(c, row);
            let (x, y) = self.geo.ball_at(c, row);
            let (col, ring) = self.colours(f);
            pen.ellipse((sx, sy + 4.0 * k), r * 0.95, r * 0.36, [0.0; 3], 0.3);
            pen.disc((x, y), r + 1.5 * k, stage::INK, 1.0);
            pen.disc((x, y), r, col, 1.0);
            pen.disc((x - r * 0.38, y - r * 0.42), r * 0.2, [255.0; 3], 0.6);
            pen.ring((x, y), r + 3.5 * k, 2.6 * k, ring, 0.92);
        }
    }

    /// How far the crowd jumps as a dive lands in it, in world pixels.
    fn crowd_jump(&self, tp: f64) -> f64 {
        let lands = self.m.turns.iter().flat_map(|t| &t.outs).filter(|o| !o.hole);
        let jump = lands.fold(0.0f64, |j, o| {
            let u = (tp - o.t) / 0.5;
            if (0.0..=1.0).contains(&u) {
                j.max(dmath::sin(u * dmath::PI))
            } else {
                j
            }
        });
        7.0 * jump
    }

    /// The follow spot: on the mover from its wind-up until the next one's, brighter until the one.
    fn spot(&self, t: f64, tp: f64) -> Option<((f64, f64), V3, f64)> {
        let beat = self.m.clock.bar / 4.0;
        let turn = self
            .m
            .turns
            .iter()
            .find(|turn| t >= turn.t_start - 2.0 * beat && t < turn.t_end - 2.0 * beat)?;
        let mover = turn.mover?;
        let s = self.places.at(mover, tp)?;
        let at = self.geo.ball_at(f64::from(s.c), f64::from(s.r));
        Some((at, self.colours(mover).1, if t < turn.t_one { 0.9 } else { 0.5 }))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use bf_stagedive::lineup::{Formation, Kind};
    use bf_stagedive::play::{Setup, run};
    use bf_stagedive::time::Clock;
    use std::sync::OnceLock;

    /// Recorded matches of every kind, head count and several bar counts, for the picture's tests.
    pub(crate) fn matches() -> &'static [Match] {
        static MATCHES: OnceLock<Vec<Match>> = OnceLock::new();
        MATCHES.get_or_init(|| {
            let line = |kind: Kind, sides: &[&[&str]], bars: u32, seed: u64| {
                let names: Vec<Vec<String>> = sides
                    .iter()
                    .map(|s| s.iter().map(|n| n.to_string()).collect())
                    .collect();
                let clock = Clock::of_tempo(f64::from(bars) * 240.0 / VIDEO);
                let setup = Setup::new(kind, &names, None, None, Formation::Line, clock, seed).unwrap();
                run(&setup, true)
            };
            let mut all = Vec::new();
            for seed in 0..3 {
                all.push(line(Kind::Duel, &[&["BASS TRUMPET"], &["TRUMPET"]], 24, seed));
                all.push(line(Kind::Squads, &[&["FLUTE"; 3], &["EUPHONIUM"; 3]], 30, seed));
                all.push(line(
                    Kind::Pairs,
                    &[&["FLUTE", "CLARINET"], &["TUBA", "TRUMPET"]],
                    37,
                    seed,
                ));
                all.push(line(Kind::FreeForAll, &[&["FLUTE"], &["TUBA"], &["TRUMPET"]], 44, seed));
                all.push(line(
                    Kind::FreeForAll,
                    &[&["FLUTE"], &["TUBA"], &["TRUMPET"], &["CELLO"], &["HARP"], &["VIOLA"]],
                    42,
                    seed,
                ));
            }
            all
        })
    }

    fn art(m: &Match, fps: u32) -> DiveArt {
        let n = m.fighters.len();
        DiveArt {
            names: m.fighters.iter().map(|f| f.name.clone()).collect(),
            colors: (0..n).map(|i| [60 + 30 * i as u8, 120, 200 - 20 * i as u8]).collect(),
            rings: vec![
                [255, 214, 60],
                [176, 98, 255],
                [80, 220, 120],
                [255, 90, 90],
                [90, 200, 255],
                [240, 240, 240],
            ],
            sprites: vec![BallSprites::default(); n],
            request: None,
            fps,
        }
    }

    #[test]
    fn frames_are_the_frame_number_alone() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<DivePicture>();
        let m = &matches()[1];
        let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
        assert_eq!(pic.nf(), 1830);
        let f = (m.turns[2].t_one * 30.0) as usize + 3;
        let a = pic.frame(f);
        assert_eq!((a.w, a.h, a.c), (360, 640, 3));
        assert_eq!(a, pic.frame(f), "the same frame twice");
        assert_eq!(pic.frame(5000), pic.frame(1829), "past the end: the last frame");
        assert_eq!(DivePicture::new(Arc::new(m.clone()), art(m, 60)).nf(), 3660);
        assert_eq!(pic.cover_frame(), pic.frame((m.clock.bar * 15.0).round() as usize));
    }

    #[test]
    fn the_stage_shows_and_the_balls_stand_on_it() {
        let m = &matches()[1];
        let pic = DivePicture::new(Arc::new(m.clone()), art(m, 30));
        // at the line-up the camera shows the whole stage: a fighter's colour on its start square's ball
        let img = pic.frame(0);
        let start = m.fighters[0].start;
        let (x, y) = pic.geo.ball_at(f64::from(start.c), f64::from(start.r));
        let (got, want) = (img.px(x as usize, y as usize), art(m, 30).colors[0]);
        // only light falls on it
        assert!(
            (0..3).all(|k| got[k] >= want[k] && got[k] <= want[k].saturating_add(80)),
            "{got:?} for {want:?}"
        );
        // the sky is dark at the top and warm by the floor's side
        let top = img.px(180, 2);
        assert!(top[2] > top[0], "{top:?}");
    }
}
