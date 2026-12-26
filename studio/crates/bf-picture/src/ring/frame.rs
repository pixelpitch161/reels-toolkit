//! One frame: `render(f)` of `kit/picture.py`, every stage and every hook call in the order the Python file
//! makes it, and the buffer after each stage for finding where a frame first differs.
//!
//! The pipeline: arena floor (per pixel), stands and crowd, ring skirt, canvas (per pixel), back ropes and posts,
//! the balls and the fighters' items (painter), front ropes and posts, the fighters' effects over the ring,
//! shards, sparks, particles, lens, shimmers, glows, spot beam, bloom, grade, scrim, the fighters' crisp
//! overlays, post fx, count-in, HP numbers, fight HUD, captions, the VS title card.

use std::any::Any;
use std::sync::OnceLock;

use bf_core::dmath;

use super::canvas::circle_angles;
use super::floor_fx::FloorFx;
use super::{Picture, PictureCtx, SHARP, entrance, remaster};
use crate::camera::{Cam, V3};
use crate::config::{FPS, H, W, ss};
use crate::hull::{self, Unusual};
use crate::img::{Img, Rgb8};
use crate::lens;
use crate::look::{DrawnBall, FrameCtx, Payload, Pic};
use crate::pil;
use crate::post;
use crate::raster::{self, Frame, Glow};
use crate::scene::{self, BACK, BLUE, CORNERS, FRONT, R_BALL as R, RED, SPOT, SUBJECT};
use crate::ui::DrawLog;
use crate::v3;

/// A stage of the pipeline, in order: the names of `tools/studio_export/stages.py`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// The arena floor, lit per pixel and dithered: the float buffers handed to the frame.
    Floor,
    /// After the stands, the crowd and the LED boards.
    Arena,
    /// After the ring platform's skirt.
    Skirt,
    /// The canvas, lit per pixel and dithered, with the looks' canvas overlays: the float buffers.
    Canvas,
    /// After the painter pass: back post and ropes, the balls, the looks' items, the side posts, front ropes and
    /// post, and the late balls (`ball_late`).
    Painter,
    /// After both looks' over-ring effects and the K.O. shards.
    OverRing,
    /// After the hit sparks.
    Sparks,
    /// After the particles: the float buffers handed to the frame.
    Particles,
    /// The circle-of-confusion radius per pixel.
    Coc,
    /// After the depth of field.
    Lens,
    /// After the looks' heat shimmers.
    Shimmer,
    /// After the glow sprites.
    Glows,
    /// After the spot's beam and the can at the top of the frame, clipped to 0..255.
    Beam,
    /// After the bloom.
    Bloom,
    /// After the grade.
    Grade,
    /// After the vignette and the top scrim, clipped to 0..255.
    Scrim,
    /// After both looks' crisp overlays and the post effects.
    PostFx,
    /// The picture cut to bytes, with the looks' `after_post` and the count-in drawn.
    Countdown,
    /// After the HP numbers, the fight HUD and the captions.
    Hud,
    /// After the VS title card: the frame.
    Title,
}

impl Stage {
    /// Every stage, in pipeline order.
    pub const ALL: [Stage; 20] = [
        Stage::Floor,
        Stage::Arena,
        Stage::Skirt,
        Stage::Canvas,
        Stage::Painter,
        Stage::OverRing,
        Stage::Sparks,
        Stage::Particles,
        Stage::Coc,
        Stage::Lens,
        Stage::Shimmer,
        Stage::Glows,
        Stage::Beam,
        Stage::Bloom,
        Stage::Grade,
        Stage::Scrim,
        Stage::PostFx,
        Stage::Countdown,
        Stage::Hud,
        Stage::Title,
    ];

    /// The stage's name in the export tool's dumps.
    pub fn name(self) -> &'static str {
        match self {
            Stage::Floor => "floor",
            Stage::Arena => "arena",
            Stage::Skirt => "skirt",
            Stage::Canvas => "canvas",
            Stage::Painter => "painter",
            Stage::OverRing => "over_ring",
            Stage::Sparks => "sparks",
            Stage::Particles => "particles",
            Stage::Coc => "coc",
            Stage::Lens => "lens",
            Stage::Shimmer => "shimmer",
            Stage::Glows => "glows",
            Stage::Beam => "beam",
            Stage::Bloom => "bloom",
            Stage::Grade => "grade",
            Stage::Scrim => "scrim",
            Stage::PostFx => "post_fx",
            Stage::Countdown => "countdown",
            Stage::Hud => "hud",
            Stage::Title => "title",
        }
    }
}

/// A stage's colour buffer in the dtype the renderer holds it in at that point.
#[derive(Clone, Debug, PartialEq)]
pub enum StagePic {
    U8(Img<u8>),
    F32(Img<f32>),
    F64(Img<f64>),
}

impl StagePic {
    /// The buffer as `float64` (bytes and `float32` samples widen exactly).
    pub fn to_f64(&self) -> Img<f64> {
        match self {
            StagePic::U8(a) => Img::from_vec(a.w, a.h, a.c, a.data.iter().map(|&v| f64::from(v)).collect()),
            StagePic::F32(a) => Img::from_vec(a.w, a.h, a.c, a.data.iter().map(|&v| f64::from(v)).collect()),
            StagePic::F64(a) => a.clone(),
        }
    }
}

impl From<&Pic> for StagePic {
    fn from(p: &Pic) -> StagePic {
        match p {
            Pic::F32(a) => StagePic::F32(a.clone()),
            Pic::F64(a) => StagePic::F64(a.clone()),
        }
    }
}

/// The buffers after one stage: the colour buffer (for [`Stage::Coc`], the map, one channel) and the depth
/// buffer where the stage has one.
#[derive(Clone, Debug, PartialEq)]
pub struct StageBuffers {
    pub stage: Stage,
    pub rgb: StagePic,
    pub depth: Option<Img<f32>>,
}

/// What a frame reports besides its picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameReport {
    /// Hulls drawn in the plain scan's order because Qhull's order is not known for them
    /// ([`Unusual::Merge`]). Expected: none.
    pub hull_fallbacks: usize,
    /// The spot beam's hull when scipy would refuse it (flat, or too few points), where the Python frame fails:
    /// the beam is not drawn, and a frame with one is not the kit's frame. Expected: none. It counts the beam
    /// only: a look's hull that comes back flat or with too few points is skipped by the look, as the kit's
    /// `try/except` round its `ConvexHull` does (ORGAN, ALTO SAX), and is no error of the frame.
    pub hull_errors: usize,
    /// The Boxing look kit's balls whose art index is not one of its kit's arts (`boxlook::Ball::art`): they are not
    /// drawn. Boxing's own frames: always 0.
    pub missing_art: usize,
}

/// What [`Picture::render`] returns.
pub(super) enum Rendered {
    Frame(Rgb8, DrawLog, FrameReport),
    Stage(StageBuffers),
}

/// A painter item: a side post, a ball, or a look's item.
enum Item {
    Post(usize),
    Ball(usize),
    Look(usize, Payload),
}

/// What `draw` changes on the frame, each time so many pixels lower than it puts it, instead of there
/// ([`crate::look::Look::ring_split`]).
fn moved(fr: &mut Frame, lower: &[i64], draw: impl FnOnce(&mut Frame)) {
    let (pil, dep) = (fr.pil.clone(), fr.dep.clone());
    draw(fr);
    let new = std::mem::replace(&mut fr.pil, pil);
    let far = std::mem::replace(&mut fr.dep, dep);
    let put: Vec<usize> = (0..W * H)
        .filter(|&i| new.data[3 * i..3 * i + 3] != fr.pil.data[3 * i..3 * i + 3] || far.data[i] != fr.dep.data[i])
        .collect();
    for d in lower {
        for &i in &put {
            let y = (i / W) as i64 + d;
            if (0..H as i64).contains(&y) {
                let j = y as usize * W + i % W;
                fr.pil.data[3 * j..3 * j + 3].copy_from_slice(&new.data[3 * i..3 * i + 3]);
                fr.dep.data[j] = far.data[i];
            }
        }
    }
}

/// WC4: how much of a ball is laid back over the other fighter's effects.
const BALL_OVER: f32 = 0.82;
/// WC4: the soft edge of what is laid back, in pixels.
const BALL_FEATHER: f64 = 2.5;

/// WC4: fighter `k`'s ball pixels as drawn (index into `arr.data`, colour, how much of it goes back), if drawn.
fn keep_ball(arr: &Img<f32>, drawn: &[DrawnBall], k: usize) -> Vec<(usize, [f32; 3], f32)> {
    let mut out = Vec::new();
    let Some(d) = drawn.iter().find(|d| d.k == k) else {
        return out;
    };
    let r = d.rp * 0.97;
    if r.is_nan() || r <= 0.0 || arr.c < 3 || arr.w == 0 || arr.h == 0 {
        return out;
    }
    let clampi = |v: f64, hi: usize| (v.max(0.0) as usize).min(hi - 1);
    let (x0, x1) = (clampi((d.s.0 - r).floor(), arr.w), clampi((d.s.0 + r).ceil(), arr.w));
    let (y0, y1) = (clampi((d.s.1 - r).floor(), arr.h), clampi((d.s.1 + r).ceil(), arr.h));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 + 0.5 - d.s.0, y as f64 + 0.5 - d.s.1);
            let dd = (dx * dx + dy * dy).sqrt();
            if dd <= r {
                let i = (y * arr.w + x) * arr.c;
                let edge = ((r - dd) / BALL_FEATHER).clamp(0.0, 1.0) as f32;
                out.push((i, [arr.data[i], arr.data[i + 1], arr.data[i + 2]], BALL_OVER * edge));
            }
        }
    }
    out
}

/// WC4: lays kept ball pixels back over what was drawn since.
fn lay_back(arr: &mut Img<f32>, kept: &[(usize, [f32; 3], f32)]) {
    for &(i, c, a) in kept {
        for (v, k) in arr.data[i..i + 3].iter_mut().zip(c) {
            *v = *v * (1.0 - a) + k * a;
        }
    }
}

/// Lets only `1 - away` of what was laid over `clear` since be seen ([`crate::look::Look::away`]).
fn thin_out(img: &mut Img<f64>, clear: Option<Img<f64>>, away: f64) {
    if let Some(clear) = clear {
        for (v, c) in img.data.iter_mut().zip(&clear.data) {
            *v += (c - *v) * away;
        }
    }
}

/// `tuple(col)` as the colour of a glow.
fn glow(fr: &mut Frame, s: (f64, f64), r: f64, col: V3, inten: f64) {
    fr.glow(s.0, s.1, r, col, inten);
}

/// The spot's beam ([`spot_cone`]) and its can ([`spot_can`]), as the Boxing look kit draws them.
pub(crate) fn spot_beam(
    img64: &mut Img<f64>,
    cam: &Cam,
    spot: V3,
    aim: V3,
    cos0: f64,
    beam_k: f64,
    tint: V3,
) -> FrameReport {
    let report = spot_cone(img64, cam, spot, aim, cos0, beam_k, tint);
    spot_can(img64, cam, spot);
    report
}

/// The spot's beam: a soft wedge of light from the can (the spot on the screen) down to the pool round
/// `aim` (the cone's edge, `cos0` its outer cosine, at 0.92 of its radius at the spot's height), the convex hull of
/// the can and the pool's 32 points filled as a mask, the light `floor((mask x fall x beam_k) x 10 + bayer x 0.9) /
/// 10` fading down the screen (`fall = clip(1 - (y - can) / 520, 0.25, 1)`) added in `tint x 0.55`. From `render`
/// (from `s0 = cam.wp(spot)`), lifted so the Boxing look kit draws the same beam; Boxing calls it with its spot, its
/// aim, `scene::spot_cos()`, `(0.10 + 0.04 wk)` x its venue's beam strength and its venue's tint. Reports a hull
/// that scipy would refuse (the beam is then not drawn) or one drawn in the plain scan's order.
fn spot_cone(img64: &mut Img<f64>, cam: &Cam, spot: V3, aim: V3, cos0: f64, beam_k: f64, tint: V3) -> FrameReport {
    let mut report = FrameReport::default();
    let s0 = cam.wp(&[spot])[0];
    let pool_r = spot[1] * dmath::tan(dmath::acos(cos0)) * 0.92;
    let circle: Vec<V3> = circle_angles(32)
        .iter()
        .map(|&a| {
            [
                aim[0] + pool_r * dmath::cos(a),
                aim[1] + 0.0,
                aim[2] + pool_r * dmath::sin(a),
            ]
        })
        .collect();
    let mut pts = vec![s0];
    pts.extend(cam.wp(&circle));
    let mut mask: Img<u8> = Img::new(W, H, 1);
    // hull = pts[ConvexHull(pts).vertices]: scipy raises for a flat hull, and the Python frame fails
    let hull = hull::convex_hull(&pts);
    match hull.fallback {
        Some(Unusual::Flat) | Some(Unusual::NotEnoughPoints) => report.hull_errors += 1,
        other => {
            if other.is_some() {
                report.hull_fallbacks += 1;
            }
            let poly: Vec<(f64, f64)> = hull.vertices.iter().map(|&v| pts[v]).collect();
            if poly.len() >= 2 {
                pil::polygon(&mut mask, &poly, &[255]);
            }
        }
    }
    for y in 0..H {
        // fall = np.clip(1 - (YY_ - s0[1]) / 520.0, 0.25, 1.0)
        let fall = crate::np::clip(1.0 - (y as f64 - s0.1) / 520.0, 0.25, 1.0);
        for x in 0..W {
            // mk = np.asarray(m, np.float32) / 255.0
            let mk = f64::from(f32::from(mask.data[y * W + x]) / 255.0f32);
            // beam = np.floor((mk * fall * (0.10 + 0.04 * wk)) * 10 + BAYER_FULL * 0.9) / 10
            let beam = ((mk * fall * beam_k) * 10.0 + super::bayer(x, y) * 0.9).floor() / 10.0;
            let px = img64.px_mut(x, y);
            for c in 0..3 {
                // img = img + beam[..., None] * np.array([255, 246, 230])[None, None] * 0.55
                px[c] += beam * tint[c] * 0.55;
            }
        }
    }
    report
}

/// The can of the spot and its truss, when they are near the top of the frame: two glows (30 px warm, 10 px white).
fn spot_can(img64: &mut Img<f64>, cam: &Cam, spot: V3) {
    let s0 = cam.wp(&[spot])[0];
    if -30.0 < s0.1 && s0.1 < 60.0 {
        let can = |r: f64, col: V3, inten: f64| Glow {
            x: s0.0,
            y: s0.1,
            r,
            col,
            inten,
        };
        raster::apply_glows(
            img64,
            &[
                can(30.0, [255.0, 244.0, 220.0], 0.9),
                can(10.0, [255.0, 255.0, 255.0], 1.0),
            ],
        );
    }
}

impl PictureCtx {
    /// (opt-in `over_title`) A look at work on the card itself.
    fn over_title(&self, img: &mut Rgb8, t: f64) {
        for (k, look) in self.looks.iter().enumerate() {
            if !self.fx_muted[k] {
                look.over_title(self, img, t);
            }
        }
    }
}

impl Picture {
    /// `render(f)`: the frame, or the buffers after `stop`.
    pub(super) fn render(&self, f: usize, stop: Option<Stage>) -> Rendered {
        let p = &self.p;
        let g = &p.show.grid;
        macro_rules! stage {
            ($stage:expr, $rgb:expr, $depth:expr) => {
                if stop == Some($stage) {
                    return Rendered::Stage(StageBuffers {
                        stage: $stage,
                        rgb: $rgb,
                        depth: $depth,
                    });
                }
            };
        }
        let mut report = FrameReport::default();
        let t = f as f64 / f64::from(g.fps);
        if stop.is_none() && self.card.covers(t) {
            // the hall's own card covers it: there is nothing else to draw
            let (mut out, mut log) = (Rgb8::new(W, H, 3), DrawLog::new());
            self.draw_card(&mut out, &mut log, t);
            p.over_title(&mut out, t);
            return Rendered::Frame(out, log, report);
        }
        let cam = p.camera(t);
        let l = p.lights(t, &cam);
        let mut fs = [p.fighter(0, t), p.fighter(1, t)];
        if self.card.hides_fighters(t) {
            // the bold VS card's own balls are the fighters until they land in the ring
            for st in &mut fs {
                st.vis = false;
            }
        }
        let fs = fs;
        let i = p.sim_i(t);
        let in_fight = g.t_fight <= t && t < p.t_hs;
        let spot = SPOT;
        let aim = p.spot_aim(t);
        let to_aim = v3::sub(aim, spot);
        let axis = v3::div(to_aim, v3::norm(to_aim));
        let wk = p.win_k(t);
        let mut fr = Frame::new(p.venue.as_ref().map_or([10.0, 8.0, 18.0], |v| v.pal.bg));
        let fc = FrameCtx {
            t,
            // the looks' frame number (1/30 s frames): at 60 fps two video frames share it, so a look's flicker
            // keeps its pace
            f: f * FPS as usize / g.fps as usize,
            cam: &cam,
            l: &l,
            fs: &fs,
            i,
            in_fight,
            spot,
            memo: [OnceLock::<Box<dyn Any + Send + Sync>>::new(), OnceLock::new()],
        };
        // ---------------- arena floor: per pixel (spill under the ring, corner lights)
        let (mut arr, mut depth) = (fr.array(), fr.depth());
        p.floor(&cam, &l, &mut arr, &mut depth, t);
        stage!(Stage::Floor, StagePic::F32(arr), Some(depth));
        fr.set_array(&arr, Some(&depth));
        p.arena(&mut fr, &cam, &l, t, &fs);
        stage!(Stage::Arena, StagePic::U8(fr.pil), Some(fr.dep));
        // (opt-in) what a look puts in the arena's place
        let mut away = 0.0f64;
        for (k, look) in p.looks.iter().enumerate() {
            if let Some(gone) = look.away(p, t).filter(|_| !p.fx_muted[k]) {
                away = away.max(gone.clamp(0.0, 1.0));
                let (mut arr, depth) = (fr.array(), fr.depth());
                look.behind_ring(p, &fc, &mut arr);
                fr.set_array(&arr, Some(&depth));
            }
        }
        // ---------------- ring skirt (front sides only face the camera)
        if !p.own_hall() {
            p.skirt(&mut fr, &cam, &l);
        }
        stage!(Stage::Skirt, StagePic::U8(fr.pil), Some(fr.dep));
        p.signs_behind(&mut fr.pil, t, &fs);
        // ---------------- canvas: per pixel
        let (mut arr, mut depth) = (fr.array(), fr.depth());
        // (an arena) what the fighters' effects do to its floor (`floor_fx`); never in the original arena
        let lights_base = p.venue.as_ref().map(|_| p.lights_base(t, &cam));
        let mut floor_fx = lights_base.as_ref().map(FloorFx::new);
        p.canvas(&fc, &fs, axis, &mut arr, &mut depth, floor_fx.as_mut());
        // (the Main Event) what the fighters put before its signs, which are drawn on the finished picture
        let mut near = p.entrance.as_ref().map(|_| entrance::front::Front::new());
        // lines on the canvas
        let before = floor_fx.as_ref().map(|_| arr.clone());
        for (k, look) in p.looks.iter().enumerate() {
            if !p.fx_muted[k] {
                if let Some(x) = near.as_mut().filter(|_| !look.paints_hall()) {
                    x.before(|i| [0, 1, 2].map(|c| f64::from(arr.data[i * 3 + c])));
                    look.canvas_overlay(p, &fc, &mut arr);
                    x.after(|i| [0, 1, 2].map(|c| f64::from(arr.data[i * 3 + c])));
                } else {
                    look.canvas_overlay(p, &fc, &mut arr);
                }
            }
        }
        if let (Some(x), Some(b)) = (floor_fx.as_mut(), &before) {
            x.add_drawn(b, &arr);
        }
        drop(before);
        let canvas_arr = floor_fx.as_ref().map(|_| arr.clone());
        stage!(Stage::Canvas, StagePic::F32(arr), Some(depth));
        fr.set_array(&arr, Some(&depth));
        // ---------------- back ropes + posts
        p.draw_post(&mut fr, &cam, &l, BACK, t);
        p.draw_rope_side(&mut fr, &cam, &l, t, 2);
        p.draw_rope_side(&mut fr, &cam, &l, t, 3);
        if let Some(x) = &mut near {
            x.before(|i| [0, 1, 2].map(|c| f64::from(fr.pil.data[i * 3 + c])));
        }
        // (opt-in) the ring in two halves
        let split = (0..2)
            .filter(|&k| !p.fx_muted[k])
            .find_map(|k| p.looks[k].ring_split(p, t))
            .map(|(up, down)| (up.round() as i64, down.round() as i64));
        // ---------------- balls, the fighters' items, posts (painter by depth)
        let mut items: Vec<(f64, Item)> = Vec::new();
        // a late ball and its look's items_ball are drawn after the front ropes (opt-in `ball_late`)
        let mut late_items: Vec<(f64, Item)> = Vec::new();
        for corner in [RED, BLUE] {
            let w = scene::to_world(CORNERS[corner][0], CORNERS[corner][1], 0.7);
            items.push((cam.depth(&[w])[0], Item::Post(corner)));
        }
        for (k, st) in fs.iter().enumerate() {
            if !st.vis || st.scale < 0.05 {
                continue;
            }
            // pw = S.to_world(p[0], p[1], st.get('paint_h', R + st['lift']))
            let pw = scene::to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift));
            let dz = cam.depth(&[pw])[0] - st.air_bias;
            let late = p.looks.iter().any(|l| l.ball_late(p, k, &fc, st));
            let dest = if late { &mut late_items } else { &mut items };
            dest.push((dz, Item::Ball(k)));
            for (dz, pay) in p.looks[k].items_ball(p, &fc, st) {
                dest.push((dz, Item::Look(k, pay)));
            }
        }
        for k in (0..2).filter(|&k| !p.fx_muted[k]) {
            for (dz, pay) in p.looks[k].items_free(p, &fc) {
                items.push((dz, Item::Look(k, pay)));
            }
        }
        // items.sort(key=lambda it: -it[0]): a stable sort, far to near
        let by_depth = |a: &(f64, Item), b: &(f64, Item)| (-a.0 + 0.0).total_cmp(&(-b.0 + 0.0));
        items.sort_by(by_depth);
        let mut drawn: Vec<DrawnBall> = Vec::new();
        let paint = |fr: &mut Frame, items: &[(f64, Item)], drawn: &mut Vec<DrawnBall>| {
            for (_, item) in items {
                match item {
                    Item::Post(corner) => match split {
                        Some((up, down)) => moved(fr, &[-up, down], |fr| p.draw_post(fr, &cam, &l, *corner, t)),
                        None => p.draw_post(fr, &cam, &l, *corner, t),
                    },
                    Item::Ball(k) => {
                        let (mut arr, mut depth) = (fr.array(), fr.depth());
                        let (s, rp) = p.draw_ball(&mut arr, &mut depth, &cam, *k, &fs[*k], t);
                        drawn.push(DrawnBall { k: *k, s, rp });
                        fr.set_array(&arr, Some(&depth));
                    }
                    Item::Look(k, pay) => p.looks[*k].draw_item(p, &fc, fr, pay),
                }
            }
        };
        let (far, items) = items.split_at(items.partition_point(|i| i.0 == f64::MAX));
        paint(&mut fr, far, &mut drawn);
        if let Some(x) = &mut near {
            let look = (0..2).filter(|&k| !p.fx_muted[k]);
            for (at, reach) in look.filter_map(|k| p.looks[k].before_signs(p, &fc)) {
                x.behind(at, reach, |i| [0, 1, 2].map(|c| f64::from(fr.pil.data[i * 3 + c])));
            }
        }
        paint(&mut fr, items, &mut drawn);
        // ---------------- front ropes + posts
        let front = |fr: &mut Frame| {
            p.draw_rope_side(fr, &cam, &l, t, 0);
            p.draw_rope_side(fr, &cam, &l, t, 1);
            p.draw_post(fr, &cam, &l, FRONT, t);
        };
        match split {
            Some((_, down)) => moved(&mut fr, &[down], front),
            None => front(&mut fr),
        }
        late_items.sort_by(by_depth);
        paint(&mut fr, &late_items, &mut drawn);
        let (mut arr, mut depth) = (fr.array(), fr.depth());
        stage!(Stage::Painter, StagePic::F32(arr), Some(depth));
        // ---------------- the fighters' effects over the ring, shards, sparks
        // WC4 (2026-12-10): the other fighter's effects pass behind a ball; a fighter's own stay on top of it
        let behind = p.bold && p.hit_fx.on && t < p.t_ko;
        let painted = floor_fx.as_ref().map(|_| arr.clone());
        for (j, look) in p.looks.iter().enumerate() {
            let kept = if behind {
                keep_ball(&arr, &drawn, 1 - j)
            } else {
                Vec::new()
            };
            if !p.fx_muted[j] {
                look.over_ring(p, &fc, &mut fr, &mut arr, &mut depth);
            }
            lay_back(&mut arr, &kept);
        }
        let kept = if t >= p.t_hs && p.looks[p.lose].shards_behind() {
            keep_ball(&arr, &drawn, p.win)
        } else {
            Vec::new()
        };
        p.draw_shards(&mut arr, &cam, t);
        lay_back(&mut arr, &kept);
        if p.bold {
            p.bold_rope_sparks(&mut arr, &cam, t);
        }
        if let (Some(mut x), Some(painted), Some(canvas_arr)) = (floor_fx, painted, canvas_arr) {
            x.add_drawn(&painted, &arr);
            x.backing(&mut arr, &canvas_arr, &painted);
        }
        stage!(Stage::OverRing, StagePic::F32(arr), None);
        p.sparks(&mut arr, &cam, t);
        stage!(Stage::Sparks, StagePic::F32(arr), None);
        let tc = p.fx_clock(t);
        // attack lights colour the particles too: light = lambda P: 1.0 + 0.6 * FL.tint(P, tc_)
        let light = |pts: &[V3]| -> Vec<V3> {
            p.fx.fl
                .tint(pts, tc, 1.0)
                .iter()
                .map(|c| c.map(|v| 1.0 + 0.6 * v))
                .collect()
        };
        if let Some(new) = p.fx.pa.draw(&arr, &cam, tc, Some(&light)) {
            arr = new;
        }
        // the countdown's spot in the ring
        let cs = cam.wp(&[super::hud::COUNT_AT])[0];
        if let Some(x) = &mut near {
            x.after(|i| [0, 1, 2].map(|c| f64::from(arr.data[i * 3 + c])));
        }
        stage!(Stage::Particles, StagePic::F32(arr), Some(depth));
        fr.set_array(&arr, Some(&depth));
        // ---------------- lens (focus locked on the ring), glows, the spot beam, bloom, grade
        let (img32, depth) = (fr.array(), fr.depth());
        let zf = cam.depth(&[SUBJECT])[0];
        let mut img = if self.blur {
            let coc = lens::coc_map(&depth, zf, 26.0, self.sharp_at(f));
            stage!(Stage::Coc, StagePic::F64(coc), None);
            match lens::dof(&img32, &coc) {
                Some(blurred) => Pic::F64(blurred),
                None => Pic::F32(img32),
            }
        } else {
            // no blur: the map is only worked out for a look at this stage
            stage!(
                Stage::Coc,
                StagePic::F64(lens::coc_map(&depth, zf, 26.0, self.sharp_at(f))),
                None
            );
            Pic::F32(img32)
        };
        stage!(Stage::Lens, StagePic::from(&img), None);
        p.shimmers(&mut img, &cam, t);
        stage!(Stage::Shimmer, StagePic::from(&img), None);
        let pulse = 0.35 + 0.15 * g.beat_pulse(t, 0.2, 0.12);
        for (lp, col) in [(p.scene.red_light, p.col[0]), (p.scene.blue_light, p.col[1])] {
            glow(&mut fr, cam.wp(&[lp])[0], 16.0, col, pulse);
        }
        for d in &drawn {
            let st = &fs[d.k];
            if st.glow > 0.05 {
                glow(
                    &mut fr,
                    d.s,
                    d.rp * 2.2,
                    p.col[d.k].map(|c| c * 0.8 + 50.0),
                    0.45 * st.glow,
                );
            }
        }
        for (k, look) in p.looks.iter().enumerate() {
            if !p.fx_muted[k] {
                look.glows(p, &fc, &mut fr, &drawn);
            }
        }
        if p.venue.is_some() && away < 1.0 {
            p.venue_glows(&mut fr, &cam, t);
        }
        for ei in p.events_between(t - 0.15, t, &["hit"]) {
            let e = &p.rec.events[ei];
            let att = super::checked_owner(e);
            if p.fx_muted[att] {
                continue;
            }
            if let Some((r, a)) = p.looks[att].hit_glow(p, e) {
                let s = cam.wp(&[scene::to_world(e.f(5), e.f(6), R)])[0];
                let col = p.fl_col[att].map(|c| c * 0.7 + 70.0);
                glow(&mut fr, s, r, col, a * (1.0 - (t - e.t) / 0.15));
            }
        }
        let pk = p.p_ko[p.lose];
        if p.t_ko <= t && t < p.t_hs + 0.25 && !p.looks[p.win].takes_ko() {
            let s = cam.wp(&[scene::to_world(pk[0], pk[1], R)])[0];
            let k = 0.9 * (1.0 - ss(p.t_ko, p.t_hs + 0.25, t));
            glow(&mut fr, s, 46.0, [255.0, 240.0, 220.0], k);
        }
        match &mut img {
            Pic::F32(a) => raster::apply_glows(a, &fr.glows),
            Pic::F64(a) => raster::apply_glows(a, &fr.glows),
        }
        stage!(Stage::Glows, StagePic::from(&img), None);
        // the spot's beam: a soft wedge of light from the can down to the pool
        let beam_k = (0.10 + 0.04 * wk) * p.venue.as_ref().map_or(1.0, |v| v.pal.beam) * (1.0 - away);
        let tint = p.venue.as_ref().map_or([255.0, 246.0, 230.0], |v| v.pal.beam_tint);
        let mut img64 = img.to_f64();
        drop(img);
        if away < 1.0 {
            let beam = spot_cone(&mut img64, &cam, spot, aim, scene::spot_cos().0, beam_k, tint);
            report.hull_errors += beam.hull_errors;
            report.hull_fallbacks += beam.hull_fallbacks;
            // (a hall of its own has its own lamps)
            if !p.own_hall() {
                spot_can(&mut img64, &cam, spot);
            }
        }
        if p.venue.is_some() && away < 1.0 {
            let clear = (away > 0.0).then(|| img64.clone());
            p.venue_air(&mut img64, &cam, t);
            thin_out(&mut img64, clear, away);
        }
        // img = grade(bloom(np.clip(img, 0, 255), thr=225, k=0.22), contrast=0.18, sat=1.18)
        for v in &mut img64.data {
            *v = crate::np::clip(*v, 0.0, 255.0);
        }
        stage!(Stage::Beam, StagePic::F64(img64), None);
        // (the arenas with their own halls have their own light)
        let ((from, much), (contrast, sat), (edge, top)) = if p.entrance.is_some() {
            (entrance::BLOOM, entrance::GRADE, (0.0, 0.0))
        } else if p.remaster.is_some() {
            (remaster::BLOOM, remaster::GRADE, remaster::EDGE)
        } else {
            ((225.0, 0.22), (0.18, 1.18), (0.45, 0.45))
        };
        let img64 = post::bloom(&img64, from, much, None);
        stage!(Stage::Bloom, StagePic::F64(img64), None);
        let mut img64 = post::grade(&img64, contrast, sat, 0.0, 1.0);
        if let Some(v) = &p.venue {
            for (i, c) in img64.data.iter_mut().enumerate() {
                *c *= v.pal.tint[i % 3];
            }
        }
        stage!(Stage::Grade, StagePic::F64(img64), None);
        // img = np.clip(img * vignette(strength=0.45) * top_scrim(0.45, 100, 90), 0, 255)
        let (vig, scrim) = (post::vignette(edge, 0.55, 0.5, 0.47), post::top_scrim(top, 100.0, 90.0));
        for (i, c) in img64.data.iter_mut().enumerate() {
            let (v, s) = (vig.data[i / 3], scrim.data[i / 3]);
            let lit = if away > 0.0 {
                // (what is in the arena's place has its own light: half the hall's darkness at the edges)
                *c * (v * s + (1.0 - v * s) * 0.5 * away)
            } else {
                // (in the kit's order: v * s first is another last bit, and a pixel here and there another level)
                *c * v * s
            };
            *c = crate::np::clip(lit, 0.0, 255.0);
        }
        if p.venue.is_some() && away < 1.0 {
            let clear = (away > 0.0).then(|| img64.clone());
            p.venue_front(&mut img64, &cam, t);
            thin_out(&mut img64, clear, away);
            for c in img64.data.iter_mut() {
                *c = crate::np::clip(*c, 0.0, 255.0);
            }
        }
        stage!(Stage::Scrim, StagePic::F64(img64), None);
        let mut img = Pic::F64(img64);
        // (bold effects, S7) the ring dims round a low-HP move's fighter, under every crisp mark
        if p.bold {
            p.bold_spotlight(&mut img, t, &drawn);
        }
        if let Some(x) = &mut near {
            x.before(|i| img.at(i));
        }
        // crisp status overlays (after the grade)
        for (k, look) in p.looks.iter().enumerate() {
            if !p.fx_muted[k] {
                look.after_grade(p, &mut img, &fc, &drawn);
            }
        }
        p.post_fx(&mut img, &cam, t, &fs, &drawn);
        if p.bold {
            // (bold hit effects) the HP rings, the white flash and the crowd's camera flashes, under the marks
            let front: Vec<(usize, V3)> = p
                .looks
                .iter()
                .flat_map(|l| l.before_rings(p, &fc, &depth))
                .map(|i| (i, img.at(i)))
                .collect();
            p.bold_hits_under(&mut img, &cam, t, &fs, &drawn);
            for (i, c) in front {
                img.set(i, c);
            }
            p.bold_marks(&mut img, &cam, t, &fs, &drawn);
            // (bold hit effects) the hits' numbers, over every mark
            p.bold_hits_over(&mut img, &cam, t);
        }
        if let Some(x) = &mut near {
            x.after(|i| img.at(i));
        }
        stage!(Stage::PostFx, StagePic::from(&img), None);
        let mut out = img.to_bytes();
        drop(img);
        let mut log = DrawLog::new();
        if let Some(x) = &mut near {
            x.before(|i| [0, 1, 2].map(|c| f64::from(out.data[i * 3 + c])));
        }
        // the looks' overlays on the bytes (opt-in `after_post`)
        for (k, look) in p.looks.iter().enumerate() {
            if !p.fx_muted[k] {
                look.after_post(p, &mut out, &mut log, &fc, &drawn);
            }
        }
        if let Some(x) = &mut near {
            x.after(|i| [0, 1, 2].map(|c| f64::from(out.data[i * 3 + c])));
        }
        // ---------------- UI: countdown, HP numbers in the balls, fight HUD, captions
        p.countdown(&mut out, &mut log, t, cs);
        stage!(Stage::Countdown, StagePic::U8(out), None);
        // the title card covers the HUD: skip it
        let card_closed = self.card.door_offset(t) == 0.0;
        p.draw_ui(&mut out, &mut log, t, &fs, &drawn, card_closed, near.as_ref());
        // the looks' overlays over all of that (opt-in `over_ui`)
        for (k, look) in p.looks.iter().enumerate() {
            if !p.fx_muted[k] {
                look.over_ui(p, &mut out, &mut log, &fc, &drawn);
            }
        }
        stage!(Stage::Hud, StagePic::U8(out), None);
        // the VS title card, over everything
        self.draw_card(&mut out, &mut log, t);
        p.over_title(&mut out, t);
        stage!(Stage::Title, StagePic::U8(out), None);
        Rendered::Frame(out, log, report)
    }

    /// The VS card, or what of it is there at `t`: drawn by the hall that has its own.
    fn draw_card(&self, out: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let p = &self.p;
        match (&p.entrance, &p.remaster) {
            (Some(e), _) => e.walk(p, &self.card, out, log, t),
            (_, Some(r)) => r.card(p, &self.card, out, log, t),
            _ => self.card.draw_logged(out, log, t),
        }
    }

    /// The subject points of frame `f` with the circle of confusion of each, in pixels: the port of the focus
    /// check's inner loop (`kit/checks.py` `focus`): the ring's corners, both balls (bottom and top), each
    /// look's `focus_points`, the projectiles in flight and the shards. A frame is in focus when every value is 0.
    pub fn focus_points(&self, f: usize) -> Vec<(f64, String)> {
        let f = f.min(self.nf().saturating_sub(1));
        if !self.blur {
            // nothing is blurred: every subject point is sharp
            return self.focus_offsets(f).into_iter().map(|(_, name)| (0.0, name)).collect();
        }
        let sharp = self.sharp_at(f);
        let top = lens::LEVELS[lens::LEVELS.len() - 1];
        self.focus_offsets(f)
            .into_iter()
            .map(|(off, name)| {
                // coc_map on float64 depths: np.clip(K * np.maximum(0.0, np.abs(1 - zf / np.maximum(d, 1e-3)) - sharp), 0, top)
                let off = crate::np::maximum(0.0, off - sharp);
                (crate::np::clip(26.0 * off, 0.0, top), name)
            })
            .collect()
    }

    /// Keeps every count of the count-in (3, 2, 1, FIGHT!) inside the safe zone from now on: one that would
    /// reach out of it (into the apps' buttons, as FIGHT! does at 138 BPM) is drawn smaller, or moved in. The
    /// render turns this on only when the safe-zone check fails, so a video that passes is drawn as before.
    pub fn keep_counts_inside(&mut self) {
        self.p.counts_inside = true;
    }

    /// Draws the kit's depth-of-field blur on every frame from now on, though videos go without it
    /// ([`super::LENS_BLUR`]). For the golden-frame gate, whose reference frames Python drew with the blur; never in a
    /// video.
    pub fn draw_lens_blur(&mut self) {
        self.blur = true;
    }

    /// Leaves fighter `k`'s own effects out of every frame (its canvas marks, lights, items in the air, effects
    /// over the ring, glows, shimmers and crisp overlays; its ball and what it holds stay). For the every-arena
    /// check, which draws a moment with and without them; never in a video.
    pub fn mute_effects(&mut self, k: usize) {
        self.p.fx_muted[k] = true;
    }

    /// The lens's sharp zone on frame `f`: [`SHARP`], or wider where [`Picture::widen_focus`] widened it.
    pub fn sharp_at(&self, f: usize) -> f64 {
        self.sharp.get(f).copied().unwrap_or(SHARP)
    }

    /// Widens the lens's sharp zone on the frames where a subject point would be blurred, so every subject is
    /// sharp and the focus check passes instead of stopping the render. The zone eases out over half a second on
    /// either side, so the background's blur never jumps. A picture whose subjects are all sharp already is left
    /// exactly as it is. Gives `(frames widened, widest zone)`, or `None` when nothing needed it.
    pub fn widen_focus(&mut self) -> Option<(usize, f64)> {
        if !self.blur {
            return None;
        }
        let nf = self.nf();
        // the zone each frame needs: just past its farthest subject point
        let need: Vec<f64> = (0..nf)
            .map(|f| {
                self.focus_offsets(f)
                    .iter()
                    .map(|(off, _)| *off)
                    .filter(|off| off.is_finite())
                    .fold(SHARP, f64::max)
            })
            .collect();
        if need.iter().all(|&s| s <= SHARP) {
            return None;
        }
        // held for 3 frames (of 1/30 s) on either side, then eased back to the kit's zone over 15 more
        let per = self.p.show.grid.fps as usize / FPS as usize;
        let (hold, ease) = (3 * per, 15 * per);
        let mut sharp = vec![SHARP; nf];
        for (j, &s) in need.iter().enumerate().filter(|&(_, &s)| s > SHARP) {
            let s = s + 1e-6;
            for (f, out) in sharp
                .iter_mut()
                .enumerate()
                .take((j + hold + ease + 1).min(nf))
                .skip(j.saturating_sub(hold + ease))
            {
                let d = f.abs_diff(j);
                let w = if d <= hold {
                    1.0
                } else {
                    1.0 - (d - hold) as f64 / (ease + 1) as f64
                };
                *out = out.max(SHARP + (s - SHARP) * w);
            }
        }
        let widened = sharp.iter().filter(|&&s| s > SHARP).count();
        let widest = sharp.iter().copied().fold(SHARP, f64::max);
        self.sharp = sharp;
        Some((widened, widest))
    }

    /// The subject points of frame `f` (see [`Picture::focus_points`]) with how far each lies off the focus
    /// depth: `|1 - zf / max(d, 1e-3)|`, as a share of the focus depth.
    fn focus_offsets(&self, f: usize) -> Vec<(f64, String)> {
        let p = &self.p;
        let t = f as f64 / f64::from(p.show.grid.fps);
        let cam = p.camera(t);
        let zf = cam.depth(&[SUBJECT])[0];
        let mut pts: Vec<(V3, String)> = Vec::new();
        // corners = [S.to_world(sx, sz, y) for sx in (-AP, AP) for sz in (-AP, AP) for y in (0.0, POST_H)]
        for sx in [-scene::AP, scene::AP] {
            for sz in [-scene::AP, scene::AP] {
                for y in [0.0, scene::POST_H] {
                    pts.push((scene::to_world(sx, sz, y), "ring".to_string()));
                }
            }
        }
        let fs = [p.fighter(0, t), p.fighter(1, t)];
        for (k, st) in fs.iter().enumerate() {
            for dy in [0.0, 2.0 * R] {
                pts.push((scene::to_world(st.p[0], st.p[1], dy), p.names[k].clone()));
            }
            pts.extend(p.looks[k].focus_points(p, t, st));
        }
        // the projectiles in flight: for row in RUN['K'][sim_i(t)] that is not NaN
        if p.show.grid.t_fight <= t && t < p.t_hs {
            for row in p.run.projectiles(p.sim_i(t)) {
                pts.push((scene::to_world(row[0], row[1], 0.45), "key".to_string()));
            }
        }
        for part in p.parts_at(t) {
            pts.push((scene::to_world(part.p[0], part.p[2], part.p[1]), "shard".to_string()));
        }
        pts.into_iter()
            .map(|(w, name)| {
                let d = crate::np::maximum(cam.depth(&[w])[0], 1e-3);
                ((1.0 - zf / d).abs(), name)
            })
            .collect()
    }
}
