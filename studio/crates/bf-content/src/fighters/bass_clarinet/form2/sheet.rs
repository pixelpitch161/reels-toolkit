//! All its poses on one sheet of paper, for the eye: `cargo test -p bf-content --release ballerina_sheet -- --ignored`
//! writes it to `$OUT` (a PPM).

use bf_core::dmath::{self, TAU};
use bf_picture::config::{H, W};
use bf_picture::img::Img;

use super::body::{self, Body, Part, RIG_R};
use super::lay::{Board, Lay, Tone};

/// `body` with its toe at `foot`, with a plain ball in it, on the picture.
pub(super) fn dummy(arr: &mut Img<f32>, body: &Body, foot: (f64, f64), k: f64, col: [u8; 3]) {
    let b = body.board(foot, k);
    body.draw(&b, Part::Back).on(arr, 1.0);
    ball(arr, b.c, k, (body.sx, body.sy), col);
    body.draw(&b, Part::Front).on(arr, 1.0);
}

pub(super) fn ball(arr: &mut Img<f32>, c: (f64, f64), k: f64, sq: (f64, f64), col: [u8; 3]) {
    let mut l = Lay::new();
    let b = Board::new((c.0, c.1 + RIG_R * k * (1.0 - sq.1)), k, 0.0, false);
    l.cut(&b, Tone::flat(col), |c| {
        c.oval((0.0, 0.0), 29.0 * sq.0, 29.0 * sq.1);
    });
    l.cut(&b, Tone::flat([214, 216, 228]), |c| {
        c.oval((0.0, 0.0), 22.0 * sq.0, 22.0 * sq.1);
    });
    l.on(arr, 1.0);
}

fn save(name: &str, pages: &[Img<f32>]) {
    let Ok(dir) = std::env::var("OUT") else { return };
    let mut out = format!("P6\n{} {}\n255\n", W * pages.len(), H).into_bytes();
    for y in 0..H {
        for p in pages {
            out.extend(p.data[y * W * 3..(y + 1) * W * 3].iter().map(|v| *v as u8));
        }
    }
    std::fs::write(format!("{dir}/{name}.ppm"), out).expect("the sheet is written");
}

fn paper(col: [f32; 3]) -> Img<f32> {
    let mut a = Img::<f32>::new(W, H, 3);
    for (i, v) in a.data.iter_mut().enumerate() {
        *v = col[i % 3];
    }
    a
}

const SLATE: [u8; 3] = [110, 132, 170];
const GOLD: [u8; 3] = [250, 200, 40];

#[test]
#[ignore = "draws a sheet for the eye"]
fn ballerina_sheet() {
    let floors = [[126.0, 108.0, 190.0], [220.0, 230.0, 242.0], [12.0, 12.0, 20.0]];
    let mut pages = Vec::new();
    for floor in floors {
        let mut a = paper(floor);
        let poses = [
            Body::tiptoe(1.0, 0.25),
            Body::stand(2.0),
            Body::plie(2.0),
            Body::leap(2.0, 1.0),
            Body::arabesque(3.0, -1.0),
            Body::curtsey(3.0),
            Body::split(3.0),
            Body::lying(3.0),
            Body::stand(4.0),
        ];
        for (i, b) in poses.iter().enumerate() {
            let foot = (62.0 + 118.0 * (i % 3) as f64, 180.0 + 200.0 * (i / 3) as f64);
            dummy(&mut a, b, foot, 1.0, SLATE);
        }
        pages.push(a);
    }
    save("poses", &pages);
    let mut pages = Vec::new();
    for far in [2.6, 2.1, 1.7] {
        let mut a = paper(floors[0]);
        for i in 0..8 {
            let way = f64::from(i) * TAU / 8.0;
            let foot = (90.0 + 180.0 * f64::from(i % 2), 130.0 + 160.0 * f64::from(i / 2));
            let mut b = Body::stand(1.0 + f64::from(i % 4));
            b.arms = body::fourth(if dmath::cos(way) >= 0.0 { 1.0 } else { -1.0 });
            let on = |far: f64| {
                (
                    foot.0 + 36.0 * far * dmath::cos(way),
                    foot.1 + 31.0 * far * dmath::sin(way) - 11.0,
                )
            };
            let sole = b.board(foot, 1.0).back(on(far - 0.6));
            b.reach(sole, way, 1.0);
            let e = on(far);
            if dmath::sin(way) <= 0.0 {
                ball(&mut a, e, 1.0, (1.0, 1.0), GOLD);
            }
            dummy(&mut a, &b, foot, 1.0, SLATE);
            if dmath::sin(way) > 0.0 {
                ball(&mut a, e, 1.0, (1.0, 1.0), GOLD);
            }
            if !b.behind {
                b.draw(&b.board(foot, 1.0), Part::Shoe).on(&mut a, 1.0);
            }
        }
        pages.push(a);
    }
    save("kicks", &pages);
    let mut a = paper(floors[0]);
    for i in 0..6 {
        let mut b = Body::plie(2.0);
        b.tutu.over = f64::from(i) / 5.0;
        dummy(
            &mut a,
            &b,
            (62.0 + 118.0 * f64::from(i % 3), 180.0 + 200.0 * f64::from(i / 3)),
            1.0,
            SLATE,
        );
        let mut l = Lay::new();
        body::rose(&mut l, (30.0 + 50.0 * f64::from(i), 560.0), f64::from(i), 1.0);
        l.on(&mut a, 1.0);
    }
    save("over", &[a]);
}
