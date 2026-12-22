//! From a Bar Fight match to its picture (`docs/studio/2026-12-17-bar-fight-design.md` section 6), as
//! [`crate::build_picture`] is for a boxing fight: [`build_bar_picture_at`] checks the fight file against what this
//! app has and against the match, gathers what `bf_picture::page` draws the match with ([`BarArt`] and the Boxing look
//! kit's ball art) and builds the [`BarPicture`] at a number of frames a second ([`build_bar_picture`]: at 30):
//!
//! - each side's name as the video writes it ([`names::drawn`]) and its roster colours;
//! - each side's glass ball as the Boxing look kit draws it on the page ([`ball_art`]: the fighter's model, roster
//!   colours and view, its look dressed in its colour design);
//! - each side's ball drawn ready at every radius the winner card shows it at, the one drawing of a fighter's ball
//!   that the app's corner-card portraits show too ([`FighterBall`]): the instrument's close-up (the look's own, else
//!   the model at its roster view's yaw and roll, at 0.8 of the ball's radius; the TROMBONE turned, [`TURNED`]) in a
//!   glass ball ([`draw_big_ball`]: the look's glass, the rim in the fighter's colour, an ink edge). The fighter wears
//!   the colour design the file names for its corner (`picture.designs`, as in boxing): in every fight made in the
//!   Studio that is its newest, the one the portraits show, and a file keeps the one it was made with, so its frames
//!   never change when a design is added;
//! - the damage numbers' size and the request's hooks from the file (Bar Fight has one look, so the hooks come
//!   whatever `picture.effects` says);
//! - when the music plays the opening bar ([`bar_opening`]), so the line-up card shows each note as it sounds;
//! - the mood the page is lit in ([`MOOD`], the one every Bar Fight is drawn in).
//!
//! Everything a fight file or a match can do wrong comes back as a [`ContentError`]; so do what the kit refuses and a
//! panic while the balls are drawn or the picture is built.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use bf_barfight::Match;
use bf_core::fightfile::{BarSettings, FightFile};
use bf_core::roster::FighterCfg;
use bf_picture::boxlook::KitError;
use bf_picture::config::FPS;
use bf_picture::img::Img;
use bf_picture::look::Look;
use bf_picture::names;
use bf_picture::page::{BallSprites, BarArt, BarPicture, MOOD, RequestArt};
use bf_picture::ring::PictureError;
use bf_picture::sprite::{Mesh, render_sprite};
use bf_picture::title::panels::draw_big_ball;

use crate::bar_soundtrack::bar_opening;
use crate::error::ContentError;
use crate::fighters::look_for;
use crate::picture::{ball_art, fighter, panic_text, view};

/// How lit the instrument is in the ball: the VS title card's ball at rest (`0.25 + 0.5 * flare`, with no flare).
const GLOW: f64 = 0.25;

/// Fighters whose model reads better in a ball this small turned another way than its roster view: (name, yaw, roll,
/// the close-up's radius in a ball of radius [`TURNED_BALL`]). At the roster view the TROMBONE is an edge-on line;
/// turned 60 degrees and rolled 45, its slide and bell both show. A fighter with a close-up of its own (the FLUTE's)
/// keeps it.
const TURNED: [(&str, f64, f64, u32); 1] = [("TROMBONE", 60.0, 45.0, 22)];

/// The radius of the portraits' ball, which [`TURNED`]'s close-up radii are for.
const TURNED_BALL: u32 = 24;

/// The picture of the Bar Fight match `m` (played with `run(.., true)`, so its shots keep their paths) under its
/// fight file `ff`: every frame of its video at 30 fps ([`build_bar_picture_at`] at [`FPS`]).
///
/// # Errors
/// As [`build_bar_picture_at`].
pub fn build_bar_picture(m: Arc<Match>, ff: &FightFile) -> Result<BarPicture, ContentError> {
    build_bar_picture_at(m, ff, FPS)
}

/// The picture of the Bar Fight match `m` (played with `run(.., true)`, so its shots keep their paths) under its
/// fight file `ff`: every frame of its video at `fps` frames a second, drawn on demand ([`BarPicture::frame`]). The
/// picture is `Send + Sync` and a frame is a pure function of its number, so the preview and the render job draw
/// frames in any order on any number of threads and get the same bytes on every PC.
///
/// # Errors
/// - [`ContentError::FightFile`]: what [`bar_opening`] refuses (what `FightFile::validate` refuses, a boxing file, an
///   unknown or unported theme, theme options the theme does not have), a colour design this app does not have, or
///   a fighter whose look is not in this app.
/// - [`ContentError::Picture`]: the match is not this file's (another pair, or other Bar Fight settings), a
///   fighter's model or roster view cannot be read, the Boxing look kit refuses a fighter's ball art (a model with no
///   faces, [`PictureError::Mesh`]) or the balls ([`PictureError::Recording`]), or the picture code panicked (caught
///   here).
pub fn build_bar_picture_at(m: Arc<Match>, ff: &FightFile, fps: u32) -> Result<BarPicture, ContentError> {
    let opening = bar_opening(&m, ff)?;
    if m.names[..] != ff.fighters[..] || m.settings != ff.bar {
        let what = |names: &[String], s: &BarSettings| {
            format!(
                "{} with {} a side, cover {} and mix {}",
                names.join(" vs "),
                s.balls,
                s.cover,
                s.mix
            )
        };
        return Err(ContentError::Picture(PictureError::Recording(format!(
            "the match is {}, but the fight file is {}, so they do not belong together",
            what(&m.names, &m.settings),
            what(&ff.fighters, &ff.bar)
        ))));
    }
    crate::designs::check(ff)?;
    let d = ff.picture.designs;
    let sides = [
        FighterBall::of(&m.names[0], 0, d[0])?,
        FighterBall::of(&m.names[1], 1, d[1])?,
    ];
    let balls = [ball_art(&m.names[0], d[0])?, ball_art(&m.names[1], d[1])?];
    let built = catch_unwind(AssertUnwindSafe(|| {
        let colors = sides.each_ref().map(|s| s.cfg.color);
        let art = BarArt {
            names: m.names.each_ref().map(|name| names::drawn(name).to_string()),
            colors,
            darks: sides.each_ref().map(|s| s.cfg.dark),
            sprites: sides.each_ref().map(FighterBall::sprites),
            number_size: ff.picture.number_size,
            request: ff
                .picture
                .opening
                .as_ref()
                .map(|o| RequestArt::new(o, &m.names, colors.map(|c| c.map(f64::from)))),
            opening: Some(opening),
            fps,
            mood: MOOD,
        };
        BarPicture::new(m, art, balls)
    }));
    match built {
        Ok(Ok(pic)) => Ok(pic),
        Ok(Err(e)) => Err(ContentError::Picture(kit_refused(&e))),
        Err(payload) => Err(ContentError::Picture(PictureError::Recording(format!(
            "the picture could not be built: {}",
            panic_text(payload)
        )))),
    }
}

/// What the Boxing look kit refused, in words: a ball art whose model has no faces as [`PictureError::Mesh`], anything
/// else as [`PictureError::Recording`], each naming the kit's error.
fn kit_refused(e: &KitError) -> PictureError {
    let said = format!("the Boxing look kit refused the picture: {e}");
    match e {
        KitError::Mesh(_) => PictureError::Mesh(said),
        KitError::Floor(_) | KitError::Balls(_) => PictureError::Recording(said),
    }
}

/// A roster fighter's ball with its instrument inside: the one drawing of it, which a Bar Fight's page shows at every
/// radius and the app's corner-card portraits show at theirs. It holds what the ball is drawn from: the fighter's
/// roster entry, the model its close-ups are drawn from (wearing its colour design), its look (told the design), and
/// the yaw and roll of its roster view (or its [`TURNED`] entry's).
pub struct FighterBall {
    cfg: &'static FighterCfg,
    mesh: Mesh,
    look: Box<dyn Look>,
    yaw: f64,
    roll: f64,
    /// Its close-up's radius in a ball of radius [`TURNED_BALL`], for a [`TURNED`] fighter.
    turned_r: Option<u32>,
}

impl FighterBall {
    /// The fighter `name` on side `k` (which an error names), wearing its colour design `design` (0: none).
    ///
    /// # Errors
    /// The fighter's look is not in this app, or its model or its roster view cannot be read.
    pub fn of(name: &str, k: usize, design: u32) -> Result<FighterBall, ContentError> {
        let (cfg, mesh) = fighter(name, k, design)?;
        let (yaw, roll) = view(cfg)?;
        let mut look = look_for(name);
        crate::designs::dress(look.as_mut(), name, design);
        let (yaw, roll, turned_r) = match TURNED.iter().find(|(turned, ..)| *turned == name) {
            Some(&(_, yaw, roll, r)) => (yaw, roll, Some(r)),
            None => (yaw, roll, None),
        };
        Ok(FighterBall {
            cfg,
            mesh,
            look,
            yaw,
            roll,
            turned_r,
        })
    }

    /// Its ball of radius `r`, at rest, on a clear RGBA square of side `side` with the ball's middle at (`mid`,
    /// `mid`): opaque over the ball and its ink edge (as far as they fall on the square) and all 0 elsewhere. The
    /// close-up in it is the VS card's (the look's own, else the model's at 0.8 of the ball's radius, `int(r * 0.8)`),
    /// or for a [`TURNED`] fighter the model turned, its close-up as big in the ball as in a ball of [`TURNED_BALL`];
    /// its middle pixel is pixel `floor(mid)` across and down ([`ball`]).
    pub fn draw(&self, r: u32, side: usize, mid: f64) -> Img<u8> {
        let rc = self
            .turned_r
            .map_or((f64::from(r) * 0.8) as u32, |turned| r * turned / TURNED_BALL);
        let closeup = self
            .look
            .title_closeup(rc)
            .unwrap_or_else(|| render_sprite(&self.mesh, rc, self.yaw, self.roll));
        ball(&closeup, self.look.glass(), self.cfg.color, r, side, mid)
    }

    /// Its ball at every radius the page draws, each on a clear square of side `2 r + 7` with the ball's middle on
    /// the middle pixel ([`BallSprites`]).
    fn sprites(&self) -> BallSprites {
        BallSprites::new(|r| self.draw(r, 2 * r as usize + 7, f64::from(r) + 3.5))
    }
}

/// A ball of radius `r` with `closeup` inside, its glass `glass` and its rim `color`, on a clear square of side
/// `side` with the ball's middle at (`mid`, `mid`): [`draw_big_ball`] with the glow at rest ([`GLOW`]), opaque over
/// the ball and its ink edge and all 0 elsewhere.
///
/// `draw_big_ball` pastes the close-up's middle pixel on the ball's middle rounded half to even. Where that rounds
/// up (on the page, a ball of even radius, its middle on the middle of the square's middle pixel) it lands a pixel
/// right of and below the pixel the middle is in; there the close-up is given two clear columns on its right and two
/// clear rows below, which moves its middle back up and left. So the close-up's middle pixel is always pixel
/// `floor(mid)`: on the page the instrument sits in the middle of the ball at every radius and does not jump a pixel
/// as the camera zooms.
fn ball(closeup: &Img<u8>, glass: [f64; 3], color: [u8; 3], r: u32, side: usize, mid: f64) -> Img<u8> {
    let padded;
    let closeup = if mid.round_ties_even() > mid {
        padded = pad(closeup);
        &padded
    } else {
        closeup
    };
    let mut layer: Img<f64> = Img::new(side, side, 3);
    let mut alpha: Img<f64> = Img::new(side, side, 1);
    draw_big_ball(
        &mut layer,
        &mut alpha,
        closeup,
        glass,
        mid,
        mid,
        f64::from(r),
        GLOW,
        color.map(f64::from),
    );
    let mut s = Img::new(side, side, 4);
    let px = |v: f64| v.clamp(0.0, 255.0).round() as u8;
    for ((rgb, &a), out) in layer.data.chunks(3).zip(&alpha.data).zip(s.data.chunks_mut(4)) {
        if a > 0.0 {
            out.copy_from_slice(&[px(rgb[0]), px(rgb[1]), px(rgb[2]), 255]);
        }
    }
    s
}

/// `s` with two clear columns on its right and two clear rows below.
fn pad(s: &Img<u8>) -> Img<u8> {
    let mut p = Img::new(s.w + 2, s.h + 2, s.c);
    for y in 0..s.h {
        for x in 0..s.w {
            p.px_mut(x, y).copy_from_slice(s.px(x, y));
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [`ball`] as the page draws it: on a square of side `2 r + 7`, the ball's middle on the middle pixel's middle.
    fn on_page(closeup: &Img<u8>, glass: [f64; 3], color: [u8; 3], r: u32) -> Img<u8> {
        ball(closeup, glass, color, r, 2 * r as usize + 7, f64::from(r) + 3.5)
    }

    /// A close-up of radius `rc` (side `2 rc + 7`) that is clear but for its middle pixel, in `mark`.
    fn dot(rc: u32, mark: [u8; 3]) -> Img<u8> {
        let side = 2 * rc as usize + 7;
        let mut s = Img::new(side, side, 4);
        let [r, g, b] = mark;
        s.px_mut(side / 2, side / 2).copy_from_slice(&[r, g, b, 255]);
        s
    }

    /// The instrument sits in the middle of the ball at every radius the page draws: the close-up's middle pixel
    /// lands on the ball's middle pixel, odd radius or even (`draw_big_ball` pastes the close-up at the ball's middle
    /// rounded half to even, a pixel right and down of it for an even radius).
    #[test]
    fn the_instrument_sits_in_the_middle() {
        let mark = [40, 200, 90];
        let lit = |v: u8| (f64::from(v) * (1.06 + 0.3 * GLOW)).clamp(0.0, 255.0).round() as u8;
        let mut off = Vec::new();
        for r in 8..=48 {
            let rc = (f64::from(r) * 0.8) as u32;
            let s = on_page(&dot(rc, mark), [200.0, 200.0, 200.0], [30, 60, 220], r);
            let side = 2 * rc as usize + 7;
            let empty = on_page(&Img::new(side, side, 4), [200.0, 200.0, 200.0], [30, 60, 220], r);
            let mid = r as usize + 3;
            let marked: Vec<(usize, usize)> = (0..s.h)
                .flat_map(|y| (0..s.w).map(move |x| (x, y)))
                .filter(|&(x, y)| s.px(x, y) != empty.px(x, y))
                .collect();
            if marked != [(mid, mid)] || s.px(mid, mid)[..3] != mark.map(lit) {
                off.push((r, marked));
            }
        }
        assert!(
            off.is_empty(),
            "the close-up's middle lands off the ball's middle: {off:?}"
        );
    }

    /// The ball is opaque over the glass and its ink edge and all 0 elsewhere, its middle on the middle pixel: the
    /// clear pixels are the same on every side of it.
    #[test]
    fn the_ball_is_round_about_its_middle() {
        for r in 8..=48 {
            let rc = (f64::from(r) * 0.8) as u32;
            let s = on_page(&dot(rc, [255, 255, 255]), [200.0, 200.0, 200.0], [30, 60, 220], r);
            let n = s.w - 1;
            for y in 0..s.h {
                for x in 0..s.w {
                    let a = s.px(x, y)[3];
                    assert!(a == 0 || a == 255, "radius {r}: alpha {a} at ({x}, {y})");
                    assert!(
                        a == 255 || s.px(x, y) == [0, 0, 0, 0],
                        "radius {r}: colour under clear at ({x}, {y})"
                    );
                    for (u, v) in [(n - x, y), (x, n - y), (y, x)] {
                        assert_eq!(a, s.px(u, v)[3], "radius {r}: ({x}, {y}) and ({u}, {v})");
                    }
                }
            }
        }
    }

    /// The TROMBONE's ball shows its slide and bell, turned as the app's portraits turn it: at its roster view it is an
    /// edge-on line in a ball this small (66 pixels of the portrait's ball differ from the empty glass; turned, 93).
    #[test]
    fn the_trombone_is_turned_to_show_its_slide_and_bell() {
        let side = FighterBall::of("TROMBONE", 1, 0).expect("the TROMBONE");
        let r = 24;
        let s = side.sprites();
        let empty = on_page(&Img::new(1, 1, 4), side.look.glass(), side.cfg.color, r);
        let differ = s
            .at(r)
            .data
            .chunks(4)
            .zip(empty.data.chunks(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(differ > 80, "{differ} pixels show the TROMBONE");
    }

    /// The app's corner-card portrait (a ball of radius 24 on a square of 52, its middle on the corner of pixels 25
    /// and 26, the fighter in its newest design) shows the instrument: against the same ball with nothing in it, many
    /// pixels differ (the TROMBONE at its roster view showed 66; turned, 93; the FLUTE's own close-up more).
    #[test]
    fn a_portrait_shows_its_instrument() {
        for name in ["FLUTE", "TROMBONE"] {
            let fb = FighterBall::of(name, 0, crate::designs::latest_design(name)).expect(name);
            let portrait = fb.draw(24, 52, 26.0);
            let empty = ball(&Img::new(1, 1, 4), fb.look.glass(), fb.cfg.color, 24, 52, 26.0);
            let differ = portrait
                .data
                .chunks(4)
                .zip(empty.data.chunks(4))
                .filter(|(a, b)| a != b)
                .count();
            assert!(differ > 80, "{name}: {differ} pixels show the instrument");
        }
    }
}
