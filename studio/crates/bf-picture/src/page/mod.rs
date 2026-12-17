//! Bar Fight's picture (`docs/studio/2026-12-17-bar-fight-design.md` section 6): the page of music the match is fought
//! on, seen through the follow cam. One [`BarPicture`] is one match's video, built from its record
//! ([`bf_barfight::Match`], played with `run(.., true)` so its traces keep their paths) and its art ([`BarArt`]); a
//! frame is a pure function of its number, so frames render in any order and on any number of threads.
//!
//! - [`paper`]: the page as printed (paper, staves, clefs, the cover in ink), drawn once at twice the page's size and
//!   sampled through the camera.
//! - [`camera`]: the follow cam's plan ([`cam_plan`], [`cam_at`]) and the hit stop ([`picture_time`]).
//!
//! A frame maps the page to the screen as `sx = (x - cx) * z + 180`, `sy = (y - cy) * z + 320`
//! ([`camera::to_screen`]), the camera looking at the page point (`cx`, `cy`) with the zoom `z`: 0.5 shows the whole
//! page, the desk above and below it. Everything on the page is drawn on the picture's time, which the hit stop holds
//! still for a sixteenth note on each turn's first hit; the music never stops for it.
//!
//! What lives on the page (balls, holes, shots, specials) and what sits on the screen (the top bar, the cards, the
//! mini-map) are drawn over this. [`shot_pos`] says where a shot's head is at a time, for the camera and the shots.

use std::sync::Arc;

use bf_barfight::Match;
use bf_barfight::flight;
use bf_barfight::shot::Trace;

use crate::config::DUR;
use crate::img::{Img, Rgb8};
use crate::ui::DrawLog;

pub mod camera;
pub mod paper;

#[cfg(test)]
mod tests;

pub use self::camera::{CamKey, cam_at, cam_plan, picture_time};
pub use self::paper::{DESK, INK, PAPER};

/// A requested fight's hooks as the cards draw them: who asked for the fight, their comment and their pick, and what
/// the K.O. says to them (CALLED IT or NOT TODAY). They are boxing's opening hooks, made the same way from the fight
/// file's opening ([`OpeningFx::new`](crate::bold::opening::OpeningFx::new)), so both games read a request alike.
pub type RequestArt = crate::bold::opening::OpeningFx;

/// What a Bar Fight's picture draws its fighters with: side A's first, then side B's in each pair.
#[derive(Clone, Debug, PartialEq)]
pub struct BarArt {
    /// The fighters' names as the video writes them.
    pub names: [String; 2],
    /// Each side's colour: its balls', its shots' and its bars'.
    pub colors: [[u8; 3]; 2],
    /// Each side's dark colour.
    pub darks: [[u8; 3]; 2],
    /// Each side's ball, drawn ready at every radius the page shows it at.
    pub sprites: [BallSprites; 2],
    /// The size of the damage numbers, as a share of their own size (the fight file's `picture.number_size`).
    pub number_size: f64,
    /// The request's hooks, for a fight someone asked for.
    pub request: Option<RequestArt>,
    /// Frames a second: 30, or 60 for a smoother video.
    pub fps: u32,
}

/// A side's ball drawn ready at every whole radius from [`BallSprites::MIN_R`] to [`BallSprites::MAX_R`] pixels (the
/// page shows a ball at its radius, 22, times the zoom): RGBA squares of odd side with the ball's middle on the middle
/// pixel, as `sprite::render_sprite` makes them (side `2 r + 7`). A pixel belongs to the ball where its alpha is 255.
#[derive(Clone, Debug, PartialEq)]
pub struct BallSprites {
    /// The sprite of radius `MIN_R + k` at `k`.
    by_radius: Vec<Img<u8>>,
}

impl BallSprites {
    /// The smallest radius drawn.
    pub const MIN_R: u32 = 8;
    /// The largest radius drawn.
    pub const MAX_R: u32 = 48;

    /// The sprites `draw(r)` makes for every radius from [`BallSprites::MIN_R`] to [`BallSprites::MAX_R`].
    ///
    /// # Panics
    /// Where a sprite is not an RGBA square of odd side.
    pub fn new(mut draw: impl FnMut(u32) -> Img<u8>) -> BallSprites {
        let by_radius = (Self::MIN_R..=Self::MAX_R)
            .map(|r| {
                let s = draw(r);
                assert!(
                    s.c == 4 && s.w == s.h && s.w % 2 == 1,
                    "the sprite of radius {r} is {} x {} x {}, not an RGBA square of odd side",
                    s.w,
                    s.h,
                    s.c
                );
                s
            })
            .collect();
        BallSprites { by_radius }
    }

    /// A flat disc of `color` at every radius, for tests: no 3D model needed. Each sprite is `2 r + 7` on a side,
    /// alpha 255 on the pixels whose middles lie within `r` of the middle pixel's middle and all 0 elsewhere.
    pub fn plain(color: [u8; 3]) -> BallSprites {
        BallSprites::new(|r| {
            let side = 2 * r as usize + 7;
            let mid = f64::from(r) + 3.5;
            let mut s = Img::new(side, side, 4);
            for y in 0..side {
                for x in 0..side {
                    let (dx, dy) = (x as f64 + 0.5 - mid, y as f64 + 0.5 - mid);
                    if dx * dx + dy * dy <= f64::from(r * r) {
                        let [cr, cg, cb] = color;
                        s.px_mut(x, y).copy_from_slice(&[cr, cg, cb, 255]);
                    }
                }
            }
            s
        })
    }

    /// The sprite of radius `r`, which counts as the nearer end of the range outside it.
    pub fn at(&self, r: u32) -> &Img<u8> {
        let k = r.clamp(Self::MIN_R, Self::MAX_R) - Self::MIN_R;
        &self.by_radius[k as usize]
    }
}

/// A Bar Fight's video: the match, its art, the follow cam's keys and the page, each made once.
pub struct BarPicture {
    m: Arc<Match>,
    art: BarArt,
    keys: Vec<CamKey>,
    paper: paper::Paper,
    nf: usize,
}

impl BarPicture {
    /// The video of the match `m` drawn with `art`: the follow cam planned and the page printed, once.
    pub fn new(m: Arc<Match>, art: BarArt) -> BarPicture {
        let fps = art.fps.max(1);
        let keys = cam_plan(&m);
        let paper = paper::Paper::new(m.seed, &m.cover);
        BarPicture {
            nf: (f64::from(fps) * DUR) as usize,
            m,
            art,
            keys,
            paper,
        }
    }

    /// The match it draws.
    pub fn record(&self) -> &Match {
        &self.m
    }

    /// What it draws the fighters with.
    pub fn art(&self) -> &BarArt {
        &self.art
    }

    /// The follow cam's keys ([`cam_plan`]), on the picture's time.
    pub fn cam_keys(&self) -> &[CamKey] {
        &self.keys
    }

    /// The number of frames of the video: 61 s of them, 1,830 at 30 fps (3,660 at 60).
    pub fn nf(&self) -> usize {
        self.nf
    }

    /// Frames a second.
    pub fn fps(&self) -> u32 {
        self.art.fps.max(1)
    }

    /// Where the camera looks at the video's time `t`, as (`cx`, `cy`, `z`): the keys at the picture's time.
    pub fn camera(&self, t: f64) -> (f64, f64, f64) {
        camera::camera_at(&self.m, &self.keys, t)
    }

    /// Frame `f`, 360 x 640: a pure function of `f`. A number at or past [`BarPicture::nf`] gives the last frame.
    pub fn frame(&self, f: usize) -> Rgb8 {
        self.frame_logged(f).0
    }

    /// Frame `f` with its draw log: every word and panel drawn on it, for the safe-zone check.
    pub fn frame_logged(&self, f: usize) -> (Rgb8, DrawLog) {
        let f = f.min(self.nf - 1);
        let t = f as f64 / f64::from(self.fps());
        (self.paper.view(self.camera(t)), DrawLog::new())
    }

    /// The video's cover: frame 0, where the line-up card stands over the whole page.
    pub fn cover_frame(&self) -> Rgb8 {
        self.frame(0)
    }
}

/// Where the head of the shot flying `trace` is at `t`, in a turn whose first hit lands on the one at `one`, its bars
/// `bar` seconds long; `None` before the shot leaves, and for a way with no points (a search's record keeps none).
///
/// The head leaves the way's first point (the shooter's rim) [`flight::beats`] beats before its first contact and
/// flies to it at one speed, so the first contact lands on its own eighth of the hit bar: the one, for a turn's own
/// shot (its first trace), which leaves at `one - beats * beat`. It meets each later contact on that contact's own
/// eighth, but those that share an eighth with the contact before (a long way's last ones, which the engine lands on
/// the bar's last eighth, or a beam's) it meets one after another flying on at its first speed, so it never jumps
/// along the way. Past its last contact it flies on at that speed to the way's end, where it stays. A way that
/// touched nothing it flies whole by the one.
///
/// A way that starts at a hit rather than at a shooter (a chain's jump, a split's piece) leaves when the hit it starts
/// from lands, which its trace does not say: the caller times those itself.
pub(crate) fn shot_pos(trace: &Trace, one: f64, bar: f64, t: f64) -> Option<[f64; 2]> {
    let along = lengths(&trace.path.pts);
    let s = flown(trace, &along, one, bar, t)?;
    Some(point_along(&trace.path.pts, &along, s))
}

/// How far along its way the head of the shot flying `trace` is at `t` ([`shot_pos`]), `along` its way's points'
/// distances ([`lengths`]).
fn flown(trace: &Trace, along: &[f64], one: f64, bar: f64, t: f64) -> Option<f64> {
    let total = *along.last()?;
    let eighth = bar / 8.0;
    let fly = flight::beats(trace.flight) * bar / 4.0;
    // how far along each contact lies (on its point of the way exactly)
    let at = |share: f64| snap(along, share * total);
    let first = trace.contacts.first().map_or(total, |&(share, _)| at(share));
    // its speed to the first contact, and on from there (a way that touches something at its very start flies on at
    // the speed that would take it the whole way)
    let speed = first / fly;
    let pace = if speed > 0.0 { speed } else { total / fly };
    // each contact as how far along it lies and when the head meets it
    let mut keys: Vec<(f64, f64)> = Vec::with_capacity(trace.contacts.len());
    for &(share, slot) in &trace.contacts {
        let (s, due) = (at(share), one + f64::from(slot) * eighth);
        let met = match keys.last() {
            Some(&(s0, t0)) if due <= t0 => t0 + if pace > 0.0 { (s - s0) / pace } else { 0.0 },
            _ => due,
        };
        keys.push((s, met));
    }
    let (first_t, last) = match (keys.first(), keys.last()) {
        (Some(&(_, t0)), Some(&k)) => (t0, k),
        _ => (one, (total, one)),
    };
    let launch = first_t - fly;
    if t < launch || t.is_nan() {
        return None;
    }
    if t < first_t {
        return Some(speed * (t - launch));
    }
    // the last contact it met by `t`, and the next
    let k = keys.partition_point(|&(_, kt)| kt <= t);
    Some(match (k.checked_sub(1).map(|j| keys[j]), keys.get(k)) {
        (Some((s0, t0)), Some(&(s1, t1))) => s0 + (s1 - s0) * (t - t0) / (t1 - t0),
        _ => (last.0 + pace * (t - last.1)).min(total).max(last.0),
    })
}

/// How far along the way `pts` each of its points lies, summed point to point as the engine sums it (so a contact's
/// share of the whole is its point's share exactly).
fn lengths(pts: &[[f64; 2]]) -> Vec<f64> {
    let mut along = Vec::with_capacity(pts.len());
    let mut s = 0.0;
    for (i, p) in pts.iter().enumerate() {
        if i > 0 {
            let (dx, dy) = (p[0] - pts[i - 1][0], p[1] - pts[i - 1][1]);
            s += (dx * dx + dy * dy).sqrt();
        }
        along.push(s);
    }
    along
}

/// `s` moved onto the point of the way it is within a millionth of a unit of (a contact's share times the way's length
/// can miss its point by a rounding), else `s` itself.
fn snap(along: &[f64], s: f64) -> f64 {
    let k = along.partition_point(|&a| a < s);
    [k.checked_sub(1), Some(k)]
        .into_iter()
        .flatten()
        .filter_map(|i| along.get(i).copied())
        .find(|a| (a - s).abs() <= 1e-6)
        .unwrap_or(s)
}

/// The point `s` along the way `pts` (`along` its points' distances): its first point before the way, its last past
/// it.
fn point_along(pts: &[[f64; 2]], along: &[f64], s: f64) -> [f64; 2] {
    let k = along.partition_point(|&a| a <= s);
    let Some(i) = k.checked_sub(1) else {
        return pts[0];
    };
    match pts.get(i + 1) {
        Some(q) if along[i] < s => {
            let (p, u) = (pts[i], (s - along[i]) / (along[i + 1] - along[i]));
            [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]
        }
        _ => pts[i],
    }
}
