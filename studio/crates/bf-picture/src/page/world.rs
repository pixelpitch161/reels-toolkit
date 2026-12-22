//! The kit draws Bar Fight (the Bar Fight look plan, Task V9): the page's world through the Boxing look kit
//! ([`crate::boxlook`]), every ball one of its glass balls with the fighter's instrument in it.
//!
//! - The kit's floor is the page ([`FLOOR`]: 720 x 640 units, a ball the engine's 22), so a ball is Boxing's ball at
//!   zoom 1. Its options ([`bar_kit_options`]) are a camera looking straight down with its optical centre on the
//!   follow cam's middle row, and the kit sees the page through its straight-down orthographic view on the follow
//!   cam's centre at its zoom ([`BarPicture::kit_view`](super::BarPicture::kit_view)): a page point, at any height,
//!   is on the screen where [`super::camera::to_screen`] puts it.
//! - A frame ([`draw`]) is one [`Shot`] at the picture's time: that view; the kit's rig with its spot hung at the
//!   mood's key and aimed at the key's pool, and none of its side lights or their beat glows (the lit page has its own
//!   side lights); the balls (each standing on the page, [`balls::glass`], then the line-up card's,
//!   [`Cards::glass`](super::cards::Cards::glass)); no surfaces, solids or people (the page is the backdrop), and no
//!   lens or beam. The kit draws it with the page's stages as its hooks ([`BarWorld`]):
//!   - `backdrop`: the lit page ([`World::backdrop`]), the balls popping on it ([`balls::pops`]), the popped balls'
//!     glass on it ([`shatter::lying`]) and, while the line-up card shows, its sheet; the depth is left far;
//!   - `over_world`: a lights-out's dark on the balls the kit drew standing on the page ([`glass_lamp`]), the glass
//!     flying over them ([`shatter::flying`]), then what is drawn over them in light ([`World::over_world`]: each
//!     turn's sight, what the balls wear, each turn's target ring, its shots and its hits' sparks); the line-up card's
//!     sheet covers them as much as it shows;
//!   - `glows`: [`World::glows`], as the world made them (each already as strong as the mood's `glow_k` makes it);
//!   - `after_grade`: the mood's vignette in place of the kit's, each pixel times the mood's over the kit's.
//!
//! The balls a frame shows are those the kit drew ([`Drawn::balls`]), each with its ball and whether it is the card's.

use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W};
use bf_core::dmath;

use super::cards::CARD_Y;
use super::lit::{World, glass_lamp};
use super::{ShownBall, balls, shatter};
use crate::boxlook::{CrowdNow, Drawn, DrawnBall, FloorSpec, Frame, Hooks, KitOptions, Pic, PostNow, Shot, View};
use crate::config::W;
use crate::img::{Img, Rgb8};
use crate::{np, post};

/// The kit's floor: the page, a ball on it the engine's.
pub(crate) const FLOOR: FloorSpec = FloorSpec {
    size: (PAGE_W, PAGE_H),
    ball_r: BALL_R,
};
/// The kit's vignette's strength (its post chain's `post::vignette(0.45, 0.55, 0.5, 0.47)`), and the start, cap and
/// middle's height the mood's vignette shares with it.
const KIT_VIGNETTE: f64 = 0.45;
const VIGNETTE: (f64, f64, f64) = (0.55, 0.5, 0.47);
/// The least radius, in pixels, the kit renders an instrument at inside a ball: the kit's value for a whole-page view.
/// It holds only under about 10 pixels (a long line-up's card balls, a ball growing in), so the balls at the size floor
/// keep Boxing's instrument to ball proportion.
const SPRITE_MIN: u32 = 8;
/// Balls drawn smaller than this radius, in pixels, are drawn at twice the size and box-filtered down: the size floor's
/// balls, and a weakened one shrunk under it, get a smooth rim. No more than that: a look's own sprite may stop short
/// of twice its size (the TRUMPET's stops at radius 19, Boxing's own sizes), and a supersampled ball shows it at half.
const SUPERSAMPLE_BELOW: f64 = 16.0;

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
    let d = w.d;
    let pic = d.pic;
    let view = pic.kit_view(d.view);
    let floor = pic.kit.floor();
    let mut rig = pic.kit.rig(pic.art.colors, d.p);
    rig.spot.pos = floor.to_world(w.key[0], w.key[1], w.key[2]);
    rig.spot.aim = floor.to_world(w.aim.0, w.aim.1, 0.0);
    rig.points.clear();
    rig.glows.clear();
    // the balls standing on the page, then the line-up card's: each with its ball and whether it is the card's
    let mut glass = balls::glass(d, &w.balls, &view);
    let mut whose: Vec<(usize, bool)> = w.balls.iter().map(|b| (b.ball, false)).collect();
    if let Some(t) = w.card_t {
        for (ball, b) in pic.screen.cards.glass(pic, t, d.view, &view) {
            glass.push(b);
            whose.push((ball, true));
        }
    }
    let shot = Shot {
        t: d.p,
        view,
        rig,
        surfaces: &[],
        solids: &[],
        people: &[],
        crowd: CrowdNow::default(),
        balls: &glass,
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
    let sheet = w.card_t.map_or(0.0, |t| pic.screen.times.sheet(t));
    let Drawn { img, balls, .. } = pic.kit.draw(&shot, &BarWorld { w, sheet });
    let shown = (balls.iter())
        .map(|b| ShownBall {
            ball: whose[b.k].0,
            s: b.s,
            rp: b.rp,
            on_card: whose[b.k].1,
        })
        .collect();
    (img, shown)
}

/// The page's stages as the kit's hooks, for one frame: its world, and how much of the line-up card's sheet shows (0
/// for the page alone).
struct BarWorld<'w, 'a> {
    w: &'w World<'a>,
    sheet: f64,
}

impl Hooks for BarWorld<'_, '_> {
    /// The lit page, the balls popping on it, the popped balls' glass and the line-up card's sheet while the card
    /// shows. The pops and the sheet are drawn on bytes, as the page holds whole steps of 5 and the kit cuts the
    /// backdrop to bytes after it.
    fn backdrop(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, _view: &View) {
        let (w, d) = (self.w, self.w.d);
        w.backdrop(arr);
        let mut img = bytes(arr);
        balls::pops(&mut img, d);
        floats(&img, arr);
        shatter::lying(arr, w);
        if let Some(t) = w.card_t {
            let mut img = bytes(arr);
            d.pic.screen.cards.sheet(&mut img, d.pic, t);
            floats(&img, arr);
        }
    }

    /// Over the balls the kit drew: a lights-out's dark on those standing on the page ([`dim_balls`]), the glass flying
    /// over them ([`shatter::flying`]), then what the world draws over them in light ([`World::over_world`]: the
    /// sights, what the balls wear, the target rings, the shots and the hits' sparks). The line-up card's sheet covers
    /// them all as much as it shows.
    fn over_world(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, _view: &View, drawn: &[DrawnBall]) {
        let w = self.w;
        let before = (self.sheet > 0.0).then(|| arr.clone());
        dim_balls(arr, drawn, w.balls.len(), glass_lamp(w.dim));
        shatter::flying(arr, w);
        w.over_world(arr);
        if let Some(before) = before {
            let a = self.sheet as f32;
            let rows = CARD_Y.0 as usize * W * 3..CARD_Y.1 as usize * W * 3;
            for (o, &b) in arr.data[rows.clone()].iter_mut().zip(&before.data[rows]) {
                *o += (b - *o) * a;
            }
        }
    }

    /// The world's glows, as the world made them: each is already as strong as the mood's `glow_k` makes it
    /// ([`World::new`] applies it, once).
    fn glows(&self, fr: &mut Frame, _view: &View, _drawn: &[DrawnBall]) {
        self.w.glows(&mut fr.glows);
    }

    /// The mood's vignette in place of the kit's: each pixel times the mood's vignette over the kit's.
    fn after_grade(&self, img: &mut Pic, _view: &View, _drawn: &[DrawnBall]) {
        let (start, cap, cy) = VIGNETTE;
        let mood = post::vignette(self.w.mood.vig, start, cap, cy);
        let kit = post::vignette(KIT_VIGNETTE, start, cap, cy);
        for (i, c) in img.widen().data.iter_mut().enumerate() {
            *c *= mood.data[i / 3] / kit.data[i / 3];
        }
    }
}

/// The glass balls the kit drew standing on the page (those of `drawn` among the shot's first `n`; the line-up
/// card's come after them) dimmed to `k` of their light: each pixel within a ball's drawn radius, its edge's as much as
/// the ball covers it.
fn dim_balls(arr: &mut Img<f32>, drawn: &[DrawnBall], n: usize, k: f64) {
    if k >= 1.0 {
        return;
    }
    for b in drawn.iter().filter(|b| b.k < n) {
        let ((cx, cy), r) = (b.s, b.rp);
        let (x0, x1) = (
            (cx - r - 1.0).floor().max(0.0),
            (cx + r + 1.0).ceil().min(arr.w as f64 - 1.0),
        );
        let (y0, y1) = (
            (cy - r - 1.0).floor().max(0.0),
            (cy + r + 1.0).ceil().min(arr.h as f64 - 1.0),
        );
        if !(x0 <= x1 && y0 <= y1) {
            continue;
        }
        for y in y0 as usize..=y1 as usize {
            for x in x0 as usize..=x1 as usize {
                let d = dmath::hypot(x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                let cover = (r + 0.5 - d).clamp(0.0, 1.0);
                if cover > 0.0 {
                    let f = (1.0 - (1.0 - k) * cover) as f32;
                    for o in arr.px_mut(x, y) {
                        *o *= f;
                    }
                }
            }
        }
    }
}

/// The picture `arr` as bytes (`np.clip(arr, 0, 255).astype(np.uint8)`, as the kit cuts it).
fn bytes(arr: &Img<f32>) -> Rgb8 {
    Img::from_vec(
        arr.w,
        arr.h,
        arr.c,
        arr.data.iter().map(|&v| np::clip_u8_f32(v)).collect(),
    )
}

/// The bytes `img` back into the picture `arr`.
fn floats(img: &Rgb8, arr: &mut Img<f32>) {
    for (o, &v) in arr.data.iter_mut().zip(&img.data) {
        *o = f32::from(v);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::page::tests::{MATCHES, art, picture_of};
    use crate::page::{BarArt, Draw, MOOD_A, Mood};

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
            mood: Mood { glow_k: 2.5, ..MOOD_A },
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
        BarWorld { w: &w, sheet: 0.0 }.glows(&mut fr, &pic.kit_view(d.view), &[]);
        assert_eq!(fr.glows, glows);
    }
}
