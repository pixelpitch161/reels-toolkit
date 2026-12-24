//! The post chain in Boxing's order (`ring::frame::render`, from the lens to the cut to bytes): lens, glows, the
//! spot's beam, `air`, clip, bloom, grade, tint, vignette x top scrim, clip, `after_grade`, bursts, fringes, bytes.

use super::{Hooks, Kit, Rig, Shot};
use crate::camera::V3;
use crate::fx::warp::fringe;
use crate::img::{Img, Rgb8};
use crate::lens;
use crate::look::{DrawnBall, Pic};
use crate::np;
use crate::post;
use crate::raster::{self, Frame};
use crate::ring::FrameReport;
use crate::ring::frame::{spot_beam, spot_can};

/// The post chain's choices this frame. `Default` is Boxing's (no lens: the kit cannot know the subject; the
/// beam's strength and tint; no tint).
#[derive(Clone, Debug, PartialEq)]
pub struct PostNow {
    /// The lens: off, or focused on a floor point with a sharp zone (Boxing: on its subject, `SHARP` 0.17).
    pub lens: Option<((f64, f64, f64), f64)>,
    /// The spot's beam from the can, with its strength and tint (Boxing: 0.10 + 0.04 wk, [255, 246, 230]); `None`:
    /// no beam. Boxing's own beam (`ring::frame::spot_beam`) from the rig's spot down to the pool round its aim, its
    /// can (`spot_can`) glowing when it is near the top of the frame; drawn in a perspective view only (looking straight down
    /// there is no wedge of light to see).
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
/// focus depth, 26.0, sharp)` and `lens::dof`; the glows are those filed on `fr` by the painter's items, then, in
/// `render`'s order, the rig's beat glows (16 px, `0.35 + 0.15 beat_pulse(t, 0.2, 0.12)`, as Boxing's side lights),
/// each drawn ball's whose glow is over 0.05 (`rp * 2.2`, its colour `* 0.8 + 50`, `0.45 glow`) and
/// `Hooks::glows`; then the spot's beam (`ring::frame::spot_beam` with the rig's spot, in a perspective view; what it
/// reports added to `report`), `Hooks::air`, clip, `post::bloom(225, 0.22)`, `post::grade(0.18, 1.18, 0.0, 1.0)`,
/// the tint, `post::vignette(0.45, 0.55, 0.5, 0.47)` x `post::top_scrim(0.45, 100, 90)`, clip, `Hooks::after_grade`,
/// the fringes (`fx::warp::fringe`) and then the bursts (`Bursts::draw` through `View::fx_cam`), in Boxing's
/// `post_fx` order (`ring/post_fx.rs`: fringes first, bursts last), bytes.
#[allow(clippy::too_many_arguments)] // the frame, its shot and hooks, and `Kit::draw_laps`' lap
pub(super) fn chain(
    kit: &Kit,
    fr: &mut Frame,
    shot: &Shot<'_>,
    rig: &Rig,
    hooks: &dyn Hooks,
    drawn: &[DrawnBall],
    report: &mut FrameReport,
    lap: &mut dyn FnMut(&'static str),
) -> Rgb8 {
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
    lap("lens");
    let pulse = 0.35 + 0.15 * kit.grid.beat_pulse(shot.t, 0.2, 0.12);
    for &(pos, col) in &shot.rig.glows {
        let s = view.wp(&[pos])[0];
        fr.glow(s.0, s.1, 16.0, col, pulse);
    }
    for d in drawn {
        let b = &shot.balls[d.k];
        if b.glow > 0.05 {
            let col = kit.balls[b.art].color.map(|c| f64::from(c) * 0.8 + 50.0);
            fr.glow(d.s.0, d.s.1, d.rp * 2.2, col, 0.45 * b.glow);
        }
    }
    hooks.glows(fr, view, drawn);
    match &mut img {
        Pic::F32(a) => raster::apply_glows(a, &fr.glows),
        Pic::F64(a) => raster::apply_glows(a, &fr.glows),
    }
    let mut img64: Img<f64> = img.to_f64();
    drop(img);
    lap("glows");
    if let (Some((beam_k, tint)), Some(cam)) = (shot.post.beam, view.cam()) {
        let spot = &rig.spot;
        let r = spot_beam(&mut img64, cam, spot.pos, spot.aim, spot.cos.0, beam_k, tint);
        report.hull_errors += r.hull_errors;
        report.hull_fallbacks += r.hull_fallbacks;
        spot_can(&mut img64, cam, spot.pos);
    }
    lap("beam");
    hooks.air(&mut img64, view);
    for v in &mut img64.data {
        *v = np::clip(*v, 0.0, 255.0);
    }
    lap("air");
    let img64 = post::bloom(&img64, 225.0, 0.22, None);
    lap("bloom");
    let mut img64 = post::grade(&img64, 0.18, 1.18, 0.0, 1.0);
    let tint = shot.post.tint;
    if tint != [1.0; 3] {
        for px in img64.data.as_chunks_mut::<3>().0 {
            for (c, t) in px.iter_mut().zip(tint) {
                *c *= t;
            }
        }
    }
    let (vig, scrim) = (
        post::vignette(0.45, 0.55, 0.5, 0.47),
        post::top_scrim(0.45, 100.0, 90.0),
    );
    let dark = vig.data.iter().zip(&scrim.data);
    for (px, (v, s)) in img64.data.as_chunks_mut::<3>().0.iter_mut().zip(dark) {
        for c in px {
            *c = np::clip(*c * v * s, 0.0, 255.0);
        }
    }
    lap("grade");
    let mut pic = Pic::F64(img64);
    hooks.after_grade(&mut pic, view, drawn);
    // Boxing's `post_fx`: the fringes first, the bursts last
    for &(x, y, r, px, k) in shot.fringes {
        match &mut pic {
            Pic::F32(a) => fringe(a, x, y, r, px, k),
            Pic::F64(a) => fringe(a, x, y, r, px, k),
        }
    }
    if let Some((bu, tc)) = shot.bursts {
        let cam = view.fx_cam();
        match &mut pic {
            Pic::F32(a) => bu.draw(a, &cam, tc),
            Pic::F64(a) => bu.draw(a, &cam, tc),
        }
    }
    lap("after grade");
    let bytes = pic.to_bytes();
    lap("bytes");
    bytes
}
