//! The kit's own tests. `KIT_OUT=dir` writes PNGs (1080 x 1920) of the scenes drawn.

use std::sync::Mutex;

use bf_core::grid::Grid;

use super::*;
use crate::config::{H, W};
use crate::scene::{self, R_BALL};
use crate::{np, v3};
use bf_core::dmath;

/// A ring-sized floor (200 x 200 units, a ball 20 units: 6 world units square).
const SMALL: FloorSpec = FloorSpec {
    size: (200.0, 200.0),
    ball_r: 20.0,
};

/// Bar Fight's page (720 x 640, a ball 22 units).
const PAGE: FloorSpec = FloorSpec {
    size: (720.0, 640.0),
    ball_r: 22.0,
};

const SIDES: [[u8; 3]; 2] = [[230, 70, 80], [70, 120, 235]];

fn kit(spec: FloorSpec) -> Kit {
    Kit::new(spec, Grid::new(120.0), vec![art([200, 60, 70])], KitOptions::default()).expect("a kit")
}

/// A cube of side 0.8 about the model's centre, in one colour: a test instrument.
fn cube(rgb: [f64; 3]) -> crate::sprite::Mesh {
    let quad = |n: [f64; 3]| {
        // the face of the cube whose outward normal is n, corners counter-clockwise seen from outside
        let k = n.iter().position(|v| *v != 0.0).expect("an axis");
        let (a, b) = ((k + 1) % 3, (k + 2) % 3);
        let mut p = Vec::new();
        for (u, v) in [(-0.4, -0.4), (0.4, -0.4), (0.4, 0.4), (-0.4, 0.4)] {
            let mut q = [0.0; 3];
            q[k] = 0.4 * n[k];
            q[a] = u;
            q[b] = v * n[k];
            p.push(q);
        }
        crate::sprite::Face {
            p,
            n,
            rgb,
            two: true,
            emit: false,
            gid: 2,
            spec: 0.0,
        }
    };
    let faces = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ]
    .map(quad)
    .to_vec();
    crate::sprite::Mesh { faces }
}

/// A test fighter's ball art: the bare look, a cube instrument, colour `color`.
fn art(color: [u8; 3]) -> BallArt {
    BallArt {
        look: Box::new(crate::look::DefaultLook),
        mesh: cube([230.0, 190.0, 60.0]),
        color,
        dark: color.map(|c| c / 3),
        view: (20.0, 10.0, 0.0),
    }
}

/// The floor's top over its whole rectangle.
fn top(kit: &Kit) -> Surface {
    let (w, d) = kit.floor().size();
    Surface {
        key: 0,
        h: 0.0,
        rect: Some((0.0, 0.0, w, d)),
        step: 5.0,
    }
}

fn shot<'a>(kit: &Kit, view: View, surfaces: &'a [Surface], solids: &'a [Solid], post: PostNow) -> Shot<'a> {
    Shot {
        t: 0.5,
        rig: kit.rig(SIDES, 0.5),
        view,
        surfaces,
        solids,
        people: &[],
        crowd: CrowdNow::default(),
        balls: &[],
        shatters: &[],
        sparks: &[],
        flares: None,
        particles: None,
        bursts: None,
        fringes: &[],
        post,
    }
}

/// The middle view of a kit at zoom 1.
fn middle(kit: &Kit) -> View {
    let (w, d) = kit.floor().size();
    kit.view((w / 2.0, d / 2.0), 1.0, 0.0, (0.0, 0.0))
}

/// Surfaces painted by key: a light checker on key 0, a flat colour on the others.
struct Paint;

impl Hooks for Paint {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        for (j, a) in out.alb.iter_mut().enumerate() {
            *a = match key {
                0 => {
                    let c = ((px.x[j] / 20.0).floor() + (px.y[j] / 20.0).floor()).rem_euclid(2.0);
                    [150.0 + 20.0 * c, 140.0 + 20.0 * c, 170.0 + 20.0 * c]
                }
                1 => [200.0, 40.0, 40.0],
                _ => [40.0, 60.0, 200.0],
            };
        }
    }
}

/// The mean of the 3 x 3 pixels round a screen point, per channel.
fn at(img: &Rgb8, s: (f64, f64)) -> V3 {
    let (x, y) = (s.0.round() as usize, s.1.round() as usize);
    let mut c = [0.0; 3];
    for yy in y - 1..=y + 1 {
        for xx in x - 1..=x + 1 {
            for (ch, v) in img.px(xx, yy).iter().enumerate() {
                c[ch] += f64::from(*v) / 9.0;
            }
        }
    }
    c
}

fn luma(c: V3) -> f64 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

/// Writes `img` three times as large under `KIT_OUT`, if set.
fn out(name: &str, img: &Rgb8) {
    if let Some(dir) = std::env::var_os("KIT_OUT") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("the KIT_OUT folder");
        let big = crate::upscale3(img);
        bf_testdata::write_png_rgb(&dir.join(format!("{name}.png")), big.w, big.h, &big.data);
    }
}

#[test]
fn a_floor_point_goes_to_the_world_and_back() {
    let f = kit(PAGE);
    let floor = f.floor();
    for p in [
        (0.0, 0.0, 0.0),
        (720.0, 640.0, 0.0),
        (123.4, 567.8, 36.0),
        (-50.0, 900.0, -40.0),
    ] {
        let back = floor.from_world(floor.to_world(p.0, p.1, p.2));
        assert!(
            (back.0 - p.0).abs() < 1e-12 && (back.1 - p.1).abs() < 1e-12 && (back.2 - p.2).abs() < 1e-12,
            "{p:?}: {back:?}"
        );
    }
    // centred on the world's origin, x along x, y toward the camera (+z), h up
    assert_eq!(floor.to_world(360.0, 320.0, 0.0), [0.0, 0.0, 0.0]);
    let w = floor.to_world(720.0, 640.0, 10.0);
    assert!(w[0] > 0.0 && w[1] > 0.0 && w[2] > 0.0);
    assert!(floor.contains(0.0, 640.0) && !floor.contains(-0.1, 3.0) && !floor.contains(3.0, 640.1));
    assert!((floor.scale() - R_BALL / 22.0).abs() < 1e-15 && floor.size() == (720.0, 640.0));
}

#[test]
fn a_ball_radius_is_boxings_ball() {
    for spec in [SMALL, PAGE] {
        let f = kit(spec.clone());
        let r = f.floor().to_world(10.0, 10.0, spec.ball_r)[1] - f.floor().to_world(10.0, 10.0, 0.0)[1];
        assert!((r - R_BALL).abs() < 1e-12, "{r}");
    }
}

#[test]
fn a_kit_refuses_a_bad_floor() {
    let bad = |size: (f64, f64), ball_r: f64| {
        Kit::new(
            FloorSpec { size, ball_r },
            Grid::new(120.0),
            vec![art([200, 60, 70])],
            KitOptions::default(),
        )
        .err()
    };
    assert!(matches!(bad((0.0, 10.0), 1.0), Some(KitError::Floor(_))));
    assert!(matches!(bad((10.0, f64::NAN), 1.0), Some(KitError::Floor(_))));
    assert!(matches!(bad((10.0, 10.0), -1.0), Some(KitError::Floor(_))));
    assert!(bad((10.0, 10.0), 1.0).is_none());
}

#[test]
fn a_screen_point_goes_back_to_its_floor_point_on_its_plane() {
    let f = kit(PAGE);
    for (zoom, yaw) in [(1.0, 0.0), (0.5, 0.0), (1.8, 12.0)] {
        let v = f.view((300.0, 350.0), zoom, yaw, (2.0, -1.5));
        for h in [0.0, 36.0, -40.0] {
            for p in [(300.0, 350.0), (250.0, 400.0), (380.0, 300.0)] {
                let s = v.to_screen(p.0, p.1, h);
                let back = v.to_plane(s.0, s.1, h).expect("a point on the plane");
                assert!(
                    (back.0 - p.0).abs() < 1e-9 && (back.1 - p.1).abs() < 1e-9,
                    "{p:?} at {h}: {back:?}"
                );
            }
        }
    }
    // the screen's top row looks 40 degrees below the horizon: no plane over the camera is hit
    let v = f.view((360.0, 320.0), 1.0, 0.0, (0.0, 0.0));
    assert!(v.to_plane(180.0, 0.0, 0.0).is_some());
    assert!(v.to_plane(180.0, 300.0, 1e6).is_none());
    // the same view's other answers
    assert_eq!((v.center(), v.zoom()), ((360.0, 320.0), 1.0));
    let all = v.to_screen_all(&[(1.0, 2.0, 3.0), (300.0, 200.0, 0.0)]);
    assert!((all[1].0 - v.to_screen(300.0, 200.0, 0.0).0).abs() < 1e-9);
    // a ball's radius is about 22 px at zoom 1 (Boxing's `R * f / depth`, 21.5 at the middle), and 1.8 times
    // that (and a little more: the camera is nearer) at 1.8
    let r = |zoom: f64| {
        f.view((360.0, 320.0), zoom, 0.0, (0.0, 0.0))
            .px_per_unit(360.0, 320.0, 22.0)
            * 22.0
    };
    assert!((20.0..24.0).contains(&r(1.0)), "{}", r(1.0));
    assert!((1.8..2.2).contains(&(r(1.8) / r(1.0))), "{} against {}", r(1.8), r(1.0));
}

#[test]
fn a_larger_zoom_draws_a_point_further_from_the_centre() {
    let f = kit(PAGE);
    let off = |zoom: f64| {
        let v = f.view((360.0, 320.0), zoom, 0.0, (0.0, 0.0));
        let s = v.to_screen(420.0, 280.0, 0.0);
        let cam = v.cam().expect("a perspective view");
        dmath::hypot(s.0 - cam.cx, s.1 - cam.cy)
    };
    assert!(
        off(0.5) < off(1.0) && off(1.0) < off(1.8),
        "{} {} {}",
        off(0.5),
        off(1.0),
        off(1.8)
    );
}

#[test]
fn zoom_to_fit_puts_the_points_inside_the_box() {
    let f = kit(PAGE);
    let pts = [
        (0.0, 0.0, 0.0),
        (720.0, 0.0, 0.0),
        (0.0, 640.0, 0.0),
        (720.0, 640.0, 0.0),
    ];
    let fit = (10, 120, 350, 560);
    let center = (360.0, 320.0);
    let z = f.zoom_to_fit(center, &pts, fit);
    let inside = |zoom: f64| {
        let v = f.view(center, zoom, 0.0, (0.0, 0.0));
        pts.iter().all(|&(x, y, h)| {
            let s = v.to_screen(x, y, h);
            f64::from(fit.0) <= s.0 && s.0 <= f64::from(fit.2) && f64::from(fit.1) <= s.1 && s.1 <= f64::from(fit.3)
        })
    };
    assert!(inside(z) && !inside(z * 1.05), "{z}");
}

#[test]
fn the_rig_is_boxings_fitted_to_the_floor() {
    let small = kit(SMALL).rig(SIDES, 0.0);
    assert_eq!(small.spot.pos, crate::scene::SPOT);
    assert_eq!(
        (small.amb, small.sky, small.spill),
        (super::rig::AMB, super::rig::SKY, 0.48)
    );
    assert_eq!(small.points.len(), 2);
    // the side lights: left and right, at post height + 0.35, coloured side / max x 1.1 x the beat
    let (l, r) = (small.points[0], small.points[1]);
    assert!(l.0[0] < 0.0 && r.0[0] > 0.0 && (l.0[1] - 1.77).abs() < 1e-12 && l.2 == 2.6);
    let rk = 1.0 + 0.25 * Grid::new(120.0).beat_pulse(0.0, 0.2, 0.12);
    assert!((l.1[0] - 1.1 * rk).abs() < 1e-12 && (r.1[2] - 1.1 * rk).abs() < 1e-12);
    // a big floor moves the spot and the side lights out
    let big = kit(PAGE).rig(SIDES, 0.0);
    assert!(big.spot.pos[1] > small.spot.pos[1] && big.points[0].0[0] < l.0[0] && big.points[0].2 > 2.6);
    // a point light added in floor units
    let mut rig = small.clone();
    let k = kit(SMALL);
    rig.point(k.floor(), (100.0, 100.0, 20.0), [1.0; 3], 10.0);
    assert_eq!(rig.points[2].0, [0.0, 0.6, 0.0]);
    assert!((rig.points[2].2 - 0.3).abs() < 1e-12);
    let lights = rig.lights(&middle(&k));
    assert_eq!((lights.keys.len(), lights.points.len()), (1, 3));
}

#[test]
fn under_the_spot_the_middle_is_brighter_than_the_corners() {
    let f = kit(SMALL);
    let v = middle(&f);
    let surfaces = [top(&f)];
    let img = f
        .draw(&shot(&f, v.clone(), &surfaces, &[], PostNow::default()), &Paint)
        .img;
    out("lit_surface", &img);
    let mid = luma(at(&img, v.to_screen(100.0, 100.0, 0.0)));
    for c in [(8.0, 8.0), (192.0, 8.0), (8.0, 192.0), (192.0, 192.0)] {
        let s = v.to_screen(c.0, c.1, 0.0);
        assert!(
            s.0 > 2.0 && s.0 < 357.0 && s.1 > 2.0 && s.1 < 637.0,
            "{c:?} is off screen at {s:?}"
        );
        let lc = luma(at(&img, s));
        assert!(mid > lc + 20.0, "middle {mid} against corner {c:?} {lc}");
    }
    // nothing is drawn off the floor: the background
    let bg = at(&img, (2.0, 2.0));
    assert!(luma(bg) < 15.0, "{bg:?}");
}

#[test]
fn a_block_casts_a_shadow_away_from_the_spot_and_its_top_is_lit() {
    let f = kit(SMALL);
    let v = middle(&f);
    let surfaces = [top(&f)];
    let block = [Solid::block(85.0, 85.0, 115.0, 115.0, 0.0, 60.0, [190.0, 170.0, 150.0])];
    let with = f
        .draw(&shot(&f, v.clone(), &surfaces, &block, PostNow::default()), &Paint)
        .img;
    let without = f
        .draw(&shot(&f, v.clone(), &surfaces, &[], PostNow::default()), &Paint)
        .img;
    out("block_shadow", &with);
    // the spot hangs behind the floor: the block's shadow falls toward the camera, just in front of it
    let front = v.to_screen(100.0, 120.0, 0.0);
    let (lw, lo) = (luma(at(&with, front)), luma(at(&without, front)));
    assert!(lw + 20.0 < lo, "in front of the block: {lw} with it, {lo} without");
    // beside it, out of its shadow, the floor is as it was
    let side = v.to_screen(150.0, 120.0, 0.0);
    assert!((luma(at(&with, side)) - luma(at(&without, side))).abs() < 4.0);
    // the lit top is brighter than the front, which looks away from the spot
    let top_c = luma(at(&with, v.to_screen(100.0, 100.0, 60.0)));
    let front_c = luma(at(&with, v.to_screen(100.0, 115.0, 30.0)));
    assert!(top_c > front_c + 20.0, "top {top_c}, front {front_c}");
}

#[test]
fn a_glowing_panel_is_brighter_than_the_same_panel_unlit() {
    let f = kit(SMALL);
    let v = middle(&f);
    let surfaces = [top(&f)];
    let panel = Solid::panel(60.0, 90.0, 140.0, 90.0, 0.0, 40.0, [60.0, 50.0, 80.0]);
    let lit = [panel.clone().glowing([120.0, 200.0, 255.0])];
    let plain = [panel];
    let a = f
        .draw(&shot(&f, v.clone(), &surfaces, &lit, PostNow::default()), &Paint)
        .img;
    let b = f
        .draw(&shot(&f, v.clone(), &surfaces, &plain, PostNow::default()), &Paint)
        .img;
    out("glowing_panel", &a);
    let s = v.to_screen(100.0, 90.0, 20.0);
    let (la, lb) = (luma(at(&a, s)), luma(at(&b, s)));
    assert!(la > lb + 60.0, "glowing {la}, unlit {lb}");
}

#[test]
fn of_two_surfaces_the_nearer_wins_a_pixel_both_cover() {
    let f = kit(SMALL);
    let v = middle(&f);
    let upper = Surface {
        key: 1,
        h: 0.0,
        rect: Some((0.0, 0.0, 200.0, 200.0)),
        step: 5.0,
    };
    let lower = Surface {
        key: 2,
        h: -30.0,
        rect: None,
        step: 6.0,
    };
    for surfaces in [[upper.clone(), lower.clone()], [lower.clone(), upper.clone()]] {
        let img = f
            .draw(&shot(&f, v.clone(), &surfaces, &[], PostNow::default()), &Paint)
            .img;
        // on the floor: the upper (red); off it, where only the lower ground is: blue
        let on = at(&img, v.to_screen(100.0, 100.0, 0.0));
        let off = at(&img, v.to_screen(-30.0, 100.0, -30.0));
        assert!(on[0] > on[2] + 40.0, "{on:?}");
        assert!(off[2] > off[0] + 15.0, "{off:?}");
    }
}

/// Paints as [`Paint`] and keeps the frame before the post chain (colour and depth).
struct Grab(Mutex<Option<(Img<f32>, Img<f32>)>>);

impl Hooks for Grab {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
    }
    fn over_world(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, _view: &View, _drawn: &[DrawnBall]) {
        *self.0.lock().expect("the grab") = Some((arr.clone(), depth.clone()));
    }
}

/// The frame before the post chain, and the finished picture.
fn grab(kit: &Kit, shot: &Shot<'_>) -> (Img<f32>, Img<f32>, Rgb8) {
    let g = Grab(Mutex::new(None));
    let img = kit.draw(shot, &g).img;
    let (arr, depth) = g.0.into_inner().expect("the grab").expect("over_world was called");
    (arr, depth, img)
}

/// The pixels whose ray meets the plane of height `h` inside the floor rectangle `rect` (x0, y0, x1, y1).
fn on_plane(v: &View, h: f64, rect: (f64, f64, f64, f64)) -> Vec<usize> {
    let mut out = Vec::new();
    for y in 0..crate::config::H {
        for x in 0..crate::config::W {
            if let Some((fx, fy)) = v.to_plane(x as f64, y as f64, h)
                && rect.0 <= fx
                && fx <= rect.2
                && rect.1 <= fy
                && fy <= rect.3
            {
                out.push(y * crate::config::W + x);
            }
        }
    }
    out
}

/// Whether pixel `i` holds the same colour and depth in both frames.
fn same_px(a: &(Img<f32>, Img<f32>, Rgb8), b: &(Img<f32>, Img<f32>, Rgb8), i: usize) -> bool {
    a.0.data[i * 3..i * 3 + 3] == b.0.data[i * 3..i * 3 + 3] && a.1.data[i] == b.1.data[i]
}

#[test]
fn a_block_behind_a_higher_floors_edge_is_hidden_where_the_floor_covers_it() {
    let f = kit(PAGE);
    let v = f.view((360.0, 60.0), 1.0, 0.0, (0.0, 0.0));
    let surfaces = [
        top(&f),
        Surface {
            key: 2,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ];
    // on the lower ground, 20 to 40 units behind the floor's back edge, its top a little under the floor's level
    let block = [Solid::block(
        300.0,
        -40.0,
        420.0,
        -20.0,
        -40.0,
        -2.0,
        [220.0, 200.0, 120.0],
    )];
    let with = grab(&f, &shot(&f, v.clone(), &surfaces, &block, PostNow::default()));
    let without = grab(&f, &shot(&f, v.clone(), &surfaces, &[], PostNow::default()));
    out("block_behind_edge", &with.2);
    let floor = on_plane(&v, 0.0, (0.0, 0.0, 720.0, 640.0));
    // the block's front face reaches under the floor on screen: its foot is seen through the floor's back edge
    let foot = v.to_screen(360.0, -20.0, -40.0);
    let fi = foot.1.round() as usize * crate::config::W + foot.0.round() as usize;
    assert!(
        floor.contains(&fi),
        "the block's foot {foot:?} is behind the floor on screen"
    );
    // where the floor is, nothing of the block shows; above the edge, its top part does
    let covered: Vec<usize> = floor
        .iter()
        .copied()
        .filter(|&i| !same_px(&with, &without, i))
        .collect();
    assert!(covered.is_empty(), "{} floor pixels painted over", covered.len());
    let shows = v.to_screen(360.0, -20.0, -4.0);
    let si = shows.1.round() as usize * crate::config::W + shows.0.round() as usize;
    assert!(
        !floor.contains(&si) && !same_px(&with, &without, si),
        "the block's top part shows at {shows:?}"
    );
}

#[test]
fn a_block_level_with_a_surface_leaves_the_surfaces_pixels() {
    let f = kit(SMALL);
    let v = middle(&f);
    // a raised stage: its surface (key 1, the hook's red) over a block body whose top face is level with it
    let rect = (60.0, 60.0, 140.0, 140.0);
    let surfaces = [
        top(&f),
        Surface {
            key: 1,
            h: 40.0,
            rect: Some(rect),
            step: 5.0,
        },
    ];
    let body = [Solid::block(60.0, 60.0, 140.0, 140.0, 0.0, 40.0, [120.0, 120.0, 120.0])];
    let with = grab(&f, &shot(&f, v.clone(), &surfaces, &body, PostNow::default()));
    let without = grab(&f, &shot(&f, v.clone(), &surfaces, &[], PostNow::default()));
    let stage = on_plane(&v, 40.0, rect);
    assert!(stage.len() > 1000, "the stage is on screen: {}", stage.len());
    let painted = stage.iter().filter(|&&i| !same_px(&with, &without, i)).count();
    assert_eq!(painted, 0, "stage pixels painted over by the body's top");
    let c = v.to_screen(100.0, 100.0, 40.0);
    let i = (c.1.round() as usize * crate::config::W + c.0.round() as usize) * 3;
    let red = &with.0.data[i..i + 3];
    assert!(red[0] > red[2] + 40.0, "the hook's colour shows: {red:?}");
    // the body's front shows below the stage's front edge
    let front = v.to_screen(100.0, 140.0, 20.0);
    let fi = front.1.round() as usize * crate::config::W + front.0.round() as usize;
    assert!(!same_px(&with, &without, fi), "the body's front face is drawn");
}

/// A backdrop of `sky_wall` with a gradient from red low down to blue high up.
struct Sky {
    stops: Vec<(f64, V3)>,
}

impl Hooks for Sky {
    fn backdrop(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View) {
        fx::sky_wall(arr, depth, view, -400.0, &self.stops);
    }
}

#[test]
fn sky_wall_is_the_gradients_colours_top_over_bottom() {
    let f = kit(SMALL);
    let v = middle(&f);
    let (mut arr, mut depth) = (Frame::new([0.0; 3]).array(), Frame::new([0.0; 3]).depth());
    // every pixel of this view meets the wall far below the floor: heights from -6000 to -500 or so
    let stops = vec![(-6000.0, [200.0, 40.0, 30.0]), (-500.0, [40.0, 60.0, 220.0])];
    fx::sky_wall(&mut arr, &mut depth, &v, -400.0, &stops);
    let px = |x: usize, y: usize| -> V3 { std::array::from_fn(|c| f64::from(arr.data[(y * 360 + x) * 3 + c])) };
    let (topc, bottom) = (px(180, 2), px(180, 636));
    assert!(
        topc[2] > bottom[2] + 30.0 && bottom[0] > topc[0] + 30.0,
        "top {topc:?}, bottom {bottom:?}"
    );
    // each colour is the gradient's, dithered in steps of 6
    assert!(arr.data.iter().all(|&c| c % 6.0 == 0.0 && (0.0..=226.0).contains(&c)));
    assert!(depth.data.iter().all(|&d| d == crate::raster::SKY_DEPTH as f32));
    // one stop: every pixel its colour
    fx::sky_wall(&mut arr, &mut depth, &v, -400.0, &[(0.0, [60.0, 60.0, 60.0])]);
    assert!(arr.data.iter().all(|&c| c == 60.0));
    // drawn as a backdrop under a floor: the floor in front, the wall round it
    let sky = Sky {
        stops: vec![
            (-3000.0, [255.0, 150.0, 60.0]),
            (-1500.0, [200.0, 70.0, 110.0]),
            (-400.0, [40.0, 30.0, 90.0]),
        ],
    };
    let surfaces = [top(&f)];
    let img = f
        .draw(&shot(&f, v.clone(), &surfaces, &[], PostNow::default()), &sky)
        .img;
    out("sky_wall", &img);
    assert!(luma(at(&img, (180.0, 30.0))) > 15.0);
}

/// Records whether every float of the frame before the post chain is finite.
struct Finite(Mutex<Option<bool>>);

impl Hooks for Finite {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
    }
    fn over_world(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, _view: &View, _drawn: &[DrawnBall]) {
        let ok = arr.data.iter().chain(&depth.data).all(|v| v.is_finite());
        *self.0.lock().expect("the record") = Some(ok);
    }
}

#[test]
fn the_same_shot_draws_the_same_bytes_on_any_thread() {
    let f = kit(PAGE);
    let surfaces = [
        top(&f),
        Surface {
            key: 2,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ];
    let solids = [
        Solid::block(300.0, 250.0, 380.0, 330.0, 0.0, 60.0, [180.0, 160.0, 140.0]),
        Solid::panel(200.0, 120.0, 500.0, 120.0, 0.0, 90.0, [40.0, 40.0, 60.0]).glowing([90.0, 160.0, 255.0]),
    ];
    let views: Vec<View> = (0..6)
        .map(|i| f.view((300.0 + 20.0 * i as f64, 320.0), 0.5 + 0.25 * i as f64, 0.0, (0.0, 0.0)))
        .collect();
    let post = |i: usize| PostNow {
        lens: i.is_multiple_of(2).then_some(((360.0, 320.0, 0.0), 0.17)),
        ..PostNow::default()
    };
    let hooks = Finite(Mutex::new(None));
    let once: Vec<Vec<u8>> = views
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let img = f.draw(&shot(&f, v.clone(), &surfaces, &solids, post(i)), &hooks).img;
            assert_eq!(
                *hooks.0.lock().expect("the record"),
                Some(true),
                "view {i}: a float that is not finite"
            );
            img.data
        })
        .collect();
    let again = f
        .draw(&shot(&f, views[3].clone(), &surfaces, &solids, post(3)), &Paint)
        .img
        .data;
    assert!(again == once[3]);
    // on 4 threads, in reverse order
    let mut threaded: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4)
            .map(|w| {
                let (f, views, surfaces, solids) = (&f, &views, &surfaces, &solids);
                s.spawn(move || {
                    (0..views.len())
                        .rev()
                        .filter(|i| i % 4 == w)
                        .map(|i| {
                            (
                                i,
                                f.draw(&shot(f, views[i].clone(), surfaces, solids, post(i)), &Paint)
                                    .img
                                    .data,
                            )
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a thread")).collect()
    });
    threaded.sort_by_key(|(i, _)| *i);
    assert_eq!(threaded.len(), once.len());
    for (i, data) in threaded {
        assert!(data == once[i], "view {i} differs on another thread");
    }
}

// ---------------------------------------------------------------- views and glass balls (task 2a)

/// A shot with balls and no post-chain lens.
fn with_balls<'a>(kit: &Kit, view: View, surfaces: &'a [Surface], solids: &'a [Solid], balls: &'a [Ball]) -> Shot<'a> {
    Shot {
        balls,
        ..shot(kit, view, surfaces, solids, PostNow::default())
    }
}

/// A kit of eight test arts in eight colours.
fn kit8(spec: FloorSpec, opts: KitOptions) -> Kit {
    let arts = (0..8u8)
        .map(|i| art([40 + 25 * i, 220 - 20 * i, 90 + 15 * (i % 3)]))
        .collect();
    Kit::new(spec, Grid::new(120.0), arts, opts).expect("a kit")
}

#[test]
fn an_ortho_view_maps_exactly_and_to_plane_inverts_it() {
    let f = kit(PAGE);
    for (c, z, shake) in [
        ((360.0, 320.0), 0.5, (0.0, 0.0)),
        ((200.0, 450.0), 1.0, (2.5, -1.25)),
        ((500.0, 100.0), 1.8, (-3.0, 4.0)),
    ] {
        let v = f.ortho_view(c, z, shake);
        assert!(v.is_ortho() && v.cam().is_none() && v.zoom() == z && v.center() == c);
        for (x, y, h) in [
            (0.0, 0.0, 0.0),
            (720.0, 640.0, 36.0),
            (123.4, 567.8, -40.0),
            (-50.0, 900.0, 300.0),
        ] {
            let s = v.to_screen(x, y, h);
            let want = ((x - c.0) * z + 180.0 + shake.0, (y - c.1) * z + 288.0 + shake.1);
            assert!(
                (s.0 - want.0).abs() < 1e-12 && (s.1 - want.1).abs() < 1e-12,
                "{s:?} {want:?}"
            );
            let back = v.to_plane(s.0, s.1, h).expect("an ortho ray always hits");
            assert!((back.0 - x).abs() < 1e-9 && (back.1 - y).abs() < 1e-9, "{back:?}");
            assert_eq!(v.px_per_unit(x, y, h), z);
            // depth: the camera's height minus the point's
            assert!((v.depth(x, y, 0.0) - v.depth(x, y, h) - h * f.floor().scale()).abs() < 1e-9);
            // the ray goes straight down from over the point
            let (o, d) = v.ray(s.0, s.1);
            assert!(d == [0.0, -1.0, 0.0] || (d[1] + 1.0).abs() < 1e-15, "{d:?}");
            let w = f.floor().to_world(x, y, h);
            assert!((o[0] - w[0]).abs() < 1e-9 && (o[2] - w[2]).abs() < 1e-9, "{o:?} {w:?}");
        }
        assert_eq!(v.to_screen_all(&[(10.0, 20.0, 0.0)])[0], v.to_screen(10.0, 20.0, 0.0));
    }
}

#[test]
fn a_view_at_pitch_90_is_finite_and_keeps_x_right_and_y_down() {
    let opts = KitOptions {
        pitch: 90.0,
        ..KitOptions::default()
    };
    let f = Kit::new(PAGE, Grid::new(120.0), vec![art([200, 60, 70])], opts).expect("a kit");
    let v = f.view((360.0, 320.0), 1.0, 0.0, (0.0, 0.0));
    let cam = v.cam().expect("a perspective view");
    assert!(cam.m.iter().flatten().chain(&cam.pos).all(|c| c.is_finite()));
    let c = v.to_screen(360.0, 320.0, 0.0);
    let (r, d) = (v.to_screen(400.0, 320.0, 0.0), v.to_screen(360.0, 360.0, 0.0));
    assert!(r.0 > c.0 + 10.0 && (r.1 - c.1).abs() < 1e-9, "{c:?} {r:?}");
    assert!(d.1 > c.1 + 10.0 && (d.0 - c.0).abs() < 1e-9, "{c:?} {d:?}");
    // the floor's middle is under the optical centre, and the pixels' rays come back to their points
    assert!((c.0 - 180.0).abs() < 1e-9 && (c.1 - 288.0).abs() < 1e-6, "{c:?}");
    let back = v.to_plane(r.0, r.1, 0.0).expect("a hit");
    assert!((back.0 - 400.0).abs() < 1e-9 && (back.1 - 320.0).abs() < 1e-9);
    // a whole frame draws, every byte from finite floats
    let surfaces = [top(&f)];
    let hooks = Finite(Mutex::new(None));
    let _ = f.draw(&shot(&f, v, &surfaces, &[], PostNow::default()), &hooks);
    assert_eq!(*hooks.0.lock().expect("the record"), Some(true));
}

/// The bounding box of the pixels that differ between two frames before the post chain: (x0, y0, x1, y1).
fn changed_box(a: &Img<f32>, b: &Img<f32>) -> Option<(usize, usize, usize, usize)> {
    let mut bx: Option<(usize, usize, usize, usize)> = None;
    for y in 0..a.h {
        for x in 0..a.w {
            if a.px(x, y) != b.px(x, y) {
                bx = Some(match bx {
                    None => (x, y, x, y),
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                });
            }
        }
    }
    bx
}

#[test]
fn a_ball_is_drawn_at_its_point_and_size_in_both_kinds_of_view() {
    let f = kit(PAGE);
    let at = (330.0, 300.0, 22.0);
    for v in [
        f.view((360.0, 320.0), 1.0, 0.0, (0.0, 0.0)),
        f.view((360.0, 320.0), 1.8, 0.0, (1.0, 2.0)),
        f.ortho_view((360.0, 320.0), 1.0, (0.0, 0.0)),
        f.ortho_view((360.0, 320.0), 0.5, (0.0, 0.0)),
    ] {
        let balls = [Ball::new(0, at)];
        let g = Grab(Mutex::new(None));
        let drawn = f.draw(&with_balls(&f, v.clone(), &[], &[], &balls), &g);
        let with = g.0.into_inner().expect("the grab").expect("grabbed").0;
        let without = grab(&f, &with_balls(&f, v.clone(), &[], &[], &[])).0;
        let s = v.to_screen(at.0, at.1, at.2);
        let rp = R_BALL / f.floor().scale() * v.px_per_unit(at.0, at.1, at.2);
        assert_eq!(drawn.balls.len(), 1);
        let d = &drawn.balls[0];
        assert!(
            d.k == 0 && (d.s.0 - s.0).abs() < 1e-9 && (d.s.1 - s.1).abs() < 1e-9,
            "{:?} {s:?}",
            d.s
        );
        assert!((d.rp - rp).abs() < 0.5, "{} {rp}", d.rp);
        // on the frame: the disc and its dark edge (out to rp + 1.3) about the centre
        let (x0, y0, x1, y1) = changed_box(&with, &without).expect("the ball drew");
        let (mx, my) = ((x0 + x1 + 1) as f64 / 2.0, (y0 + y1 + 1) as f64 / 2.0);
        let half = (x1 + 1 - x0) as f64 / 2.0;
        assert!((mx - s.0).abs() <= 1.0 && (my - s.1).abs() <= 1.0, "{mx} {my} {s:?}");
        assert!((half - (rp + 1.3)).abs() <= 1.0, "{half} {rp}");
    }
}

#[test]
fn a_ball_looks_the_same_under_boxings_view_and_an_ortho_view() {
    let f = kit(PAGE);
    let at = (330.0, 300.0, 22.0);
    let ball = [Ball {
        yaw: Some(12.0),
        ..Ball::new(0, at)
    }];
    let vp = f.view((360.0, 320.0), 1.0, 0.0, (0.0, 0.0));
    let s = vp.to_screen(at.0, at.1, at.2);
    let z = vp.px_per_unit(at.0, at.1, at.2);
    // the ortho view at the same scale, the ball at the same screen point
    let vo = f.ortho_view((at.0 - (s.0 - 180.0) / z, at.1 - (s.1 - 288.0) / z), z, (0.0, 0.0));
    let so = vo.to_screen(at.0, at.1, at.2);
    assert!((so.0 - s.0).abs() < 1e-9 && (so.1 - s.1).abs() < 1e-9);
    let a = grab(&f, &with_balls(&f, vp, &[], &[], &ball)).0;
    let b = grab(&f, &with_balls(&f, vo, &[], &[], &ball)).0;
    let rp = R_BALL / f.floor().scale() * z;
    let mut n = 0;
    for y in 0..a.h {
        for x in 0..a.w {
            if dmath::hypot(x as f64 + 0.5 - s.0, y as f64 + 0.5 - s.1) <= rp + 1.0 {
                assert_eq!(a.px(x, y), b.px(x, y), "({x}, {y})");
                n += 1;
            }
        }
    }
    assert!(n > 1000, "{n}");
}

/// Boxing's example episode (FLUTE v TROMBONE) with the default look for both fighters, as `ring`'s own tests
/// build it.
fn boxing_picture() -> &'static crate::ring::Picture {
    use bf_core::fightfile::FightFile;
    use bf_core::recording::Recording;
    use bf_core::roster::parse_roster;
    use bf_core::show::Show;
    use bf_testdata::{reference, repo_root};
    static PICTURE: std::sync::OnceLock<crate::ring::Picture> = std::sync::OnceLock::new();
    PICTURE.get_or_init(|| {
        let read =
            |p: std::path::PathBuf| std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let rec = Recording::read(&reference("fights/flute_vs_trombone/ep392.bfrec")).expect("the recording reads");
        let ff = FightFile::parse(&read(repo_root().join("studio/fights/flute_vs_trombone.toml"))).expect("the fight");
        let show = Show::new(&rec, &ff).expect("the episode has a K.O.");
        let roster =
            parse_roster(&read(repo_root().join("studio/crates/bf-content/data/roster.json"))).expect("roster");
        let cfg: Vec<_> = show
            .names
            .iter()
            .map(|n| roster.iter().find(|f| &f.name == n).expect("in the roster").clone())
            .collect();
        let mesh = |pp: &str| {
            let text = read(repo_root().join(format!("studio/crates/bf-content/data/models/{pp}.json")));
            crate::sprite::Mesh::from_json(&text).expect("the model")
        };
        let meshes = [mesh(&cfg[0].pp), mesh(&cfg[1].pp)];
        let looks: [Box<dyn crate::look::Look>; 2] =
            [Box::new(crate::look::DefaultLook), Box::new(crate::look::DefaultLook)];
        crate::ring::Picture::new(std::sync::Arc::new(rec), &ff, show, [&cfg[0], &cfg[1]], meshes, looks)
            .expect("the picture builds")
    })
}

#[test]
fn a_kit_ball_is_boxings_ball_at_the_same_centre_and_radius() {
    use crate::ring::ball::{BoxingGlass, GlassBall, paint};
    let pic = boxing_picture();
    let p = pic.ctx();
    let mut n = 0;
    for k in 0..2 {
        // the fighter's own art in a kit: its model, its colour, its roster view, the default look
        let art = BallArt {
            look: Box::new(crate::look::DefaultLook),
            mesh: p.meshes[k].clone(),
            color: p.col[k].map(|c| c as u8),
            dark: [0, 0, 0],
            view: p.view[k],
        };
        assert_eq!(art.color.map(f64::from), p.col[k]);
        let f = Kit::new(PAGE, Grid::new(120.0), vec![art], KitOptions::default()).expect("a kit");
        for t in [2.0, 6.5, 11.0, 17.5, 24.0] {
            let mut st = p.fighter(k, t);
            if !st.vis {
                continue;
            }
            // a ball at rest in its pose: no sink, no squash, a Python-float glow
            (st.sink, st.sx, st.sy, st.glow_np, st.air_bias) = (0.0, None, None, false, 0.0);
            // `draw_ball`'s head
            let cam = p.camera(t);
            let pw = scene::to_world(st.p[0], st.p[1], R_BALL + st.lift);
            let pc = cam.to_cam(&[pw])[0];
            let s = cam.proj(&[pc])[0];
            let rp = R_BALL * cam.f / pc[2] * st.scale;
            if !(16.0..37.0).contains(&rp) {
                continue;
            }
            let gb = GlassBall {
                s,
                rp,
                ri: crate::ui::round_i32(rp),
                squash: None,
                pc_z: pc[2],
                col: p.col[k],
                glass: p.looks[k].glass(),
                roll: p.view[k].2,
                glow: st.glow,
                glow_np: false,
                sink: 0.0,
                air_bias: 0.0,
            };
            // Boxing's paint with Boxing's hooks (its looks and its own sprite cache)
            let mut boxing = Frame::new(f.options().bg);
            let (mut arr, mut dep) = (boxing.array(), boxing.depth());
            let squash = gb.squash;
            paint(
                &mut arr,
                &mut dep,
                &gb,
                &mut BoxingGlass {
                    p,
                    k,
                    st: &st,
                    t,
                    squash,
                },
            );
            boxing.set_array(&arr, Some(&dep));
            // the kit's, at the same centre, radius, depth and yaw
            let (yc, sw, _) = p.view[k];
            let yaw = yc + sw * bf_core::dmath::sin(1.25 * st.p[0] + 0.45 * st.p[1]);
            let mut kit = Frame::new(f.options().bg);
            f.paint_glass(&mut kit, 0, &gb, yaw, R_BALL * st.scale);
            assert!(boxing.pil.data == kit.pil.data, "fighter {k} at {t}: the pixels differ");
            assert!(boxing.dep.data == kit.dep.data, "fighter {k} at {t}: the depths differ");
            assert!(boxing.pil.data != Frame::new(f.options().bg).pil.data);
            n += 1;
        }
    }
    assert!(n >= 4, "{n} balls compared");
}

#[test]
fn a_balls_rim_is_its_colour() {
    let f = kit(PAGE);
    let v = middle(&f);
    let at = (360.0, 320.0, 22.0);
    let ball = [Ball::new(0, at)];
    let a = grab(&f, &with_balls(&f, v.clone(), &[], &[], &ball)).0;
    let s = v.to_screen(at.0, at.1, at.2);
    let rp = R_BALL / f.floor().scale() * v.px_per_unit(at.0, at.1, at.2);
    let col = [200.0f64, 60.0, 70.0];
    let mut n = 0;
    for y in 0..a.h {
        for x in 0..a.w {
            let (dx, dy) = ((x as f64 + 0.5 - s.0) / rp, (y as f64 + 0.5 - s.1) / rp);
            let d2 = dx * dx + dy * dy;
            // the rim: inside the disc and outside (1 - 2 / rp)^2, a little off both edges
            let rim_in = (1.0 - 2.0 / rp) * (1.0 - 2.0 / rp);
            if d2 <= 0.995 && d2 > rim_in + 0.005 {
                let got = a.px(x, y);
                for c in 0..3 {
                    assert_eq!(got[c], (col[c] * 0.9) as u8 as f32, "({x}, {y})");
                }
                n += 1;
            }
        }
    }
    assert!(n > 50, "{n}");
}

#[test]
fn eight_balls_draw_in_depth_order() {
    let f = kit8(PAGE, KitOptions::default());
    let v = middle(&f);
    // a row going back from the camera, each overlapping the one behind it
    let balls: Vec<Ball> = (0..8)
        .map(|i| Ball::new(i, (250.0 + 20.0 * i as f64, 460.0 - 30.0 * i as f64, 22.0)))
        .collect();
    let mut shuffled = balls.clone();
    shuffled.reverse();
    shuffled.swap(1, 5);
    let g = Grab(Mutex::new(None));
    let drawn = f.draw(&with_balls(&f, v.clone(), &[], &[], &balls), &g);
    let a = g.0.into_inner().expect("the grab").expect("grabbed").0;
    let other = f.draw(&with_balls(&f, v.clone(), &[], &[], &shuffled), &Paint);
    assert!(
        drawn.img.data == other.img.data,
        "the order the balls are given in changes nothing"
    );
    // far to near: the last listed is the furthest
    let ks: Vec<usize> = drawn.balls.iter().map(|d| d.k).collect();
    assert_eq!(ks, vec![7, 6, 5, 4, 3, 2, 1, 0]);
    // where ball i overlaps ball i + 1 (behind it), the rim of ball i shows on its far side
    for i in 0..7 {
        let (x, y, h) = balls[i].at;
        let s = v.to_screen(x, y, h);
        let rp = drawn.balls[7 - i].rp;
        // a rim pixel toward the ball behind (up and to the right)
        let dir = {
            let (x2, y2, h2) = balls[i + 1].at;
            let s2 = v.to_screen(x2, y2, h2);
            let (dx, dy) = (s2.0 - s.0, s2.1 - s.1);
            let l = dmath::hypot(dx, dy);
            (dx / l, dy / l)
        };
        let p = (s.0 + dir.0 * (rp - 1.0), s.1 + dir.1 * (rp - 1.0));
        let got = a.px(p.0.floor() as usize, p.1.floor() as usize);
        let col = f.balls[i].color.map(|c| (f64::from(c) * 0.9) as u8 as f32);
        assert_eq!(got, &col[..], "ball {i} at {p:?}");
    }
    out("eight_balls", &drawn.img);
}

#[test]
fn a_ball_behind_a_block_is_hidden_where_the_block_covers_it() {
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = [top(&f)];
    // a wall across the floor, 60 units high; one ball just behind it, one in front
    let wall = [Solid::block(
        200.0,
        290.0,
        520.0,
        300.0,
        0.0,
        60.0,
        [90.0, 110.0, 150.0],
    )];
    let empty = grab(&f, &with_balls(&f, v.clone(), &surfaces, &[], &[]));
    let wall_only = grab(&f, &with_balls(&f, v.clone(), &surfaces, &wall, &[]));
    // the wall's pixels: where it changed the depth (its shadow changes only colours)
    let is_wall = |i: usize| wall_only.1.data[i] != empty.1.data[i];
    let disc = |i: usize, at: (f64, f64, f64)| {
        let s = v.to_screen(at.0, at.1, at.2);
        let rp = R_BALL / f.floor().scale() * v.px_per_unit(at.0, at.1, at.2);
        let (x, y) = ((i % crate::config::W) as f64 + 0.5, (i / crate::config::W) as f64 + 0.5);
        dmath::hypot(x - s.0, y - s.1) < rp - 1.0
    };
    let n = crate::config::W * crate::config::H;
    for (at, hidden) in [((360.0, 266.0, 22.0), true), ((360.0, 325.0, 40.0), false)] {
        let balls = [Ball::new(0, at)];
        let b = grab(&f, &with_balls(&f, v.clone(), &surfaces, &wall, &balls));
        let over_wall: Vec<usize> = (0..n).filter(|&i| disc(i, at) && is_wall(i)).collect();
        let clear: Vec<usize> = (0..n).filter(|&i| disc(i, at) && !is_wall(i)).collect();
        assert!(
            over_wall.len() > 100,
            "{at:?}: {} pixels over the wall",
            over_wall.len()
        );
        // where nothing stands in front, the ball shows
        assert!(clear.len() > 100 && clear.iter().all(|&i| !same_px(&b, &wall_only, i)));
        // where the wall stands in front, the wall stays; where the ball is in front, the ball covers it
        let kept = over_wall.iter().filter(|&&i| same_px(&b, &wall_only, i)).count();
        if hidden {
            assert_eq!(kept, over_wall.len(), "the wall is painted over");
            out("ball_behind_block", &b.2);
        } else {
            assert_eq!(kept, 0, "the ball in front is hidden");
        }
    }
}

#[test]
fn a_ball_below_the_floor_behind_its_front_face_is_hidden() {
    let f = kit(PAGE);
    let v = f.view((360.0, 640.0), 1.0, 0.0, (0.0, 0.0));
    // the page raised 40 over a lower ground: its top, and its body's front face
    let surfaces = [
        top(&f),
        Surface {
            key: 2,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ];
    let body = [Solid::block(0.0, 0.0, 720.0, 640.0, -40.0, 0.0, [120.0, 90.0, 70.0])];
    // a ball under the floor's level (its top 8 units under it) just behind the front edge (no shadows: they fall
    // on the lower ground, in front of the edge)
    let ball = [Ball {
        shadow: false,
        contact: false,
        ..Ball::new(0, (360.0, 610.0, -30.0))
    }];
    let with = grab(&f, &with_balls(&f, v.clone(), &surfaces, &body, &ball));
    let without = grab(&f, &with_balls(&f, v.clone(), &surfaces, &body, &[]));
    assert!(
        with.0.data == without.0.data && with.1.data == without.1.data,
        "a ball under the floor shows"
    );
    // the same ball in front of the edge shows
    let ball = [Ball::new(0, (360.0, 700.0, -30.0))];
    let front = grab(&f, &with_balls(&f, v.clone(), &surfaces, &body, &ball));
    assert!(front.0.data != without.0.data);
}

#[test]
fn a_small_balls_instrument_is_drawn_at_sprite_min_and_supersampled() {
    let f = kit(PAGE);
    // 6 px: an ortho view at 6 / 22 px per unit
    let z = 6.0 / 22.0;
    let v = f.ortho_view((360.0, 320.0), z, (0.0, 0.0));
    let ball = [Ball {
        yaw: Some(0.0),
        ..Ball::new(0, (360.0, 320.0, 22.0))
    }];
    let drawn = f.draw(&with_balls(&f, v.clone(), &[], &[], &ball), &Paint);
    assert!((drawn.balls[0].rp - 6.0).abs() < 1e-9);
    // one sprite, at twice sprite_min (6 * 0.8 rounds to 5, held to 6, drawn at 2x)
    assert_eq!(f.sprites.len(), 1);
    let key = crate::sprite::SpriteKey::new(0, 12, 0, 0.0);
    assert_eq!(f.sprite_key(0, 6.0, 0.0, 0.0, 2), key);
    let _ = f
        .sprites
        .get_or_draw(key, || panic!("the sprite was drawn under another key"));
    // supersampled: box-filtered values that the 1x ball never makes (its pixels are rim, glass or ink)
    let a = grab(&f, &with_balls(&f, v.clone(), &[], &[], &ball)).0;
    let plain = Kit::new(
        PAGE,
        Grid::new(120.0),
        vec![art([200, 60, 70])],
        KitOptions {
            supersample_below: 0.0,
            ..KitOptions::default()
        },
    )
    .expect("a kit");
    let b = grab(&plain, &with_balls(&plain, v.clone(), &[], &[], &ball)).0;
    assert!(a.data != b.data);
    assert_eq!(plain.sprites.len(), 1);
    let _ = plain
        .sprites
        .get_or_draw(crate::sprite::SpriteKey::new(0, 6, 0, 0.0), || panic!("not at 6"));
    // the rim's colour is in the 1x ball and blended in the 2x one
    let s = v.to_screen(360.0, 320.0, 22.0);
    let rim = (s.0 + 5.5) as usize;
    assert_eq!(b.px(rim, s.1 as usize), &[180.0, 54.0, 63.0][..]);
    out("small_ball", &f.draw(&with_balls(&f, v, &[], &[], &ball), &Paint).img);
}

#[test]
fn a_kit_refuses_too_many_arts_none_and_an_empty_mesh() {
    let make = |arts: Vec<BallArt>| Kit::new(PAGE, Grid::new(120.0), arts, KitOptions::default()).err();
    assert_eq!(make(Vec::new()), Some(KitError::Balls(0)));
    let many = |n: usize| (0..n).map(|_| art([1, 2, 3])).collect();
    assert_eq!(make(many(MAX_BALLS + 1)), Some(KitError::Balls(MAX_BALLS + 1)));
    assert!(make(many(MAX_BALLS)).is_none());
    let mut empty = art([1, 2, 3]);
    empty.mesh.faces.clear();
    assert_eq!(make(vec![art([1, 2, 3]), empty]), Some(KitError::Mesh(1)));
}

#[test]
fn the_sprite_cache_holds_one_sprite_per_key_on_any_thread() {
    let f = kit8(PAGE, KitOptions::default());
    let views: Vec<View> = (0..8)
        .map(|i| f.view((360.0, 320.0), 0.6 + 0.15 * i as f64, 0.0, (0.0, 0.0)))
        .collect();
    let balls: Vec<Ball> = (0..8)
        .map(|i| Ball::new(i, (200.0 + 40.0 * i as f64, 320.0, 22.0)))
        .collect();
    let draw_all = |kit: &Kit, order: &[usize]| -> Vec<(usize, Vec<u8>)> {
        order
            .iter()
            .map(|&i| {
                (
                    i,
                    kit.draw(&with_balls(kit, views[i].clone(), &[], &[], &balls), &Paint)
                        .img
                        .data,
                )
            })
            .collect()
    };
    let one = draw_all(&f, &(0..8).collect::<Vec<_>>());
    let n = f.sprites.len();
    // a second kit, its frames drawn on 4 threads in reverse order
    let g = kit8(PAGE, KitOptions::default());
    let mut many: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4)
            .map(|w| {
                let (g, draw_all) = (&g, &draw_all);
                s.spawn(move || draw_all(g, &(0..8).rev().filter(|i| i % 4 == w).collect::<Vec<_>>()))
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a thread")).collect()
    });
    many.sort_by_key(|(i, _)| *i);
    assert_eq!(g.sprites.len(), n);
    assert!(n >= 8, "{n}");
    for ((i, a), (_, b)) in one.iter().zip(&many) {
        assert!(a == b, "view {i} differs on another thread");
    }
}

#[test]
fn balls_draw_the_same_bytes_on_four_threads() {
    let f = kit8(PAGE, KitOptions::default());
    let surfaces = [top(&f)];
    let solids = [Solid::block(
        300.0,
        250.0,
        380.0,
        330.0,
        0.0,
        60.0,
        [180.0, 160.0, 140.0],
    )];
    let shots: Vec<(View, Vec<Ball>)> = (0..8)
        .map(|i| {
            let v = if i % 2 == 0 {
                f.view((360.0, 320.0), 0.5 + 0.2 * i as f64, 0.0, (0.0, 0.0))
            } else {
                f.ortho_view((360.0, 320.0), 0.3 + 0.2 * i as f64, (1.0, -1.0))
            };
            let balls = (0..8)
                .map(|k| Ball {
                    glow: 0.3 * (k % 2) as f64,
                    sink: 0.2 * (k % 3) as f64,
                    squash: (k == 5).then_some((1.2, 0.8)),
                    tint: (k == 6).then_some([0.6, 0.9, 1.2]),
                    ..Ball::new(
                        k,
                        (150.0 + 60.0 * k as f64, 200.0 + 30.0 * i as f64, 22.0 + 10.0 * k as f64),
                    )
                })
                .collect();
            (v, balls)
        })
        .collect();
    let draw = |i: usize| {
        let (v, b) = &shots[i];
        f.draw(&with_balls(&f, v.clone(), &surfaces, &solids, b), &Paint)
            .img
            .data
    };
    let once: Vec<Vec<u8>> = (0..shots.len()).map(draw).collect();
    let mut threaded: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4)
            .map(|w| {
                let draw = &draw;
                let n = shots.len();
                s.spawn(move || {
                    (0..n)
                        .rev()
                        .filter(|i| i % 4 == w)
                        .map(|i| (i, draw(i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a thread")).collect()
    });
    threaded.sort_by_key(|(i, _)| *i);
    for (i, data) in threaded {
        assert!(data == once[i], "shot {i} differs on another thread");
    }
}

#[test]
fn aim_share_moves_the_spots_aim_and_the_side_lights_glow() {
    let f = kit(PAGE);
    let mut rig = f.rig(SIDES, 0.0);
    let spot = rig.spot.pos;
    rig.aim_share(f.floor(), (720.0, 320.0), 0.5);
    let to = f.floor().to_world(720.0, 320.0, 0.0);
    assert!((rig.spot.aim[0] - to[0] / 2.0).abs() < 1e-12 && rig.spot.pos == spot);
    rig.aim_share(f.floor(), (720.0, 320.0), 1.0);
    assert_eq!(rig.spot.aim, to);
    // the two side lights' beat glows, in the sides' colours
    let rig = f.rig(SIDES, 0.0);
    assert_eq!(rig.glows.len(), 2);
    assert_eq!(rig.glows[0], (rig.points[0].0, [230.0, 70.0, 80.0]));
    // a glowing ball files a glow that the bloom spreads; at rest none
    let v = middle(&f);
    let at = (360.0, 320.0, 22.0);
    let lit = [Ball {
        glow: 1.0,
        ..Ball::new(0, at)
    }];
    let rest = [Ball::new(0, at)];
    let a = f.draw(&with_balls(&f, v.clone(), &[], &[], &lit), &Paint).img;
    let b = f.draw(&with_balls(&f, v.clone(), &[], &[], &rest), &Paint).img;
    let s = v.to_screen(at.0, at.1, at.2);
    let near = (s.0 + 30.0, s.1);
    assert!(luma(super::tests::at(&a, near)) > luma(super::tests::at(&b, near)) + 5.0);
}

// ---------------------------------------------------------------- fixes from the ball review

#[test]
fn a_ball_under_scale_0_05_is_skipped_as_boxings_painter_skips_it() {
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = [top(&f)];
    let none = f.draw(&with_balls(&f, v.clone(), &surfaces, &[], &[]), &Paint);
    for (scale, drawn) in [(0.04, false), (0.0, false), (0.05, true), (0.3, true)] {
        let balls = [Ball {
            scale,
            shadow: false,
            contact: false,
            ..Ball::new(0, (360.0, 320.0, 22.0))
        }];
        let d = f.draw(&with_balls(&f, v.clone(), &surfaces, &[], &balls), &Paint);
        assert_eq!(d.balls.len(), usize::from(drawn), "scale {scale}");
        assert_eq!(d.img.data == none.img.data, !drawn, "scale {scale}");
    }
}

#[test]
fn a_ball_whose_art_is_not_the_kits_is_reported_and_not_drawn() {
    let f = kit(PAGE);
    let v = middle(&f);
    let balls = [Ball::new(0, (300.0, 320.0, 22.0)), Ball::new(3, (420.0, 320.0, 22.0))];
    let d = f.draw(&with_balls(&f, v.clone(), &[], &[], &balls), &Paint);
    assert_eq!(d.report.missing_art, 1);
    assert_eq!(d.balls.iter().map(|b| b.k).collect::<Vec<_>>(), vec![0]);
    let ok = f.draw(&with_balls(&f, v, &[], &[], &balls[..1]), &Paint);
    assert_eq!(ok.report, FrameReport::default());
    assert!(ok.img.data == d.img.data);
}

#[test]
fn a_small_balls_instrument_is_hidden_behind_a_block_with_the_ball() {
    // a ball of 4.5 px with its instrument held to 20 px (the test cube reaches 0.4 to 0.7 of it): the instrument
    // reaches past the ball's patch (2 ri + 5 px square), as a thin real instrument can at a whole-page
    // `sprite_min`; drawn at twice its size and box-filtered, and drawn at 1x
    for supersample_below in [0.0, 16.0] {
        let opts = KitOptions {
            sprite_min: 20,
            supersample_below,
            ..KitOptions::default()
        };
        let f = Kit::new(PAGE, Grid::new(120.0), vec![art([200, 60, 70])], opts).expect("a kit");
        let z = 4.5 / 22.0;
        let v = f.ortho_view((360.0, 320.0), z, (0.0, 0.0));
        // a tall block over the ball's upper half, its top a surface (drawn before the painter, so the ball's
        // depth test is what keeps it in front: a block's top face alone is painted after the ball)
        let surfaces = [
            top(&f),
            Surface {
                key: 1,
                h: 120.0,
                rect: Some((200.0, 200.0, 520.0, 320.0)),
                step: 5.0,
            },
        ];
        let wall = [Solid::block(
            200.0,
            200.0,
            520.0,
            320.0,
            0.0,
            120.0,
            [90.0, 110.0, 150.0],
        )];
        let ball = [Ball {
            yaw: Some(0.0),
            shadow: false,
            contact: false,
            ..Ball::new(0, (360.0, 320.0, 22.0))
        }];
        let empty = grab(&f, &with_balls(&f, v.clone(), &surfaces[..1], &[], &[]));
        let wall_only = grab(&f, &with_balls(&f, v.clone(), &surfaces, &wall, &[]));
        let b = grab(&f, &with_balls(&f, v.clone(), &surfaces, &wall, &ball));
        let n = crate::config::W * crate::config::H;
        let over: Vec<usize> = (0..n).filter(|&i| wall_only.1.data[i] != empty.1.data[i]).collect();
        assert!(over.len() > 500, "{}", over.len());
        assert!((0..n).any(|i| !same_px(&b, &wall_only, i)), "the ball drew");
        let shows = over.iter().filter(|&&i| !same_px(&b, &wall_only, i)).count();
        assert_eq!(shows, 0, "{supersample_below}: ball pixels over the block");
        // the instrument does reach past the patch here: with no block it changes pixels outside it
        let free = grab(&f, &with_balls(&f, v.clone(), &surfaces[..1], &[], &ball));
        let s = v.to_screen(360.0, 320.0, 22.0);
        let (x0, y0) = (s.0.round() - 6.0, s.1.round() - 6.0);
        let outside = (0..n)
            .filter(|&i| !same_px(&free, &empty, i))
            .filter(|&i| {
                let (x, y) = ((i % crate::config::W) as f64, (i / crate::config::W) as f64);
                x < x0 || x >= x0 + 13.0 || y < y0 || y >= y0 + 13.0
            })
            .count();
        assert!(
            outside > 0,
            "{supersample_below}: the instrument stays inside the patch"
        );
    }
}

// ---------------------------------------------------------------- shadows and lit surfaces (task 2b)

/// Delegates the surface hooks and the casters to `inner` and keeps the frame before the post chain.
struct Keep<'a> {
    inner: &'a dyn Hooks,
    kept: Mutex<Option<(Img<f32>, Img<f32>)>>,
}

impl Hooks for Keep<'_> {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        self.inner.surface(key, px, out);
    }
    fn surface_light(&self, key: u32, px: &SurfacePx<'_>, rig: &Rig, light: &mut [V3]) {
        self.inner.surface_light(key, px, rig, light);
    }
    fn casters(&self, view: &View) -> Vec<Caster> {
        self.inner.casters(view)
    }
    fn over_world(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, _view: &View, _drawn: &[DrawnBall]) {
        *self.kept.lock().expect("the keep") = Some((arr.clone(), depth.clone()));
    }
}

/// The frame before the post chain (colour, depth) drawn with `hooks`.
fn kept(kit: &Kit, shot: &Shot<'_>, hooks: &dyn Hooks) -> (Img<f32>, Img<f32>) {
    let k = Keep {
        inner: hooks,
        kept: Mutex::new(None),
    };
    let _ = kit.draw(shot, &k);
    k.kept.into_inner().expect("the keep").expect("over_world was called")
}

/// One flat grey surface over the whole floor, not dithered (so a darkening reads to the bit).
fn plain(kit: &Kit) -> [Surface; 1] {
    let (w, d) = kit.floor().size();
    [Surface {
        key: 0,
        h: 0.0,
        rect: Some((0.0, 0.0, w, d)),
        step: 0.0,
    }]
}

/// Grey surfaces.
struct Grey;

impl Hooks for Grey {
    fn surface(&self, _key: u32, _px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        out.alb.fill([150.0, 150.0, 150.0]);
    }
}

/// Each pixel's darkening of `a` against `b` (`1 - luma(a) / luma(b)`), where both hold the same depth (the same
/// surface pixel), else `None`.
fn darkening(a: &(Img<f32>, Img<f32>), b: &(Img<f32>, Img<f32>)) -> Vec<Option<f64>> {
    (0..a.1.data.len())
        .map(|i| {
            if a.1.data[i] != b.1.data[i] {
                return None;
            }
            let l = |img: &Img<f32>| {
                let p = &img.data[i * 3..i * 3 + 3];
                luma([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
            };
            let (la, lb) = (l(&a.0), l(&b.0));
            (lb > 1.0).then(|| 1.0 - la / lb)
        })
        .collect()
}

/// The pixels a shadow darkens by more than a fraction of its deepest, and those in its soft edge (between 15 % and
/// 85 % of its deepest): (all, edge).
fn shadow_size(d: &[Option<f64>]) -> (usize, usize) {
    let top = d.iter().flatten().fold(0.0f64, |a, &v| a.max(v));
    assert!(top > 0.2, "no shadow ({top})");
    let all = d.iter().flatten().filter(|&&v| v > 0.05 * top).count();
    let edge = d
        .iter()
        .flatten()
        .filter(|&&v| v > 0.15 * top && v < 0.85 * top)
        .count();
    (all, edge)
}

#[test]
fn a_balls_shadow_darkens_the_surface_away_from_the_spot() {
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = plain(&f);
    let rig = f.rig(SIDES, 0.5);
    let at = (520.0, 420.0, 40.0);
    let ball = |shadow: bool| {
        [Ball {
            shadow,
            contact: false,
            ..Ball::new(0, at)
        }]
    };
    let on = kept(&f, &with_balls(&f, v.clone(), &surfaces, &[], &ball(true)), &Grey);
    let off = kept(&f, &with_balls(&f, v.clone(), &surfaces, &[], &ball(false)), &Grey);
    let d = darkening(&on, &off);
    let dark: Vec<usize> = (0..d.len()).filter(|&i| d[i].is_some_and(|x| x > 0.05)).collect();
    assert!(dark.len() > 50, "{}", dark.len());
    // the shadow's middle lies past the ball, away from the spot (over the floor)
    let (sx, sy, _) = f.floor().from_world(rig.spot.pos);
    let (mut cx, mut cy) = (0.0, 0.0);
    for &i in &dark {
        let p = v
            .to_plane((i % crate::config::W) as f64, (i / crate::config::W) as f64, 0.0)
            .expect("a floor pixel");
        cx += p.0 / dark.len() as f64;
        cy += p.1 / dark.len() as f64;
    }
    let (ax, ay) = (at.0 - sx, at.1 - sy);
    assert!(
        (cx - at.0) * ax + (cy - at.1) * ay > 0.0,
        "({cx}, {cy}) against the spot at ({sx}, {sy})"
    );
    // shadow off: the ball changes nothing but its own pixels
    let none = kept(&f, &with_balls(&f, v.clone(), &surfaces, &[], &[]), &Grey);
    let s = v.to_screen(at.0, at.1, at.2);
    let rp = R_BALL / f.floor().scale() * v.px_per_unit(at.0, at.1, at.2);
    for i in 0..d.len() {
        let (x, y) = ((i % crate::config::W) as f64 + 0.5, (i / crate::config::W) as f64 + 0.5);
        if (x - s.0).abs() > rp + 4.0 || (y - s.1).abs() > rp + 4.0 {
            assert_eq!(off.0.data[i * 3..i * 3 + 3], none.0.data[i * 3..i * 3 + 3], "pixel {i}");
        }
    }
}

#[test]
fn a_higher_balls_shadow_is_larger_and_softer() {
    let f = kit(PAGE);
    // straight down, the spot moved to one side so the shadow falls clear of the ball
    let v = f.ortho_view((360.0, 320.0), 1.0, (0.0, 0.0));
    let surfaces = plain(&f);
    let mut rig = f.rig(SIDES, 0.5);
    rig.spot.pos = f.floor().to_world(160.0, 320.0, 340.0);
    rig.spot.aim = f.floor().to_world(360.0, 320.0, 0.0);
    rig.points.clear();
    let size = |h: f64| {
        let balls = |shadow: bool| {
            vec![Ball {
                shadow,
                contact: false,
                ..Ball::new(0, (360.0, 320.0, h))
            }]
        };
        let (b1, b0) = (balls(true), balls(false));
        let on = kept(
            &f,
            &Shot {
                rig: rig.clone(),
                ..with_balls(&f, v.clone(), &surfaces, &[], &b1)
            },
            &Grey,
        );
        let off = kept(
            &f,
            &Shot {
                rig: rig.clone(),
                ..with_balls(&f, v.clone(), &surfaces, &[], &b0)
            },
            &Grey,
        );
        shadow_size(&darkening(&on, &off))
    };
    let (low_all, low_edge) = size(22.0);
    let (high_all, high_edge) = size(22.0 + 44.0);
    assert!(high_all > low_all, "{high_all} {low_all}");
    assert!(high_edge > 3 * low_edge, "{high_edge} {low_edge}");
}

#[test]
fn the_contact_shadow_weakens_as_the_ball_rises_and_is_gone_past_contact_fade() {
    let f = kit(PAGE);
    let v = f.ortho_view((360.0, 320.0), 1.0, (0.0, 0.0));
    let surfaces = plain(&f);
    // the mean darkening of the ring 1.1 to 1.5 radii round the point under the ball (outside its disc)
    let ring = |gap: f64| {
        let at = (360.0, 320.0, 22.0 + gap);
        let balls = |contact: bool| {
            [Ball {
                shadow: false,
                contact,
                ..Ball::new(0, at)
            }]
        };
        let on = kept(&f, &with_balls(&f, v.clone(), &surfaces, &[], &balls(true)), &Grey);
        let off = kept(&f, &with_balls(&f, v.clone(), &surfaces, &[], &balls(false)), &Grey);
        let d = darkening(&on, &off);
        let (mut sum, mut n) = (0.0, 0);
        for (i, di) in d.iter().enumerate() {
            let p = v
                .to_plane(
                    (i % crate::config::W) as f64 + 0.5,
                    (i / crate::config::W) as f64 + 0.5,
                    0.0,
                )
                .expect("a floor pixel");
            let r = dmath::hypot(p.0 - at.0, p.1 - at.1) / 22.0;
            if (1.1..1.5).contains(&r) {
                sum += di.expect("the surface");
                n += 1;
            }
        }
        assert!(n > 100);
        (sum / n as f64, on.0.data == off.0.data)
    };
    let (rest, _) = ring(0.0);
    let (half, _) = ring(11.0);
    let (high, _) = ring(33.0);
    let (gone, same) = ring(1.9 * 22.0 + 1.0);
    assert!(rest > 0.03, "{rest}");
    assert!(rest > half && half > high && high > 0.0, "{rest} {half} {high}");
    assert!(gone == 0.0 && same, "{gone}");
}

/// Grey surfaces under one square caster 60 units over the floor, with the soft edge given.
struct Square(f64);

impl Hooks for Square {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Grey.surface(key, px, out);
    }
    fn casters(&self, view: &View) -> Vec<Caster> {
        let f = view.floor();
        let pts = [(300.0, 260.0), (420.0, 260.0), (420.0, 380.0), (300.0, 380.0)]
            .iter()
            .map(|&(x, y)| f.to_world(x, y, 60.0))
            .collect();
        vec![Caster { pts, soft: self.0 }]
    }
}

#[test]
fn a_soft_caster_has_a_wider_edge_than_a_crisp_one() {
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = plain(&f);
    let shot = with_balls(&f, v.clone(), &surfaces, &[], &[]);
    let none = kept(&f, &shot, &Grey);
    let crisp = shadow_size(&darkening(&kept(&f, &shot, &Square(0.0)), &none));
    let soft = shadow_size(&darkening(&kept(&f, &shot, &Square(26.0)), &none));
    assert!(soft.1 > 3 * crisp.1, "{soft:?} {crisp:?}");
    assert!(soft.0 > crisp.0, "{soft:?} {crisp:?}");
    // a solid's soft edge is its faces' too
    let block = |soft: f64| {
        [Solid {
            soft,
            ..Solid::block(300.0, 260.0, 420.0, 380.0, 40.0, 60.0, [90.0, 90.0, 90.0])
        }]
    };
    let (b0, b26) = (block(0.0), block(26.0));
    let d0 = shadow_size(&darkening(
        &kept(&f, &with_balls(&f, v.clone(), &surfaces, &b0, &[]), &Grey),
        &none,
    ));
    let d26 = shadow_size(&darkening(
        &kept(&f, &with_balls(&f, v.clone(), &surfaces, &b26, &[]), &Grey),
        &none,
    ));
    assert!(d26.1 > 3 * d0.1, "{d26:?} {d0:?}");
}

/// Grey surfaces whose pixels are given a normal, a gloss, an occlusion and a self-shadow by `set`.
struct Lit<F: Fn(f64, f64) -> ([f64; 3], f64, f64, f64, f64) + Sync>(F);

impl<F: Fn(f64, f64) -> ([f64; 3], f64, f64, f64, f64) + Sync> Hooks for Lit<F> {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Grey.surface(key, px, out);
        for j in 0..px.x.len() {
            (
                out.normal[j],
                out.spec[j],
                out.exponent[j],
                out.occlusion[j],
                out.shade[j],
            ) = (self.0)(px.x[j], px.y[j]);
        }
    }
}

/// The defaults of `SurfaceOut`, as `Lit` sets them.
fn flat(_x: f64, _y: f64) -> ([f64; 3], f64, f64, f64, f64) {
    ([0.0, 0.0, 1.0], 0.0, 32.0, 1.0, 1.0)
}

#[test]
fn a_pixel_leaning_toward_the_spot_is_brighter_than_a_flat_one() {
    let f = kit(PAGE);
    // the whole floor: its edges, where the spot falls at a slant
    let v = f.view((360.0, 320.0), 0.5, 0.0, (0.0, 0.0));
    let surfaces = plain(&f);
    let rig = f.rig(SIDES, 0.5);
    let (sx, sy, sh) = f.floor().from_world(rig.spot.pos);
    let toward = move |x: f64, y: f64| {
        let d = [sx - x, sy - y, sh];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        // half way between up and the way to the spot
        let n = [0.5 * d[0] / l, 0.5 * d[1] / l, 1.0 + 0.5 * d[2] / l];
        let m = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        ([n[0] / m, n[1] / m, n[2] / m], 0.0, 32.0, 1.0, 1.0)
    };
    let shot = with_balls(&f, v.clone(), &surfaces, &[], &[]);
    let a = kept(&f, &shot, &Lit(toward));
    let b = kept(&f, &shot, &Lit(flat));
    for p in [(80.0, 560.0), (640.0, 560.0), (360.0, 620.0)] {
        let s = v.to_screen(p.0, p.1, 0.0);
        let i = s.1 as usize * crate::config::W + s.0 as usize;
        let l = |img: &Img<f32>| luma(std::array::from_fn(|c| f64::from(img.data[i * 3 + c])));
        assert!(l(&a.0) > l(&b.0) + 3.0, "{p:?}: {} against {}", l(&a.0), l(&b.0));
    }
}

#[test]
fn gloss_adds_light_only_where_the_highlight_is() {
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = plain(&f);
    let shot = with_balls(&f, v.clone(), &surfaces, &[], &[]);
    let gloss = kept(&f, &shot, &Lit(|_, _| ([0.0, 0.0, 1.0], 0.8, 300.0, 1.0, 1.0)));
    let matte = kept(&f, &shot, &Lit(flat));
    let n = matte.1.data.len();
    let added: Vec<f64> = (0..n)
        .map(|i| {
            let l = |img: &Img<f32>| luma(std::array::from_fn(|c| f64::from(img.data[i * 3 + c])));
            l(&gloss.0) - l(&matte.0)
        })
        .collect();
    assert!(added.iter().all(|&a| a >= 0.0), "gloss darkens");
    let bright = added.iter().filter(|&&a| a > 20.0).count();
    let none = added.iter().filter(|&&a| a < 0.5).count();
    assert!(bright > 50, "{bright}");
    assert!(none > n / 2, "{none} of {n}");
    // the highlight is where the spot's reflection meets the camera, not everywhere
    let peak = (0..n).max_by(|&a, &b| added[a].total_cmp(&added[b])).expect("pixels");
    assert!(added[peak] > 60.0, "{}", added[peak]);
}

#[test]
fn occlusion_0_removes_the_ambient_and_shade_0_the_spot() {
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = plain(&f);
    let rig = f.rig(SIDES, 0.5);
    let shot = |rig: Rig| Shot {
        rig,
        ..with_balls(&f, v.clone(), &surfaces, &[], &[])
    };
    // occlusion 0 is the rig without its ambient
    let closed = kept(
        &f,
        &shot(rig.clone()),
        &Lit(|_, _| ([0.0, 0.0, 1.0], 0.0, 32.0, 0.0, 1.0)),
    );
    let no_amb = kept(
        &f,
        &shot(Rig {
            amb: [0.0; 3],
            ..rig.clone()
        }),
        &Lit(flat),
    );
    assert!(closed.0.data == no_amb.0.data);
    let open = kept(&f, &shot(rig.clone()), &Lit(flat));
    assert!(open.0.data != closed.0.data);
    // shade 0 is the rig without its spot
    let shaded = kept(
        &f,
        &shot(rig.clone()),
        &Lit(|_, _| ([0.0, 0.0, 1.0], 0.0, 32.0, 1.0, 0.0)),
    );
    let mut dark = rig.clone();
    dark.spot.rgb = [0.0; 3];
    let no_spot = kept(&f, &shot(dark), &Lit(flat));
    assert!(shaded.0.data == no_spot.0.data);
    assert!(open.0.data != shaded.0.data);
}

#[test]
fn the_defaults_draw_task_1s_and_2as_frames() {
    use sha2::{Digest, Sha256};
    let hex = |d: &[u8]| Sha256::digest(d).iter().map(|b| format!("{b:02x}")).collect::<String>();
    let no_beam = PostNow {
        beam: None,
        ..PostNow::default()
    };
    // Task 1's lit world: two surfaces, a block and a glowing panel (hashed at 700f3ddc, before the shadows and
    // the lit surfaces joined)
    let f = kit(PAGE);
    let surfaces = [
        top(&f),
        Surface {
            key: 2,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ];
    let solids = [
        Solid::block(300.0, 250.0, 380.0, 330.0, 0.0, 60.0, [180.0, 160.0, 140.0]),
        Solid::panel(200.0, 120.0, 500.0, 120.0, 0.0, 90.0, [40.0, 40.0, 60.0]).glowing([90.0, 160.0, 255.0]),
    ];
    let v = f.view((360.0, 320.0), 1.25, 0.0, (1.5, -2.0));
    let shot = shot(&f, v, &surfaces, &solids, no_beam.clone());
    let img = f.draw(&shot, &Paint).img;
    assert_eq!(
        hex(&img.data),
        "238d9416716b61ce9c89f301021eff8a23a1b7b8bc6a9cec8bcd90cdd8286065"
    );
    // the same with every SurfaceOut field set to its default by the hook
    struct Defaults;
    impl Hooks for Defaults {
        fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
            Paint.surface(key, px, out);
            out.normal.fill([0.0, 0.0, 1.0]);
            out.spec.fill(0.0);
            out.exponent.fill(32.0);
            out.occlusion.fill(1.0);
            out.shade.fill(1.0);
        }
    }
    assert!(f.draw(&shot, &Defaults).img.data == img.data);
    // Task 2a's balls (no shadows) among them, close up (hashed after this task's ball fixes)
    let f = kit8(PAGE, KitOptions::default());
    let v = f.view((330.0, 300.0), 1.8, 10.0, (0.5, 0.5));
    let i = 5usize;
    let balls: Vec<Ball> = (0..8)
        .map(|k| Ball {
            glow: 0.3 * (k % 2) as f64,
            sink: 0.2 * ((k + i) % 3) as f64,
            squash: (k == 5).then_some((1.2, 0.8)),
            tint: (k == 6).then_some([0.6, 0.9, 1.2]),
            scale: if k == 7 { 0.02 + 0.1 * i as f64 } else { 1.0 },
            shadow: false,
            contact: false,
            ..Ball::new(
                k,
                (
                    200.0 + 45.0 * k as f64,
                    200.0 + 25.0 * i as f64 + 10.0 * k as f64,
                    22.0 + 8.0 * k as f64,
                ),
            )
        })
        .collect();
    let d = f.draw(
        &Shot {
            post: no_beam,
            ..with_balls(&f, v, &surfaces, &solids, &balls)
        },
        &Paint,
    );
    assert_eq!(d.balls.len(), 5);
    assert_eq!(
        hex(&d.img.data),
        "3f0a86bc3e5eba0474a4fa1f7d0e280eb43fa7e1c6a7c732f08d4d7965b51eaa"
    );
}

/// Planks with a raised glossy disc (normals, gloss, occlusion at its foot and a short self-shadow from a height
/// map), a soft caster, and a grey lower ground.
struct Raised;

impl Hooks for Raised {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
        if key != 0 {
            return;
        }
        for j in 0..px.x.len() {
            let (dx, dy) = (px.x[j] - 360.0, px.y[j] - 320.0);
            let r = dmath::hypot(dx, dy);
            if r < 80.0 {
                // a dome: h = 9 (1 - (r / 80)^2), its normal from the slope
                let k = 2.0 * 9.0 / (80.0 * 80.0);
                let n = [k * dx, k * dy, 1.0];
                let m = (n[0] * n[0] + n[1] * n[1] + 1.0).sqrt();
                out.normal[j] = [n[0] / m, n[1] / m, 1.0 / m];
                out.spec[j] = 0.6;
                out.exponent[j] = 48.0;
                out.occlusion[j] = 0.6 + 0.4 * (1.0 - r / 80.0);
                out.shade[j] = if dx > 40.0 { 0.5 } else { 1.0 };
            }
        }
    }
    fn surface_light(&self, key: u32, px: &SurfacePx<'_>, rig: &Rig, light: &mut [V3]) {
        // a faint sheen in the spot's colour on the lower ground
        if key == 2 {
            for (j, l) in light.iter_mut().enumerate() {
                let k = 0.05 * (1.0 + bf_core::dmath::sin(px.x[j] / 30.0));
                for (v, rgb) in l.iter_mut().zip(rig.spot.rgb) {
                    *v += k * rgb;
                }
            }
        }
    }
    fn casters(&self, view: &View) -> Vec<Caster> {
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
fn shadows_and_lit_surfaces_draw_the_same_bytes_on_four_threads() {
    let f = kit8(PAGE, KitOptions::default());
    let surfaces = [
        top(&f),
        Surface {
            key: 2,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ];
    let solids = [
        Solid {
            soft: 12.0,
            ..Solid::block(300.0, 250.0, 380.0, 330.0, 0.0, 60.0, [180.0, 160.0, 140.0])
        },
        Solid::panel(200.0, 120.0, 500.0, 120.0, 0.0, 90.0, [40.0, 40.0, 60.0]),
    ];
    let shots: Vec<(View, Vec<Ball>)> = (0..8)
        .map(|i| {
            let v = if i % 2 == 0 {
                f.view((360.0, 320.0), 0.5 + 0.2 * i as f64, 0.0, (0.0, 0.0))
            } else {
                f.ortho_view((360.0, 320.0), 0.3 + 0.2 * i as f64, (1.0, -1.0))
            };
            let balls = (0..8)
                .map(|k| {
                    Ball::new(
                        k,
                        (150.0 + 60.0 * k as f64, 200.0 + 30.0 * i as f64, 22.0 + 12.0 * k as f64),
                    )
                })
                .collect();
            (v, balls)
        })
        .collect();
    let draw = |i: usize| {
        let (v, b) = &shots[i];
        f.draw(&with_balls(&f, v.clone(), &surfaces, &solids, b), &Raised)
            .img
            .data
    };
    let once: Vec<Vec<u8>> = (0..shots.len()).map(draw).collect();
    out(
        "shadows_lit",
        &f.draw(
            &with_balls(&f, shots[2].0.clone(), &surfaces, &solids, &shots[2].1),
            &Raised,
        )
        .img,
    );
    let mut threaded: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4)
            .map(|w| {
                let draw = &draw;
                let n = shots.len();
                s.spawn(move || {
                    (0..n)
                        .rev()
                        .filter(|i| i % 4 == w)
                        .map(|i| (i, draw(i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a thread")).collect()
    });
    threaded.sort_by_key(|(i, _)| *i);
    for (i, data) in threaded {
        assert!(data == once[i], "shot {i} differs on another thread");
    }
}

// ---------------------------------------------------------------- crowd figures (task 3)

/// A stage-like floor (400 x 400 units, a ball 20 units: 12 world units square).
const FIELD: FloorSpec = FloorSpec {
    size: (400.0, 400.0),
    ball_r: 20.0,
};

/// The crowd block of the crowd tests: six rows across the field's front half, on the floor's top.
fn block(kit: &Kit) -> Vec<Person> {
    let f = kit.floor();
    crowd_rows(7, 40.0, 360.0, 190.0, 18.0, 0.0, 0.0, 6, f, &|x| side_tone(SIDES, f, x))
}

/// A shot of the field with `people` and `balls` at time `t`.
fn crowd_shot<'a>(
    kit: &Kit,
    surfaces: &'a [Surface],
    solids: &'a [Solid],
    people: &'a [Person],
    balls: &'a [Ball],
    t: f64,
) -> Shot<'a> {
    Shot {
        t,
        rig: kit.rig(SIDES, t),
        people,
        balls,
        ..shot(kit, middle(kit), surfaces, solids, PostNow::default())
    }
}

#[test]
fn crowd_rows_gives_the_same_people_for_the_same_seed_in_boxings_rows() {
    let f = kit(FIELD);
    let fl = f.floor();
    let tone = |_x: f64| [1.0, 1.0, 1.0];
    let a = crowd_rows(11, 0.0, 400.0, 100.0, 20.0, 0.0, 5.0, 4, fl, &tone);
    let b = crowd_rows(11, 0.0, 400.0, 100.0, 20.0, 0.0, 5.0, 4, fl, &tone);
    let c = crowd_rows(12, 0.0, 400.0, 100.0, 20.0, 0.0, 5.0, 4, fl, &tone);
    assert_eq!(a, b);
    assert_ne!(a, c);
    // 0.40 world units apart: 400 units of 0.03 world units each hold 30 places a row; one in ten left out
    let places = 4 * 30;
    assert!(a.len() < places && a.len() > places * 3 / 4, "{} of {places}", a.len());
    for (j, row) in [(0usize, 100.0), (1, 120.0), (2, 140.0), (3, 160.0)] {
        let p: Vec<&Person> = a.iter().filter(|p| p.at.1 == row).collect();
        assert!(!p.is_empty(), "row {j}");
        for q in &p {
            assert_eq!(q.at.2, 5.0 * j as f64);
            assert!((0.92..1.1).contains(&q.ht) && (0.0..1.0).contains(&q.ph) && q.shirt < scene::CROWD_COLS.len());
            // its place, give or take Boxing's jitter (0.035 radians at the front row: 0.23 world units)
            let place = (q.at.0 / (0.40 / fl.scale()) - 0.25 - 0.5 * (j % 2) as f64).round();
            let off = (q.at.0 - (place + 0.25 + 0.5 * (j % 2) as f64) * 0.40 / fl.scale()) * fl.scale();
            assert!(off.abs() <= 0.035 * (scene::STAND_R0 + 0.42) + 1e-9, "{off}");
        }
    }
    // the tone is asked at each person's x
    let toned = crowd_rows(11, 0.0, 400.0, 100.0, 20.0, 0.0, 5.0, 4, fl, &|x| [x, 0.0, 0.0]);
    assert!(toned.iter().all(|p| p.tone[0] == p.at.0));
    // a row that holds nobody, and none at all
    assert!(crowd_rows(1, 10.0, 5.0, 0.0, 1.0, 0.0, 0.0, 3, fl, &tone).is_empty());
    assert!(crowd_rows(1, 0.0, 400.0, 0.0, 1.0, 0.0, 0.0, 0, fl, &tone).is_empty());
}

#[test]
fn side_tone_is_boxings_crowd_tint() {
    let p = boxing_picture().ctx();
    let sides: [[u8; 3]; 2] = std::array::from_fn(|k| p.col[k].map(|c| c as u8));
    assert!(
        p.col.iter().all(|c| c.iter().all(|v| v.fract() == 0.0)),
        "whole colours"
    );
    let f = kit(FIELD);
    let fl = f.floor();
    // world x -1.5 and +1.5 on this floor (12 world units across: 0.03 a unit)
    let (left, right) = (200.0 - 1.6 / fl.scale(), 200.0 + 1.6 / fl.scale());
    assert_eq!(side_tone(sides, fl, left), p.crowd_tint[0]);
    assert_eq!(side_tone(sides, fl, right), p.crowd_tint[1]);
    assert_eq!(side_tone(sides, fl, 200.0), [1.0, 0.92, 1.0]);
}

#[test]
fn a_persons_head_is_over_where_they_stand_and_its_size_follows_the_depth() {
    let f = kit(FIELD);
    let fl = f.floor();
    let people = [
        Person {
            at: (200.0, 120.0, 0.0),
            shirt: 1,
            tone: [1.0; 3],
            ph: 0.5,
            ht: 1.0,
        },
        Person {
            at: (180.0, 300.0, 10.0),
            shirt: 2,
            tone: [1.0; 3],
            ph: 0.5,
            ht: 1.1,
        },
    ];
    let surfaces = [top(&f)];
    // t = 0.3 is off the beat (120 bpm): nobody hops
    let shot = crowd_shot(&f, &surfaces, &[], &people, &[], 0.3);
    let v = &shot.view;
    let c = f.crowd(&shot);
    let mut rhs = Vec::new();
    for (j, q) in people.iter().enumerate() {
        let p = f.pose(&shot, &c, j).expect("on screen");
        let h = q.at.2 + 0.55 * q.ht / fl.scale();
        let s = v.to_screen(q.at.0, q.at.1, h);
        assert!(
            (p.x - s.0).abs() < 1e-9 && (p.y - s.1).abs() < 1e-9,
            "{:?} {s:?}",
            (p.x, p.y)
        );
        // 0.15 world units: Boxing's `0.15 cam.f / depth`
        let want = 0.15 * v.cam().expect("a perspective view").f / v.depth(q.at.0, q.at.1, h);
        assert!((p.rh - want).abs() < 1e-9, "{} {want}", p.rh);
        rhs.push(p.rh);
    }
    // the nearer person's head is larger
    assert!(rhs[1] > rhs[0] * 1.1, "{rhs:?}");
    // and it is drawn there: the head's colour (body x 0.62) at its point before the post chain
    let g = grab(&f, &shot);
    let p = f.pose(&shot, &c, 1).expect("on screen");
    let i = (p.y as usize) * crate::config::W + p.x as usize;
    let want = p.body.map(|v| (v * 0.62) as u8 as f32);
    assert_eq!(&g.0.data[i * 3..i * 3 + 3], &want, "the head's pixel");
    // a person behind the camera, or off the screen, is not drawn
    let away = [Person {
        at: (200.0, 2000.0, 0.0),
        ..people[0].clone()
    }];
    let shot = crowd_shot(&f, &surfaces, &[], &away, &[], 0.3);
    assert!(f.pose(&shot, &f.crowd(&shot), 0).is_none());
}

#[test]
fn people_hop_on_the_beat_half_of_them_or_all_with_all_hop() {
    let f = kit(FIELD);
    let people = block(&f);
    let surfaces = [top(&f)];
    let ys = |t: f64, now: CrowdNow| -> Vec<f64> {
        let shot = Shot {
            crowd: now,
            ..crowd_shot(&f, &surfaces, &[], &people, &[], t)
        };
        let c = f.crowd(&shot);
        (0..people.len())
            .map(|j| f.pose(&shot, &c, j).map_or(f64::NAN, |p| p.y))
            .collect()
    };
    // 120 bpm: a beat every 0.5 s; t = 1.0 is on beat 2, 1.3 between beats
    let (off, on) = (ys(1.3, CrowdNow::default()), ys(1.0, CrowdNow::default()));
    let shown: Vec<usize> = (0..people.len()).filter(|&j| off[j].is_finite()).collect();
    assert!(shown.len() > 100, "{}", shown.len());
    let hop: Vec<usize> = shown.iter().copied().filter(|&j| on[j] < off[j]).collect();
    // every other person by shirt: (beat + shirt) even
    for &j in &shown {
        let even = (2 + people[j].shirt).is_multiple_of(2);
        assert_eq!(hop.contains(&j), even, "person {j}");
        if even {
            assert_eq!(off[j] - on[j], 1.0);
        }
    }
    let share = hop.len() as f64 / shown.len() as f64;
    assert!((0.3..0.7).contains(&share), "{share}");
    // everyone with all_hop (2 px where the head is 1.4 px or more), nobody between beats
    let all = CrowdNow {
        all_hop: true,
        ..CrowdNow::default()
    };
    let (off_all, on_all) = (ys(1.3, all), ys(1.0, all));
    assert!(shown.iter().all(|&j| on_all[j] < off_all[j]));
    assert!(shown.iter().all(|&j| off_all[j] == off[j]));
}

#[test]
fn people_are_lit_by_the_rigs_spill_and_the_attack_lights() {
    let f = kit(FIELD);
    let fl = f.floor();
    let people = block(&f);
    let surfaces = [top(&f)];
    let body = |shot: &Shot<'_>, j: usize| f.pose(shot, &f.crowd(shot), j).expect("on screen").body;
    // Boxing's crowd light: no point lights (the kit's own point light on the people is tested on its own)
    let unlit = || {
        let mut s = crowd_shot(&f, &surfaces, &[], &people, &[], 0.3);
        s.rig.points.clear();
        s
    };
    let base = unlit();
    let j = (0..people.len())
        .find(|&j| f.pose(&base, &f.crowd(&base), j).is_some())
        .expect("someone on screen");
    let b0 = body(&base, j);
    // Boxing's body: shirt x tone x spill
    let want: V3 = std::array::from_fn(|c| {
        (scene::CROWD_COLS[people[j].shirt][c] * people[j].tone[c] * base.rig.spill).clamp(0.0, 255.0)
    });
    assert_eq!(b0, want);
    // more spill (the winner's), brighter
    let mut rig = base.rig.clone();
    rig.spill = 0.76;
    let lit = Shot { rig, ..unlit() };
    assert!(body(&lit, j).iter().zip(&b0).all(|(a, b)| a > b));
    // a red attack light over their head reddens them; people far from it barely change
    let q = &people[j];
    let head = fl.to_world(q.at.0, q.at.1, q.at.2);
    let mut fls = Flares::new(4, 3.0);
    fls.add(
        0.0,
        [head[0], head[1] + 0.8, head[2]],
        [255.0, 40.0, 40.0],
        1.0,
        1.0,
        0.03,
        0.25,
        1.0,
    );
    let flared = Shot {
        flares: Some((&fls, 0.1)),
        ..unlit()
    };
    let b1 = body(&flared, j);
    assert!(b1[0] > b0[0] * 1.3, "{b1:?} {b0:?}");
    let far = (0..people.len())
        .filter(|&k| f.pose(&base, &f.crowd(&base), k).is_some())
        .max_by(|&a, &b| {
            let d = |k: usize| dmath::hypot(people[k].at.0 - q.at.0, people[k].at.1 - q.at.1);
            d(a).total_cmp(&d(b))
        })
        .expect("someone");
    let (n0, n1) = (body(&base, far), body(&flared, far));
    assert!(n1[0] - n0[0] < (b1[0] - b0[0]) * 0.2, "{n0:?} {n1:?}");
}

#[test]
fn people_take_the_rigs_point_lights_near_them() {
    let f = kit(FIELD);
    let fl = f.floor();
    let people = block(&f);
    let surfaces = [top(&f)];
    let body = |shot: &Shot<'_>, j: usize| f.pose(shot, &f.crowd(shot), j).expect("on screen").body;
    // the game opts in to the point lights on its people (Ruling K16)
    let unlit = || {
        let mut s = crowd_shot(&f, &surfaces, &[], &people, &[], 0.3);
        s.rig.points.clear();
        s.crowd.points = 1.0;
        s
    };
    let base = unlit();
    let shown: Vec<usize> = (0..people.len())
        .filter(|&j| f.pose(&base, &f.crowd(&base), j).is_some())
        .collect();
    let j = shown[shown.len() / 2];
    let q = &people[j];
    // a red can a little over their head, 30 floor units of radius (a stage's can)
    let mut canned = unlit();
    canned
        .rig
        .point(fl, (q.at.0, q.at.1, q.at.2 + 40.0), [1.2, 0.1, 0.1], 30.0);
    let (b0, b1) = (body(&base, j), body(&canned, j));
    assert!(b1[0] > b0[0] * 1.3, "{b1:?} {b0:?}");
    assert!(b1[1] - b0[1] < (b1[0] - b0[0]) * 0.2, "{b1:?} {b0:?}");
    // the surfaces' falloff: shirt x tone x (spill + 0.8 rgb / (1 + (d / r)^2))
    let head = fl.to_world(q.at.0, q.at.1, q.at.2);
    let head = [head[0], head[1] + 0.55 * q.ht, head[2]];
    let (lp, lc, r) = canned.rig.points[0];
    let d = v3::norm(v3::sub(lp, head)) / r;
    let w = 0.8 / (1.0 + d * d);
    for c in 0..3 {
        let want = (scene::CROWD_COLS[q.shirt][c] * q.tone[c] * (canned.rig.spill + w * lc[c])).clamp(0.0, 255.0);
        assert!((b1[c] - want).abs() < 1e-9, "channel {c}: {} {want}", b1[c]);
    }
    // the people far from it barely change
    let far = *shown
        .iter()
        .max_by(|&&a, &&b| {
            let d = |k: usize| dmath::hypot(people[k].at.0 - q.at.0, people[k].at.1 - q.at.1);
            d(a).total_cmp(&d(b))
        })
        .expect("someone");
    let (n0, n1) = (body(&base, far), body(&canned, far));
    assert!(n1[0] - n0[0] < (b1[0] - b0[0]) * 0.1, "{n0:?} {n1:?}");
    // a light with no radius gives nothing
    let mut flat = unlit();
    flat.rig
        .point(fl, (q.at.0, q.at.1, q.at.2 + 40.0), [1.2, 0.1, 0.1], 0.0);
    assert_eq!(body(&flat, j), b0);
    // `CrowdNow::points` scales them: half gives half the lamp; the default 0 is Boxing's crowd, the can unseen
    let can = |s: &mut Shot<'_>| s.rig.point(fl, (q.at.0, q.at.1, q.at.2 + 40.0), [1.2, 0.1, 0.1], 30.0);
    let mut half = unlit();
    can(&mut half);
    half.crowd.points = 0.5;
    let bh = body(&half, j);
    for c in 0..3 {
        let want = (scene::CROWD_COLS[q.shirt][c] * q.tone[c] * (half.rig.spill + 0.5 * w * lc[c])).clamp(0.0, 255.0);
        assert!((bh[c] - want).abs() < 1e-9, "channel {c}: {} {want}", bh[c]);
    }
    let (mut off, mut off_base) = (unlit(), unlit());
    can(&mut off);
    off.crowd = CrowdNow::default();
    off_base.crowd = CrowdNow::default();
    assert_eq!(CrowdNow::default().points, 0.0);
    assert_eq!(body(&off, j), body(&off_base, j));
}

#[test]
fn crowd_rows_refuses_an_endless_row_and_clamps_a_huge_one() {
    let f = kit(FIELD);
    let fl = f.floor();
    let tone = |_x: f64| [1.0, 1.0, 1.0];
    assert!(crowd_rows(3, 0.0, f64::INFINITY, 100.0, 20.0, 0.0, 0.0, 2, fl, &tone).is_empty());
    assert!(crowd_rows(3, f64::NEG_INFINITY, 400.0, 100.0, 20.0, 0.0, 0.0, 2, fl, &tone).is_empty());
    assert!(crowd_rows(3, 0.0, f64::NAN, 100.0, 20.0, 0.0, 0.0, 2, fl, &tone).is_empty());
    let huge = crowd_rows(3, 0.0, 1e15, 100.0, 20.0, 0.0, 0.0, 1, fl, &tone);
    assert!(
        huge.len() <= MAX_ROW_PLACES && huge.len() > MAX_ROW_PLACES * 3 / 4,
        "{}",
        huge.len()
    );
    // the clamped row is the row's first places
    let sp = 0.40 / fl.scale();
    assert!(huge.iter().all(|q| q.at.0 < (MAX_ROW_PLACES as f64 + 1.0) * sp));
}

/// An upright green quad behind the wall of the depth tests, sorted at `sort` in the painter and filled with
/// [`fill_poly`].
struct Board {
    sort: (f64, f64, f64),
}

const BOARD: [f64; 3] = [20.0, 230.0, 40.0];

impl Hooks for Board {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
    }
    fn items(&self, _view: &View) -> Vec<Item> {
        vec![Item { at: self.sort, key: 7 }]
    }
    fn draw_item(&self, item: &Item, fr: &mut Frame, view: &View, _rig: &Rig) {
        assert_eq!(item.key, 7);
        let q = [
            (300.0, 270.0, 0.0),
            (420.0, 270.0, 0.0),
            (420.0, 270.0, 90.0),
            (300.0, 270.0, 90.0),
        ];
        fill_poly(fr, view, &q, BOARD);
        // nothing for a polygon with no area or a point that is not a number
        fill_poly(fr, view, &q[..2], [255.0; 3]);
        fill_poly(
            fr,
            view,
            &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (20.0, 0.0, 0.0)],
            [255.0; 3],
        );
        fill_poly(
            fr,
            view,
            &[(0.0, 0.0, 0.0), (f64::NAN, 0.0, 0.0), (20.0, 9.0, 0.0)],
            [255.0; 3],
        );
    }
    fn over_world(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View, drawn: &[DrawnBall]) {
        let _ = (view, drawn);
        *GRABBED.lock().expect("the grab") = Some((arr.clone(), depth.clone()));
    }
}

/// [`Board`]'s frame before the post chain (the board tests share it under this lock).
static GRABBED: Mutex<Option<(Img<f32>, Img<f32>)>> = Mutex::new(None);
static BOARD_TESTS: Mutex<()> = Mutex::new(());

fn grab_board(kit: &Kit, shot: &Shot<'_>, sort: (f64, f64, f64)) -> (Img<f32>, Img<f32>, Rgb8) {
    let img = kit.draw(shot, &Board { sort }).img;
    let (arr, depth) = GRABBED.lock().expect("the grab").take().expect("over_world was called");
    (arr, depth, img)
}

#[test]
fn an_items_polygon_is_hidden_behind_nearer_solids_and_hides_what_is_behind_it() {
    let _one = BOARD_TESTS.lock().expect("one board test at a time");
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = [top(&f)];
    let wall = [Solid::block(
        200.0,
        290.0,
        520.0,
        300.0,
        0.0,
        60.0,
        [90.0, 110.0, 150.0],
    )];
    let empty = grab(&f, &with_balls(&f, v.clone(), &surfaces, &[], &[]));
    let wall_only = grab(&f, &with_balls(&f, v.clone(), &surfaces, &wall, &[]));
    let is_wall = |i: usize| wall_only.1.data[i] != empty.1.data[i];
    let n = crate::config::W * crate::config::H;
    let green = |g: &(Img<f32>, Img<f32>, Rgb8), i: usize| g.0.data[i * 3..i * 3 + 3] == BOARD.map(|c| c as f32);
    // sorted nearest of all (drawn last): the wall in front still hides it, pixel by pixel
    let last = grab_board(
        &f,
        &with_balls(&f, v.clone(), &surfaces, &wall, &[]),
        (360.0, 630.0, 0.0),
    );
    let changed: Vec<usize> = (0..n).filter(|&i| !same_px(&last, &wall_only, i)).collect();
    assert!(changed.len() > 1500, "{} board pixels", changed.len());
    assert!(changed.iter().all(|&i| !is_wall(i) && green(&last, i)));
    // where the board alone would be, the wall in front of it covers a good part
    let alone = grab_board(&f, &with_balls(&f, v.clone(), &surfaces, &[], &[]), (360.0, 630.0, 0.0));
    let behind = (0..n).filter(|&i| is_wall(i) && green(&alone, i)).count();
    assert!(behind > 300, "the wall covers {behind} pixels of the board");
    // its depth is written: sorted furthest of all (drawn first), it still hides a ball behind it
    let at = (360.0, 250.0, 22.0);
    let balls = [Ball::new(0, at)];
    let ball_wall = grab(&f, &with_balls(&f, v.clone(), &surfaces, &wall, &balls));
    let first = grab_board(
        &f,
        &with_balls(&f, v.clone(), &surfaces, &wall, &balls),
        (360.0, -600.0, 0.0),
    );
    let board_px: Vec<usize> = changed.clone();
    let ball_px: Vec<usize> = (0..n).filter(|&i| !same_px(&ball_wall, &wall_only, i)).collect();
    let both: Vec<usize> = ball_px.iter().copied().filter(|i| board_px.contains(i)).collect();
    assert!(both.len() > 300, "{} pixels of the ball behind the board", both.len());
    assert!(
        both.iter().all(|&i| green(&first, i)),
        "the ball is drawn over the board in front of it"
    );
    out("item_poly", &first.2);
}

/// The stage scene of the crowd tests: a raised block at the back (its top a surface), the crowd's rows in front of
/// it on the field, one ball among the rows.
fn stage(kit: &Kit) -> ([Surface; 2], [Solid; 1]) {
    let surfaces = [
        Surface {
            key: 0,
            h: 0.0,
            rect: None,
            step: 6.0,
        },
        Surface {
            key: 1,
            h: 40.0,
            rect: Some((80.0, 60.0, 320.0, 150.0)),
            step: 5.0,
        },
    ];
    let _ = kit;
    let solids = [Solid::block(80.0, 60.0, 320.0, 150.0, 0.0, 40.0, [70.0, 60.0, 90.0])];
    (surfaces, solids)
}

#[test]
fn a_ball_among_the_rows_is_covered_by_the_nearer_people_and_covers_the_further() {
    let f = kit(FIELD);
    let (surfaces, solids) = stage(&f);
    let people = block(&f);
    let ball = [Ball::new(0, (200.0, 245.0, 20.0))];
    let shot = |people: &[Person], balls: &[Ball]| grab(&f, &crowd_shot(&f, &surfaces, &solids, people, balls, 0.3));
    // who is drawn after the ball (nearer in the painter) and who before
    let base = crowd_shot(&f, &surfaces, &solids, &people, &ball, 0.3);
    let c = f.crowd(&base);
    let bd = base.view.depth(200.0, 245.0, 20.0);
    let (mut front, mut back) = (Vec::new(), Vec::new());
    for (j, q) in people.iter().enumerate() {
        if c.sort_depth(j) < bd {
            front.push(q.clone());
        } else {
            back.push(q.clone());
        }
    }
    assert!(front.len() > 20 && back.len() > 20, "{} {}", front.len(), back.len());
    let all = shot(&people, &ball);
    let none = shot(&[], &[]);
    let all_people = shot(&people, &[]);
    let front_only = shot(&front, &[]);
    let back_ball = shot(&back, &ball);
    let n = crate::config::W * crate::config::H;
    let col = |g: &(Img<f32>, Img<f32>, Rgb8), i: usize| g.0.data[i * 3..i * 3 + 3].to_vec();
    let s = base.view.to_screen(200.0, 245.0, 20.0);
    let rp = R_BALL / f.floor().scale() * base.view.px_per_unit(200.0, 245.0, 20.0);
    let in_disc = |i: usize| {
        let (x, y) = ((i % crate::config::W) as f64 + 0.5, (i / crate::config::W) as f64 + 0.5);
        dmath::hypot(x - s.0, y - s.1) < rp - 2.0
    };
    let is_front = |i: usize| col(&front_only, i) != col(&none, i);
    let (mut over, mut under) = (0, 0);
    for i in 0..n {
        if is_front(i) {
            // the people in front of the ball are drawn over it
            assert_eq!(col(&all, i), col(&all_people, i), "pixel {i}");
            over += usize::from(in_disc(i));
        } else {
            // elsewhere the frame is the ball drawn over the people behind it
            assert_eq!(col(&all, i), col(&back_ball, i), "pixel {i}");
            if in_disc(i) && col(&all_people, i) != col(&none, i) && col(&all, i) != col(&all_people, i) {
                under += 1;
            }
        }
    }
    assert!(
        over > 20 && under > 20,
        "front people over the ball {over}, the ball over people behind {under}"
    );
    out("crowd_ball_among_rows", &all.2);
}

#[test]
fn crowd_frames_draw_the_same_bytes_on_four_threads() {
    let f = kit(FIELD);
    let fl = f.floor();
    let (surfaces, solids) = stage(&f);
    let people = block(&f);
    let ball = [Ball::new(0, (200.0, 245.0, 20.0))];
    // a red and a blue attack light over the crowd
    let mut fls = Flares::new(4, 3.0);
    fls.add(
        0.0,
        fl.to_world(120.0, 230.0, 40.0),
        [255.0, 60.0, 90.0],
        1.6,
        1.0,
        0.03,
        0.25,
        2.0,
    );
    fls.add(
        0.0,
        fl.to_world(290.0, 260.0, 40.0),
        [60.0, 120.0, 255.0],
        1.6,
        1.0,
        0.03,
        0.25,
        2.0,
    );
    let shots: Vec<(View, CrowdNow, f64, bool)> = (0..8)
        .map(|i| {
            let v = if i % 4 == 3 {
                f.ortho_view((200.0, 220.0), 1.2, (0.0, 0.0))
            } else {
                f.view((200.0, 220.0), 0.8 + 0.2 * i as f64, 0.0, (1.0, -1.0))
            };
            let now = CrowdNow {
                wk: 0.15 * i as f64,
                arms: if i % 2 == 0 { 1.0 } else { 0.0 },
                all_hop: i % 3 == 0,
                flash: (i % 2 == 1).then_some((0.95 + 0.25 * i as f64, i)),
                points: if i % 3 == 1 { 0.6 } else { 0.0 },
            };
            (v, now, 1.0 + 0.25 * i as f64, i % 2 == 0)
        })
        .collect();
    let draw = |i: usize| {
        let (v, now, t, flared) = &shots[i];
        let shot = Shot {
            view: v.clone(),
            crowd: *now,
            flares: flared.then_some((&fls, 0.1)),
            ..crowd_shot(&f, &surfaces, &solids, &people, &ball, *t)
        };
        let img = f.draw(&shot, &Paint).img;
        if i == 0 {
            out("crowd_under_the_lights", &img);
        }
        img.data
    };
    let once: Vec<Vec<u8>> = (0..shots.len()).map(draw).collect();
    let mut threaded: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4)
            .map(|w| {
                let draw = &draw;
                let n = shots.len();
                s.spawn(move || {
                    (0..n)
                        .rev()
                        .filter(|i| i % 4 == w)
                        .map(|i| (i, draw(i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a thread")).collect()
    });
    threaded.sort_by_key(|(i, _)| *i);
    for (i, data) in threaded {
        assert!(data == once[i], "shot {i} differs on another thread");
    }
    // the people show: the crowd's frame is not the empty stage's
    let empty = f
        .draw(&crowd_shot(&f, &surfaces, &solids, &[], &ball, 1.0), &Paint)
        .img
        .data;
    assert!(empty != once[0]);
}

// ---------------------------------------------------------------- effects

/// Paints as [`Paint`], runs `over` in [`Hooks::over_world`], and keeps the frame there (after `over`).
struct Over<F: Fn(&mut Img<f32>, &View) + Sync> {
    over: F,
    grabbed: Mutex<Option<Img<f32>>>,
}

impl<F: Fn(&mut Img<f32>, &View) + Sync> Over<F> {
    fn new(over: F) -> Over<F> {
        Over {
            over,
            grabbed: Mutex::new(None),
        }
    }
    /// The frame `over_world` left, and the finished picture.
    fn draw(&self, kit: &Kit, shot: &Shot<'_>) -> (Img<f32>, Rgb8) {
        let img = kit.draw(shot, self).img;
        let arr = self
            .grabbed
            .lock()
            .expect("the grab")
            .take()
            .expect("over_world was called");
        (arr, img)
    }
}

impl<F: Fn(&mut Img<f32>, &View) + Sync> Hooks for Over<F> {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
    }
    fn over_world(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, view: &View, _drawn: &[DrawnBall]) {
        (self.over)(arr, view);
        *self.grabbed.lock().expect("the grab") = Some(arr.clone());
    }
}

/// The screen pixels where two pictures differ.
fn differ(a: &Img<f32>, b: &Img<f32>) -> Vec<(usize, usize)> {
    (0..crate::config::W * crate::config::H)
        .filter(|&i| a.data[i * 3..i * 3 + 3] != b.data[i * 3..i * 3 + 3])
        .map(|i| (i % crate::config::W, i / crate::config::W))
        .collect()
}

const SPARK: (V3, usize, f64, f64) = ([255.0, 190.0, 80.0], 40, 2.6, 0.3);

#[test]
fn a_spray_lights_pixels_round_its_point_only_and_its_seed_draws_the_same_sparks() {
    let f = kit(SMALL);
    let surfaces = [top(&f)];
    let at = (100.0, 110.0, 20.0);
    let spray = |seed: u64, dt: f64, flash: bool| {
        Over::new(move |arr: &mut Img<f32>, view: &View| fx::sparks(arr, view, at, dt, seed, SPARK, flash))
            .draw(&f, &shot(&f, middle(&f), &surfaces, &[], PostNow::default()))
    };
    let none =
        Over::new(|_: &mut Img<f32>, _: &View| {}).draw(&f, &shot(&f, middle(&f), &surfaces, &[], PostNow::default()));
    let (a, _) = spray(5, 0.06, false);
    let lit = differ(&a, &none.0);
    assert!(lit.len() >= 20, "{} sparks", lit.len());
    let s = middle(&f).to_screen(at.0, at.1, at.2);
    let far = lit
        .iter()
        .map(|&(x, y)| dmath::hypot(x as f64 - s.0, y as f64 - s.1))
        .fold(0.0, f64::max);
    assert!(far < 25.0, "a spark {far} px from its point");
    // the same seed, the same sparks; another seed, others
    assert!(spray(5, 0.06, false).0.data == a.data);
    assert!(spray(6, 0.06, false).0.data != a.data);
    // the flash: a 3 x 3 white point for the first 0.08 s; nothing once the sparks' life is over
    let (b, _) = spray(5, 0.06, true);
    let (fx_, fy) = (np::f64_to_i64(s.0) as usize, np::f64_to_i64(s.1) as usize);
    assert_eq!(b.px(fx_, fy), &[255.0; 3]);
    assert_eq!(spray(5, 0.31, true).0.data, none.0.data);
    // the picture: two balls at a push, close up, the sparks flying from between them
    let f8 = kit8(SMALL, KitOptions::default());
    let v = f8.view((100.0, 110.0), 2.2, 0.0, (0.0, 0.0));
    let balls = [Ball::new(0, (82.0, 110.0, 20.0)), Ball::new(3, (118.0, 110.0, 20.0))];
    let push = Over::new(|arr: &mut Img<f32>, view: &View| {
        fx::sparks(arr, view, (100.0, 110.0, 20.0), 0.07, 7, SPARK, true);
        fx::sparks(
            arr,
            view,
            (100.0, 110.0, 20.0),
            0.13,
            8,
            ([160.0, 220.0, 255.0], 30, 2.6, 0.3),
            false,
        );
    })
    .draw(&f8, &with_balls(&f8, v, &surfaces, &[], &balls));
    out("sparks_at_a_push", &push.1);
}

/// The test field of the shatters: a raised block 40 units high in the middle (20 to 180), a lower field 40 units
/// down round it.
fn raised(x: f64, y: f64) -> f64 {
    if (20.0..=180.0).contains(&x) && (20.0..=180.0).contains(&y) {
        40.0
    } else {
        -40.0
    }
}

#[test]
fn a_shatter_lands_on_the_raised_block_and_the_lower_field_and_keeps_its_seed() {
    let f = kit(SMALL);
    let fl = f.floor();
    let lift = 0.02 / fl.scale();
    // a K.O. near the raised block's front edge: shards fly off its front to the lower field
    let at = (110.0, 165.0, 60.0);
    let sh = Shatter::new(9, at, fl, &raised, None);
    assert_eq!(sh, Shatter::new(9, at, fl, &raised, None));
    assert!(sh != Shatter::new(10, at, fl, &raised, None));
    assert!(sh.parts_at(-0.1).is_empty());
    let start = sh.parts_at(0.0);
    assert_eq!(start.len(), 24);
    // no shard is ever under the ground under it
    for i in 0..=840 {
        for q in sh.parts_at(i as f64 / 120.0) {
            let g = raised(q.at.0, q.at.1) + lift;
            assert!(q.at.2 >= g - 1e-6, "step {i}: {q:?} under {g}");
        }
    }
    // at the end every shard rests on the ground under it: some on the block, some on the field
    let end = sh.parts_at(6.99);
    let (mut up, mut down) = (0, 0);
    for q in &end {
        let g = raised(q.at.0, q.at.1);
        assert!((q.at.2 - (g + lift)).abs() < 0.05, "{q:?} not resting on {g}");
        if g > 0.0 {
            up += 1;
        } else {
            down += 1;
        }
    }
    assert!(up >= 3 && down >= 3, "{up} on the block, {down} on the field");
    // past the end the shards stay where they came to rest
    assert_eq!(sh.parts_at(99.0), sh.parts_at(7.0));
    // a shard's size is Boxing's (0.10 to 0.22 world units) in floor units
    assert!(start.iter().all(|q| (0.10..=0.22).contains(&(q.size * fl.scale()))));
}

#[test]
fn a_shatter_stays_inside_its_walls() {
    let f = kit(SMALL);
    let fl = f.floor();
    let walls = (80.0, 90.0, 150.0, 160.0);
    let sh = Shatter::new(4, (120.0, 140.0, 60.0), fl, &raised, Some(walls));
    let mut met = 0;
    for i in 0..=840 {
        for q in sh.parts_at(i as f64 / 120.0) {
            assert!(walls.0 <= q.at.0 && q.at.0 <= walls.2, "{q:?}");
            assert!(walls.1 <= q.at.1 && q.at.1 <= walls.3, "{q:?}");
            met += usize::from(q.at.0 == walls.0 || q.at.0 == walls.2 || q.at.1 == walls.1 || q.at.1 == walls.3);
        }
    }
    assert!(met > 0, "no shard reached a wall");
}

#[test]
fn a_shard_that_runs_into_the_side_of_higher_ground_bounces_back() {
    let f = kit(SMALL);
    let fl = f.floor();
    // a pop on the lower field right in front of a high wall of ground: no shard climbs onto it
    let wall = |x: f64, y: f64| {
        if y < 100.0 && (0.0..=200.0).contains(&x) {
            200.0
        } else {
            0.0
        }
    };
    let sh = Shatter::new(2, (100.0, 125.0, 20.0), fl, &wall, None);
    for i in 0..=840 {
        for q in sh.parts_at(i as f64 / 120.0) {
            assert!(
                q.at.1 >= 100.0 || q.at.2 >= 200.0,
                "step {i}: {q:?} inside the high ground"
            );
            assert!(q.at.2 < 150.0, "step {i}: {q:?} climbed");
        }
    }
}

/// The raised stage of the effects' pictures: a block on the field with its top a surface at 40, the lower field
/// at -40 round it.
fn raised_stage(kit: &Kit) -> ([Surface; 2], [Solid; 1]) {
    let _ = kit;
    (
        [
            Surface {
                key: 0,
                h: 40.0,
                rect: Some((20.0, 20.0, 180.0, 180.0)),
                step: 5.0,
            },
            Surface {
                key: 2,
                h: -40.0,
                rect: None,
                step: 6.0,
            },
        ],
        [Solid::block(20.0, 20.0, 180.0, 180.0, -40.0, 40.0, [90.0, 80.0, 110.0])],
    )
}

#[test]
fn a_shatter_is_drawn_over_the_world_and_hidden_behind_a_nearer_wall() {
    let f = kit(SMALL);
    let fl = f.floor();
    let v = f.view((100.0, 150.0), 1.1, 0.0, (0.0, 0.0));
    let (surfaces, solids) = raised_stage(&f);
    let sh = Shatter::new(9, (110.0, 165.0, 60.0), fl, &raised, None);
    let pops = [(&sh, 0.35, [230.0, 60.0, 80.0])];
    let draw = |solids: &[Solid], pops: &[(&Shatter, f64, [f64; 3])]| {
        f.draw(
            &Shot {
                shatters: pops,
                ..shot(&f, v.clone(), &surfaces, solids, PostNow::default())
            },
            &Paint,
        )
        .img
    };
    let with = draw(&solids, &pops);
    let without = draw(&solids, &[]);
    assert!(with.data != without.data);
    out("shatter_over_a_raised_block", &with);
    // a wall right in front of a shatter further back, higher than any shard flies, hides it all
    let back = Shatter::new(9, (100.0, 50.0, 60.0), fl, &raised, None);
    let back_pops = [(&back, 0.35, [230.0, 60.0, 80.0])];
    let wall = [
        solids[0].clone(),
        Solid::block(0.0, 150.0, 200.0, 156.0, -40.0, 400.0, [60.0, 60.0, 70.0]),
    ];
    assert!(draw(&solids, &back_pops).data != draw(&solids, &[]).data);
    assert!(draw(&wall, &back_pops).data == draw(&wall, &[]).data);
}

#[test]
fn the_beam_brightens_the_pool_under_the_spot() {
    let f = kit(PAGE);
    let v = middle(&f);
    let surfaces = [top(&f)];
    let draw = |beam: Option<(f64, V3)>, v: &View| {
        f.draw(
            &shot(
                &f,
                v.clone(),
                &surfaces,
                &[],
                PostNow {
                    beam,
                    ..PostNow::default()
                },
            ),
            &Paint,
        )
    };
    let none = draw(None, &v);
    let boxing = draw(Some((0.10, [255.0, 246.0, 230.0])), &v);
    let strong = draw(Some((0.30, [255.0, 246.0, 230.0])), &v);
    assert_eq!(boxing.report, FrameReport::default());
    // Boxing's default
    assert!(PostNow::default().beam == Some((0.10, [255.0, 246.0, 230.0])));
    let rig = f.rig(SIDES, 0.5);
    let (ax, ay, _) = f.floor().from_world(rig.spot.aim);
    let pool = v.to_screen(ax, ay, 0.0);
    let (l0, l1, l2) = (
        luma(at(&none.img, pool)),
        luma(at(&boxing.img, pool)),
        luma(at(&strong.img, pool)),
    );
    assert!(l1 > l0 && l2 > l1 + 4.0, "{l0} {l1} {l2}");
    // the picture: Boxing's beam over a small floor, the can at the top of the frame
    let g = kit(SMALL);
    let small = [top(&g)];
    out(
        "beam",
        &g.draw(&shot(&g, middle(&g), &small, &[], PostNow::default()), &Paint)
            .img,
    );
    // an ortho view draws no beam
    let o = f.ortho_view((360.0, 320.0), 0.6, (0.0, 0.0));
    assert!(draw(None, &o).img.data == draw(Some((0.3, [255.0; 3])), &o).img.data);
}

#[test]
fn a_trails_head_is_brighter_than_its_tail_and_the_bloom_spreads_it() {
    let f = kit(SMALL);
    let surfaces = [top(&f)];
    let pts: Vec<(f64, f64, f64)> = (0..40)
        .map(|i| {
            let u = i as f64 / 39.0;
            (30.0 + 140.0 * u, 140.0 - 60.0 * u + 25.0 * dmath::sin(3.0 * u), 20.0)
        })
        .collect();
    let s = shot(&f, middle(&f), &surfaces, &[], PostNow::default());
    let (a, img) =
        Over::new(|arr: &mut Img<f32>, view: &View| fx::trail(arr, view, &pts, 26.0, [255.0, 90.0, 60.0], 1.0))
            .draw(&f, &s);
    let (b, plain) = Over::new(|_: &mut Img<f32>, _: &View| {}).draw(&f, &s);
    let v = middle(&f);
    let lum = |arr: &Img<f32>, p: (f64, f64, f64)| {
        let s = v.to_screen(p.0, p.1, p.2);
        let px = arr.px(s.0 as usize, s.1 as usize);
        luma([f64::from(px[0]), f64::from(px[1]), f64::from(px[2])])
    };
    let (tail, head) = (lum(&a, pts[2]) - lum(&b, pts[2]), lum(&a, pts[37]) - lum(&b, pts[37]));
    assert!(head > tail * 2.0 && head > 100.0, "head {head}, tail {tail}");
    // where the capsules did not reach, the bloom still brightens the finished picture
    let touched: std::collections::BTreeSet<(usize, usize)> = differ(&a, &b).into_iter().collect();
    assert!(touched.len() > 200);
    let spread = (0..crate::config::W * crate::config::H)
        .map(|i| (i % crate::config::W, i / crate::config::W))
        .filter(|p| !touched.contains(p))
        .filter(|&(x, y)| {
            let (p, q) = (img.px(x, y), plain.px(x, y));
            p.iter().zip(q).map(|(u, w)| i32::from(*u) - i32::from(*w)).sum::<i32>() > 6
        })
        .count();
    assert!(spread > 100, "{spread} pixels lit by the bloom");
    // nothing for no points or no fade
    let (c, _) = Over::new(|arr: &mut Img<f32>, view: &View| {
        fx::trail(arr, view, &[], 26.0, [255.0; 3], 1.0);
        fx::trail(arr, view, &pts, 26.0, [255.0; 3], 0.0);
    })
    .draw(&f, &s);
    assert!(c.data == b.data);
    out("trail", &img);
}

/// An LED face on a glowing panel: `text` on the quad, its cells drawn as an item sorted in front of the panel.
struct Led {
    quad: [(f64, f64, f64); 4],
    text: &'static str,
    cols: usize,
    scroll: i64,
    grabbed: Mutex<Option<Img<f32>>>,
}

const LIT: V3 = [250.0, 240.0, 90.0];
const OFF: V3 = [30.0, 20.0, 40.0];

impl Hooks for Led {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
    }
    fn items(&self, _view: &View) -> Vec<Item> {
        let (x, y, h) = self.quad[0];
        vec![Item {
            at: (x, y + 1.0, h),
            key: 1,
        }]
    }
    fn draw_item(&self, _item: &Item, fr: &mut Frame, view: &View, _rig: &Rig) {
        fx::led_panel(fr, view, self.quad, self.text, self.cols, self.scroll, LIT, OFF);
    }
    fn over_world(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, _view: &View, _drawn: &[DrawnBall]) {
        *self.grabbed.lock().expect("the grab") = Some(arr.clone());
    }
}

#[test]
fn an_led_panels_lit_cells_of_a_match_the_glyph() {
    let f = kit(SMALL);
    let v = middle(&f);
    let surfaces = [top(&f)];
    // 7 cells across and 9 up (square cells): the glyph's 5 x 7 in the middle
    let h = 9.0 * 60.0 / 7.0;
    let quad = [(70.0, 60.0, 0.0), (130.0, 60.0, 0.0), (130.0, 60.0, h), (70.0, 60.0, h)];
    let panel = [Solid::panel(70.0, 60.0, 130.0, 60.0, 0.0, h, [20.0, 20.0, 30.0]).glowing([10.0, 10.0, 20.0])];
    let led = Led {
        quad,
        text: "A",
        cols: 7,
        scroll: 0,
        grabbed: Mutex::new(None),
    };
    f.draw(&shot(&f, v.clone(), &surfaces, &panel, PostNow::default()), &led);
    let arr = led.grabbed.lock().expect("the grab").take().expect("drawn");
    let glyph = crate::font::glyph('A').expect("the font has A");
    let mut lit = 0;
    for cy in 0..9usize {
        for cx in 0..7usize {
            let (u, w) = ((cx as f64 + 0.5) / 7.0, 1.0 - (cy as f64 + 0.5) / 9.0);
            let s = v.to_screen(70.0 + 60.0 * u, 60.0, h * w);
            let got = arr.px(s.0 as usize, s.1 as usize);
            let on = (1..8).contains(&cy) && (1..6).contains(&cx) && glyph[cy - 1][cx - 1];
            let want = if on { LIT } else { OFF };
            assert_eq!(got, &want.map(|c| c as f32), "cell ({cx}, {cy})");
            lit += usize::from(on);
        }
    }
    assert_eq!(lit, glyph.iter().flatten().filter(|&&b| b).count());
    // scrolled by one cell the letter moves one cell left
    let led1 = Led {
        scroll: 1,
        grabbed: Mutex::new(None),
        ..led
    };
    f.draw(&shot(&f, v.clone(), &surfaces, &panel, PostNow::default()), &led1);
    let arr = led1.grabbed.lock().expect("the grab").take().expect("drawn");
    for (row, cy) in glyph.iter().zip(1..8usize) {
        for (&on, cx) in row.iter().zip(0..5usize) {
            let (u, w) = ((cx as f64 + 0.5) / 7.0, 1.0 - (cy as f64 + 0.5) / 9.0);
            let s = v.to_screen(70.0 + 60.0 * u, 60.0, h * w);
            let want = if on { LIT } else { OFF };
            assert_eq!(arr.px(s.0 as usize, s.1 as usize), &want.map(|c| c as f32));
        }
    }
}

#[test]
fn a_large_led_wall_shows_its_words_line_by_line_and_hides_behind_a_nearer_block() {
    let f = kit(PAGE);
    let v = f.view((360.0, 300.0), 0.8, 0.0, (0.0, 0.0));
    let surfaces = [top(&f)];
    // a wall across the back of the floor, 90 cells across: two lines
    let quad = [
        (60.0, 40.0, 0.0),
        (660.0, 40.0, 0.0),
        (660.0, 40.0, 200.0),
        (60.0, 40.0, 200.0),
    ];
    let wall = Solid::panel(60.0, 40.0, 660.0, 40.0, 0.0, 200.0, [20.0, 20.0, 30.0]).glowing([8.0, 6.0, 20.0]);
    let led = Led {
        quad,
        text: "K.O.\nTRUMPET WINS",
        cols: 90,
        scroll: 0,
        grabbed: Mutex::new(None),
    };
    let img = f
        .draw(
            &shot(
                &f,
                v.clone(),
                &surfaces,
                std::slice::from_ref(&wall),
                PostNow::default(),
            ),
            &led,
        )
        .img;
    let arr = led.grabbed.lock().expect("the grab").take().expect("drawn");
    let lit_px = (0..crate::config::W * crate::config::H)
        .filter(|&i| arr.data[i * 3..i * 3 + 3] == LIT.map(|c| c as f32))
        .count();
    assert!(lit_px > 400, "{lit_px} lit pixels");
    out("led_wall", &img);
    // a block in front of the wall hides the cells behind it
    let block = Solid::block(300.0, 200.0, 420.0, 260.0, 0.0, 400.0, [120.0, 110.0, 100.0]);
    let led2 = Led {
        grabbed: Mutex::new(None),
        ..led
    };
    f.draw(
        &shot(&f, v.clone(), &surfaces, &[wall, block], PostNow::default()),
        &led2,
    );
    let hidden = led2.grabbed.lock().expect("the grab").take().expect("drawn");
    let lit2 = (0..crate::config::W * crate::config::H)
        .filter(|&i| hidden.data[i * 3..i * 3 + 3] == LIT.map(|c| c as f32))
        .count();
    assert!(lit2 < lit_px, "{lit2} of {lit_px}");
}

/// Glows filed at a point by the hook.
struct Glowing(Option<(f64, f64)>);

impl Hooks for Glowing {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
    }
    fn glows(&self, fr: &mut Frame, _view: &View, _drawn: &[DrawnBall]) {
        if let Some((x, y)) = self.0 {
            fr.glow(x, y, 14.0, [255.0, 140.0, 60.0], 0.9);
        }
    }
}

#[test]
fn a_glow_brightens_its_point_after_the_bloom() {
    let f = kit(SMALL);
    let surfaces = [top(&f)];
    let s = shot(&f, middle(&f), &surfaces, &[], PostNow::default());
    let p = (180.0, 420.0);
    let lit = f.draw(&s, &Glowing(Some(p))).img;
    let dark = f.draw(&s, &Glowing(None)).img;
    assert!(luma(at(&lit, p)) > luma(at(&dark, p)) + 30.0);
    // and only round it
    assert!(at(&lit, (40.0, 120.0)) == at(&dark, (40.0, 120.0)));
}

#[test]
fn the_attack_lights_join_the_rig_and_light_the_surfaces_and_solids() {
    let f = kit(SMALL);
    let fl = f.floor();
    let surfaces = [top(&f)];
    let solids = [Solid::block(
        120.0,
        80.0,
        150.0,
        110.0,
        0.0,
        30.0,
        [160.0, 160.0, 160.0],
    )];
    let mut fls = Flares::new(4, 3.0);
    let pos = fl.to_world(100.0, 100.0, 25.0);
    fls.add(0.0, pos, [255.0, 30.0, 30.0], 2.0, 1.0, 0.03, 0.25, 1.0);
    let base = shot(&f, middle(&f), &surfaces, &solids, PostNow::default());
    let g = |s: &Shot<'_>| Over::new(|_: &mut Img<f32>, _: &View| {}).draw(&f, s).0;
    let plain = g(&base);
    let flared = g(&Shot {
        flares: Some((&fls, 0.1)),
        ..shot(&f, middle(&f), &surfaces, &solids, PostNow::default())
    });
    let v = middle(&f);
    let red = |arr: &Img<f32>, p: (f64, f64, f64)| {
        let s = v.to_screen(p.0, p.1, p.2);
        let px = arr.px(s.0 as usize, s.1 as usize);
        f64::from(px[0]) - f64::from(px[2])
    };
    // the floor under it and the block's top beside it redden
    assert!(red(&flared, (100.0, 100.0, 0.0)) > red(&plain, (100.0, 100.0, 0.0)) + 20.0);
    assert!(red(&flared, (125.0, 95.0, 30.0)) > red(&plain, (125.0, 95.0, 30.0)) + 10.0);
    // the shot's own rig is not changed
    assert_eq!(base.rig.points.len(), 2);
}

#[test]
fn particles_bursts_and_fringes_draw_in_both_kinds_of_view() {
    let f = kit(SMALL);
    let fl = f.floor();
    let surfaces = [top(&f)];
    let pos = fl.to_world(100.0, 100.0, 20.0);
    let mut pa = Particles::new(3, 600);
    pa.emit(0.0, pos, "sparks", &crate::fx::Emit::default());
    let mut bu = Bursts::new(3, 7.0, 9.0, 2);
    bu.add(0.0, pos, [255.0, 200.0, 120.0], 1.5, None, true);
    for v in [middle(&f), f.ortho_view((100.0, 100.0), 1.6, (0.0, 0.0))] {
        let s = v.to_screen(100.0, 100.0, 20.0);
        let near = |a: &Rgb8, b: &Rgb8| {
            let mut n = 0;
            for y in 0..crate::config::H {
                for x in 0..crate::config::W {
                    if a.px(x, y) != b.px(x, y) {
                        assert!(
                            dmath::hypot(x as f64 - s.0, y as f64 - s.1) < 120.0,
                            "({x}, {y}) far from {s:?}"
                        );
                        n += 1;
                    }
                }
            }
            n
        };
        let draw = |particles, bursts, fringes: &[(f64, f64, f64, f64, f64)]| {
            f.draw(
                &Shot {
                    particles,
                    bursts,
                    fringes,
                    ..shot(&f, v.clone(), &surfaces, &[], PostNow::default())
                },
                &Paint,
            )
            .img
        };
        let none = draw(None, None, &[]);
        assert!(near(&draw(Some((&pa, 0.15)), None, &[]), &none) > 10, "particles");
        assert!(near(&draw(None, Some((&bu, 0.01)), &[]), &none) > 10, "bursts");
        assert!(
            near(&draw(None, None, &[(s.0, s.1, 30.0, 3.0, 1.0)]), &none) > 10,
            "fringes"
        );
        if v.is_ortho() {
            // the stand-in camera puts a particle's point where the ortho view does
            let cam = v.fx_cam();
            for h in [0.0, 20.0, 40.0] {
                let p = cam.wp(&[fl.to_world(130.0, 70.0, h)])[0];
                let q = v.to_screen(130.0, 70.0, h);
                assert!((p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01, "{p:?} {q:?}");
            }
        }
    }
}

#[test]
fn held_sign_holds_the_name_over_the_head() {
    let mut img = Rgb8::new(crate::config::W, crate::config::H, 3);
    fx::held_sign(&mut img, "@fan", (180.0, 300.0), 4.0, [180.0, 60.0, 60.0], [1.0; 3]);
    let mut above = 0;
    for y in 0..crate::config::H {
        for x in 0..crate::config::W {
            if img.px(x, y) != [0, 0, 0] {
                assert!(y < 310, "({x}, {y})");
                above += usize::from(y < 296);
            }
        }
    }
    assert!(above > 100, "{above}");
}

#[test]
fn effects_draw_the_same_bytes_on_four_threads() {
    let f = kit8(SMALL, KitOptions::default());
    let fl = f.floor();
    let (surfaces, solids) = raised_stage(&f);
    let sh: Vec<Shatter> = (0..3)
        .map(|k| {
            Shatter::new(
                k,
                (70.0 + 30.0 * k as f64, 120.0, 60.0),
                fl,
                &raised,
                Some((0.0, 0.0, 200.0, 200.0)),
            )
        })
        .collect();
    let mut fls = Flares::new(4, 3.0);
    fls.add(
        0.0,
        fl.to_world(100.0, 100.0, 60.0),
        [255.0, 40.0, 200.0],
        2.0,
        1.0,
        0.03,
        0.25,
        1.0,
    );
    let mut pa = Particles::new(5, 600);
    pa.emit(
        0.0,
        fl.to_world(90.0, 110.0, 60.0),
        "glass",
        &crate::fx::Emit::default(),
    );
    let mut bu = Bursts::new(3, 7.0, 9.0, 2);
    bu.add(
        0.0,
        fl.to_world(110.0, 120.0, 60.0),
        [255.0, 200.0, 120.0],
        1.5,
        None,
        true,
    );
    let pts: Vec<(f64, f64, f64)> = (0..20).map(|i| (20.0 + 8.0 * i as f64, 170.0, 30.0)).collect();
    let quad = [
        (60.0, 60.0, 40.0),
        (140.0, 60.0, 40.0),
        (140.0, 60.0, 100.0),
        (60.0, 60.0, 100.0),
    ];
    let fx_hooks = Over::new(|arr: &mut Img<f32>, view: &View| {
        fx::sparks(arr, view, (100.0, 120.0, 60.0), 0.05, 3, SPARK, true);
        fx::trail(arr, view, &pts, 20.0, [80.0, 140.0, 255.0], 0.8);
    });
    struct All<'a, F: Fn(&mut Img<f32>, &View) + Sync>(&'a Over<F>, [(f64, f64, f64); 4]);
    impl<F: Fn(&mut Img<f32>, &View) + Sync> Hooks for All<'_, F> {
        fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
            Paint.surface(key, px, out);
        }
        fn items(&self, _view: &View) -> Vec<Item> {
            vec![Item {
                at: (100.0, 61.0, 70.0),
                key: 0,
            }]
        }
        fn draw_item(&self, _item: &Item, fr: &mut Frame, view: &View, _rig: &Rig) {
            fx::led_panel(fr, view, self.1, "WIN", 20, 1, LIT, OFF);
        }
        fn over_world(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, view: &View, _drawn: &[DrawnBall]) {
            (self.0.over)(arr, view);
        }
    }
    let hooks = All(&fx_hooks, quad);
    let views: Vec<View> = (0..8)
        .map(|i| {
            if i % 2 == 0 {
                f.view((100.0, 110.0), 0.8 + 0.2 * i as f64, 5.0 * i as f64, (0.5, -0.5))
            } else {
                f.ortho_view((100.0, 110.0), 1.0 + 0.2 * i as f64, (1.0, 0.0))
            }
        })
        .collect();
    let draw = |i: usize| {
        let pops: Vec<(&Shatter, f64, [f64; 3])> =
            sh.iter().map(|s| (s, 0.1 * i as f64, [200.0, 80.0, 120.0])).collect();
        let t = 0.05 + 0.04 * i as f64;
        f.draw(
            &Shot {
                shatters: &pops,
                sparks: &[fx::Spray {
                    at: (60.0, 90.0, 40.0),
                    dt: 0.03 * i as f64,
                    seed: i as u64,
                    spark: SPARK,
                    flash: i.is_multiple_of(2),
                }],
                flares: Some((&fls, t)),
                particles: Some((&pa, t)),
                bursts: Some((&bu, 0.01 * i as f64)),
                fringes: &[(150.0, 300.0, 20.0, 2.0, 0.8)],
                ..shot(&f, views[i].clone(), &surfaces, &solids, PostNow::default())
            },
            &hooks,
        )
        .img
        .data
    };
    let once: Vec<Vec<u8>> = (0..views.len()).map(draw).collect();
    let mut threaded: Vec<(usize, Vec<u8>)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4)
            .map(|w| {
                let draw = &draw;
                let n = views.len();
                s.spawn(move || {
                    (0..n)
                        .rev()
                        .filter(|i| i % 4 == w)
                        .map(|i| (i, draw(i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("a thread")).collect()
    });
    threaded.sort_by_key(|(i, _)| *i);
    for (i, data) in threaded {
        assert!(data == once[i], "shot {i} differs on another thread");
    }
}

#[test]
fn filed_sparks_are_drawn_over_the_shatters_glass() {
    let f = kit(SMALL);
    let v = f.view((100.0, 150.0), 1.1, 0.0, (0.0, 0.0));
    let (surfaces, solids) = raised_stage(&f);
    let at = (110.0, 165.0, 60.0);
    let sh = Shatter::new(9, at, f.floor(), &raised, None);
    let pops = [(&sh, 0.02, [230.0, 60.0, 80.0])];
    let spray = [fx::Spray {
        at,
        dt: 0.02,
        seed: 5,
        spark: SPARK,
        flash: true,
    }];
    let filed = |pops: &[(&Shatter, f64, [f64; 3])]| {
        f.draw(
            &Shot {
                shatters: pops,
                sparks: &spray,
                ..shot(&f, v.clone(), &surfaces, &solids, PostNow::default())
            },
            &Paint,
        )
        .img
    };
    let hooked = |pops: &[(&Shatter, f64, [f64; 3])]| {
        let over = Over::new(move |arr: &mut Img<f32>, view: &View| fx::sparks(arr, view, at, 0.02, 5, SPARK, true));
        let shot = Shot {
            shatters: pops,
            ..shot(&f, v.clone(), &surfaces, &solids, PostNow::default())
        };
        over.draw(&f, &shot).1
    };
    // no shatter: a filed spray is the spray drawn in `over_world`
    assert!(filed(&[]).data == hooked(&[]).data);
    // over a shatter just after its pop, the filed spray's white flash stays on top of the glass; drawn in
    // `over_world` the glass covers it
    let (a, b) = (filed(&pops), hooked(&pops));
    assert!(a.data != b.data);
    let s = v.to_screen(at.0, at.1, at.2);
    let (x, y) = (s.0 as usize, s.1 as usize);
    let sum = |img: &Rgb8| img.px(x, y).iter().map(|&c| u32::from(c)).sum::<u32>();
    assert!(sum(&a) > sum(&b), "{:?} {:?}", a.px(x, y), b.px(x, y));
    out("sparks_over_the_glass", &a);
}

#[test]
fn a_shatter_asked_far_past_its_end_is_where_the_shards_came_to_rest() {
    let f = kit(SMALL);
    let sh = Shatter::new(9, (110.0, 165.0, 60.0), f.floor(), &raised, None);
    let rest = sh.parts_at(7.0);
    assert_eq!(rest.len(), 24);
    assert!(sh.parts_at(0.0) != rest);
    for since in [8.0, 7.7e16, 1e17, 1e300, f64::MAX, f64::INFINITY] {
        assert_eq!(sh.parts_at(since), rest, "{since}");
    }
    assert!(sh.parts_at(f64::NEG_INFINITY).is_empty());
    assert!(sh.parts_at(f64::NAN).is_empty());
}

#[test]
fn an_led_panel_holds_its_columns_and_takes_any_scroll() {
    let f = kit(SMALL);
    let v = middle(&f);
    let surfaces = [top(&f)];
    // a thin strip: as many columns as asked would never end; held to 4096 across, a few dozen rows
    let quad = [
        (40.0, 60.0, 0.0),
        (160.0, 60.0, 0.0),
        (160.0, 60.0, 1.0),
        (40.0, 60.0, 1.0),
    ];
    let panel = [Solid::panel(40.0, 60.0, 160.0, 60.0, 0.0, 1.0, [20.0, 20.0, 30.0])];
    for (cols, scroll) in [(usize::MAX, 0), (7, i64::MAX), (7, i64::MIN), (usize::MAX, i64::MAX)] {
        let led = Led {
            quad,
            text: "AB",
            cols,
            scroll,
            grabbed: Mutex::new(None),
        };
        f.draw(&shot(&f, v.clone(), &surfaces, &panel, PostNow::default()), &led);
        let arr = led.grabbed.lock().expect("the grab").take().expect("drawn");
        if scroll != 0 {
            // scrolled past either end: every cell dark
            let lit = LIT.map(|c| c as f32);
            assert!(arr.data.chunks(3).all(|px| px != lit), "{cols} {scroll}");
        }
    }
}

/// Paints as [`Paint`] and keeps the picture `after_grade` is given.
struct Graded(Mutex<Option<Pic>>);

impl Hooks for Graded {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Paint.surface(key, px, out);
    }
    fn after_grade(&self, img: &mut Pic, _view: &View, _drawn: &[DrawnBall]) {
        *self.0.lock().expect("the grab") = Some(img.clone());
    }
}

#[test]
fn the_fringes_come_before_the_bursts_as_in_boxings_post_fx() {
    let f = kit(SMALL);
    let surfaces = [top(&f)];
    let v = middle(&f);
    let pos = f.floor().to_world(100.0, 100.0, 20.0);
    let mut bu = Bursts::new(3, 7.0, 9.0, 2);
    bu.add(0.0, pos, [255.0, 200.0, 120.0], 1.5, None, true);
    let s = v.to_screen(100.0, 100.0, 20.0);
    let fringes = [(s.0, s.1, 30.0, 3.0, 1.0)];
    let g = Graded(Mutex::new(None));
    let got = f
        .draw(
            &Shot {
                bursts: Some((&bu, 0.01)),
                fringes: &fringes,
                ..shot(&f, v.clone(), &surfaces, &[], PostNow::default())
            },
            &g,
        )
        .img;
    let graded = g.0.into_inner().expect("the grab").expect("after_grade was called");
    let cam = v.fx_cam();
    // Boxing's `post_fx`: the fringe, then the bursts
    let mut boxing = graded.clone();
    boxing.fringe(s.0, s.1, 30.0, 3.0, 1.0);
    boxing.bursts(&bu, &cam, 0.01);
    assert!(got.data == boxing.to_bytes().data);
    // the other order is another picture (the fringe would split the burst's starburst)
    let mut other = graded;
    other.bursts(&bu, &cam, 0.01);
    other.fringe(s.0, s.1, 30.0, 3.0, 1.0);
    assert!(got.data != other.to_bytes().data);
}

// ---------------------------------------------------------------- text and panels

/// Boxing's two-fighter HUD on a grey frame (the right fighter's single ability row as given), for the text helpers
/// to be held against.
fn boxing_hud(left: &crate::ui::Fighter, right_row: crate::ui::AbilityRow) -> (Rgb8, crate::ui::Hud) {
    use crate::ui::{Fighter, HudOptions, fight_hud};
    let mut img: Rgb8 = Img::filled(360, 640, &[128, 128, 128]);
    let right = Fighter::new("TROMBONE", [120.0, 240.0, 184.0], 35.0);
    let rows_l = [crate::ui::AbilityRow::new("A")];
    let rows_r = [right_row];
    let hud = fight_hud(
        &mut img,
        &mut text::DrawLog::new(),
        left,
        &right,
        Some([&rows_l, &rows_r]),
        &HudOptions::default(),
    );
    (img, hud)
}

/// The kit's bar drawn over Boxing's own at `rect` leaves it as it was (Boxing's bar covers every pixel of the bar
/// and its frame but the frame's top row, where Boxing's labels over the bar drop their shadow after it) and draws
/// that row in ink.
fn is_boxings_bar(ours: &Rgb8, img: &Rgb8, (x0, y0, x1, y1): (i32, i32, i32, i32)) -> bool {
    let u = |v: i32| v as usize;
    let top = (u(x0 - 1)..u(x1 + 1)).all(|x| ours.px(x, u(y0 - 1)) == crate::ui::INK);
    let rest = (u(y0)..u(y1 + 1)).all(|y| (u(x0 - 1)..u(x1 + 1)).all(|x| ours.px(x, y) == img.px(x, y)));
    let outside = (0..640).all(|y| {
        (0..360).all(|x| {
            let inside = (u(x0 - 1)..u(x1 + 1)).contains(&x) && (u(y0 - 1)..u(y1 + 1)).contains(&y);
            inside || ours.px(x, y) == img.px(x, y)
        })
    });
    top && rest && outside
}

#[test]
fn a_bar_is_boxings_hp_bar_at_its_rectangle() {
    use crate::ui::{AbilityRow, Fighter};
    // the left bar: 60 HP of 100 with the trail at 80
    let mut left = Fighter::new("FLUTE", [222.0, 232.0, 246.0], 60.0);
    left.trail = Some(80.0);
    let (img, hud) = boxing_hud(&left, AbilityRow::new("B"));
    let (xa, xb, y0, y1) = hud.bars[0];
    let mut ours = img.clone();
    let mut log = text::DrawLog::new();
    text::bar(&mut ours, &mut log, (xa, y0, xb, y1), 0.6, 0.8, [222, 232, 246], None);
    assert!(is_boxings_bar(&ours, &img, (xa, y0, xb, y1)), "the left bar");
    assert_eq!(
        (
            log.boxes[0].x0,
            log.boxes[0].y0,
            log.boxes[0].x1,
            log.boxes[0].y1,
            log.boxes[0].kind
        ),
        (xa - 1, y0 - 1, xb + 1, y1 + 1, text::Kind::Panel)
    );
    // the right bar fills from its right end: 35 HP, no trail
    let (xa, xb, y0, y1) = hud.bars[1];
    let mut ours = img.clone();
    text::bar_from_right(&mut ours, &mut log, (xa, y0, xb, y1), 0.35, 0.0, [120, 240, 184], None);
    assert!(is_boxings_bar(&ours, &img, (xa, y0, xb, y1)), "the right bar");
    // low: 20 HP at t = 1/8 s, where Boxing's pulse is 1 and its colour [255, 96, 52]
    let mut low = Fighter::new("FLUTE", [222.0, 232.0, 246.0], 20.0);
    low.t = 0.125;
    let (img, hud) = boxing_hud(&low, AbilityRow::new("B"));
    let (xa, xb, y0, y1) = hud.bars[0];
    let mut ours = img.clone();
    text::bar(
        &mut ours,
        &mut log,
        (xa, y0, xb, y1),
        0.2,
        0.0,
        [222, 232, 246],
        Some([255, 96, 52]),
    );
    assert!(is_boxings_bar(&ours, &img, (xa, y0, xb, y1)), "the low bar");
    // out of range and not a number: empty and full; an empty rectangle draws nothing
    let mut a = img.clone();
    text::bar(
        &mut a,
        &mut log,
        (xa, y0, xb, y1),
        f64::NAN,
        -1.0,
        [222, 232, 246],
        None,
    );
    assert_eq!(a.px((xa + 2) as usize, (y0 + 2) as usize), &[40, 30, 52]);
    text::bar(&mut a, &mut log, (xa, y0, xb, y1), 7.0, 0.0, [222, 232, 246], None);
    assert_eq!(a.px((xb - 2) as usize, (y0 + 2) as usize), &[222, 232, 246]);
    let mut b = img.clone();
    text::bar(&mut b, &mut log, (10, 10, 10, 20), 0.5, 0.5, [222, 232, 246], None);
    assert!(b == img);
    // partly off the picture: cut, never wrapped round to the far side
    let mut c: Rgb8 = Img::filled(360, 640, &[128, 128, 128]);
    text::bar(&mut c, &mut log, (-40, -3, 30, 3), 0.8, 0.8, [222, 232, 246], None);
    assert_eq!(c.px(359, 0), &[128, 128, 128]);
    assert_eq!(c.px(359, 639), &[128, 128, 128]);
    assert_eq!(c.px(0, 1), &[222, 232, 246]);
}

#[test]
fn a_lit_pill_is_boxings_ability_pill_and_centres_its_text() {
    use crate::ui::{AbilityRow, Fighter};
    // a row named by spaces draws no letters: lit, its pill alone; locked, nothing
    let row = |on: bool| AbilityRow {
        unlocked: on,
        glow: if on { 1.0 } else { 0.0 },
        ..AbilityRow::new("   ")
    };
    let left = Fighter::new("FLUTE", [222.0, 232.0, 246.0], 100.0);
    let (lit, hud) = boxing_hud(&left, row(true));
    let (bare, _) = boxing_hud(&left, row(false));
    assert!(lit != bare);
    // Boxing's pill round the right fighter's row (its text box from `Hud::rows`): three pixels past the text each
    // side, a row above it and two below
    let (x0, y0, x1, _) = hud.rows.expect("rows")[1][0];
    let rect = (x0 - 3, y0 - 1, x1 + 3, y0 + 9);
    let mut ours = bare.clone();
    let mut log = text::DrawLog::new();
    text::pill(&mut ours, &mut log, rect, "", [120, 240, 184], 1.0);
    assert!(ours == lit, "the pill's body is Boxing's");
    // unlit: no pill
    let mut dark = bare.clone();
    text::pill(&mut dark, &mut log, rect, "", [120, 240, 184], 0.0);
    assert!(dark == bare);
    // the text is centred and, lit, white-hot with a deep outline of the colour
    let mut img: Rgb8 = Img::filled(360, 640, &[128, 128, 128]);
    let mut log = text::DrawLog::new();
    text::pill(&mut img, &mut log, (100, 200, 160, 212), "LV2", [120, 240, 184], 1.0);
    let m = crate::font::text_mask("LV2", 1);
    let (tx, ty) = (100 + (60 - 17) / 2, 200 + (12 - 7) / 2);
    let (mx, my) = (0..m.w)
        .flat_map(|x| (0..m.h).map(move |y| (x, y)))
        .find(|&(x, y)| m.px(x, y)[0] != 0)
        .expect("a set pixel");
    assert_eq!(img.px(tx as usize + mx, ty as usize + my), &[255, 250, 232]);
    let ol = [120.0 * 0.38, 240.0 * 0.38, 184.0 * 0.38].map(|v: f64| v as u8);
    assert_eq!(img.px(tx as usize + mx - 1, ty as usize + my), &ol);
    let noted: Vec<_> = log.boxes.iter().map(|b| (b.x0, b.y0, b.x1, b.y1, b.kind)).collect();
    assert_eq!(
        noted,
        [
            (99, 199, 161, 213, text::Kind::Panel),
            (tx, ty, tx + 17, ty + 7, text::Kind::Label)
        ]
    );
}

#[test]
fn a_pip_is_an_inked_dot_lit_by_its_colour() {
    let grey = || -> Rgb8 { Img::filled(60, 60, &[128, 128, 128]) };
    let col = [120, 240, 184];
    // centred half a row down, so the pixel 4.5 px to the right of the centre lies on the ring alone
    let c = (30.0, 30.5);
    let (mut on, mut off) = (grey(), grey());
    text::pip(&mut on, c, 4.0, col, 1.0);
    text::pip(&mut off, c, 4.0, col, 0.0);
    // the middle: Boxing's lit pip colour (col x 0.9 + 30) or its unlit [70, 64, 88]
    assert_eq!(on.px(30, 30), &[138, 246, 195]);
    assert_eq!(off.px(30, 30), &[70, 64, 88]);
    // lit at the top (col x 0.9 + 60), shaded at the bottom (col x 0.55 + 6)
    assert_eq!(on.px(30, 27), &[168, 255, 225]);
    assert_eq!(on.px(30, 33), &[72, 138, 107]);
    // the ink ring, a pixel wide, outside the fill
    assert_eq!(on.px(34, 30), &crate::ui::INK);
    assert_eq!(off.px(34, 30), &crate::ui::INK);
    // the halo: lit, a pixel past the ring brightens toward the colour; unlit, untouched
    assert!(on.px(35, 30)[1] > 128);
    assert_eq!(off.px(35, 30), &[128, 128, 128]);
    // far off untouched; nothing for a radius of 0, a point that is not a number, or off the picture
    assert_eq!(on.px(30, 40), &[128, 128, 128]);
    let mut none = grey();
    text::pip(&mut none, c, 0.0, col, 1.0);
    text::pip(&mut none, (f64::NAN, 30.0), 3.0, col, 1.0);
    text::pip(&mut none, (-100.0, 900.0), 3.0, col, 1.0);
    assert!(none == grey());
}

#[test]
fn glow_add_is_boxings_glow_on_the_bytes() {
    let mut img: Rgb8 = Img::filled(360, 640, &[20, 30, 40]);
    for (i, v) in img.data.iter_mut().enumerate() {
        *v = (i % 200) as u8;
    }
    let base = img.clone();
    // Boxing's add_glow on a float copy, then cut to bytes
    let mut f: Img<f64> = Img {
        w: base.w,
        h: base.h,
        c: 3,
        data: base.data.iter().map(|&v| f64::from(v)).collect(),
    };
    crate::raster::add_glow(&mut f, 100.4, 7.6, 18.0, [255.0, 200.0, 90.0], 0.8);
    crate::raster::add_glow(&mut f, 355.0, 300.0, 70.0, [90.0, 200.0, 255.0], 1.3);
    text::glow_add(&mut img, (100.4, 7.6), 18.0, [255, 200, 90], 0.8);
    text::glow_add(&mut img, (355.0, 300.0), 70.0, [90, 200, 255], 1.3);
    let want: Vec<u8> = f.data.iter().map(|&v| np::clip_u8(v)).collect();
    assert!(img.data == want);
    assert!(img != base);
    // nothing for k 0, a radius not above 0, a point that is not a number, or off the picture
    let mut same = base.clone();
    text::glow_add(&mut same, (100.0, 100.0), 10.0, [255, 255, 255], 0.0);
    for r in [0.0, -3.0, f64::NAN] {
        text::glow_add(&mut same, (100.0, 100.0), r, [255, 255, 255], 1.0);
    }
    text::glow_add(&mut same, (f64::NAN, 100.0), 10.0, [255, 255, 255], 1.0);
    text::glow_add(&mut same, (-500.0, 100.0), 10.0, [255, 255, 255], 1.0);
    assert!(same == base);
    // a radius just above 0 is still a glow of 1 px
    text::glow_add(&mut same, (100.0, 100.0), 0.2, [255, 255, 255], 1.0);
    assert!(same != base);
}

#[test]
fn panel_clear_is_boxings_panel_at_alpha_1_and_shows_the_picture_under_it() {
    let picture = || -> Rgb8 {
        let mut img: Rgb8 = Img::filled(360, 640, &[0, 0, 0]);
        for (i, v) in img.data.iter_mut().enumerate() {
            *v = (i * 7 % 251) as u8;
        }
        img
    };
    let (fill, edge) = (text::PANEL_FILL, text::PANEL_EDGE);
    for rect in [
        (3, 2, 13, 9),
        (40, 50, 42, 52),
        (40, 50, 43, 52),
        (40, 50, 42, 55),
        (0, 0, 3, 3),
        (300, 600, 360, 640),
        (350, 630, 380, 660),
    ] {
        let (mut a, mut b) = (picture(), picture());
        let (mut la, mut lb) = (text::DrawLog::new(), text::DrawLog::new());
        text::panel(&mut a, &mut la, rect.0, rect.1, rect.2 - 1, rect.3 - 1, fill, edge);
        text::panel_clear(&mut b, &mut lb, rect, fill, 1.0, edge);
        assert!(a == b, "{rect:?}");
        assert_eq!(la, lb, "{rect:?}");
    }
    // at a half: the fill shows the picture under it, the edge and the lit line are solid, outside is untouched
    let base = picture();
    let mut img = base.clone();
    text::panel_clear(
        &mut img,
        &mut text::DrawLog::new(),
        (100, 100, 200, 160),
        fill,
        0.5,
        edge,
    );
    let p = base.px(150, 130);
    let want: Vec<u8> = (0..3)
        .map(|c| np::f64_to_u8(f64::from(p[c]) * 0.5 + f64::from(fill[c]) * 0.5))
        .collect();
    assert_eq!(img.px(150, 130), &want[..]);
    assert_eq!(img.px(100, 130), &edge);
    assert_eq!(img.px(199, 159), &edge);
    assert_eq!(img.px(150, 101), &[40, 50, 84]);
    // the shadow, below the box and two pixels right of it
    let s = base.px(201, 161);
    let want: Vec<u8> = (0..3)
        .map(|c| np::f64_to_u8(f64::from(s[c]) * 0.5 + f64::from([6u8, 8, 18][c]) * 0.5))
        .collect();
    assert_eq!(img.px(201, 161), &want[..]);
    assert_eq!(img.px(202, 162), base.px(202, 162));
    assert_eq!(img.px(99, 130), base.px(99, 130));
}

#[test]
fn draw_laps_names_its_stages_and_draws_draws_picture() {
    let k = kit8(PAGE, KitOptions::default());
    let surfaces = [top(&k)];
    let solids = [Solid::block(300.0, 300.0, 360.0, 340.0, 0.0, 40.0, [90.0, 80.0, 70.0])];
    let balls = [Ball::new(0, (200.0, 320.0, 22.0)), Ball::new(1, (420.0, 330.0, 22.0))];
    let people = crowd_rows(4, 0.0, 720.0, 600.0, 20.0, 0.0, 0.0, 2, k.floor(), &|_| [1.0; 3]);
    let mut s = with_balls(&k, middle(&k), &surfaces, &solids, &balls);
    s.people = &people;
    s.post.lens = Some(((360.0, 320.0, 0.0), 0.17));
    let plain = k.draw(&s, &Paint);
    let mut names: Vec<&'static str> = Vec::new();
    let laps = k.draw_laps(&s, &Paint, &mut |n| names.push(n));
    assert!(laps.img == plain.img);
    assert_eq!(laps.balls, plain.balls);
    // every name is one of LAPS, they come in LAPS' order, and each of the frame's stages is reached
    let first: Vec<usize> = names
        .iter()
        .map(|n| LAPS.iter().position(|l| l == n).expect("a stage LAPS names"))
        .collect();
    for want in [
        "backdrop",
        "surface rays",
        "shadow masks",
        "solids",
        "people",
        "balls",
        "lens",
        "bloom",
        "bytes",
    ] {
        assert!(names.contains(&want), "{want}");
    }
    assert_eq!(names.iter().filter(|n| **n == "balls").count(), 2);
    assert_eq!(names.last(), Some(&"bytes"));
    // after the painter, the stages come in LAPS' order
    let post: Vec<usize> = first.iter().copied().filter(|&i| i >= 13).collect();
    assert!(post.windows(2).all(|w| w[0] < w[1]), "{names:?}");
}

// ---------------------------------------------------------------- a ball on a finished picture, the camera alone

/// A picture with something different at every pixel.
fn busy(w: usize, h: usize) -> Rgb8 {
    let mut img: Rgb8 = Img::new(w, h, 3);
    for (i, v) in img.data.iter_mut().enumerate() {
        *v = (i * 7 % 251) as u8;
    }
    img
}

#[test]
fn a_ball_on_a_picture_is_draws_ball_to_the_byte() {
    let f = kit8(
        PAGE,
        KitOptions {
            bg: [0.0; 3],
            ..KitOptions::default()
        },
    );
    // radii from about 5 px (supersampled) to 48, both kinds of view, off the pixel grid
    let views = [
        f.ortho_view((361.3, 322.7), 5.0 / 22.0, (0.0, 0.0)),
        f.ortho_view((361.3, 322.7), 0.6, (0.0, 0.0)),
        f.view((365.0, 311.0), 1.0, 0.0, (0.3, 0.0)),
        f.view((365.0, 311.0), 2.2, 0.0, (0.0, 0.4)),
    ];
    for (i, v) in views.iter().enumerate() {
        for (yaw, glow, roll, tint) in [(20.0, 0.0, 0.0, None), (-31.0, 0.7, 25.0, Some([0.6, 0.9, 1.2]))] {
            let ball = [Ball {
                yaw: Some(yaw),
                glow,
                roll,
                tint,
                ..Ball::new(3, (350.0, 320.0, 22.0))
            }];
            let g = Grab(Mutex::new(None));
            let drawn = f.draw(&with_balls(&f, v.clone(), &[], &[], &ball), &g);
            let want = g.0.into_inner().expect("the grab").expect("grabbed").0;
            let d = &drawn.balls[0];
            let mut img: Rgb8 = Img::new(W, H, 3);
            // the art's centre yaw is 20: the first ball asks for it by asking for none
            let look = BallOn {
                yaw: (i % 2 == 1 || yaw != 20.0).then_some(yaw),
                glow,
                roll,
                tint,
                ..BallOn::default()
            };
            f.ball_on(&mut img, 3, d.s, d.rp, &look);
            assert!(img.data.iter().any(|&b| b > 0));
            assert!(
                img.data.iter().zip(&want.data).all(|(&a, &b)| f32::from(a) == b),
                "view {i} yaw {yaw}"
            );
        }
    }
}

#[test]
fn a_ball_on_a_picture_mixes_by_alpha_and_draws_nothing_without_a_place() {
    let f = kit8(PAGE, KitOptions::default());
    let base = busy(W, H);
    let on = |art: usize, at: (f64, f64), r: f64, alpha: f64| {
        let mut img = base.clone();
        f.ball_on(
            &mut img,
            art,
            at,
            r,
            &BallOn {
                alpha,
                ..BallOn::default()
            },
        );
        img
    };
    let at = (180.0, 300.0);
    for (art, at, r, alpha) in [
        (1, at, 20.0, 0.0),
        (1, at, 20.0, -1.0),
        (1, at, 20.0, f64::NAN),
        (8, at, 20.0, 1.0),
        (1, at, 0.0, 1.0),
        (1, at, -5.0, 1.0),
        (1, at, f64::NAN, 1.0),
        (1, at, f64::INFINITY, 1.0),
        (1, (f64::NAN, 300.0), 20.0, 1.0),
        (1, (180.0, f64::INFINITY), 20.0, 1.0),
        (1, (-500.0, 300.0), 20.0, 1.0),
        (1, (1e12, -1e12), 20.0, 1.0),
    ] {
        assert!(on(art, at, r, alpha) == base, "{art} {at:?} {r} {alpha}");
    }
    // the radii from 2 to sprite_max draw, and no pixel past the ball's dark edge moves
    for r in [2.0, 3.5, 12.0, 15.9, 16.0, 56.0] {
        let whole = on(1, at, r, 1.0);
        assert!(whole != base, "{r}");
        for y in 0..H {
            for x in 0..W {
                if dmath::hypot(x as f64 + 0.5 - at.0, y as f64 + 0.5 - at.1) > r + 9.0 {
                    assert_eq!(whole.px(x, y), base.px(x, y), "{r}: ({x}, {y})");
                }
            }
        }
        // past 1 is 1; a half lies half way between, within the byte the cut drops
        assert!(on(1, at, r, 7.0) == whole);
        let half = on(1, at, r, 0.5);
        for ((&h, &a), &b) in half.data.iter().zip(&base.data).zip(&whole.data) {
            let mid = (f64::from(a) + f64::from(b)) / 2.0;
            assert!((f64::from(h) - mid).abs() < 1.0, "{r}: {a} {h} {b}");
        }
    }
}

#[test]
fn a_ball_cut_by_a_pictures_edge_is_the_whole_balls_part() {
    let f = kit8(PAGE, KitOptions::default());
    // the same picture in the middle of a larger one, `PAD` px more each way (even, as the rounding of a half is)
    const PAD: usize = 80;
    let large = busy(W + 2 * PAD, H + 2 * PAD);
    let cut = |img: &Rgb8| {
        let mut out: Rgb8 = Img::new(W, H, 3);
        for y in 0..H {
            for x in 0..W {
                out.px_mut(x, y).copy_from_slice(img.px(x + PAD, y + PAD));
            }
        }
        out
    };
    let small = cut(&large);
    let (w, h, p) = (W as f64, H as f64, PAD as f64);
    for r in [5.0, 12.0, 20.0, 48.0] {
        for at in [
            (0.0, 300.25),
            (w, 300.25),
            (170.5, 0.0),
            (170.5, h),
            (0.5, 0.5),
            (w - 0.5, h - 0.25),
            (-r + 1.0, 200.0),
        ] {
            for alpha in [1.0, 0.4] {
                let look = BallOn {
                    alpha,
                    ..BallOn::default()
                };
                let (mut a, mut b) = (small.clone(), large.clone());
                f.ball_on(&mut a, 2, at, r, &look);
                f.ball_on(&mut b, 2, (at.0 + p, at.1 + p), r, &look);
                assert!(a != small, "{r} at {at:?}");
                assert!(a == cut(&b), "{r} at {at:?}, alpha {alpha}");
            }
        }
    }
}

#[test]
fn balls_on_a_picture_are_the_same_bytes_on_four_threads() {
    let draw = |f: &Kit, i: usize| {
        let mut img = busy(W, H);
        for k in 0..8 {
            let look = BallOn {
                glow: 0.1 * k as f64,
                yaw: (k % 2 == 0).then_some(12.0 * i as f64),
                alpha: if k == 3 { 0.5 } else { 1.0 },
                ..BallOn::default()
            };
            let at = (30.0 + 43.0 * k as f64, 90.0 + 60.0 * i as f64);
            f.ball_on(&mut img, k, at, 4.0 + 5.5 * ((i + k) % 8) as f64, &look);
        }
        img.data
    };
    let one = kit8(PAGE, KitOptions::default());
    let once: Vec<Vec<u8>> = (0..8).map(|i| draw(&one, i)).collect();
    // a fresh kit shared by the threads, so they fill its sprite cache together
    let shared = kit8(PAGE, KitOptions::default());
    std::thread::scope(|s| {
        for w in 0..4 {
            let (draw, shared, once) = (&draw, &shared, &once);
            s.spawn(move || {
                for i in (0..8).rev().filter(|i| i % 2 == w % 2) {
                    assert!(draw(shared, i) == once[i], "picture {i} differs on thread {w}");
                }
            });
        }
    });
    assert_eq!(shared.sprites_cached(), one.sprites_cached());
}

#[test]
fn an_eyes_views_are_the_kits() {
    for opts in [
        KitOptions::default(),
        KitOptions {
            pitch: 41.0,
            sy: 300.0,
            dist1: 33.0,
            ..KitOptions::default()
        },
        KitOptions {
            pitch: 90.0,
            ..KitOptions::default()
        },
    ] {
        let eye = Eye::new(PAGE, opts.clone()).expect("an eye");
        let f = Kit::new(PAGE, Grid::new(120.0), vec![art([200, 60, 70])], opts).expect("a kit");
        assert!(*f.eye() == eye && eye.floor() == f.floor());
        for x in [-50.0, 0.0, 200.0, 360.0, 720.0] {
            for y in [0.0, 320.0, 700.0] {
                for zoom in [0.3, 0.77, 1.0, 1.8, 4.0] {
                    for (yaw, shake) in [(0.0, (0.0, 0.0)), (12.0, (2.5, -1.25))] {
                        assert!(eye.view((x, y), zoom, yaw, shake) == f.view((x, y), zoom, yaw, shake));
                    }
                }
            }
        }
        let pts = [(100.0, 100.0, 0.0), (600.0, 500.0, 44.0)];
        let fit = (10, 120, 350, 560);
        let (a, b) = (
            eye.zoom_to_fit((360.0, 320.0), &pts, fit),
            f.zoom_to_fit((360.0, 320.0), &pts, fit),
        );
        assert_eq!(a.to_bits(), b.to_bits());
    }
    // the kit's refusals, without a kit
    let bad = |size: (f64, f64), ball_r: f64| Eye::new(FloorSpec { size, ball_r }, KitOptions::default());
    for (size, ball_r) in [((0.0, 5.0), 1.0), ((5.0, f64::NAN), 1.0), ((5.0, 5.0), -1.0)] {
        assert!(matches!(bad(size, ball_r), Err(KitError::Floor(_))));
    }
}
