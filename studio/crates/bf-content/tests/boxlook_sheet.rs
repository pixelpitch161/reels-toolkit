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
//! Ignored: `KIT_OUT=dir cargo test --release -p bf-content --test boxlook_sheet -- --ignored` writes the PNGs
//! (1080 x 1920) there.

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

#[test]
#[ignore = "the look sheet: KIT_OUT=dir writes its PNGs"]
fn the_stage() {
    let names = ["TRUMPET", "TUBA", "FLUTE", "TROMBONE", "VIOLIN"];
    let spec = FloorSpec {
        size: (700.0, 700.0),
        ball_r: 30.0,
    };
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
        let kit = Kit::new(
            spec.clone(),
            Grid::new(120.0),
            arts(&names),
            KitOptions {
                pitch,
                ..KitOptions::default()
            },
        )
        .expect("a kit");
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
