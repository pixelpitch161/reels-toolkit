//! Sheets of the goose, its flock and its loot, for the eye. They are written to the folder `TN_SHEETS` names, each
//! picture on violet, ice and black side by side, once at three times its size and once as it is:
//!
//! `TN_SHEETS=/tmp/sheets cargo test --release -p bf-content tenor_sax::form2 -- --ignored`

use bf_core::dmath::{PI, sin};

use super::flock::{Chick, Face, Mood, Small, feather, goose_small, gosling, neck_only};
use super::goose::{Foot, P2, Part, Pose, carry};
use super::loot::{Cut, Thing, chips, gum};
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb, mix};

const FLOORS: [Rgb; 3] = [[120, 96, 190], [232, 240, 250], [12, 12, 20]];
const GREEN: Rgb = [60, 150, 110];
const ORANGE: Rgb = [230, 110, 30];

/// Writes `draw`, `w` x `h` px, to `name`.png.
fn sheet(name: &str, w: i32, h: i32, draw: impl Fn(&mut Canvas)) {
    let mut cv = Canvas::round((f64::from(w / 2), f64::from(h / 2)), w / 2, h / 2);
    draw(&mut cv);
    let Ok(dir) = std::env::var("TN_SHEETS") else { return };
    for zoom in [1usize, 3] {
        let (tw, th) = (w as usize * zoom, h as usize * zoom);
        let mut rgb = vec![0u8; tw * 3 * th * 3];
        for (k, floor) in FLOORS.iter().enumerate() {
            for y in 0..th {
                for x in 0..tw {
                    let (i, j) = ((x / zoom) as i32, (y / zoom) as i32);
                    let grid = k == 2 && (i % 18 == 0 || j % 18 == 0);
                    let bg = if grid { [40, 30, 90] } else { *floor };
                    let c = cv.get(i, j).unwrap_or(bg);
                    let o = (y * tw * 3 + k * tw + x) * 3;
                    rgb[o..o + 3].copy_from_slice(&c);
                }
            }
        }
        let file = std::path::Path::new(&dir).join(format!("{name}_{zoom}x.png"));
        bf_testdata::write_png_rgb(&file, tw * 3, th, &rgb);
    }
}

/// A stand-in for the ball the engine draws.
fn ball(cv: &mut Canvas, c: P2, col: Rgb, s: f64) {
    let dark = mix(col, [20, 6, 10], 0.5);
    cv.disc(c, 28.0 * s, dark);
    cv.disc(c, 26.5 * s, col);
    cv.disc(c, 22.0 * s, dark);
    cv.disc(c, 20.5 * s, [206, 190, 176]);
    cv.disc((c.0 - 8.0 * s, c.1 - 9.0 * s), 3.5 * s, [255; 3]);
    let sax = [[240, 200, 90], [200, 150, 50], [120, 80, 20]];
    let p = |x: f64, y: f64| (c.0 + x * s, c.1 + y * s);
    cv.rod(p(3.0, -14.0), p(1.0, 8.0), 1.0 * s, 2.0 * s, 0.0, sax, [60, 40, 10]);
    cv.rod(p(1.0, 8.0), p(7.0, 11.0), 2.0 * s, 2.5 * s, 0.0, sax, [60, 40, 10]);
    cv.rod(p(7.0, 11.0), p(10.0, 2.0), 2.5 * s, 4.0 * s, 0.0, sax, [60, 40, 10]);
    for y in 0..9 {
        for x in 0..19 {
            cv.put(c.0 as i32 - 9 + x, c.1 as i32 + 13 + y, [16, 14, 20]);
        }
    }
}

/// The whole goose round its ball, with what it holds, `side` of the way round to facing left.
fn goose(cv: &mut Canvas, p: &Pose, loot: Option<(Thing, f64)>) {
    p.draw(cv, Part::Behind);
    ball(cv, p.c, ORANGE, p.s);
    p.draw(cv, Part::Front);
    p.draw(cv, Part::Neck);
    p.draw(cv, Part::HeadUnder);
    if let Some((t, side)) = loot {
        let (beak, gaze) = p.beak();
        let ang = carry(gaze, side);
        t.draw(cv, t.handle(beak, ang, p.s, side), ang, p.s, 1.0);
        p.draw(cv, Part::HeadOver);
    }
}

fn number(value: i64) -> Thing {
    Thing::Number {
        value,
        rim: GREEN,
        turn: 0.0,
    }
}

fn foot(x: f64, y: f64, lift: f64, yaw: f64) -> Foot {
    Foot {
        at: (x, y),
        lift,
        slap: 0.0,
        yaw,
    }
}

/// `p` facing the other way: everything about it mirrored, never what it carries.
fn mirrored(p: &Pose) -> Pose {
    let mut q = p.clone();
    q.yaw = PI - p.yaw;
    q.gaze = PI - p.gaze;
    q.head.0 = -p.head.0;
    q.root.0 = -p.root.0;
    q.tail = -p.tail;
    for f in &mut q.feet {
        f.at.0 = -f.at.0;
        f.yaw = PI - f.yaw;
    }
    q
}

/// Dead still, the head up, looking at the enemy.
fn stare() -> Pose {
    Pose {
        gape: 0.42,
        brow: 0.35,
        ..Pose::default()
    }
}

/// Running, the neck along the floor; `step` counts strides.
fn run(step: f64) -> Pose {
    let w = sin(step * 2.0 * PI);
    Pose {
        head: (60.0, -10.0 + 2.0 * w),
        root: (15.0, -14.0),
        gaze: 0.05,
        bend: 0.7,
        gape: 0.42,
        brow: 1.0,
        feet: [
            foot(-4.0 + 12.0 * w, 31.0, (6.0 * w).max(0.0), -0.1),
            foot(2.0 - 12.0 * w, 36.0, (-6.0 * w).max(0.0), -0.1),
        ],
        tail: 0.5 * w,
        ..Pose::default()
    }
}

/// `u` of the way from `a` to `b`.
fn between(a: &Pose, b: &Pose, u: f64) -> Pose {
    let f = |x: f64, y: f64| x + (y - x) * u;
    let g = |x: P2, y: P2| (f(x.0, y.0), f(x.1, y.1));
    Pose {
        c: a.c,
        s: f(a.s, b.s),
        yaw: f(a.yaw, b.yaw),
        head: g(a.head, b.head),
        gaze: f(a.gaze, b.gaze),
        bend: f(a.bend, b.bend),
        root: g(a.root, b.root),
        gape: f(a.gape, b.gape),
        front: f(a.front, b.front),
        blink: f(a.blink, b.blink),
        brow: f(a.brow, b.brow),
        feet: std::array::from_fn(|i| Foot {
            at: g(a.feet[i].at, b.feet[i].at),
            lift: f(a.feet[i].lift, b.feet[i].lift),
            slap: f(a.feet[i].slap, b.feet[i].slap),
            yaw: f(a.feet[i].yaw, b.feet[i].yaw),
        }),
        wings: f(a.wings, b.wings),
        sweep: f(a.sweep, b.sweep),
        flap: f(a.flap, b.flap),
        tail: f(a.tail, b.tail),
        neck_fat: a.neck_fat,
        flash: f(a.flash, b.flash),
        dirt: f(a.dirt, b.dirt),
    }
}

/// The stare left and right, the look at YOU, the run, the whip.
#[test]
#[ignore = "writes pictures for the eye"]
fn stills() {
    sheet("1_stills", 300, 470, |cv| {
        let put = |p: Pose, x: f64, y: f64| Pose { c: (x, y), ..p };
        goose(cv, &put(stare(), 52.0, 90.0), Some((number(34), 0.0)));
        goose(cv, &put(mirrored(&stare()), 232.0, 90.0), Some((number(34), 1.0)));
        let mut you = Pose {
            head: (2.0, -64.0),
            front: 1.0,
            bend: 0.3,
            root: (1.0, -20.0),
            yaw: -PI / 2.0,
            ..Pose::default()
        };
        you.feet = [foot(-11.0, 33.0, 0.0, -PI / 2.0), foot(11.0, 34.0, 0.0, -PI / 2.0)];
        goose(cv, &put(you.clone(), 52.0, 208.0), None);
        you.brow = 1.0;
        you.gaze = -PI / 2.0;
        goose(cv, &put(you, 140.0, 208.0), Some((number(34), 0.5)));
        goose(cv, &put(run(0.25), 60.0, 285.0), Some((number(34), 0.0)));
        goose(cv, &put(mirrored(&run(0.75)), 230.0, 285.0), Some((number(34), 1.0)));
        // the whip: drawn back, the blow, through
        let back = Pose {
            head: (-34.0, -52.0),
            gaze: 2.3,
            bend: 0.5,
            gape: 0.42,
            brow: 1.0,
            ..Pose::default()
        };
        goose(cv, &put(back, 60.0, 415.0), Some((number(34), 0.0)));
        let blow = Pose {
            head: (52.0, -30.0),
            root: (14.0, -15.0),
            gaze: -0.1,
            bend: -0.3,
            gape: 0.42,
            brow: 1.0,
            ..Pose::default()
        };
        goose(cv, &put(blow, 165.0, 415.0), Some((number(34), 0.0)));
    });
}

/// Eight ways to face, each with the head the same way; the head alone at sixteen.
#[test]
#[ignore = "writes pictures for the eye"]
fn turns() {
    sheet("2_yaws", 440, 330, |cv| {
        for i in 0..8 {
            let a = f64::from(i) * PI / 4.0;
            let (c, s) = (bf_core::dmath::cos(a), sin(a));
            let p = Pose {
                c: (56.0 + 108.0 * f64::from(i % 4), 95.0 + 122.0 * f64::from(i / 4)),
                yaw: a,
                gaze: a,
                head: (13.0 * c, -66.0 - 3.0 * s),
                root: (5.0 * c, -20.0),
                feet: [
                    foot(-10.0 * s - 3.0 * c, 34.0 - 2.0 * c, 0.0, a),
                    foot(10.0 * s + 3.0 * c, 34.0 + 2.0 * c, 0.0, a),
                ],
                ..Pose::default()
            };
            goose(cv, &p, None);
        }
        for i in 0..16 {
            let a = f64::from(i) * PI / 8.0;
            let h = (22.0 + 26.5 * f64::from(i), 285.0);
            neck_only(cv, (h.0, 326.0), h, a, 0.0, 1.0, Face::default());
        }
    });
}

/// The wings, open every way.
#[test]
#[ignore = "writes pictures for the eye"]
fn wings() {
    sheet("3_wings", 480, 400, |cv| {
        let low = Pose {
            head: (0.0, 4.0),
            root: (0.0, -14.0),
            front: 1.0,
            yaw: -PI / 2.0,
            brow: 1.0,
            gape: 0.8,
            wings: 1.0,
            feet: [foot(-12.0, 32.0, 0.0, -PI / 2.0), foot(12.0, 32.0, 0.0, -PI / 2.0)],
            ..Pose::default()
        };
        for (i, sweep) in [1.0, 0.0, -1.0].into_iter().enumerate() {
            let x = 80.0 + 160.0 * i as f64;
            goose(
                cv,
                &Pose {
                    c: (x, 80.0),
                    sweep,
                    ..low.clone()
                },
                None,
            );
            let side = Pose {
                c: (x - 6.0, 200.0),
                wings: 1.0,
                sweep,
                ..run(0.25)
            };
            goose(cv, &side, None);
            let left = Pose {
                c: (x + 6.0, 320.0),
                wings: 1.0,
                sweep,
                ..mirrored(&run(0.25))
            };
            goose(cv, &left, None);
        }
    });
}

/// In-between poses: nothing may pop.
#[test]
#[ignore = "writes pictures for the eye"]
fn strips() {
    sheet("4_strip_run", 560, 420, |cv| {
        let blow = Pose {
            head: (46.0, -40.0),
            root: (12.0, -17.0),
            gaze: -0.5,
            bend: -0.4,
            ..run(0.0)
        };
        let back = Pose {
            head: (-30.0, -56.0),
            gaze: 2.1,
            bend: 0.6,
            ..stare()
        };
        let keys = [stare(), run(0.1), back, blow];
        for i in 0..12 {
            let u = f64::from(i) / 11.0 * 2.9999;
            let k = u as usize;
            let mut p = between(&keys[k], &keys[k + 1], u - k as f64);
            p.c = (62.0 + 138.0 * f64::from(i % 4), 95.0 + 135.0 * f64::from(i / 4));
            goose(cv, &p, Some((number(34), 0.0)));
        }
    });
    sheet("4b_strip_turn", 560, 420, |cv| {
        for i in 0..12 {
            let u = f64::from(i) / 11.0;
            let a = -PI * u;
            let (c, s) = (bf_core::dmath::cos(a), sin(a));
            let p = Pose {
                c: (70.0 + 138.0 * f64::from(i % 4), 95.0 + 135.0 * f64::from(i / 4)),
                yaw: a,
                gaze: a,
                front: 0.75 * s * s,
                head: (13.0 * c, -66.0 - 2.0 * s),
                root: (4.0 * c, -20.0),
                feet: [
                    foot(-10.0 * s - 3.0 * c, 34.0 - 2.0 * c, 0.0, a),
                    foot(10.0 * s + 3.0 * c, 34.0 + 2.0 * c, 0.0, a),
                ],
                ..stare()
            };
            goose(cv, &p, Some((number(34), u)));
        }
    });
    sheet("5_strip_front", 420, 330, |cv| {
        for i in 0..12 {
            let u = f64::from(i) / 11.0;
            let p = Pose {
                c: (45.0 + 68.0 * f64::from(i % 6), 90.0 + 122.0 * f64::from(i / 6)),
                front: u,
                blink: (1.0 - (u - 0.5).abs() * 5.0).max(0.0),
                ..Pose::default()
            };
            goose(cv, &p, None);
            let h = (24.0 + 34.0 * f64::from(i), 285.0);
            neck_only(cv, (h.0, 326.0), h, PI, u, 1.0, Face::default());
        }
    });
    sheet("6_strip_letter", 420, 200, |cv| {
        for i in 0..16 {
            let a = f64::from(i) * PI / 8.0;
            let c = (36.0 + 50.0 * f64::from(i % 8), 50.0 + 95.0 * f64::from(i / 8));
            Thing::Letter { ch: 'R', rim: GREEN }.draw(cv, c, a, 1.0, 1.0);
            cv.disc(c, 2.0, [255, 0, 0]);
        }
    });
}

/// The beak on the health bar far down on the score board; the bar bent, stretched, broken.
#[test]
#[ignore = "writes pictures for the eye"]
fn bars() {
    let whole = Thing::Bar {
        lit: 0.3,
        col: GREEN,
        cut: Cut::Whole,
        bend: 0.0,
        stretch: 1.0,
    };
    sheet("7_bar", 330, 420, |cv| {
        let p = Pose {
            c: (120.0, 60.0),
            yaw: -PI / 2.0,
            head: (30.0, 118.0),
            root: (8.0, 16.0),
            gaze: -1.2,
            bend: 0.6,
            gape: 0.4,
            feet: [foot(-13.0, 32.0, 0.0, -PI / 2.0), foot(11.0, 34.0, 0.0, -PI / 2.0)],
            ..Pose::default()
        };
        goose(cv, &p, None);
        whole.draw(cv, p.beak().0, 0.0, 1.0, 1.0);
        p.draw(cv, Part::HeadOver);
        let mut q = Pose {
            c: (60.0, 290.0),
            ..stare()
        };
        q.gape = 0.5;
        q.gaze = 0.12;
        goose(cv, &q, Some((whole, 0.0)));
        for (i, (cut, bend, stretch, ang)) in [
            (Cut::Whole, 0.7, 1.0, 0.0),
            (Cut::Whole, -0.7, 1.0, 0.0),
            (Cut::Whole, 0.0, 1.5, 0.0),
            (Cut::Inner, 0.0, 1.0, 0.0),
            (Cut::Outer, 0.0, 1.0, PI + 0.12),
        ]
        .into_iter()
        .enumerate()
        {
            let t = Thing::Bar {
                lit: 0.3,
                col: GREEN,
                cut,
                bend,
                stretch,
            };
            let x = if cut == Cut::Outer { 300.0 } else { 130.0 };
            t.draw(cv, (x, 262.0 + 32.0 * i as f64), ang, 1.0, 1.0);
        }
    });
}

/// Twenty necks behind the ropes; geese running; the heap.
#[test]
#[ignore = "writes pictures for the eye"]
fn flock() {
    sheet("8_flock", 360, 420, |cv| {
        let bread = (180.0, 120.0);
        for i in 0..14 {
            let k = f64::from(i % 7);
            let left = i < 7;
            let x = if left {
                172.0 - 23.0 * k - 12.0
            } else {
                188.0 + 23.0 * k + 12.0
            };
            let y = 61.0 + 17.0 * k;
            let up = 27.0 + 11.0 * super::ink::dice(5, i as u64);
            let head = (x, y - up);
            let to = bf_core::dmath::atan2(-(bread.1 - head.1), bread.0 - head.0);
            let front = 0.55 * (1.0 - ((bread.0 - x).abs() / 60.0).min(1.0));
            neck_only(cv, (x, y + 4.0), head, to, front, 0.85, Face::default());
        }
        Thing::Bread.lying(cv, bread, 0.2, 1.0);
        for i in 0..8 {
            let a = f64::from(i) * PI / 4.0;
            let at = (45.0 + 88.0 * f64::from(i % 4), 215.0 + 62.0 * f64::from(i / 4));
            goose_small(cv, at, a, f64::from(i) * 0.13, 1.0, Small::default());
        }
        let c = (100.0, 368.0);
        heap(cv, c, 0.3);
        for (i, peck) in [0.0, 0.3, 0.6, 1.0].into_iter().enumerate() {
            let look = Small {
                peck,
                ..Small::default()
            };
            goose_small(cv, (190.0 + 45.0 * i as f64, 385.0), 0.0, 0.1, 1.0, look);
        }
    });
}

/// A heap of geese on an enemy at `c`.
fn heap(cv: &mut Canvas, c: P2, t: f64) {
    let one = |cv: &mut Canvas, x: f64, y: f64, yaw: f64, i: f64, over: f64| {
        let look = Small {
            wings: if (i as i32) % 3 == 0 { 0.7 } else { 0.0 },
            peck: 0.5 + 0.5 * sin((t + i * 0.37) * 2.0 * PI),
            gape: 0.6,
            over,
            lift: 0.0,
        };
        goose_small(cv, (c.0 + x, c.1 + y), yaw, i * 0.21 + t, 0.85, look);
    };
    one(cv, -24.0, -14.0, 0.0, 0.0, 0.0);
    one(cv, 22.0, -16.0, PI, 1.0, 0.0);
    one(cv, 0.0, -26.0, -1.2, 2.0, 0.0);
    ball(cv, c, GREEN, 1.0);
    one(cv, -34.0, 8.0, 0.2, 3.0, 0.0);
    one(cv, 34.0, 6.0, PI - 0.2, 4.0, 0.0);
    one(cv, 2.0, -20.0, 0.4, 5.0, PI);
    one(cv, -18.0, 24.0, 0.7, 6.0, 0.0);
    one(cv, 19.0, 25.0, PI - 0.7, 7.0, 0.0);
}

/// Goslings in every mood and direction, feathers.
#[test]
#[ignore = "writes pictures for the eye"]
fn kids() {
    sheet("9_kids", 260, 170, |cv| {
        for (j, mood) in [Mood::Love, Mood::Run, Mood::Peep, Mood::Sad, Mood::Sit]
            .into_iter()
            .enumerate()
        {
            for i in 0..8 {
                let a = f64::from(i) * PI / 4.0;
                let at = (20.0 + 26.0 * f64::from(i), 32.0 + 30.0 * j as f64);
                let look = Chick {
                    step: 0.1 + 0.12 * f64::from(i),
                    walks: true,
                    mood,
                    heart: 1.0,
                };
                gosling(cv, at, a, look, 1.0);
            }
        }
        for i in 0..5 {
            feather(
                cv,
                (240.0, 25.0 + 30.0 * f64::from(i)),
                f64::from(i) * 1.1,
                1.0,
                [255, 253, 246],
            );
        }
    });
}

/// Everything it carries: held, lying, turning over, breaking, pulled out of the enemy.
#[test]
#[ignore = "writes pictures for the eye"]
fn loot() {
    sheet("10_loot", 360, 560, |cv| {
        for (i, v) in [7, 18, 34, 52, 88].into_iter().enumerate() {
            let y = 22.0 + 34.0 * i as f64;
            number(v).draw(cv, (12.0, y), 0.0, 1.0, 1.0);
            number(v).lying(cv, (150.0, y), 0.35 - 0.2 * i as f64, 1.0);
        }
        for i in 0..5 {
            let turn = f64::from(i) / 4.0;
            let t = Thing::Number {
                value: 66,
                rim: GREEN,
                turn,
            };
            t.draw(cv, (232.0, 26.0 + 46.0 * f64::from(i)), 0.0, 1.0, 1.0);
        }
        for i in 0..8 {
            let u = f64::from(i) / 8.0;
            let c = (20.0 + 88.0 * f64::from(i % 4), 278.0 + 50.0 * f64::from(i / 4));
            chips(cv, &number(34), c, 0.0, 1.0, (26.0, 0.0), u, 7);
        }
        Thing::Bread.draw(cv, (14.0, 370.0), 0.0, 1.0, 1.0);
        Thing::Bread.lying(cv, (62.0, 370.0), 0.5, 1.0);
        Thing::Baguette.draw(cv, (90.0, 372.0), 0.0, 1.0, 1.0);
        Thing::Baguette.lying(cv, (215.0, 372.0), 0.5, 1.0);
        for (i, ch) in ['T', 'R', 'U', 'M', 'P', 'E'].into_iter().enumerate() {
            Thing::Letter { ch, rim: GREEN }.lying(cv, (270.0 + 14.0 * i as f64, 370.0), 0.4 - 0.2 * i as f64, 1.0);
        }
        // the pull
        for (i, u) in [0.15, 0.6, 1.0].into_iter().enumerate() {
            let y = 420.0 + 45.0 * i as f64;
            let e = (190.0 + 34.0 * u, y);
            ball(cv, (e.0 + 26.0, e.1), GREEN, 0.75);
            let at = 176.0;
            gum(cv, (at + 14.0, y), (e.0 + 6.0, e.1), 2.0 * u, u, GREEN);
            Thing::Letter { ch: 'R', rim: GREEN }.draw(cv, (at, y), 0.0, 1.0, 1.0);
        }
        let p = Pose {
            c: (60.0, 500.0),
            head: (48.0, -26.0),
            root: (14.0, -15.0),
            gape: 0.4,
            brow: 1.0,
            bend: 0.9,
            ..Pose::default()
        };
        goose(cv, &p, Some((Thing::Letter { ch: 'E', rim: GREEN }, 0.0)));
        let p = Pose {
            c: (330.0, 520.0),
            ..mirrored(&p)
        };
        goose(cv, &p, Some((Thing::Letter { ch: 'E', rim: GREEN }, 1.0)));
    });
}

/// The states: hit, ruffled, a lump in the neck, a knot, the honk, brows and lids, the other fighters' colours.
#[test]
#[ignore = "writes pictures for the eye"]
fn states() {
    sheet("12_honk", 290, 260, |cv| {
        for (j, (gaze, front)) in [
            (0.0, 0.0),
            (0.6, 0.0),
            (-0.6, 0.0),
            (PI, 0.0),
            (0.0, 1.0),
            (PI / 2.0, 0.0),
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..7 {
                let p = Pose {
                    c: (25.0 + 40.0 * f64::from(i), 98.0 + 42.0 * j as f64),
                    gape: f64::from(i) / 6.0,
                    gaze,
                    front,
                    ..Pose::default()
                };
                p.draw(cv, Part::HeadUnder);
                if i % 2 == 1 {
                    p.draw(cv, Part::HeadOver);
                }
            }
        }
    });
    sheet("11_states", 440, 370, |cv| {
        let all = [
            Pose {
                dirt: 1.0,
                brow: -1.0,
                ..Pose::default()
            },
            Pose {
                flash: 0.7,
                dirt: 0.5,
                ..Pose::default()
            },
            Pose {
                neck_fat: Some(0.2),
                bend: 0.4,
                ..Pose::default()
            },
            Pose {
                neck_fat: Some(0.6),
                bend: 0.4,
                ..Pose::default()
            },
            Pose {
                bend: 2.5,
                ..Pose::default()
            },
            Pose {
                bend: 3.0,
                ..Pose::default()
            },
            Pose {
                gape: 1.0,
                brow: 0.6,
                head: (30.0, -58.0),
                gaze: 0.25,
                ..Pose::default()
            },
            Pose {
                head: (6.0, -84.0),
                bend: 0.1,
                gaze: 0.0,
                ..Pose::default()
            },
            Pose {
                blink: 1.0,
                ..Pose::default()
            },
            Pose {
                blink: 0.5,
                ..Pose::default()
            },
            Pose {
                brow: -1.0,
                ..Pose::default()
            },
            Pose {
                brow: 1.0,
                ..Pose::default()
            },
        ];
        for (i, p) in all.into_iter().enumerate() {
            let p = Pose {
                c: (45.0 + 70.0 * (i % 6) as f64, 98.0 + 125.0 * (i / 6) as f64),
                ..p
            };
            goose(cv, &p, None);
        }
        for (i, rim) in [
            [230, 220, 40],
            [20, 18, 26],
            [210, 212, 220],
            [255, 105, 180],
            [70, 100, 230],
            [200, 30, 40],
        ]
        .into_iter()
        .enumerate()
        {
            let t = Thing::Number {
                value: 34,
                rim,
                turn: 0.0,
            };
            t.draw(cv, (12.0 + 70.0 * i as f64, 350.0), 0.0, 1.0, 1.0);
        }
    });
}

/// How many pixels change from one picture to the next as `draw` goes from 0 to 1 in small steps: the most at once, where
/// that is, and the mean.
fn jumps(steps: i32, draw: impl Fn(&mut Canvas, f64)) -> (usize, f64, f64) {
    let shot = |u: f64| {
        let mut cv = Canvas::round((110.0, 110.0), 110, 110);
        draw(&mut cv, u);
        let px: Vec<Option<Rgb>> = (0..220 * 220).map(|i| cv.get(i % 220, i / 220)).collect();
        px
    };
    let mut last = shot(0.0);
    let (mut most, mut at, mut sum) = (0, 0.0, 0);
    for i in 1..=steps {
        let u = f64::from(i) / f64::from(steps);
        let next = shot(u);
        let n = last.iter().zip(&next).filter(|(a, b)| a != b).count();
        sum += n;
        if n > most {
            (most, at) = (n, u);
        }
        last = next;
    }
    (most, at, sum as f64 / f64::from(steps))
}

/// Every value of the pose may move freely: a small step never changes much of the picture at once.
#[test]
fn nothing_pops() {
    let base = Pose {
        c: (110.0, 120.0),
        ..Pose::default()
    };
    // a jump is a step that changes far more than the steps round it do
    let check = |name: &str, (most, at, mean): (usize, f64, f64)| {
        assert!(
            most as f64 <= 3.0 * mean + 60.0,
            "{name} pops at {at:.3}: {most} px at once, {mean:.0} as a rule"
        );
    };
    type Path = (&'static str, fn(&mut Pose, f64));
    let paths: [Path; 14] = [
        ("gaze", |p, u| p.gaze = u * 2.0 * PI),
        ("yaw", |p, u| p.yaw = u * 2.0 * PI),
        ("yaw, wings open", |p, u| {
            p.yaw = u * 2.0 * PI;
            p.wings = 1.0;
        }),
        ("front", |p, u| p.front = u),
        ("front from the left", |p, u| {
            p.gaze = PI;
            p.front = u;
        }),
        ("bend", |p, u| p.bend = -1.0 + 4.0 * u),
        ("blink", |p, u| p.blink = u),
        ("brow", |p, u| p.brow = 2.0 * u - 1.0),
        ("gape", |p, u| p.gape = u),
        ("wings", |p, u| p.wings = u),
        ("sweep", |p, u| {
            p.wings = 1.0;
            p.sweep = 2.0 * u - 1.0;
        }),
        ("dirt", |p, u| p.dirt = u),
        ("swallow", |p, u| p.neck_fat = Some(u)),
        ("reach", |p, u| p.head = (13.0 + 50.0 * u, -67.0 + 130.0 * u)),
    ];
    for (name, f) in paths {
        let seen = jumps(240, |cv, u| {
            let mut p = base.clone();
            f(&mut p, u);
            goose(cv, &p, None);
        });
        check(name, seen);
    }
    for (name, t) in [
        ("number", number(34)),
        ("letter", Thing::Letter { ch: 'R', rim: GREEN }),
        ("bread", Thing::Bread),
    ] {
        let turn = jumps(240, |cv, u| {
            let p = Pose {
                gaze: -PI * u,
                yaw: -PI * u,
                front: 0.75 * sin(PI * u) * sin(PI * u),
                ..base.clone()
            };
            goose(cv, &p, Some((t, u)));
        });
        check(name, turn);
        let round = jumps(240, |cv, u| {
            let p = Pose {
                gaze: 2.0 * PI * u,
                ..base.clone()
            };
            t.draw(cv, p.beak().0, p.gaze, 1.0, 1.0);
        });
        check(name, round);
    }
}
