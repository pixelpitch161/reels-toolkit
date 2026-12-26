//! The Boxing look kit's glass balls with real fighters ([`bf_content::ball_art`]): TRUMPET, TUBA, FLUTE and
//! TROMBONE on a lit page floor at Boxing's view, the same through a straight-down ortho view with small balls,
//! and a ball partly behind a block. `KIT_OUT=dir` writes the PNGs (1080 x 1920).

use bf_core::grid::Grid;
use bf_picture::boxlook::*;
use bf_picture::scene::R_BALL;

const NAMES: [&str; 4] = ["TRUMPET", "TUBA", "FLUTE", "TROMBONE"];

/// Bar Fight's page: 720 x 640, a ball 22 units.
const PAGE: FloorSpec = FloorSpec {
    size: (720.0, 640.0),
    ball_r: 22.0,
};

fn kit(opts: KitOptions) -> Kit {
    let arts = NAMES
        .iter()
        .map(|n| bf_content::ball_art(n, 0).expect("a fighter's ball art"))
        .collect();
    Kit::new(PAGE, Grid::new(120.0), arts, opts).expect("a kit")
}

/// The page in warm planks 40 units wide, on a dark lower ground.
struct Planks;

impl Hooks for Planks {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        for (j, a) in out.alb.iter_mut().enumerate() {
            *a = if key == 0 {
                let k = ((px.x[j] / 40.0).floor() as i64).rem_euclid(3) as f64;
                [176.0 + 8.0 * k, 140.0 + 6.0 * k, 104.0 + 4.0 * k]
            } else {
                [40.0, 30.0, 34.0]
            };
        }
    }
}

fn surfaces() -> [Surface; 2] {
    [
        Surface {
            key: 0,
            h: 0.0,
            rect: Some((0.0, 0.0, 720.0, 640.0)),
            step: 5.0,
        },
        Surface {
            key: 1,
            h: -40.0,
            rect: None,
            step: 6.0,
        },
    ]
}

fn shot<'a>(kit: &Kit, view: View, surfaces: &'a [Surface], solids: &'a [Solid], balls: &'a [Ball]) -> Shot<'a> {
    let mut rig = kit.rig([[230, 70, 80], [70, 120, 235]], 0.5);
    rig.aim_share(kit.floor(), view.center(), 0.5);
    Shot {
        t: 0.5,
        rig,
        view,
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
        post: PostNow::default(),
    }
}

/// The four fighters round the page's middle, resting on it; the TUBA glowing.
fn four() -> Vec<Ball> {
    [(260.0, 260.0), (460.0, 250.0), (280.0, 400.0), (450.0, 410.0)]
        .iter()
        .enumerate()
        .map(|(k, &(x, y))| Ball {
            glow: if k == 1 { 0.6 } else { 0.0 },
            ..Ball::new(k, (x, y, 22.0))
        })
        .collect()
}

fn out(name: &str, img: &Rgb8) {
    if let Some(dir) = std::env::var_os("KIT_OUT") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("the KIT_OUT folder");
        let big = bf_picture::upscale3(img);
        bf_testdata::write_png_rgb(&dir.join(format!("{name}.png")), big.w, big.h, &big.data);
    }
}

/// Every ball was drawn where the view puts it, at its size, and changed the picture there.
fn check(kit: &Kit, view: &View, balls: &[Ball], drawn: &Drawn, plain: &Rgb8) {
    assert_eq!(drawn.balls.len(), balls.len());
    for d in &drawn.balls {
        let (x, y, h) = balls[d.k].at;
        let s = view.to_screen(x, y, h);
        let rp = R_BALL / kit.floor().scale() * view.px_per_unit(x, y, h);
        assert!((d.s.0 - s.0).abs() < 1e-9 && (d.s.1 - s.1).abs() < 1e-9 && (d.rp - rp).abs() < 0.5);
        let (cx, cy) = (s.0 as usize, s.1 as usize);
        assert!(drawn.img.px(cx, cy) != plain.px(cx, cy), "ball {} at {s:?}", d.k);
    }
}

#[test]
fn real_fighters_at_boxings_view_and_small_through_an_ortho_view() {
    let kit = kit(KitOptions::default());
    let surfaces = surfaces();
    let balls = four();
    // Boxing's view, zoom 1
    let view = kit.view((360.0, 330.0), 1.0, 0.0, (0.0, 0.0));
    let drawn = kit.draw(&shot(&kit, view.clone(), &surfaces, &[], &balls), &Planks);
    let plain = kit.draw(&shot(&kit, view.clone(), &surfaces, &[], &[]), &Planks).img;
    check(&kit, &view, &balls, &drawn, &plain);
    assert!(drawn.balls.iter().all(|d| d.rp > 19.0));
    out("fighters_boxing_view", &drawn.img);
    // the whole page from straight above at 0.5 px per unit: 11 px balls, supersampled, the instrument at
    // sprite_min 8 (as a whole-page view sets it) and at the default 6
    for (name, sprite_min) in [("fighters_ortho_small", 8), ("fighters_ortho_small_min6", 6)] {
        let kit = self::kit(KitOptions {
            sprite_min,
            ..KitOptions::default()
        });
        let view = kit.ortho_view((360.0, 320.0), 0.5, (0.0, 0.0));
        let drawn = kit.draw(&shot(&kit, view.clone(), &surfaces, &[], &balls), &Planks);
        let plain = kit.draw(&shot(&kit, view.clone(), &surfaces, &[], &[]), &Planks).img;
        check(&kit, &view, &balls, &drawn, &plain);
        assert!(drawn.balls.iter().all(|d| (d.rp - 11.0).abs() < 1e-9));
        out(name, &drawn.img);
    }
    // the same page through an ortho view at Boxing's ball size
    let view = kit.ortho_view((360.0, 330.0), 1.0, (0.0, 0.0));
    let drawn = kit.draw(&shot(&kit, view.clone(), &surfaces, &[], &balls), &Planks);
    let plain = kit.draw(&shot(&kit, view.clone(), &surfaces, &[], &[]), &Planks).img;
    check(&kit, &view, &balls, &drawn, &plain);
    out("fighters_ortho_1", &drawn.img);
}

#[test]
fn a_real_fighter_partly_behind_a_block() {
    let kit = kit(KitOptions::default());
    let surfaces = surfaces();
    // a crate 60 high; the FLUTE just behind it shows only over its top, the TROMBONE in front of it
    let block = [Solid::block(300.0, 300.0, 420.0, 330.0, 0.0, 60.0, [120.0, 92.0, 70.0])];
    let balls = [Ball::new(2, (360.0, 276.0, 22.0)), Ball::new(3, (450.0, 380.0, 22.0))];
    let view = kit.view((360.0, 320.0), 1.4, 0.0, (0.0, 0.0));
    let drawn = kit.draw(&shot(&kit, view.clone(), &surfaces, &block, &balls), &Planks);
    let crate_only = kit.draw(&shot(&kit, view.clone(), &surfaces, &block, &[]), &Planks).img;
    check(&kit, &view, &balls, &drawn, &crate_only);
    // the FLUTE's lower half is behind the crate's front: its bottom pixel is the crate's
    let (x, y, h) = balls[0].at;
    let s = view.to_screen(x, y, h);
    let rp = drawn.balls.iter().find(|d| d.k == 0).expect("the FLUTE").rp;
    let below = (s.0 as usize, (s.1 + rp - 3.0) as usize);
    assert_eq!(drawn.img.px(below.0, below.1), crate_only.px(below.0, below.1));
    out("fighter_behind_block", &drawn.img);
}

#[test]
fn ball_art_refuses_what_this_app_does_not_have() {
    assert!(bf_content::ball_art("NOT A FIGHTER", 0).is_err());
    assert!(bf_content::ball_art("TRUMPET", 999).is_err());
    let a = bf_content::ball_art("TROMBONE", 0).expect("TROMBONE");
    assert!(!a.mesh.faces.is_empty());
}

/// Paints as [`Planks`] and keeps the frame before the post chain (colour and depth).
struct Grab(std::sync::Mutex<Option<(Img<f32>, Img<f32>)>>);

impl Hooks for Grab {
    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        Planks.surface(key, px, out);
    }
    fn over_world(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, _view: &View, _drawn: &[DrawnBall]) {
        *self.0.lock().expect("the grab") = Some((arr.clone(), depth.clone()));
    }
}

/// The frame before the post chain: colour and depth.
fn grab(kit: &Kit, shot: &Shot<'_>) -> (Img<f32>, Img<f32>) {
    let g = Grab(std::sync::Mutex::new(None));
    let _ = kit.draw(shot, &g);
    g.0.into_inner().expect("the grab").expect("over_world was called")
}

/// A block from (x0, y0) to (x1, y1), `h` high, its top a surface (drawn before the painter, so a ball behind it
/// is kept behind by its depth test, not by the painter's order).
fn raised(x0: f64, y0: f64, x1: f64, y1: f64, h: f64) -> (Vec<Surface>, Vec<Solid>) {
    let mut s = surfaces().to_vec();
    s.push(Surface {
        key: 0,
        h,
        rect: Some((x0, y0, x1, y1)),
        step: 5.0,
    });
    (s, vec![Solid::block(x0, y0, x1, y1, 0.0, h, [120.0, 92.0, 70.0])])
}

/// How many pixels of a block (where it changed the frame's depth) a ball changed, and how many it changed in all.
fn over_block(kit: &Kit, view: &View, block: &(Vec<Surface>, Vec<Solid>), ball: &Ball) -> (usize, usize) {
    let empty = grab(kit, &shot(kit, view.clone(), &surfaces(), &[], &[]));
    let only = grab(kit, &shot(kit, view.clone(), &block.0, &block.1, &[]));
    let with = grab(
        kit,
        &shot(kit, view.clone(), &block.0, &block.1, std::slice::from_ref(ball)),
    );
    let same =
        |i: usize| with.0.data[i * 3..i * 3 + 3] == only.0.data[i * 3..i * 3 + 3] && with.1.data[i] == only.1.data[i];
    let n = only.1.data.len();
    let shows = (0..n)
        .filter(|&i| only.1.data[i] != empty.1.data[i] && !same(i))
        .count();
    let changed = (0..n).filter(|&i| !same(i)).count();
    (shows, changed)
}

#[test]
fn padded_and_small_instruments_are_hidden_behind_a_block() {
    let kit = |opts: KitOptions| {
        let arts = ["CONTRABASS", "BASS DRUM"]
            .iter()
            .map(|n| bf_content::ball_art(n, 0).expect("a fighter's ball art"))
            .collect();
        Kit::new(PAGE, Grid::new(120.0), arts, opts).expect("a kit")
    };
    // the close-up (zoom 1.8): a block 40 high just in front of the ball hides its lower part, the padded
    // instrument (CONTRABASS's and BASS DRUM's sprites are cropped wider than their balls) too
    let close = kit(KitOptions::default());
    let view = close.view((360.0, 300.0), 1.8, 0.0, (0.0, 0.0));
    let block = raised(200.0, 318.0, 520.0, 400.0, 40.0);
    // a ball drawn about 5 px in radius (a whole-page view, its instrument at sprite_min 8), at 2x and at 1x: a
    // block 120 high covers its upper half
    let small: Vec<(Kit, View)> = [16.0, 0.0]
        .into_iter()
        .map(|supersample_below| {
            let k = kit(KitOptions {
                sprite_min: 8,
                supersample_below,
                ..KitOptions::default()
            });
            let v = k.ortho_view((360.0, 320.0), 5.0 / 22.0, (0.0, 0.0));
            (k, v)
        })
        .collect();
    let tall = raised(200.0, 200.0, 520.0, 320.0, 120.0);
    for art in 0..2 {
        for yaw in [-30.0, 0.0, 30.0, 60.0, 90.0] {
            let at = |y: f64| Ball {
                yaw: Some(yaw),
                shadow: false,
                contact: false,
                ..Ball::new(art, (360.0, y, 22.0))
            };
            let (shows, changed) = over_block(&close, &view, &block, &at(300.0));
            assert!(
                changed > 1000,
                "art {art} yaw {yaw}: the close ball drew {changed} pixels"
            );
            assert_eq!(shows, 0, "art {art} yaw {yaw}: close-up pixels over the block");
            for (k, v) in &small {
                let ss = k.options().supersample_below;
                let (shows, changed) = over_block(k, v, &tall, &at(320.0));
                assert!(
                    changed > 30,
                    "art {art} yaw {yaw} ({ss}): the small ball drew {changed} pixels"
                );
                assert_eq!(shows, 0, "art {art} yaw {yaw} ({ss}): small-ball pixels over the block");
            }
        }
    }
}

#[test]
fn a_supersampled_trumpets_instrument_is_as_wide_as_at_1x() {
    // TRUMPET's look caps its sprite at 19 px: a 15 px ball asks 12 at 1x and 24 at 2x
    let kit = |supersample_below: f64| {
        let arts = vec![bf_content::ball_art("TRUMPET", 0).expect("TRUMPET")];
        Kit::new(
            PAGE,
            Grid::new(120.0),
            arts,
            KitOptions {
                supersample_below,
                ..KitOptions::default()
            },
        )
        .expect("a kit")
    };
    let (ss, one) = (kit(16.0), kit(0.0));
    let surfaces = surfaces();
    let zoom = 15.0 / 22.0;
    let ball = |x: f64, roll: f64| Ball {
        yaw: Some(0.0),
        roll,
        shadow: false,
        contact: false,
        ..Ball::new(0, (x, 320.0, 22.0))
    };
    // the instrument's width: the columns where the ball turned half over (its instrument flipped) differs
    let width = |kit: &Kit| {
        let view = kit.ortho_view((360.0, 320.0), zoom, (0.0, 0.0));
        let a = grab(kit, &shot(kit, view.clone(), &surfaces, &[], &[ball(360.0, 0.0)])).0;
        let b = grab(kit, &shot(kit, view.clone(), &surfaces, &[], &[ball(360.0, 180.0)])).0;
        let cols: Vec<usize> = (0..a.w)
            .filter(|&x| {
                (0..a.h).any(|y| {
                    let d: f32 = (0..3).map(|c| (a.px(x, y)[c] - b.px(x, y)[c]).abs()).sum();
                    d > 40.0
                })
            })
            .collect();
        let (lo, hi) = (cols.first().copied().unwrap_or(0), cols.last().copied().unwrap_or(0));
        let drawn = kit.draw(&shot(kit, view, &surfaces, &[], &[ball(360.0, 0.0)]), &Planks);
        assert!((drawn.balls[0].rp - 15.0).abs() < 1e-9);
        (hi - lo + 1) as f64
    };
    let (w2, w1) = (width(&ss), width(&one));
    assert!(w1 > 15.0, "the 1x instrument is {w1} px wide");
    assert!((w2 - w1).abs() <= 1.0, "supersampled {w2} px, 1x {w1} px");
    // the picture: the supersampled TRUMPET (left) next to the 1x one (right), each in its own half
    let pic = |kit: &Kit, x: f64| {
        let view = kit.ortho_view((360.0, 320.0), zoom, (0.0, 0.0));
        kit.draw(&shot(kit, view, &surfaces, &[], &[ball(x, 0.0)]), &Planks).img
    };
    let (mut img, right) = (pic(&ss, 330.0), pic(&one, 390.0));
    let mid = (img.w / 2) * 3;
    for y in 0..img.h {
        let row = y * img.w * 3;
        img.data[row + mid..row + img.w * 3].copy_from_slice(&right.data[row + mid..row + img.w * 3]);
    }
    out("trumpet_supersampled_and_1x", &img);
}

/// FLUTE (thin), TRUMPET (its look caps its sprite at 19 px) and CONTRABASS (padded) drawn on finished pictures by
/// `Kit::ball_on` at a token's, a card's and a close-up's size: the ball `Kit::draw` draws, to the byte.
#[test]
fn real_fighters_on_a_finished_picture() {
    let names = ["FLUTE", "TRUMPET", "CONTRABASS"];
    let arts = names
        .iter()
        .map(|n| bf_content::ball_art(n, 0).expect("a fighter's ball art"))
        .collect();
    let opts = KitOptions {
        bg: [0.0; 3],
        ..KitOptions::default()
    };
    let kit = Kit::new(PAGE, Grid::new(120.0), arts, opts).expect("a kit");
    let radii = [5.0, 12.0, 20.0, 48.0];
    for (art, name) in names.iter().enumerate() {
        for r in radii {
            let ball = Ball {
                yaw: Some(12.0),
                glow: 0.4,
                ..Ball::new(art, (355.0, 317.0, 22.0))
            };
            let view = kit.ortho_view((360.0, 320.0), r / 22.0, (0.0, 0.0));
            let s = view.to_screen(355.0, 317.0, 22.0);
            let rp = kit
                .draw(
                    &shot(&kit, view.clone(), &[], &[], std::slice::from_ref(&ball)),
                    &Planks,
                )
                .balls[0]
                .rp;
            assert!((rp - r).abs() < 1e-9);
            let (want, _) = grab(&kit, &shot(&kit, view, &[], &[], std::slice::from_ref(&ball)));
            let mut img: Rgb8 = Img::new(360, 640, 3);
            let look = BallOn {
                yaw: Some(12.0),
                glow: 0.4,
                ..BallOn::default()
            };
            kit.ball_on(&mut img, art, s, rp, &look);
            assert!(img.data.iter().any(|&b| b > 0));
            let same = img.data.iter().zip(&want.data).all(|(&a, &b)| f32::from(a) == b);
            assert!(same, "{name} at {r}");
        }
    }
    // the sheet: every size on a dark and on a light half, each fighter a column; the last row half see-through
    let mut img: Rgb8 = Img::filled(360, 640, &[18, 15, 30]);
    for y in 320..640 {
        for x in 0..360 {
            img.px_mut(x, y).copy_from_slice(&[226, 214, 190]);
        }
    }
    for half in [0.0, 320.0] {
        for art in 0..names.len() {
            let x = 60.0 + 120.0 * art as f64;
            for (r, y, dx) in [
                (48.0, 58.0, 0.0),
                (20.0, 140.0, -28.0),
                (12.0, 140.0, 14.0),
                (5.0, 140.0, 40.0),
            ] {
                kit.ball_on(&mut img, art, (x + dx, half + y), r, &BallOn::default());
            }
            for (alpha, glow, dx) in [(0.5, 0.0, -28.0), (1.0, 0.8, 28.0)] {
                let look = BallOn {
                    alpha,
                    glow,
                    ..BallOn::default()
                };
                kit.ball_on(&mut img, art, (x + dx, half + 200.0), 24.0, &look);
            }
        }
    }
    // Boxing's view of the same three, to compare with
    let balls: Vec<Ball> = (0..3)
        .map(|k| Ball::new(k, (240.0 + 120.0 * k as f64, 320.0, 22.0)))
        .collect();
    let view = kit.view((360.0, 330.0), 1.0, 0.0, (0.0, 0.0));
    let surfaces = surfaces();
    out(
        "ball_on_in_the_world",
        &kit.draw(&shot(&kit, view, &surfaces, &[], &balls), &Planks).img,
    );
    out("ball_on", &img);
}
