//! The kit on paper, to look at: `cargo test -p bf-content --lib marimba -- --ignored the_kit_on_paper` writes three pages
//! into the folder `BF_SHEET` (or the system's own for such things).

use bf_core::dmath::{self, PI};
use bf_picture::config::{H, W};
use bf_picture::img::Img;

use super::can::{Can, PLAIN, Shade};
use super::pot::{self, Pot};
use super::props::{Bandana, Cone, Mallet, spike};
use super::sprites::{Lay, kid_inks, sprite, tests::names};

const VIOLET: [f32; 3] = [134.0, 112.0, 196.0];

fn page() -> Img<f32> {
    Img::filled(W, H, &VIOLET)
}

fn write(arr: &Img<f32>, name: &str) {
    const Z: usize = 4;
    let dir = std::env::var("BF_SHEET").map_or_else(|_| std::env::temp_dir(), std::path::PathBuf::from);
    let mut out = vec![0u8; W * H * Z * Z * 3];
    for y in 0..H * Z {
        for x in 0..W * Z {
            for c in 0..3 {
                out[(y * W * Z + x) * 3 + c] = arr.data[(y / Z * W + x / Z) * 3 + c] as u8;
            }
        }
    }
    bf_testdata::png::write_png_rgb(&dir.join(name), W * Z, H * Z, &out);
}

fn whole() -> Can {
    Can::over(&[(0.0, 0.0), (W as f64 - 1.0, H as f64 - 1.0)], 0.0)
}

/// A ball as the sheet has them: a rim and its glass.
fn ball(s: &mut Can, c: (f64, f64), r: f64, rim: u8, glass: u8) {
    let m = s.ell(c, r, r);
    s.part(&m, rim, Shade { dark: 2, ..PLAIN });
    let m = s.ell(c, r - 4.0, r - 4.0);
    s.part(&m, glass, PLAIN);
}

#[test]
#[ignore = "writes pictures"]
fn the_kit_on_paper() {
    let deg = |a: f64| a / 180.0 * PI;
    // the sprites, one after the other
    let mut arr = page();
    let (mut x, mut y, mut high) = (4.0, 4.0, 0.0_f64);
    for name in names() {
        if name.starts_with("pot") {
            continue;
        }
        let s = sprite(name);
        let kids = if name.starts_with("child") { 4 } else { 1 };
        for i in 0..kids {
            let (w, h) = (s.w as f64, s.h as f64);
            if x + w > W as f64 - 4.0 {
                (x, y, high) = (4.0, y + high + 5.0, 0.0);
            }
            let shirt = if i % 2 == 0 {
                [176.0, 96.0, 186.0]
            } else {
                [240.0, 190.0, 44.0]
            };
            let inks = kid_inks(i, shirt);
            let lay = Lay {
                inks: (kids > 1).then_some(&inks),
                ..Lay::default()
            };
            s.draw(&mut arr, (x + s.anchor.0 as f64, y + s.anchor.1 as f64), &lay);
            x += w + 4.0;
            high = high.max(h);
        }
    }
    write(&arr, "kit-sprites.png");
    // what is drawn by a rule
    let mut arr = page();
    let mut s = whole();
    let looks = [
        (90.0, 0.6),
        (45.0, 0.8),
        (0.0, 1.0),
        (-45.0, 0.8),
        (-90.0, 0.0),
        (-135.0, -0.8),
        (180.0, -1.0),
        (135.0, -0.8),
    ];
    for (i, &(f, vx)) in looks.iter().enumerate() {
        let c = (45.0 + 86.0 * (i % 4) as f64, 50.0 + 70.0 * (i / 4) as f64);
        let b = Bandana {
            w: 40.0,
            h: 12.0,
            tail: 22.0,
            v: (vx * 0.6, 0.0),
            wave: i as f64,
            ..Bandana::on((c.0, c.1 + 5.0), deg(f))
        };
        Bandana { w: 38.0, ..b }.behind(&mut s);
        ball(&mut s, c, 19.0, b'1', b'x');
        b.front(&mut s);
    }
    for (i, (a, r, flat)) in [
        (-90.0, 17.0, 1.0),
        (-45.0, 17.0, 1.0),
        (0.0, 19.0, 1.0),
        (-20.0, 20.0, 0.78),
    ]
    .into_iter()
    .enumerate()
    {
        let c = (45.0 + 86.0 * i as f64, 215.0);
        let (ux, uy) = (dmath::cos(deg(a)), dmath::sin(deg(a)));
        Mallet {
            flat,
            ..Mallet::new(
                (c.0 - ux * 30.0, c.1 - uy * 30.0),
                (c.0 + ux * 24.0, c.1 + uy * 24.0),
                r,
            )
        }
        .draw(&mut s);
    }
    let c = (60.0, 330.0);
    for (a, col) in [(-90.0, b'p'), (-18.0, b'b'), (54.0, b'g'), (126.0, b'o'), (198.0, b'y')] {
        Cone::new(c, deg(a), col).draw(&mut s);
    }
    ball(&mut s, c, 28.0, b'y', b'c');
    for (i, k) in [0.45, 1.3, 1.0].into_iter().enumerate() {
        let c = Cone::new((140.0 + 30.0 * i as f64, 340.0), deg(-90.0), b"pyb"[i]);
        Cone {
            foot: 2.0,
            long: 27.0 * k,
            half: 9.0,
            tassel: if k < 1.0 { 0.0 } else { 1.0 },
            ..c
        }
        .draw(&mut s);
    }
    spike(&mut s, (290.0, 330.0), 36.0, b'W', 8, 0.62, deg(-80.0));
    spike(&mut s, (290.0, 330.0), 27.0, b'y', 8, 0.62, deg(-80.0));
    super::props::crescent(&mut s, (180.0, 500.0), 100.0, deg(-170.0), deg(20.0), 22.0, 0.92);
    super::props::crescent(&mut s, (180.0, 520.0), 60.0, deg(20.0), deg(-150.0), 22.0, 0.92);
    s.outline();
    s.lay(&mut arr);
    write(&arr, "kit-props.png");
    // the big star
    let mut arr = page();
    for (i, state) in [Pot::Whole, Pot::Cracked, Pot::Broken].into_iter().enumerate() {
        let c = (100.0 + 160.0 * (i % 2) as f64, 110.0 + 200.0 * i as f64);
        let mut s = pot::paper(c, 1.0);
        pot::rope(&mut s, (c.0, c.1 - 96.0), (c.0, c.1 - 30.0), 5.0, 0.0);
        pot::star(&mut s, c, 1.0, 0.0, 0.0, state);
        s.outline();
        s.lay(&mut arr);
    }
    write(&arr, "kit-star.png");
}
