//! The Boxing look kit's sheet: two plain scenes built from kit parts only (no game crate), drawn with real
//! fighters, Boxing's light, glows and post chain, and every shadow the kit casts, for Aedan to judge the look.
//!
//! - **The page:** a 720 x 640 floor of warm planks with glowing violet lines and two raised glossy ink notes (their
//!   normals, gloss, occlusion and self-shadow from a height map), lying on a dark lacquered lower ground 40 units
//!   below with a soft drop shadow; TRUMPET, TUBA, FLUTE and TROMBONE floating at several heights, each with its
//!   spot shadow and contact shadow. Straight down through `Kit::ortho_view` at 0.5 (the whole page, small balls),
//!   1.0 and 1.8.
//! - **The stage:** a raised 7 x 7 stage (a block body, a lit lip strip, a glowing LED wall at the back, a glossy
//!   floor of squares) on a field under a `fx::sky_wall` sunset; four balls on squares and a VIOLIN in the air past
//!   the front edge, its soft shadow on the field. Square on from the front at pitch 45 and at Boxing's 58.
//!
//! - **Text and panels:** the stage at Boxing's pitch with a made-up HUD drawn through `boxlook::text` (not Boxing's
//!   HUD: a see-through panel with a label and beat pips, two bars, lit pills, a HUD glow, Boxing's panel, big text
//!   and a hit number), each helper checked to have drawn.
//!
//! The look scenes are ignored: `KIT_OUT=dir cargo test --release -p bf-content --test boxlook_sheet -- --ignored`
//! writes their PNGs (1080 x 1920) there; the text sheet runs always and writes its PNG under `KIT_OUT` too.
//! `timings` (ignored, `-- --ignored --nocapture timings`) times each stage of `Kit::draw` on one thread for the two
//! scenes with 8 balls and 300 people, and a whole 61 s at 30 fps on 4 threads.

use std::collections::BTreeMap;
use std::time::Instant;

use bf_core::dmath;
use bf_core::grid::Grid;
use bf_picture::boxlook::*;

const SIDES: [[u8; 3]; 2] = [[230, 70, 80], [70, 120, 235]];

fn out(name: &str, img: &Rgb8) {
    if let Some(dir) = std::env::var_os("KIT_OUT") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("the KIT_OUT folder");
        let big = bf_picture::upscale3(img);
        bf_testdata::write_png_rgb(&dir.join(format!("{name}.png")), big.w, big.h, &big.data);
    }
}

fn arts(names: &[&str]) -> Vec<BallArt> {
    names
        .iter()
        .map(|n| bf_content::ball_art(n, 0).expect("a fighter's ball art"))
        .collect()
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A frame's shot with Boxing's post chain.
#[allow(clippy::too_many_arguments)]
fn shot<'a>(
    t: f64,
    view: View,
    rig: Rig,
    surfaces: &'a [Surface],
    solids: &'a [Solid],
    balls: &'a [Ball],
    lens: Option<((f64, f64, f64), f64)>,
) -> Shot<'a> {
    Shot {
        t,
        view,
        rig,
        surfaces,
        solids,
        people: &[],
        crowd: CrowdNow::default(),
        balls,
        shatters: &[],
        sparks: &[],
        flares: None,
        particles: None,
        bursts: None,
        fringes: &[],
        post: PostNow {
            lens,
            ..PostNow::default()
        },
    }
}

// ---------------------------------------------------------------- the page

const PAGE: u32 = 0;
const DESK: u32 = 1;
/// The ink's height over the page, units.
const INK_H: f64 = 9.0;
/// The ink's bevel, units: the height rises from its edge to `INK_H` over this.
const BEVEL: f64 = 4.0;

/// The page: planks, glowing lines, two raised ink notes joined by a beam; and the desk under it.
struct Page {
    /// The spot's floor point (x, y, h), for the ink's own short shadows.
    spot: (f64, f64, f64),
}

/// The signed distance (units, negative inside) to the ink: two note heads (tilted ellipses), their stems and a beam.
fn ink_sd(x: f64, y: f64) -> f64 {
    let head = |cx: f64, cy: f64| {
        let (c, s) = (dmath::cos(-0.45), dmath::sin(-0.45));
        let (dx, dy) = (x - cx, y - cy);
        let (u, v) = (c * dx - s * dy, s * dx + c * dy);
        let (rx, ry) = (30.0, 21.0);
        (dmath::hypot(u / rx, v / ry) - 1.0) * ry
    };
    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| {
        let dx = (x0 - x).max(x - x1);
        let dy = (y0 - y).max(y - y1);
        let o = dmath::hypot(dx.max(0.0), dy.max(0.0));
        o + dx.max(dy).min(0.0)
    };
    // the beam: a slanted bar between the stems' tops
    let beam = {
        let (ax, ay, bx, by) = (300.0, 150.0, 488.0, 190.0);
        let (ux, uy) = (bx - ax, by - ay);
        let l = dmath::hypot(ux, uy);
        let (ux, uy) = (ux / l, uy / l);
        let (px, py) = (x - ax, y - ay);
        let along = px * ux + py * uy;
        let across = (-px * uy + py * ux).abs();
        let ex = (-along).max(along - l);
        let ey = across - 11.0;
        dmath::hypot(ex.max(0.0), ey.max(0.0)) + ex.max(ey).min(0.0)
    };
    head(272.0, 330.0)
        .min(head(460.0, 370.0))
        .min(rect(294.0, 150.0, 302.0, 322.0))
        .min(rect(482.0, 190.0, 490.0, 362.0))
        .min(beam)
}

/// The ink's height at a page point.
fn ink_h(x: f64, y: f64) -> f64 {
    INK_H * smoothstep(0.0, BEVEL, -ink_sd(x, y))
}

/// The page's planks: their colour at a point (a plank 48 units wide, its own tone, a fine grain along it, dark
/// seams).
fn plank(x: f64, y: f64) -> V3 {
    let i = (x / 48.0).floor();
    let tone = 0.92 + 0.08 * dmath::sin(i * 2.7 + 0.4);
    let grain = 0.95
        + 0.035 * dmath::sin(x * 0.9 + 2.5 * dmath::sin(y * 0.012 + i * 1.7))
        + 0.015 * dmath::sin(x * 2.3 + y * 0.02 + i);
    let seam = {
        let u = x - i * 48.0;
        if !(1.2..=46.8).contains(&u) { 0.55 } else { 1.0 }
    };
    let k = tone * grain * seam;
    [212.0 * k, 172.0 * k, 126.0 * k]
}

impl Hooks for Page {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        let (sx, sy, sh) = self.spot;
        for j in 0..px.x.len() {
            let (x, y) = (px.x[j], px.y[j]);
            if key == DESK {
                // dark lacquer with long streaks, glossy
                let g = 0.8 + 0.2 * dmath::sin(y * 0.09 + 2.0 * dmath::sin(x * 0.004));
                out.alb[j] = [46.0 * g, 32.0 * g, 36.0 * g];
                out.spec[j] = 0.22;
                out.exponent[j] = 24.0;
                continue;
            }
            out.alb[j] = plank(x, y);
            // three groups of glowing lines across the page, a little lit from within
            let line = |y0: f64| (0..5).any(|k| (y - (y0 + 14.0 * k as f64)).abs() < 1.3);
            if line(70.0) || line(470.0) || (line(250.0) && !(230.0..520.0).contains(&x)) {
                out.alb[j] = [120.0, 104.0, 170.0];
                out.emit[j] = [120.0, 96.0, 255.0];
            }
            let sd = ink_sd(x, y);
            if sd < 0.0 {
                // the raised ink: deep blue-black, glossy, its normal from the height's slope
                let e = 0.5;
                let gx = (ink_h(x + e, y) - ink_h(x - e, y)) / (2.0 * e);
                let gy = (ink_h(x, y + e) - ink_h(x, y - e)) / (2.0 * e);
                let n = [-gx, -gy, 1.0];
                let m = (n[0] * n[0] + n[1] * n[1] + 1.0).sqrt();
                out.alb[j] = [44.0, 40.0, 70.0];
                out.emit[j] = [0.0; 3];
                out.normal[j] = [n[0] / m, n[1] / m, 1.0 / m];
                out.spec[j] = 0.5;
                out.exponent[j] = 90.0;
            } else {
                // occlusion at the ink's foot
                out.occlusion[j] = 1.0 - 0.55 * (1.0 - smoothstep(0.0, 9.0, sd));
            }
            // the ink's own short shadow: a march toward the spot over the height map
            let h0 = ink_h(x, y);
            let (dx, dy) = (sx - x, sy - y);
            let d = dmath::hypot(dx, dy).max(1e-9);
            let slope = (sh - h0) / d;
            let mut shade: f64 = 1.0;
            for k in 1..=8 {
                let tt = 2.0 * k as f64;
                let h = ink_h(x + dx / d * tt, y + dy / d * tt);
                if h > h0 + tt * slope + 0.3 {
                    // darker close to the ink, lighter further along the shadow
                    shade = shade.min(0.25 + 0.5 * tt / 16.0);
                }
            }
            out.shade[j] = shade;
        }
    }

    fn casters(&self, view: &View) -> Vec<Caster> {
        // the page lying on the desk: its outline, with a wide soft edge
        let f = view.floor();
        let (w, d) = f.size();
        let pts = [(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)]
            .iter()
            .map(|&(x, y)| f.to_world(x, y, 0.0))
            .collect();
        vec![Caster { pts, soft: 26.0 }]
    }
}

#[test]
#[ignore = "the look sheet: KIT_OUT=dir writes its PNGs"]
fn the_page() {
    let names = ["TRUMPET", "TUBA", "FLUTE", "TROMBONE"];
    let spec = FloorSpec {
        size: (720.0, 640.0),
        ball_r: 22.0,
    };
    let grid = Grid::new(120.0);
    let kit = Kit::new(spec.clone(), grid.clone(), arts(&names), KitOptions::default()).expect("a kit");
    // a whole-page view sets sprite_min 8, so a thin instrument still reads in a small ball
    let wide = Kit::new(
        spec,
        grid,
        arts(&names),
        KitOptions {
            sprite_min: 8,
            ..KitOptions::default()
        },
    )
    .expect("a kit");
    let surfaces = [
        Surface {
            key: PAGE,
            h: 0.0,
            rect: Some((0.0, 0.0, 720.0, 640.0)),
            step: 5.0,
        },
        Surface {
            key: DESK,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ];
    // resting, low, floating, high: each with its spot shadow and contact shadow; the TUBA glowing
    let balls = [
        Ball::new(0, (150.0, 520.0, 22.0)),
        Ball {
            glow: 0.7,
            ..Ball::new(1, (585.0, 470.0, 38.0))
        },
        Ball::new(2, (360.0, 455.0, 60.0)),
        Ball::new(3, (590.0, 170.0, 96.0)),
    ];
    let t = 0.5;
    for (name, k, center, z) in [
        ("sheet_page_0_5", &wide, (360.0, 320.0), 0.5),
        ("sheet_page_1_0", &kit, (470.0, 330.0), 1.0),
        ("sheet_page_1_8", &kit, (395.0, 395.0), 1.8),
    ] {
        let view = k.ortho_view(center, z, (0.0, 0.0));
        // Boxing's rig, its spot hung up and to the left of the page (as Bar Fight's look spike's key) so the
        // shadows fall down and to the right and the gloss shows on the ink's bevels
        let mut rig = k.rig(SIDES, t);
        rig.spot.pos = k.floor().to_world(360.0 - 420.0, 320.0 - 560.0, 1250.0);
        rig.spot.aim = k.floor().to_world(360.0, 320.0, 0.0);
        let spot = k.floor().from_world(rig.spot.pos);
        let drawn = k.draw(&shot(t, view, rig, &surfaces, &[], &balls, None), &Page { spot });
        assert!(!drawn.balls.is_empty(), "{name}");
        out(name, &drawn.img);
    }
}

// ---------------------------------------------------------------- the stage

const STAGE: u32 = 0;
const FIELD: u32 = 1;
/// The stage's height over the field, units.
const STAGE_H: f64 = 150.0;
/// The sky wall's place behind the stage (floor y).
const WALL_Y: f64 = -220.0;

/// The stage's squares (dark and lighter panels, thin seams, glossy) and the field round it.
struct Stage;

impl Hooks for Stage {
    fn backdrop(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View) {
        fx::sky_wall(
            arr,
            depth,
            view,
            WALL_Y,
            &[
                (-STAGE_H, [255.0, 168.0, 96.0]),
                (60.0, [250.0, 118.0, 104.0]),
                (260.0, [168.0, 76.0, 132.0]),
                (520.0, [70.0, 50.0, 120.0]),
                (900.0, [24.0, 22.0, 60.0]),
            ],
        );
    }

    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        for j in 0..px.x.len() {
            let (x, y) = (px.x[j], px.y[j]);
            if key == FIELD {
                let g = 0.85
                    + 0.1 * dmath::sin(x * 0.031 + 2.0 * dmath::sin(y * 0.013))
                    + 0.05 * dmath::sin(y * 0.21 + x * 0.07);
                out.alb[j] = [74.0 * g, 112.0 * g, 58.0 * g];
                continue;
            }
            let (i, k) = ((x / 100.0).floor(), (y / 100.0).floor());
            let (u, v) = (x - i * 100.0, y - k * 100.0);
            let light = (i + k).rem_euclid(2.0) == 0.0;
            out.alb[j] = if light {
                [128.0, 112.0, 150.0]
            } else {
                [82.0, 70.0, 104.0]
            };
            if !(2.0..=98.0).contains(&u) || !(2.0..=98.0).contains(&v) {
                // the seams: dark, matte, a little sunk
                out.alb[j] = [30.0, 26.0, 40.0];
                out.occlusion[j] = 0.6;
            } else {
                out.spec[j] = 0.45;
                out.exponent[j] = 40.0;
            }
        }
    }

    fn glows(&self, fr: &mut Frame, view: &View, _drawn: &[DrawnBall]) {
        // the lip strip's bulbs
        for i in 0..15 {
            let s = view.to_screen(10.0 + 48.0 * i as f64, 704.0, -7.0);
            fr.glow(s.0, s.1, 9.0, [255.0, 176.0, 96.0], 0.35);
        }
    }
}

/// The stage's floor: 700 x 700 units, a ball 30 units.
const STAGE_SPEC: FloorSpec = FloorSpec {
    size: (700.0, 700.0),
    ball_r: 30.0,
};

/// A kit for the stage at `pitch`, with the fighters `names`.
fn stage_kit(names: &[&str], pitch: f64) -> Kit {
    Kit::new(
        STAGE_SPEC,
        Grid::new(120.0),
        arts(names),
        KitOptions {
            pitch,
            ..KitOptions::default()
        },
    )
    .expect("a kit")
}

/// The stage's surfaces (its top, the field round it) and solids (its body, the lit lip strip, the LED wall, two
/// speakers).
fn stage_world() -> ([Surface; 2], [Solid; 5]) {
    let surfaces = [
        Surface {
            key: STAGE,
            h: 0.0,
            rect: Some((0.0, 0.0, 700.0, 700.0)),
            step: 5.0,
        },
        Surface {
            key: FIELD,
            h: -STAGE_H,
            rect: Some((-8000.0, WALL_Y, 8700.0, 12000.0)),
            step: 6.0,
        },
    ];
    let solids = [
        // the stage's body
        Solid::block(0.0, 0.0, 700.0, 700.0, -STAGE_H, 0.0, [64.0, 56.0, 74.0]),
        // the lit lip strip along its front edge
        Solid::block(0.0, 700.0, 700.0, 708.0, -14.0, 0.0, [90.0, 70.0, 50.0]).glowing([255.0, 170.0, 90.0]),
        // the LED wall at the back
        Solid::panel(70.0, -24.0, 630.0, -24.0, 0.0, 300.0, [30.0, 34.0, 50.0]).glowing([70.0, 120.0, 255.0]),
        // two speakers by it
        Solid::block(10.0, -10.0, 60.0, 40.0, 0.0, 110.0, [36.0, 34.0, 40.0]),
        Solid::block(640.0, -10.0, 690.0, 40.0, 0.0, 110.0, [36.0, 34.0, 40.0]),
    ];
    (surfaces, solids)
}

/// The stage's view (the whole stage and the air in front of it in the frame) and rig (the pool toward the front, two
/// warm cans at the front corners) at `t`.
fn stage_view_rig(kit: &Kit, t: f64) -> (View, Rig) {
    let corners = [
        (0.0, -24.0, 300.0),
        (700.0, -24.0, 300.0),
        (0.0, 708.0, -14.0),
        (700.0, 708.0, -14.0),
        (360.0, 760.0, 190.0),
        (360.0, 980.0, -150.0),
    ];
    let center = (350.0, 380.0);
    let z = kit.zoom_to_fit(center, &corners, (12, 40, 348, 610));
    let view = kit.view(center, z, 0.0, (0.0, 0.0));
    let mut rig = kit.rig(SIDES, t);
    // the pool toward the front, so the VIOLIN's shadow falls lit on the field
    rig.aim_share(kit.floor(), (350.0, 640.0), 0.6);
    // two warm cans at the stage's front corners
    rig.point(kit.floor(), (-30.0, 760.0, 80.0), [1.0, 0.62, 0.34], 260.0);
    rig.point(kit.floor(), (730.0, 760.0, 80.0), [1.0, 0.62, 0.34], 260.0);
    (view, rig)
}

#[test]
#[ignore = "the look sheet: KIT_OUT=dir writes its PNGs"]
fn the_stage() {
    let names = ["TRUMPET", "TUBA", "FLUTE", "TROMBONE", "VIOLIN"];
    let (surfaces, solids) = stage_world();
    // four on squares (one glowing), the VIOLIN in the air past the front edge
    let balls = [
        Ball::new(0, (150.0, 250.0, 30.0)),
        Ball {
            glow: 0.6,
            ..Ball::new(1, (450.0, 250.0, 30.0))
        },
        Ball::new(2, (250.0, 450.0, 30.0)),
        Ball::new(3, (550.0, 550.0, 30.0)),
        Ball::new(4, (360.0, 760.0, 160.0)),
    ];
    let t = 0.5;
    for (name, pitch) in [("sheet_stage_45", 45.0), ("sheet_stage_58", 58.0)] {
        let kit = stage_kit(&names, pitch);
        let (view, rig) = stage_view_rig(&kit, t);
        let drawn = kit.draw(
            &shot(
                t,
                view,
                rig,
                &surfaces,
                &solids,
                &balls,
                Some(((350.0, 400.0, 0.0), 0.17)),
            ),
            &Stage,
        );
        assert_eq!(drawn.balls.len(), balls.len(), "{name}");
        out(name, &drawn.img);
    }
}

// ---------------------------------------------------------------- text and panels

/// A pixel rectangle `(x0, y0, x1, y1)`, ends excluded.
type Rect = (i32, i32, i32, i32);

/// The pixels of a rectangle that differ between two frames.
fn changed(a: &Rgb8, b: &Rgb8, (x0, y0, x1, y1): Rect) -> usize {
    let mut n = 0;
    for y in y0.max(0)..y1.min(640) {
        for x in x0.max(0)..x1.min(360) {
            if a.px(x as usize, y as usize) != b.px(x as usize, y as usize) {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn the_text_helpers_draw_on_a_kit_frame() {
    let names = ["TRUMPET", "TUBA", "FLUTE", "TROMBONE", "VIOLIN"];
    let (surfaces, solids) = stage_world();
    let balls = [
        Ball::new(0, (150.0, 250.0, 30.0)),
        Ball::new(1, (450.0, 250.0, 30.0)),
        Ball::new(2, (250.0, 450.0, 30.0)),
        Ball::new(3, (550.0, 550.0, 30.0)),
        Ball::new(4, (360.0, 760.0, 160.0)),
    ];
    let t = 0.5;
    let kit = stage_kit(&names, 58.0);
    let (view, rig) = stage_view_rig(&kit, t);
    let drawn = kit.draw(
        &shot(
            t,
            view,
            rig,
            &surfaces,
            &solids,
            &balls,
            Some(((350.0, 400.0, 0.0), 0.17)),
        ),
        &Stage,
    );
    let frame = drawn.img.clone();
    let mut img = drawn.img;
    let mut log = text::DrawLog::new();
    let mut boxes: Vec<(&str, Rect)> = Vec::new();
    // a see-through panel across the top with a label and a row of beat pips, three lit
    text::panel_clear(&mut img, &mut log, (14, 44, 346, 84), [16, 20, 38], 0.55, [62, 74, 112]);
    boxes.push(("panel_clear", (16, 47, 344, 82)));
    let w = text::label(
        &mut img,
        &mut log,
        "ROUND 2",
        30,
        52,
        [255, 240, 214],
        2,
        Some(text::OUTLINE),
    );
    boxes.push(("label", (30, 52, 30 + w, 66)));
    for i in 0..8 {
        let at = (200.0 + 17.0 * f64::from(i), 59.5);
        text::pip(&mut img, at, 4.0, [255, 198, 92], if i < 3 { 1.0 } else { 0.0 });
    }
    boxes.push(("pip", (194, 54, 330, 66)));
    // two bars (the right one low and filling from its right end), a glow at the left one's end
    text::bar(&mut img, &mut log, (20, 98, 160, 104), 0.62, 0.8, SIDES[0], None);
    boxes.push(("bar", (20, 98, 160, 104)));
    text::bar_from_right(
        &mut img,
        &mut log,
        (200, 98, 340, 104),
        0.2,
        0.35,
        SIDES[1],
        Some([255, 96, 52]),
    );
    boxes.push(("bar_from_right", (200, 98, 340, 104)));
    text::glow_add(&mut img, (20.0 + 140.0 * 0.62, 101.0), 9.0, [255, 160, 150], 0.9);
    boxes.push(("glow_add", (100, 93, 112, 110)));
    // lit pills under the left bar: in use, half lit, unlit
    for (i, (tag, lit)) in [("LV2", 1.0), ("LV3", 0.45), ("LOW", 0.0)].into_iter().enumerate() {
        let x = 20 + 30 * i as i32;
        text::pill(&mut img, &mut log, (x, 110, x + 25, 120), tag, SIDES[0], lit);
        boxes.push((tag, (x, 110, x + 25, 120)));
    }
    // Boxing's panel with a label, big text and a hit number over a ball
    text::panel(
        &mut img,
        &mut log,
        90,
        560,
        270,
        590,
        text::PANEL_FILL,
        text::PANEL_EDGE,
    );
    boxes.push(("panel", (90, 560, 271, 591)));
    text::label(
        &mut img,
        &mut log,
        "TURN 3",
        145,
        568,
        [255, 244, 224],
        2,
        Some(text::OUTLINE),
    );
    text::big_text(&mut img, &mut log, "GO!", 180.0, 330.0, 64.0, [255, 214, 96], 1.0);
    let bt = log.boxes.last().expect("big_text files its box");
    // its outline is 2 px wide and its shadow 3 px lower
    boxes.push(("big_text", (bt.x0 - 2, bt.y0 - 2, bt.x1 + 4, bt.y1 + 5)));
    let b = drawn.balls.iter().find(|d| d.k == 0).expect("ball 0 drawn");
    let hit = text::draw_number(
        &mut img,
        &mut log,
        b.s.0,
        b.s.1 - b.rp - 22.0,
        text::shown(11.6, 1.0),
        SIDES[1],
        1.0,
        false,
    );
    boxes.push(("draw_number", (hit.0 as i32, hit.1 as i32, hit.2 as i32, hit.3 as i32)));
    for (name, rect) in &boxes {
        assert!(changed(&img, &frame, *rect) > 10, "{name} drew nothing at {rect:?}");
    }
    // the rest of the frame is the kit's: every changed pixel lies in (or by the shadows and halos of) one of the
    // boxes, or under the TURN 3 label
    boxes.push(("TURN 3", (145, 568, 217, 582)));
    for y in 0..640i32 {
        for x in 0..360i32 {
            if img.px(x as usize, y as usize) != frame.px(x as usize, y as usize) {
                let near =
                    |&(_, (x0, y0, x1, y1)): &(&str, Rect)| x0 - 4 <= x && x < x1 + 4 && y0 - 4 <= y && y < y1 + 4;
                assert!(boxes.iter().any(near), "({x}, {y}) changed outside every box");
            }
        }
    }
    let kinds = |k: text::Kind| log.boxes.iter().filter(|b| b.kind == k).count();
    assert_eq!(kinds(text::Kind::Caption), 1);
    assert!(kinds(text::Kind::Label) >= 6);
    assert!(kinds(text::Kind::Panel) >= 7);
    out("text_on_a_kit_frame", &img);
}

// ---------------------------------------------------------------- timings

/// The eight fighters of the timings.
const EIGHT: [&str; 8] = [
    "TRUMPET",
    "TUBA",
    "FLUTE",
    "TROMBONE",
    "VIOLIN",
    "CONTRABASS",
    "BASS DRUM",
    "VIOLA",
];

/// Per-stage times of the frames drawn so far (ms, summed), and how many frames.
#[derive(Default)]
struct Laps {
    ms: BTreeMap<&'static str, f64>,
    frames: usize,
}

impl Laps {
    /// `kit.draw_laps` of the shot, each stage's time added in.
    fn draw(&mut self, kit: &Kit, shot: &Shot<'_>, hooks: &dyn Hooks) -> Drawn {
        let mut last = Instant::now();
        let ms = &mut self.ms;
        let drawn = kit.draw_laps(shot, hooks, &mut |name| {
            let now = Instant::now();
            *ms.entry(name).or_default() += (now - last).as_secs_f64() * 1e3;
            last = now;
        });
        self.frames += 1;
        drawn
    }

    fn print(&self, what: &str) {
        let n = self.frames as f64;
        let total: f64 = self.ms.values().sum::<f64>() / n;
        println!("{what}: {} frames, one thread, mean {total:.1} ms a frame", self.frames);
        for name in LAPS {
            if let Some(v) = self.ms.get(name) {
                println!("  {name:<16} {:7.2} ms", v / n);
            }
        }
    }
}

/// The eight balls at time `t`: moving round loops over the floor (`w x d`), at heights from resting to high.
fn eight_balls(t: f64, (w, d): (f64, f64), r: f64, base: f64) -> Vec<Ball> {
    (0..8)
        .map(|i| {
            let a = t * 0.6 + f64::from(i) * 0.785;
            let (x, y) = (
                w * (0.5 + 0.36 * dmath::cos(a + 0.3 * f64::from(i))),
                d * (0.5 + 0.34 * dmath::sin(1.3 * a)),
            );
            let h = base + r + r * f64::from(i % 4) * 0.9 * (0.5 + 0.5 * dmath::sin(2.0 * t + f64::from(i)));
            Ball {
                glow: if i == 1 { 0.6 } else { 0.0 },
                ..Ball::new(i as usize, (x, y, h))
            }
        })
        .collect()
}

#[test]
#[ignore = "timings: -- --ignored --nocapture timings"]
fn timings() {
    let grid = Grid::new(120.0);
    let t0 = Instant::now();
    let page_kit = Kit::new(
        FloorSpec {
            size: (720.0, 640.0),
            ball_r: 22.0,
        },
        grid.clone(),
        arts(&EIGHT),
        KitOptions::default(),
    )
    .expect("a kit");
    let stage = stage_kit(&EIGHT, 58.0);
    println!(
        "two kits with eight fighters: {:.1} ms",
        t0.elapsed().as_secs_f64() * 1e3
    );
    // ---- the page: straight down at 1.0, eight balls, 300 people on the desk along the page's foot
    let page_surfaces = [
        Surface {
            key: PAGE,
            h: 0.0,
            rect: Some((0.0, 0.0, 720.0, 640.0)),
            step: 5.0,
        },
        Surface {
            key: DESK,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ];
    let pf = *page_kit.floor();
    let mut page_people = crowd_rows(3, 290.0, 650.0, 560.0, 14.0, -40.0, 0.0, 16, &pf, &|x| {
        side_tone(SIDES, &pf, x)
    });
    page_people.truncate(300);
    assert_eq!(page_people.len(), 300);
    let mut laps = Laps::default();
    let frames = 30;
    for f in 0..frames {
        let t = 0.5 + f64::from(f) / 30.0 * 4.0;
        let view = page_kit.ortho_view((470.0, 330.0), 1.0, (0.0, 0.0));
        let mut rig = page_kit.rig(SIDES, t);
        rig.spot.pos = page_kit.floor().to_world(360.0 - 420.0, 320.0 - 560.0, 1250.0);
        rig.spot.aim = page_kit.floor().to_world(360.0, 320.0, 0.0);
        let spot = page_kit.floor().from_world(rig.spot.pos);
        let balls = eight_balls(t, (720.0, 640.0), 22.0, 0.0);
        let mut s = shot(t, view, rig, &page_surfaces, &[], &balls, None);
        s.people = &page_people;
        laps.draw(&page_kit, &s, &Page { spot });
    }
    laps.print("the page (ortho 1.0, no lens)");
    println!("  sprites cached: {}", page_kit.sprites_cached());
    // ---- the stage: Boxing's pitch, the lens on, eight balls on and over the stage, 300 people on the field
    let (surfaces, solids) = stage_world();
    let sf = *stage.floor();
    let mut people = crowd_rows(5, 0.0, 700.0, 800.0, 18.0, -STAGE_H, 0.0, 10, &sf, &|x| {
        side_tone(SIDES, &sf, x)
    });
    people.truncate(300);
    assert_eq!(people.len(), 300);
    let stage_shot = |t: f64, balls: &[Ball]| -> (View, Rig, Vec<Ball>) {
        let (view, rig) = stage_view_rig(&stage, t);
        (view, rig, balls.to_vec())
    };
    let mut laps = Laps::default();
    for f in 0..frames {
        let t = 0.5 + f64::from(f) / 30.0 * 4.0;
        let (view, rig, balls) = stage_shot(t, &eight_balls(t, (700.0, 700.0), 30.0, 0.0));
        let mut s = shot(
            t,
            view,
            rig,
            &surfaces,
            &solids,
            &balls,
            Some(((350.0, 400.0, 0.0), 0.17)),
        );
        s.people = &people;
        s.crowd = CrowdNow {
            wk: 0.3,
            ..CrowdNow::default()
        };
        laps.draw(&stage, &s, &Stage);
    }
    laps.print("the stage (pitch 58, lens on)");
    println!("  sprites cached: {}", stage.sprites_cached());
    // ---- the worst shadow mask: the field endless and the spot's cone reaching the horizon (no cone box), so the
    // field's mask is cut only by what is seen of it and by the cap of 2400 cells a side
    let endless = [
        surfaces[0].clone(),
        Surface {
            rect: None,
            ..surfaces[1].clone()
        },
    ];
    let mut laps = Laps::default();
    for f in 0..10 {
        let t = 0.5 + f64::from(f) / 30.0 * 4.0;
        let (view, mut rig, balls) = stage_shot(t, &eight_balls(t, (700.0, 700.0), 30.0, 0.0));
        rig.spot.cos = (0.05, 0.1);
        let s = shot(t, view, rig, &endless, &solids, &balls, None);
        laps.draw(&stage, &s, &Stage);
    }
    laps.print("the stage, endless field, the spot's cone to the horizon, no lens");
    // ---- the lens: its cost by the widest blur level a frame reaches (Boxing's `lens::dof`, one masked blur a
    // level, every level up to the widest circle of confusion in the frame)
    let pic: Img<f32> = Img::from_vec(360, 640, 3, (0..360 * 640 * 3).map(|i| (i % 251) as f32).collect());
    for top in &bf_picture::lens::LEVELS[1..] {
        let coc: Img<f64> = Img::from_vec(360, 640, 1, (0..360 * 640).map(|i| top * f64::from(i % 2)).collect());
        let t = Instant::now();
        let reps = 3;
        for _ in 0..reps {
            std::hint::black_box(bf_picture::lens::dof(&pic, &coc));
        }
        println!(
            "lens::dof up to a circle of confusion of {top} px: {:.1} ms",
            t.elapsed().as_secs_f64() * 1e3 / f64::from(reps)
        );
    }
    // ---- a shatter
    let t1 = Instant::now();
    let sh = Shatter::new(9, (350.0, 350.0, 30.0), stage.floor(), &|_, _| 0.0, None);
    println!(
        "Shatter::new: {:.2} ms ({} shards at rest)",
        t1.elapsed().as_secs_f64() * 1e3,
        sh.parts_at(7.0).len()
    );
    // ---- a whole 61 s at 30 fps on 4 threads: the stage, its balls moving, a fresh kit (its sprite cache empty)
    let video = stage_kit(&EIGHT, 58.0);
    let nf = 61 * 30;
    let t2 = Instant::now();
    std::thread::scope(|sc| {
        for k in 0..4 {
            let (video, surfaces, solids, people) = (&video, &surfaces, &solids, &people);
            sc.spawn(move || {
                for f in (k..nf).step_by(4) {
                    let t = f as f64 / 30.0;
                    let (view, rig) = stage_view_rig(video, t);
                    let balls = eight_balls(t, (700.0, 700.0), 30.0, 0.0);
                    let mut s = shot(
                        t,
                        view,
                        rig,
                        surfaces,
                        solids,
                        &balls,
                        Some(((350.0, 400.0, 0.0), 0.17)),
                    );
                    s.people = people;
                    let d = video.draw(&s, &Stage);
                    std::hint::black_box(d.img.data[0]);
                }
            });
        }
    });
    let secs = t2.elapsed().as_secs_f64();
    println!(
        "61 s at 30 fps ({nf} frames) on 4 threads: {secs:.1} s ({:.1} ms a frame); sprites cached: {}",
        secs * 1e3 / nf as f64,
        video.sprites_cached()
    );
    // ---- the sprite cache under a zooming camera: the page straight down, the zoom sweeping from 0.5 to 1.8 and
    // back over 61 s (ball radii from about 11 to 40 px), the sheet's page hooks left out (Boxing's canvas colour)
    struct Plain;
    impl Hooks for Plain {}
    let zooming = Kit::new(
        FloorSpec {
            size: (720.0, 640.0),
            ball_r: 22.0,
        },
        grid,
        arts(&EIGHT),
        KitOptions::default(),
    )
    .expect("a kit");
    let t3 = Instant::now();
    std::thread::scope(|sc| {
        for k in 0..4 {
            let (zooming, page_surfaces) = (&zooming, &page_surfaces);
            sc.spawn(move || {
                for f in (k..nf).step_by(4) {
                    let t = f as f64 / 30.0;
                    let z = 0.5 + 1.3 * (0.5 - 0.5 * dmath::cos(t / 61.0 * 2.0 * dmath::PI));
                    let view = zooming.ortho_view((360.0, 320.0), z, (0.0, 0.0));
                    let rig = zooming.rig(SIDES, t);
                    let balls = eight_balls(t, (720.0, 640.0), 22.0, 0.0);
                    let d = zooming.draw(&shot(t, view, rig, page_surfaces, &[], &balls, None), &Plain);
                    std::hint::black_box(d.img.data[0]);
                }
            });
        }
    });
    println!(
        "61 s of the page zooming 0.5 to 1.8 on 4 threads: {:.1} s; sprites cached: {}",
        t3.elapsed().as_secs_f64(),
        zooming.sprites_cached()
    );
}
