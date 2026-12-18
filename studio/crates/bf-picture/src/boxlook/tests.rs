//! The kit's own tests. `KIT_OUT=dir` writes PNGs (1080 x 1920) of the scenes drawn.

use std::sync::Mutex;

use bf_core::grid::Grid;

use super::*;
use crate::scene::{self, R_BALL};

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
    fn surface(&self, key: u32, px: &SurfacePx<'_>, alb: &mut [V3], _emit: &mut [V3]) {
        for (j, a) in alb.iter_mut().enumerate() {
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
        (s.0 - cam.cx).hypot(s.1 - cam.cy)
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
    fn surface(&self, key: u32, px: &SurfacePx<'_>, alb: &mut [V3], emit: &mut [V3]) {
        Paint.surface(key, px, alb, emit);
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
    fn surface(&self, key: u32, px: &SurfacePx<'_>, alb: &mut [V3], emit: &mut [V3]) {
        Paint.surface(key, px, alb, emit);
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
            if (x as f64 + 0.5 - s.0).hypot(y as f64 + 0.5 - s.1) <= rp + 1.0 {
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
            paint(&mut arr, &mut dep, &gb, &mut BoxingGlass { p, k, st: &st, t });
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
            let l = dx.hypot(dy);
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
        (x - s.0).hypot(y - s.1) < rp - 1.0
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
    // a ball under the floor's level (its top 8 units under it) just behind the front edge
    let ball = [Ball::new(0, (360.0, 610.0, -30.0))];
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
    assert_eq!(make((0..9).map(|_| art([1, 2, 3])).collect()), Some(KitError::Balls(9)));
    assert!(make((0..8).map(|_| art([1, 2, 3])).collect()).is_none());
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
