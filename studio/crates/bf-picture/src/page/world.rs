//! The kit draws Bar Fight (the Bar Fight look plan, Task V9): the page's world through the Boxing look kit
//! ([`crate::boxlook`]), its light, its post chain and its view; the balls on it are the page's own ([`balls::draw`]).
//!
//! - The kit's floor is the page ([`FLOOR`]: 720 x 392 units, a ball the engine's 22), so a ball is Boxing's ball at
//!   zoom 1. Its options ([`bar_kit_options`]) are a camera looking straight down with its optical centre on the
//!   follow cam's middle row, and the kit sees the page through its straight-down orthographic view on the follow
//!   cam's centre at its zoom ([`BarPicture::kit_view`](super::BarPicture::kit_view)): a page point, at any height,
//!   is on the screen where [`super::camera::to_screen`] puts it.
//! - A frame ([`draw`]) is one [`Shot`] at the picture's time: that view; the kit's rig with its spot hung at the
//!   mood's key and aimed at the key's pool, and none of its side lights or their beat glows (the lit page has its own
//!   side lights); no balls of the kit's own (the page draws its balls itself, [`balls::draw`]), no surfaces, solids or
//!   people (the page is the backdrop), and no lens or beam. The kit draws it with the page's stages as its hooks
//!   ([`BarWorld`]):
//!   - `backdrop`: the lit page ([`World::backdrop`]) with the mats on it, what the balls lost lying on it
//!     ([`strike::litter::under`]), what the shows draw behind the balls ([`strike::under`]) and the balls themselves
//!     ([`balls::draw`]); the depth is left far;
//!   - `over_world`: what is drawn over the balls in light ([`World::over_world`]: each turn's sight, what the balls
//!     wear, each turn's target ring and its shots), what the balls just lost flying over them
//!     ([`strike::litter::over`]), what the shows draw over them ([`strike::over`]) and the dust in the lamp's light
//!     ([`place::motes`]);
//!   - `glows`: [`World::glows`], as the world made them (each already as strong as the mood's `glow_k` makes it);
//!   - `after_grade`: the mood's vignette in place of the kit's and of its dark strip under Boxing's top bar, each pixel
//!     times the mood's over the kit's: the bottles stand there, and the top bar brings its own ground.
//!
//! The balls a frame shows ([`ShownBall`]) are those standing on the page, each where and as big as it is drawn.

use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W};
use bf_core::dmath;

use super::lit::World;
use super::{ShownBall, balls, place, strike};
use crate::boxlook::{CrowdNow, Drawn, DrawnBall, FloorSpec, Frame, Hooks, KitOptions, Pic, PostNow, Shot, View};
use crate::img::{Img, Rgb8};
use crate::post;

/// The kit's floor: the page, a ball on it the engine's.
pub(crate) const FLOOR: FloorSpec = FloorSpec {
    size: (PAGE_W, PAGE_H),
    ball_r: BALL_R,
};
/// The kit's vignette's strength (its post chain's `post::vignette(0.45, 0.55, 0.5, 0.47)`), and the start, cap and
/// middle's height the mood's vignette shares with it.
const KIT_VIGNETTE: f64 = 0.45;
const VIGNETTE: (f64, f64, f64) = (0.55, 0.5, 0.47);
/// The kit's dark strip along the top of the frame (its post chain's `post::top_scrim(0.45, 100, 90)`).
const KIT_SCRIM: (f64, f64, f64) = (0.45, 100.0, 90.0);
/// The least radius, in pixels, the kit renders an instrument at inside a ball: the kit's value for a whole-page view.
/// It holds only under about 10 pixels (a long line-up's card balls, a ball growing in), so the balls on the page keep
/// Boxing's instrument to ball proportion.
const SPRITE_MIN: u32 = 8;
/// Balls drawn smaller than this radius, in pixels, are drawn at twice the size and box-filtered down: the card's balls,
/// and a weakened one shrunk under it, get a smooth rim. No more than that: a look's own sprite may stop short
/// of twice its size (the TRUMPET's stops at radius 19, Boxing's own sizes), and a supersampled ball shows it at half.
pub(super) const SUPERSAMPLE_BELOW: f64 = 16.0;

/// The kit's options for Bar Fight: a camera looking straight down (pitch 90) with its optical centre on row 320 (the
/// follow cam's middle) and aimed at the paper, its field of view 2 degrees from `27.5 tan 18 / tan 1` world units at
/// zoom 1: as far as makes a ball Boxing's size at zoom 1, and all but orthographic (the frames use the kit's
/// orthographic view, which keeps its centre row and its height for the field of view). An instrument is rendered at
/// [`SPRITE_MIN`] pixels at the least, and a ball under [`SUPERSAMPLE_BELOW`] pixels is drawn at twice its size and
/// box-filtered down, so the 14 pixel balls of the whole page keep a crisp rim and an instrument that reads. Boxing's
/// otherwise.
pub(crate) fn bar_kit_options() -> KitOptions {
    let tan_deg = |deg: f64| dmath::tan(deg * dmath::PI / 180.0);
    KitOptions {
        pitch: 90.0,
        sy: 320.0,
        aim_h: 0.0,
        fov: 2.0,
        dist1: 27.5 * tan_deg(18.0) / tan_deg(1.0),
        sprite_min: SPRITE_MIN,
        supersample_below: SUPERSAMPLE_BELOW,
        ..KitOptions::default()
    }
}

/// The frame of the world `w` through its picture's kit (see the module): the picture, and the balls it shows.
pub(crate) fn draw(w: &World) -> (Rgb8, Vec<ShownBall>) {
    draw_with(w, &BarWorld { w })
}

/// The balls [`draw`] shows, drawn by the kit on nothing: for the tests that look at the balls of many frames and not
/// at the page under them.
#[cfg(test)]
pub(crate) fn shown(w: &World) -> Vec<ShownBall> {
    struct Bare;
    impl Hooks for Bare {}
    draw_with(w, &Bare).1
}

/// The frame of the world `w` through its picture's kit, what lives round the balls drawn by `hooks`.
fn draw_with(w: &World, hooks: &dyn Hooks) -> (Rgb8, Vec<ShownBall>) {
    let d = w.d;
    let pic = d.pic;
    let view = pic.kit_view(d.view);
    let floor = pic.kit.floor();
    let mut rig = pic.kit.rig(pic.art.colors, d.p);
    rig.spot.pos = floor.to_world(w.key[0], w.key[1], w.key[2]);
    rig.spot.aim = floor.to_world(w.aim.0, w.aim.1, 0.0);
    rig.points.clear();
    rig.glows.clear();
    let shot = Shot {
        t: d.p,
        view,
        rig,
        surfaces: &[],
        solids: &[],
        people: &[],
        crowd: CrowdNow::default(),
        balls: &[],
        shatters: &[],
        sparks: &[],
        flares: None,
        particles: None,
        bursts: None,
        fringes: &[],
        post: PostNow {
            lens: None,
            beam: None,
            tint: [1.0; 3],
        },
    };
    let Drawn { img, .. } = pic.kit.draw(&shot, hooks);
    let shown = (w.balls.iter())
        .map(|b| ShownBall {
            ball: b.ball,
            s: d.at(b.at.0, b.at.1),
            rp: b.r,
        })
        .collect();
    (img, shown)
}

/// The page's stages as the kit's hooks, for one frame: its world.
struct BarWorld<'w, 'a> {
    w: &'w World<'a>,
}

impl Hooks for BarWorld<'_, '_> {
    /// The lit page with its mats, what the balls lost lying on it, what the shows draw behind the balls, and the balls.
    fn backdrop(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, _view: &View) {
        let w = self.w;
        w.backdrop(arr);
        strike::litter::under(arr, w);
        strike::under(arr, w);
        strike::signs::under(arr, w);
        balls::draw(arr, w);
        strike::on_balls(arr, w);
    }

    /// Over the balls: what the world draws over them in light ([`World::over_world`]: the sights, what the balls wear,
    /// the target rings and the shots), what the balls just lost flying, what the shows draw over it all, and the
    /// dust in the lamp's light.
    fn over_world(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, _view: &View, _drawn: &[DrawnBall]) {
        let w = self.w;
        w.over_world(arr);
        strike::litter::over(arr, w);
        strike::over(arr, w);
        place::motes(arr, w);
    }

    /// The world's glows, as the world made them: each is already as strong as the mood's `glow_k` makes it
    /// ([`World::new`] applies it, once).
    fn glows(&self, fr: &mut Frame, _view: &View, _drawn: &[DrawnBall]) {
        self.w.glows(&mut fr.glows);
    }

    /// The mood's vignette in place of the kit's vignette and top scrim: each pixel times the mood's over the kit's.
    fn after_grade(&self, img: &mut Pic, _view: &View, _drawn: &[DrawnBall]) {
        let (start, cap, cy) = VIGNETTE;
        let mood = post::vignette(self.w.mood.vig, start, cap, cy);
        let kit = post::vignette(KIT_VIGNETTE, start, cap, cy);
        let scrim = post::top_scrim(KIT_SCRIM.0, KIT_SCRIM.1, KIT_SCRIM.2);
        let data = &mut img.widen().data;
        for (i, c) in data.iter_mut().enumerate() {
            *c = (*c * mood.data[i / 3] / (kit.data[i / 3] * scrim.data[i / 3])).min(255.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::page::tests::{MATCHES, art, picture_of};
    use crate::page::{BarArt, Draw, MOOD, Mood};

    /// The kit's glows hook files the world's glows as the world made them: the mood's `glow_k` is applied once, where
    /// the world gathers its lights ([`World::new`]), never again here.
    #[test]
    fn the_glows_hook_files_the_worlds_glows() {
        let m = Arc::new(MATCHES[0].clone());
        let turn = (m.turns.iter())
            .find(|turn| turn.aim.is_some())
            .expect("a turn that aims");
        let p = (turn.t_aim + turn.t_one) / 2.0;
        let art = BarArt {
            mood: Mood { glow_k: 2.5, ..MOOD },
            ..art(30)
        };
        let pic = picture_of(m.clone(), art);
        let d = Draw {
            pic: &pic,
            p,
            view: pic.camera(p),
        };
        let w = World::new(&d, None);
        let mut glows = Vec::new();
        w.glows(&mut glows);
        assert!(!glows.is_empty(), "no glows at {p}");
        let mut fr = Frame::new([0.0; 3]);
        BarWorld { w: &w }.glows(&mut fr, &pic.kit_view(d.view), &[]);
        assert_eq!(fr.glows, glows);
    }
}
