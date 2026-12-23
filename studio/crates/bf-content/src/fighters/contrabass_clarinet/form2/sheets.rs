//! Sheets of every drawing over real blank frames, to look at: `cargo test ... form2 -- --ignored`. They are written to the
//! folder in `KC_SHEETS`, or to the system's place for passing files.

use std::path::{Path, PathBuf};

use bf_core::dmath as dm;
use bf_picture::camera::{Cam, NEAR};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::scene::{R_BALL, to_world};
use bf_picture::title::layout::{self, Layout};
use bf_testdata::png;

use super::canvas::{Canvas, P2, Rgb, mix};
use super::fog::{self, Bank, Lights};
use super::kraken::{self, Pupil};
use super::mine::{self, Mine};
use super::panel;
use super::rope;
use super::ship::{self, Bow, Eye};
use super::tug::{Drawn, Tug};
use super::water;

/// Where the blank frames of the arenas are (360 x 640 pixels).
fn blanks() -> PathBuf {
    std::env::var_os("KC_BLANKS").map_or_else(std::env::temp_dir, PathBuf::from)
}

fn out() -> PathBuf {
    std::env::var_os("KC_SHEETS").map_or_else(std::env::temp_dir, PathBuf::from)
}

pub(super) fn cam() -> Cam {
    Cam::new([0.12, 0.25, 0.0], 27.5, 0.0, 58.0, 36.0, Some(288.0), 0.0, NEAR)
}

pub(super) fn px(q: P2, h: f64) -> P2 {
    cam().wp(&[to_world(q.0, q.1, h)])[0]
}

/// The scale of a ball at `q`.
pub(super) fn scale(q: P2) -> f64 {
    let c = cam();
    R_BALL * c.f / c.depth(&[to_world(q.0, q.1, R_BALL)])[0] / 21.6
}

/// The ring point `right` and `down` units from the middle, as the picture has it.
pub(super) fn ring(right: f64, down: f64) -> P2 {
    let k = std::f64::consts::FRAC_1_SQRT_2;
    ((right + down) * k, (down - right) * k)
}

/// One of the blank frames; a plain grey floor if it is not there.
fn frame(name: &str) -> Img<f32> {
    let path = blanks().join(format!("{name}.png"));
    let mut im = Img::<f32>::new(W, H, 3);
    if path.exists() {
        let (w, h, ch, d) = png::read_png(&path);
        assert_eq!((w, h), (W, H));
        for y in 0..H {
            for x in 0..W {
                for c in 0..3 {
                    im.px_mut(x, y)[c] = f32::from(d[(y * W + x) * ch + c]);
                }
            }
        }
    } else {
        im.data.fill(90.0);
    }
    im
}

pub(super) struct Sheet {
    tiles: Vec<Vec<u8>>,
    w: usize,
    h: usize,
}

impl Sheet {
    pub fn new() -> Sheet {
        Sheet {
            tiles: vec![],
            w: 0,
            h: 0,
        }
    }

    /// Adds the part `x0..x0+w`, `y0..y0+h` of a picture.
    pub fn add(&mut self, im: &Img<f32>, x0: usize, y0: usize, w: usize, h: usize) {
        let mut t = vec![255; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                for c in 0..3 {
                    t[(y * w + x) * 3 + c] = im.px((x + x0).min(W - 1), (y + y0).min(H - 1))[c].clamp(0.0, 255.0) as u8;
                }
            }
        }
        (self.w, self.h) = (w, h);
        self.tiles.push(t);
    }

    /// Writes them `cols` to a row, `up` times as big.
    pub fn write(&self, name: &str, cols: usize, up: usize) {
        const GAP: usize = 4;
        let rows = self.tiles.len().div_ceil(cols);
        let (w, h) = (cols * (self.w * up + GAP), rows * (self.h * up + GAP));
        let mut o = vec![255u8; w * h * 3];
        for (i, t) in self.tiles.iter().enumerate() {
            let (cx, cy) = (i % cols * (self.w * up + GAP), i / cols * (self.h * up + GAP));
            for y in 0..self.h * up {
                for x in 0..self.w * up {
                    let from = (y / up * self.w + x / up) * 3;
                    let to = ((cy + y) * w + cx + x) * 3;
                    o[to..to + 3].copy_from_slice(&t[from..from + 3]);
                }
            }
        }
        let path: &Path = &out().join(name);
        png::write_png_rgb(path, w, h, &o);
        println!("{}", path.display());
    }
}

/// A stand-in for an engine's ball: glass, its health ring, its number.
pub(super) fn ball(im: &mut Img<f32>, c: P2, s: f64, hue: Rgb) {
    let mut cv = Canvas::round(c, 40, 40);
    cv.disc(c, 31.0 * s, mix(hue, [0, 0, 0], 0.5));
    cv.disc(c, 29.5 * s, hue);
    cv.disc(c, 25.0 * s, [20, 24, 34]);
    cv.disc(c, 23.0 * s, mix(hue, [235, 240, 240], 0.75));
    cv.disc((c.0 - 8.0 * s, c.1 - 9.0 * s), 4.0 * s, [255, 255, 255]);
    cv.poly(
        &[
            (c.0 - 10.0, c.1 + 11.0),
            (c.0 + 10.0, c.1 + 11.0),
            (c.0 + 10.0, c.1 + 20.0),
            (c.0 - 10.0, c.1 + 20.0),
        ],
        [16, 20, 28],
    );
    for i in 0..3 {
        let x = c.0 - 6.5 + 5.0 * f64::from(i);
        cv.line((x, c.1 + 13.0), (x, c.1 + 17.5), 2.0, [255, 255, 255]);
    }
    cv.lay(im, 1.0);
}

/// Darkens the floor inside `p`.
pub(super) fn shade(im: &mut Img<f32>, p: &[P2], a: f64) {
    let mut cv = Canvas::screen();
    cv.poly(p, [0, 0, 0]);
    cv.lay(im, a);
}

/// A tug on the picture with its ball.
pub(super) fn sail(im: &mut Img<f32>, t: &Tug) -> Drawn {
    shade(im, &t.foot(), 0.5);
    afloat(im, t, |_| {})
}

/// The same without its shadow, with what `rope` draws between the boat and the ball.
fn afloat(im: &mut Img<f32>, t: &Tug, rope: impl FnOnce(&mut Canvas)) -> Drawn {
    let mut d = t.draw();
    rope(&mut d.back);
    d.back.lay(im, 1.0);
    ball(im, d.ball, t.s, [24, 124, 132]);
    d.front.lay(im, 1.0);
    d
}

const DARK: &str = "neon";
const ICE: &str = "ice";
const SAND: &str = "sand";

#[test]
#[ignore = "draws sheets to look at"]
fn the_tug_in_24_headings() {
    let mut sheet = Sheet::new();
    for i in 0..24 {
        let mut im = frame([DARK, ICE, SAND][i / 8]);
        let q = ring(0.0, 0.0);
        let t = Tug {
            at: px(q, 0.0),
            s: scale(q),
            th: dm::TAU * i as f64 / 24.0,
            lights: i % 2 == 0,
            ..Tug::default()
        };
        sail(&mut im, &t);
        sheet.add(&im, 100, 190, 150, 150);
    }
    sheet.write("tug-24.png", 8, 2);
}

/// The top of the far post, where the rope runs over it.
pub(super) fn post() -> P2 {
    px((-3.24, -3.24), 1.42)
}

/// The fog bank, with what `between` draws in it.
pub(super) fn fog_on(im: &mut Img<f32>, o: &Bank, between: impl FnOnce(&mut Canvas)) {
    let (mut back, mut front) = (Canvas::screen(), Canvas::screen());
    fog::bank(&mut back, &mut front, post(), o);
    between(&mut back);
    back.lay(im, 1.0);
    front.lay(im, 1.0);
}

#[test]
#[ignore = "draws sheets to look at"]
fn the_fog_and_its_lights() {
    println!("post {:?}", post());
    let mut sheet = Sheet::new();
    let steps = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    for (i, n) in steps.into_iter().enumerate() {
        let mut im = frame([DARK, ICE, SAND][i % 3]);
        fog_on(
            &mut im,
            &Bank {
                lights: Lights::Steps(n),
                t: n,
                ..Bank::default()
            },
            |_| {},
        );
        sheet.add(&im, 60, 0, 240, 170);
    }
    for (i, n) in [2.3, 3.4, 4.5, 5.25].into_iter().enumerate() {
        let mut im = frame([DARK, ICE, SAND][i % 3]);
        fog_on(
            &mut im,
            &Bank {
                lights: Lights::Steps(n),
                ..Bank::default()
            },
            |_| {},
        );
        sheet.add(&im, 60, 0, 240, 170);
    }
    let mut im = frame(SAND);
    fog_on(
        &mut im,
        &Bank {
            lights: Lights::Steps(6.0),
            bulge: 1.0,
            ..Bank::default()
        },
        |_| {},
    );
    sheet.add(&im, 60, 0, 240, 170);
    sheet.write("fog-steps.png", 4, 2);

    let mut sheet = Sheet::new();
    for (i, (wide, l)) in [
        (0.3, Lights::Steps(4.0)),
        (0.65, Lights::Eyes(1.0)),
        (1.0, Lights::Eyes(1.0)),
        (1.0, Lights::Eyes(0.0)),
        (1.0, Lights::Steps(6.0)),
        (0.0, Lights::Stern),
    ]
    .into_iter()
    .enumerate()
    {
        let mut im = frame([DARK, ICE, SAND][i % 3]);
        fog_on(
            &mut im,
            &Bank {
                wide,
                lights: l,
                dark: 0.0,
                ..Bank::default()
            },
            |_| {},
        );
        sheet.add(&im, 0, 0, 360, 200);
    }
    sheet.write("fog-wide.png", 3, 2);
}

#[test]
#[ignore = "draws sheets to look at"]
fn the_tug_at_sea() {
    let mut sheet = Sheet::new();
    let going = |u: f64| ring(-1.6 + 3.0 * u, -0.6 + 1.6 * u * u);
    for (i, u) in [0.0, 0.45, 0.8, 1.0].into_iter().enumerate() {
        let mut im = frame([ICE, DARK, SAND, DARK][i]);
        let q = going(u);
        let was = |v: f64| px(going(v), 0.0);
        let (a, b) = (was(u - 0.02), was(u + 0.02));
        let th = dm::atan2((b.1 - a.1) / 30.5, (b.0 - a.0) / 36.0) - std::f64::consts::FRAC_PI_4;
        let path: Vec<_> = (0..40)
            .map(|j| f64::from(j) * 0.025)
            .take_while(|v| u - v >= 0.0)
            .map(|v| (was(u - v), v, 1.0))
            .collect();
        fog_on(
            &mut im,
            &Bank {
                lights: Lights::Steps(i as f64 + 1.0),
                ..Bank::default()
            },
            |_| {},
        );
        let mut cv = Canvas::screen();
        water::wake(&mut cv, &path, scale(q));
        water::bow_wave(&mut cv, px(q, 0.0), th, scale(q), u);
        let t = Tug {
            at: px(q, 0.0),
            s: scale(q),
            th,
            squash: if i == 2 { 1.0 } else { 0.0 },
            funnel: if i == 0 { 0.6 } else { 0.0 },
            pitch: [0.0, 0.10, 0.0, -0.12][i],
            ..Tug::default()
        };
        let d = t.draw();
        if d.stern.1 < d.ball.1 + 12.0 {
            rope::tow(
                &mut cv,
                d.stern,
                post(),
                [22.0, 8.0, 0.0, 0.0][i],
                [0.0, 0.3, 0.8, 1.0][i],
                (i == 2).then_some(0.5),
                0.02,
            );
        }
        shade(&mut im, &t.foot(), 0.5);
        cv.lay(&mut im, 1.0);
        let d = afloat(&mut im, &t, |_| {});
        let mut cv = Canvas::screen();
        for j in 0..i + 1 {
            let j = j as f64;
            water::puff(
                &mut cv,
                (d.funnel.0 - 4.0 + 17.0 * j, d.funnel.1 - 12.0 - 8.0 * j),
                11.0,
                [0.3, 0.6, 0.8, 0.9][i] - 0.1 * j,
            );
        }
        if i == 3 {
            water::smoke(&mut cv, (d.funnel.0 - 14.0, d.funnel.1 - 16.0), 12.0, 0.4, true);
        }
        cv.lay(&mut im, 1.0);
        sheet.add(&im, 30, 100, 300, 310);
    }
    sheet.write("tug-sea.png", 4, 2);

    // its stern toward us: the rope goes over the deck and behind the ball
    let mut sheet = Sheet::new();
    for (i, th) in [-2.0, -2.36, -2.9, 2.9].into_iter().enumerate() {
        let mut im = frame([ICE, DARK, SAND, DARK][i]);
        fog_on(&mut im, &Bank::default(), |_| {});
        let q = ring(-0.8 + 0.6 * i as f64, 1.0);
        let t = Tug {
            at: px(q, 0.0),
            s: scale(q),
            th,
            ..Tug::default()
        };
        shade(&mut im, &t.foot(), 0.5);
        let stern = t.places().stern;
        let mut far = Canvas::screen();
        rope::tow(&mut far, stern, post(), 6.0, 0.3, None, 0.0);
        far.lay(&mut im, 1.0);
        // on the boat: only as much of the rope as lies on its pixels
        let boat = t.draw().back;
        afloat(&mut im, &t, |cv| {
            far.each(|x, y, c| {
                if boat.get(x, y).is_some() {
                    cv.put(x, y, c);
                }
            });
        });
        sheet.add(&im, 30, 100, 300, 310);
    }
    sheet.write("tug-away.png", 4, 2);

    // the slack loop, loose to tight, and the chain
    let mut sheet = Sheet::new();
    for (i, u) in [0.0, 0.5, 1.0].into_iter().enumerate() {
        let mut im = frame([ICE, DARK, SAND][i]);
        let q = ring(0.6, -1.0);
        let mid = ring(-0.4, 0.9);
        let t = Tug {
            at: px(q, 0.0),
            s: scale(q),
            th: 0.4 + 2.0,
            ..Tug::default()
        };
        let d = t.draw();
        let mut cv = Canvas::screen();
        rope::lay_loop(&mut cv, d.stern, px(mid, 0.0), 42.0, post(), u);
        rope::chain(&mut cv, (300.0, 150.0), (290.0, 260.0), 9.0);
        rope::chain(&mut cv, (320.0, 150.0), (330.0, 260.0), 14.0);
        cv.lay(&mut im, 1.0);
        ball(&mut im, px(mid, 0.6), scale(mid), [230, 190, 60]);
        sail(&mut im, &t);
        sheet.add(&im, 30, 100, 310, 310);
    }
    sheet.write("rope-loop.png", 3, 2);
}

const GOLD: Rgb = [230, 190, 60];

#[test]
#[ignore = "draws sheets to look at"]
fn the_buoy_and_the_mine() {
    let mut sheet = Sheet::new();
    let floor = |i: usize| frame([SAND, DARK, ICE][i % 3]);
    let at = (180.0, 280.0);
    for (i, r) in [-0.25, 0.0, 0.25].into_iter().enumerate() {
        let mut im = floor(i);
        let mut cv = Canvas::screen();
        mine::buoy(&mut cv, at, 1.0, r, -2.4 * r);
        cv.lay(&mut im, 1.0);
        sheet.add(&im, 110, 215, 140, 120);
    }
    let mut im = floor(0);
    let mut cv = Canvas::screen();
    mine::mine(
        &mut cv,
        at,
        &Mine {
            spin: 0.2,
            lit: 0,
            bent: 0,
            horns: 0.4,
            blink: 0.0,
            ..Mine::default()
        },
    );
    mine::cap(&mut cv, (214.0, 246.0), 1.0, 0.9, true);
    mine::cap(&mut cv, (140.0, 306.0), 0.8, -1.2, false);
    cv.lay(&mut im, 1.0);
    sheet.add(&im, 110, 215, 140, 120);
    for i in 0..=4_u8 {
        let mut im = floor(usize::from(i));
        let mut cv = Canvas::screen();
        mine::mine(
            &mut cv,
            at,
            &Mine {
                spin: 0.13 + 0.3 * f64::from(i),
                lit: i,
                bent: i,
                horns: 1.0,
                blink: 0.0,
                ..Mine::default()
            },
        );
        cv.lay(&mut im, 1.0);
        ball(&mut im, (232.0, 300.0), 1.0, GOLD);
        sheet.add(&im, 110, 215, 140, 120);
    }
    let mut im = floor(1);
    let mut cv = Canvas::screen();
    mine::mine(
        &mut cv,
        at,
        &Mine {
            spin: 1.2,
            lit: 4,
            bent: 4,
            horns: 1.0,
            blink: 1.0,
            ..Mine::default()
        },
    );
    cv.lay(&mut im, 1.0);
    sheet.add(&im, 110, 215, 140, 120);
    for (i, u) in [0.05, 0.3, 0.55, 0.8].into_iter().enumerate() {
        let mut im = floor(i);
        let mut cv = Canvas::screen();
        mine::star(&mut cv, (146.0, 270.0), u, 0.8, &mine::HIT);
        mine::crown(&mut cv, (212.0, 296.0), u, 1.0);
        cv.lay(&mut im, 1.0);
        sheet.add(&im, 110, 215, 140, 120);
    }
    sheet.write("mine.png", 7, 2);

    let mut sheet = Sheet::new();
    for (i, u) in [0.02, 0.07, 0.15, 0.4, 0.66, 0.78, 0.88, 0.95].into_iter().enumerate() {
        let mut im = floor(i);
        let mut cv = Canvas::screen();
        mine::column(&mut cv, (180.0, 330.0), u, 1.0);
        cv.lay(&mut im, 1.0);
        if u < 0.9 {
            ball(&mut im, mine::column_top((180.0, 330.0), u, 1.0), 1.0, GOLD);
        }
        sheet.add(&im, 70, 120, 220, 280);
    }
    sheet.write("column.png", 8, 1);
}

#[test]
#[ignore = "draws sheets to look at"]
fn the_kraken() {
    let mut sheet = Sheet::new();
    let bored = Pupil::Bar(1.0);
    for (i, (rise, lids, p, look)) in [
        (0.45, 0.5, bored, (0.0, 0.0)),
        (1.0, 0.45, bored, (0.0, 0.0)),
        (1.0, 0.22, bored, (-0.9, 0.9)),
        (1.0, 1.0, bored, (0.0, 0.0)),
        (1.0, 0.7, bored, (0.8, 0.2)),
        (1.0, 0.0, Pupil::Round(0.7), (0.0, 0.5)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut im = frame([DARK, ICE, SAND][i % 3]);
        fog_on(
            &mut im,
            &Bank {
                wide: if i == 5 { 0.0 } else { 1.0 },
                t: i as f64,
                ..Bank::default()
            },
            |cv| {
                kraken::head(cv, post(), rise, lids, p, look);
            },
        );
        sheet.add(&im, 40, 0, 280, 160);
    }
    sheet.write("kraken-head.png", 3, 2);

    let mut sheet = Sheet::new();
    let tips = [px(ring(-0.5, 0.2), 0.0), px(ring(0.9, 0.9), 0.0)];
    for (i, u) in [0.0, 0.6, 0.85, 1.0].into_iter().enumerate() {
        let mut im = frame([ICE, DARK, SAND, DARK][i]);
        fog_on(
            &mut im,
            &Bank {
                wide: 1.0,
                ..Bank::default()
            },
            |cv| {
                kraken::head(cv, post(), 1.0, 0.45, bored, (0.0, 0.6));
            },
        );
        shade(&mut im, &kraken::strip(-1.0, tips[0], 20.0), 0.5);
        let mut cv = Canvas::screen();
        kraken::arm(&mut cv, &kraken::slapped(-1.0, tips[0], u), 20.0, 7.0, 1.0);
        kraken::arm(&mut cv, &kraken::slapped(1.0, tips[1], 1.0), 20.0, 7.0, -1.0);
        cv.lay(&mut im, 1.0);
        sheet.add(&im, 0, 0, 360, 420);
    }
    for (i, (b, from)) in [
        ((132.0, 196.0), (-14.0, 360.0)),
        ((236.0, 190.0), (374.0, 340.0)),
        ((176.0, 150.0), (-14.0, 300.0)),
        ((110.0, 290.0), (-14.0, 380.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut im = frame([DARK, ICE, SAND, ICE][i]);
        fog_on(
            &mut im,
            &Bank {
                wide: 1.0,
                ..Bank::default()
            },
            |cv| {
                kraken::head(cv, post(), 1.0, 0.45, bored, (0.0, 0.6));
            },
        );
        let (mut back, mut front) = (Canvas::screen(), Canvas::screen());
        kraken::hold(&mut back, &mut front, b, from);
        back.lay(&mut im, 1.0);
        ball(&mut im, b, 1.0, GOLD);
        front.lay(&mut im, 1.0);
        sheet.add(&im, 0, 0, 360, 420);
    }
    sheet.write("kraken-arms.png", 4, 1);
}

#[test]
#[ignore = "draws sheets to look at"]
fn the_ship() {
    let mut sheet = Sheet::new();
    let a = Eye::Anchor(0.0);
    let (f, k0) = ship::far(post());
    for (i, (by, k, left, right, foam)) in [
        (f.1, k0, a, a, 0.0),
        (150.0, 0.30, a, a, 0.4),
        (210.0, 0.50, a, a, 1.0),
        (300.0, ship::FULL, a, a, 1.0),
        (396.0, ship::FULL, a, Eye::Anchor(0.3), 0.7),
        (396.0, ship::FULL, a, Eye::Hole, 0.2),
        (396.0, ship::FULL, a, Eye::Shut(0.55), 0.2),
        (396.0, ship::FULL, a, Eye::Shut(1.0), 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut im = frame([DARK, ICE, SAND][i % 3]);
        let o = Bow {
            left,
            right,
            foam,
            lit: true,
            t: i as f64,
        };
        let on = |cv: &mut Canvas| ship::bow(cv, post().0, by, k, &o);
        let wide = if k > 0.35 { 1.0 } else { 0.0 };
        fog_on(
            &mut im,
            &Bank {
                wide,
                lights: Lights::Off,
                ..Bank::default()
            },
            |cv| {
                if i < 2 {
                    on(cv)
                }
            },
        );
        let mut cv = Canvas::screen();
        if i >= 2 {
            on(&mut cv);
        }
        if i == 5 {
            rope::chain(&mut cv, ship::eye_at(post().0, by, k, 1.0), (222.0, 330.0), 9.0);
            ship::anchor(&mut cv, (222.0, 352.0), 1.1, 0.15);
        }
        cv.lay(&mut im, 1.0);
        sheet.add(&im, 0, 0, 360, 440);
    }
    sheet.write("ship.png", 4, 1);
    let mut im = frame(DARK);
    let mut cv = Canvas::screen();
    ship::bow(
        &mut cv,
        post().0,
        396.0,
        ship::FULL,
        &Bow {
            right: Eye::Shut(1.0),
            foam: 0.6,
            ..Bow::default()
        },
    );
    cv.lay(&mut im, 1.0);
    let mut one = Sheet::new();
    one.add(&im, 40, 40, 280, 390);
    let mut im = frame(SAND);
    let mut cv = Canvas::screen();
    ship::bow(&mut cv, post().0, 160.0, 0.30, &Bow::default());
    cv.lay(&mut im, 1.0);
    one.add(&im, 40, 0, 280, 390);
    one.write("ship-close.png", 2, 3);
}

#[test]
#[ignore = "draws sheets to look at"]
fn the_card() {
    let card = Layout::plain("CONTRABASS CLARINET", "CONTRABASS CLARINET");
    for w in &card.words {
        println!("{} at {} {} scale {} {:?}", w.text, w.cx, w.cy, w.scale, w.panel);
    }
    let mut im = Img::<f32>::new(W, H, 3);
    for side in 0..2 {
        let mut base = Img::<f64>::new(W, H, 3);
        panel::wall(&mut base);
        let (pic, op) = panel::deco(side, &card);
        for y in 0..H {
            for x in 0..W {
                if op.px(x, y)[0] > 0.0 {
                    base.px_mut(x, y).copy_from_slice(pic.px(x, y));
                }
            }
        }
        let b = card.balls[side];
        let [back, front] = panel::worn(side, b.r);
        let half = (back.w / 2) as i32;
        let mut on = Canvas::screen();
        let lay = |cv: &mut Canvas, o: &Img<u8>| {
            for y in 0..o.h {
                for x in 0..o.w {
                    let p = o.px(x, y);
                    if p[3] > 0 {
                        cv.put(
                            x as i32 - half + b.cx as i32,
                            y as i32 - half + b.cy as i32,
                            [p[0], p[1], p[2]],
                        );
                    }
                }
            }
        };
        lay(&mut on, &back);
        on.disc((b.cx, b.cy), b.r, [24, 124, 132]);
        on.disc((b.cx, b.cy), b.r - 5.0, [186, 214, 212]);
        lay(&mut on, &front);
        for y in 0..H {
            for x in 0..W {
                if (layout::side().px(x, y)[0] > 0.0) == (side == 0) {
                    let c = on.get(x as i32, y as i32);
                    for i in 0..3 {
                        im.px_mut(x, y)[i] = c.map_or(base.px(x, y)[i] as f32, |c| f32::from(c[i]));
                    }
                }
            }
        }
    }
    let mut cv = Canvas::screen();
    for w in &card.words {
        let (hw, hh) = (
            0.5 * f64::from(w.w.unwrap_or(6 * w.text.len() as i32 * w.scale as i32)),
            3.5 * f64::from(w.scale),
        );
        for (a, b) in [
            ((-hw, -hh), (hw, -hh)),
            ((hw, -hh), (hw, hh)),
            ((hw, hh), (-hw, hh)),
            ((-hw, hh), (-hw, -hh)),
        ] {
            cv.line((w.cx + a.0, w.cy + a.1), (w.cx + b.0, w.cy + b.1), 1.0, [255, 255, 0]);
        }
    }
    cv.lay(&mut im, 1.0);
    let mut one = Sheet::new();
    one.add(&im, 0, 0, W, H);
    one.write("card.png", 1, 2);
}

#[test]
#[ignore = "draws sheets to look at"]
fn the_tyre_and_the_poses() {
    let mut sheet = Sheet::new();
    // the tyre pressed flat on an enemy: it lies over the enemy's ball
    for th in [-0.35, 0.9] {
        for i in 0..7_u8 {
            let mut im = frame([DARK, ICE, SAND][usize::from(i) % 3]);
            let t = Tug {
                th,
                squash: f64::from(i) / 6.0,
                ..Tug::default()
            };
            let d = sail(&mut im, &t);
            let a = th + std::f64::consts::FRAC_PI_4;
            let e = (d.tyre.0 + 22.0 * dm::cos(a), d.tyre.1 + 18.0 * dm::sin(a) - 4.0);
            ball(&mut im, e, 1.0, [232, 184, 60]);
            d.tyre_canvas.lay(&mut im, 1.0);
            sheet.add(&im, 100, 210, 190, 150);
        }
    }
    let t = Tug::default();
    let poses = [
        Tug { roll: 0.22, ..t },
        Tug { roll: -0.22, ..t },
        Tug { pitch: 0.24, ..t },
        Tug { pitch: -0.18, ..t },
        Tug { lift: 0.7, ..t },
        Tug { funnel: 0.5, ..t },
        Tug { funnel: 1.0, ..t },
    ];
    for th in [-0.35, 2.4] {
        for (i, t) in poses.iter().enumerate() {
            let mut im = frame([DARK, ICE, SAND][i % 3]);
            sail(&mut im, &Tug { th, ..*t });
            sheet.add(&im, 100, 210, 190, 150);
        }
    }
    sheet.write("tyre-poses.png", 7, 2);
}

/// Turns the tug slowly: how many pixels change from one step to the next, and how much of the ball's number is covered.
#[test]
fn it_turns_steadily_and_never_covers_its_number() {
    let look = |i: u32| {
        let t = Tug {
            th: dm::TAU * f64::from(i) / 720.0,
            ..Tug::default()
        };
        let d = t.draw();
        let mut cv = Canvas::screen();
        cv.stamp(&d.back);
        cv.disc(d.ball, 31.0, [1, 2, 3]);
        cv.stamp(&d.front);
        for y in 6..19 {
            for x in -12..=12 {
                let q = ((d.ball.0 + f64::from(x)) as i32, (d.ball.1 + f64::from(y)) as i32);
                assert!(
                    d.front.get(q.0, q.1).is_none(),
                    "heading {i}: the front lies on the number at {x} {y}"
                );
            }
        }
        cv
    };
    let mut last = look(0);
    let mut most = (0, 0);
    for i in 1..=720 {
        let now = look(i);
        let mut n = 0;
        for y in 0..now.h {
            for x in 0..now.w {
                n += i32::from(now.get(x, y) != last.get(x, y));
            }
        }
        most = most.max((n, i));
        last = now;
    }
    println!("at most {} pixels change in half a degree, at step {}", most.0, most.1);
    assert!(most.0 < 700, "{most:?}");
}

/// The middle of all pixels of `cv` for which `g` holds.
fn middle(cv: &Canvas, g: impl Fn(Rgb) -> bool) -> P2 {
    let (mut n, mut q) = (0.0, (0.0, 0.0));
    cv.each(|x, y, c| {
        if g(c) {
            n += 1.0;
            q = (q.0 + f64::from(x), q.1 + f64::from(y));
        }
    });
    assert!(n > 0.0, "no such light");
    (q.0 / n, q.1 / n)
}

/// So one sees, when the ship comes out: the lights in the fog were its bridge.
#[test]
fn the_ship_far_off_has_its_lights_where_the_fog_had_them() {
    let (mut fog, mut front) = (Canvas::screen(), Canvas::screen());
    let o = Bank {
        lights: Lights::Steps(6.0),
        ..Bank::default()
    };
    fog::bank(&mut fog, &mut front, post(), &o);
    let mut ship = Canvas::screen();
    let (foot, k) = ship::far(post());
    ship::bow(&mut ship, foot.0, foot.1, k, &Bow::default());
    let green = |c: Rgb| c[1] > 200 && c[0] < 110 && c[2] < 170;
    let red = |c: Rgb| c[0] == 255 && c[1] < 90;
    for (what, a, b) in [
        ("green", middle(&fog, green), middle(&ship, green)),
        ("red", middle(&fog, red), middle(&ship, red)),
    ] {
        println!("{what}: {a:?} {b:?}");
        assert!(
            (a.0 - b.0).abs() < 2.5 && (a.1 - b.1).abs() < 2.5,
            "{what}: {a:?} {b:?}"
        );
    }
}

/// The rider's place is on the column, and the column has gone when its life ends.
#[test]
fn the_column_carries_its_rider() {
    let at = (180.0, 300.0);
    for i in 1..20 {
        let u = f64::from(i) / 20.0;
        let mut cv = Canvas::screen();
        mine::column(&mut cv, at, u, 1.0);
        let top = mine::column_top(at, u, 1.0);
        assert!((top.0 - at.0).abs() < 8.0 && top.1 <= at.1, "{u}: {top:?}");
        if (0.2..0.6).contains(&u) {
            assert!(top.1 < at.1 - 100.0, "{u}: {top:?}");
            assert!(cv.get(180, top.1 as i32 + 34).is_some(), "{u}: nothing under its rider");
        }
    }
}
