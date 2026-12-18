//! The post chain in Boxing's order (`ring::frame::render`, from the lens to the cut to bytes): lens, glows, `air`,
//! clip, bloom, grade, tint, vignette x top scrim, clip, `after_grade`, bytes.

use super::{Hooks, Shot};
use crate::camera::V3;
use crate::img::{Img, Rgb8};
use crate::lens;
use crate::look::{DrawnBall, Pic};
use crate::np;
use crate::post;
use crate::raster::{self, Frame};

/// The post chain's choices this frame. `Default` is Boxing's (no lens: the kit cannot know the subject; the
/// beam's strength and tint; no tint).
#[derive(Clone, Debug, PartialEq)]
pub struct PostNow {
    /// The lens: off, or focused on a floor point with a sharp zone (Boxing: on its subject, `SHARP` 0.17).
    pub lens: Option<((f64, f64, f64), f64)>,
    /// The spot's beam from the can, with its strength and tint (Boxing: 0.10 + 0.04 wk, [255, 246, 230]); `None`:
    /// no beam. (Not drawn yet: the beam joins the chain with the kit's effects.)
    pub beam: Option<(f64, V3)>,
    /// A colour multiplier after the grade (Boxing's venues tint here; 1 is none).
    pub tint: V3,
}

impl Default for PostNow {
    fn default() -> PostNow {
        PostNow {
            lens: None,
            beam: Some((0.10, [255.0, 246.0, 230.0])),
            tint: [1.0; 3],
        }
    }
}

/// The chain on the painted frame `fr`: Boxing's `render` from the lens on. The lens is `lens::coc_map(depth,
/// focus depth, 26.0, sharp)` and `lens::dof`; the glows are those filed on `fr` (by the painter's items and by
/// `Hooks::glows`); then `Hooks::air`, clip, `post::bloom(225, 0.22)`, `post::grade(0.18, 1.18, 0.0, 1.0)`, the
/// tint, `post::vignette(0.45, 0.55, 0.5, 0.47)` x `post::top_scrim(0.45, 100, 90)`, clip, `Hooks::after_grade`,
/// bytes.
pub(super) fn chain(fr: &mut Frame, shot: &Shot<'_>, hooks: &dyn Hooks, drawn: &[DrawnBall]) -> Rgb8 {
    let view = &shot.view;
    let (img32, depth) = (fr.array(), fr.depth());
    let mut img = match shot.post.lens {
        Some(((x, y, h), sharp)) => {
            let zf = view.depth(x, y, h);
            let coc = lens::coc_map(&depth, zf, 26.0, sharp);
            match lens::dof(&img32, &coc) {
                Some(blurred) => Pic::F64(blurred),
                None => Pic::F32(img32),
            }
        }
        None => Pic::F32(img32),
    };
    drop(depth);
    hooks.glows(fr, view, drawn);
    match &mut img {
        Pic::F32(a) => raster::apply_glows(a, &fr.glows),
        Pic::F64(a) => raster::apply_glows(a, &fr.glows),
    }
    let mut img64: Img<f64> = img.to_f64();
    drop(img);
    hooks.air(&mut img64, view);
    for v in &mut img64.data {
        *v = np::clip(*v, 0.0, 255.0);
    }
    let img64 = post::bloom(&img64, 225.0, 0.22, None);
    let mut img64 = post::grade(&img64, 0.18, 1.18, 0.0, 1.0);
    let tint = shot.post.tint;
    for (i, c) in img64.data.iter_mut().enumerate() {
        *c *= tint[i % 3];
    }
    let (vig, scrim) = (
        post::vignette(0.45, 0.55, 0.5, 0.47),
        post::top_scrim(0.45, 100.0, 90.0),
    );
    for (i, c) in img64.data.iter_mut().enumerate() {
        *c = np::clip(*c * vig.data[i / 3] * scrim.data[i / 3], 0.0, 255.0);
    }
    let mut pic = Pic::F64(img64);
    hooks.after_grade(&mut pic, view, drawn);
    pic.to_bytes()
}
