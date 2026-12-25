//! The place's tests, on a few stills of the sample's matches: what its light may be (a lit spot in a coloured night,
//! never a jump), that something in the frame always moves, and that nothing on the counter hides the match.

use std::sync::Arc;

use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_barfight::{Play, Turn};
use bf_core::dmath;

use super::super::camera::to_page;
use super::super::lit::{World, knee, lamp};
use super::super::paper::PAPER;
use super::super::tests::{MATCHES, art, name, picture_of};
use super::super::{BarPicture, Draw};
use super::{BACK, Cam, Stands};
use crate::config::{FPS, H, W, lerp};
use crate::img::Rgb8;

/// How far from the page's edge the music and the balls begin (page units): what lies on the counter may lie over the
/// rim of the paper, no more.
const RIM: f64 = 14.0;
/// The frame's rows over the score's rail.
const TOP: usize = 80;

/// The picture of the sample's `k`th match.
fn picture(k: usize) -> BarPicture {
    picture_of(Arc::new(MATCHES[k].clone()), art(FPS))
}

/// The first frame of the picture's video at or after the picture's time `p`.
fn frame_at(pic: &BarPicture, p: f64) -> usize {
    (0..pic.nf())
        .find(|&f| pic.clock(seconds(f)) >= p)
        .expect("a frame of the match")
}

/// The video's time of the frame `f`.
fn seconds(f: usize) -> f64 {
    f as f64 / f64::from(FPS)
}

/// The match's turns in which a ball plays, with room for an aim.
fn played(pic: &BarPicture) -> impl Iterator<Item = &Turn> {
    (pic.record().turns.iter()).filter(|turn| turn.ball.is_some() && turn.t_one > turn.t_aim + 0.8)
}

/// How light the colour `c` (0 to 255 a channel) looks, 0 to 100, and how strong its colour is: CIE L* and chroma.
fn seen(c: [f64; 3]) -> (f64, f64) {
    let [r, g, b] = c.map(|v| {
        let v = v.clamp(0.0, 255.0) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            dmath::pow((v + 0.055) / 1.055, 2.4)
        }
    });
    let f = |t: f64| {
        if t > 0.008856 {
            dmath::pow(t, 1.0 / 3.0)
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047);
    let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883);
    (116.0 * y - 16.0, dmath::hypot(500.0 * (x - y), 200.0 * (y - z)))
}

/// The share of the blocks of 2 x 2 pixels that differ between the two frames by more than 10 levels in a channel.
fn moved(a: &Rgb8, b: &Rgb8) -> f64 {
    let block = |img: &Rgb8, x: usize, y: usize, c: usize| -> i32 {
        [(0, 0), (1, 0), (0, 1), (1, 1)]
            .map(|(dx, dy)| i32::from(img.px(2 * x + dx, 2 * y + dy)[c]))
            .iter()
            .sum()
    };
    let (w, h) = (W / 2, H / 2);
    let differ = |x, y| (0..3).any(|c| (block(a, x, y, c) - block(b, x, y, c)).abs() > 40);
    let n = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| differ(x, y));
    n.count() as f64 / (w * h) as f64
}

/// How light bare paper would be at the point (`sx`, `sy`) of the world `w`'s screen, L*.
fn paper(w: &World, (sx, sy): (f64, f64)) -> f64 {
    let (x, y) = to_page(w.d.view, sx, sy);
    let (light, _, _) = w.room([x, y, 0.0], [0.0, 0.0, 1.0], 0.0, 0.0, lamp(w.dim));
    seen(knee(std::array::from_fn(|c| f64::from(PAPER[c]) * light[c]))).0
}

/// Points all over the screen, 40 pixels apart.
fn points() -> Vec<(f64, f64)> {
    let across = |n: usize| (0..n).map(|i| 20.0 + 40.0 * i as f64);
    across(16).flat_map(|y| across(9).map(move |x| (x, y))).collect()
}

#[test]
fn an_aim_is_a_lit_spot_in_a_coloured_night_and_never_stands_still() {
    for k in [1, 6] {
        let pic = picture(k);
        // normal attacks (a special brings its own light), but the match's first: the camera stands on the opening picture
        // through that one's aim
        let shots = played(&pic).filter(|turn| matches!(turn.play, Play::Shot));
        let mut colour = Vec::new();
        for turn in shots.skip(1).take(3) {
            let f = frame_at(&pic, lerp(turn.t_aim, turn.t_one, 0.3));
            let [now, later] = [f, f + 2 * FPS as usize / 5].map(|f| pic.at(seconds(f)).0);
            let looks: Vec<(f64, f64)> = (now.data.chunks(3))
                .map(|c| seen(std::array::from_fn(|i| f64::from(c[i]))))
                .collect();
            let share = |is: &dyn Fn(f64, f64) -> bool| {
                looks.iter().filter(|&&(light, chroma)| is(light, chroma)).count() as f64 / looks.len() as f64
            };
            let (light, coloured) = (share(&|light, _| light > 70.0), share(&|_, chroma| chroma > 40.0));
            let moves = moved(&now, &later);
            let what = format!(
                "{} at {:.2} s: {light:.3} of the frame is light, {coloured:.3} in strong colour, {moves:.3} has \
                 moved .4 s later",
                name(pic.record()),
                seconds(f),
            );
            println!("{what}");
            assert!(light < 0.20 && moves >= 0.03, "{what}");
            colour.push(coloured);
        }
        let mean = colour.iter().sum::<f64>() / colour.len() as f64;
        assert!(
            colour.len() == 3 && mean >= 0.12,
            "{}: {mean:.3} of its aims is in strong colour ({colour:.3?})",
            name(pic.record()),
        );
    }
}

#[test]
fn the_night_round_a_special_is_no_blackout() {
    let pic = picture(1);
    let mut aims = 0;
    for turn in played(&pic).filter(|turn| matches!(turn.play, Play::Special { .. })) {
        let t = seconds(frame_at(&pic, lerp(turn.t_aim, turn.t_one, 0.4)));
        let d = Draw {
            pic: &pic,
            p: pic.clock(t),
            view: pic.camera(t),
        };
        let w = World::new(&d, Some(t));
        // a special that puts the lights out is dark on purpose
        if w.dim > 0.0 {
            continue;
        }
        aims += 1;
        let darkest = points().iter().map(|&at| paper(&w, at)).fold(100.0, f64::min);
        assert!(
            darkest >= 7.0,
            "{} at {t:.2} s: the paper is as dark as L* {darkest:.1}",
            name(pic.record()),
        );
    }
    assert!(aims > 0, "the match has a special's aim");
}

#[test]
fn nothing_on_the_counter_hides_a_ball_or_the_music() {
    for k in [1, 6, 30] {
        let pic = picture(k);
        for turn in played(&pic) {
            for p in [turn.t_aim, turn.t_one] {
                let t = seconds(frame_at(&pic, p));
                let d = Draw {
                    pic: &pic,
                    p: pic.clock(t),
                    view: pic.camera(t),
                };
                let w = World::new(&d, Some(t));
                let stands = Stands::new(&w);
                for i in (0..W * H).filter(|i| stands.at(i % W, i / W).is_some()) {
                    let (x, y) = to_page(d.view, (i % W) as f64 + 0.5, (i / W) as f64 + 0.5);
                    let music = x > RIM && x < PAGE_W - RIM && y > RIM && y < PAGE_H - RIM;
                    let ball = (w.balls.iter()).find(|b| dmath::hypot(b.at.0 - x, b.at.1 - y) < b.r / d.z());
                    assert!(
                        !music && ball.is_none(),
                        "{} at {t:.2} s: something of the counter's stands at ({x:.0}, {y:.0}), over {}",
                        name(pic.record()),
                        ball.map_or("the music".to_string(), |b| format!("the ball {}", b.ball)),
                    );
                }
            }
        }
    }
}

#[test]
fn the_back_bar_fills_the_top_however_wide_the_picture() {
    let mut barest = (1.0_f64, String::new());
    for k in [1, 6] {
        let pic = picture(k);
        for turn in played(&pic) {
            let t = seconds(frame_at(&pic, lerp(turn.t_aim, turn.t_one, 0.5)));
            let d = Draw {
                pic: &pic,
                p: pic.clock(t),
                view: pic.camera(t),
            };
            // the rows over the rail in which the wall is seen: none of them where the camera is close
            let cam = Cam::of(d.view);
            let wall = (0..TOP).filter(|&sy| cam.on(0.0, sy as f64 + 0.5).1 < BACK).count();
            if wall < TOP / 2 {
                continue;
            }
            let stands = Stands::new(&World::new(&d, Some(t)));
            let taken = (0..W * wall).filter(|i| stands.at(i % W, i / W).is_some()).count();
            let share = taken as f64 / (W * wall) as f64;
            if share < barest.0 {
                barest = (
                    share,
                    format!("{} at {t:.2} s, zoom {:.2}", name(pic.record()), d.view.2),
                );
            }
        }
    }
    println!("bottles stand before {:.2} of the wall: {}", barest.0, barest.1);
    assert!(
        (0.50..1.0).contains(&barest.0),
        "{:.2} of the wall: {}",
        barest.0,
        barest.1
    );
}

#[test]
fn the_light_never_jumps() {
    let points = points();
    let pic = picture(6);
    let mut before: Option<Vec<f64>> = None;
    // the largest change of the screen's mean in 4 frames, and the largest share of the screen that changes by more
    // than 20 L* in them (the lamp goes from one ball to the next, so its circle leaves one place and comes to
    // another; what may not be is that the room flashes), each with when
    let (mut mean, mut share) = ((0.0_f64, 0.0), (0.0_f64, 0.0));
    for f in (0..pic.nf()).step_by(4) {
        let t = pic.screen.times.room(seconds(f));
        let d = Draw {
            pic: &pic,
            p: pic.clock(t),
            view: pic.camera(t),
        };
        let w = World::new(&d, Some(t));
        // a lights-out may fall at once; and the last bar's picture is another's: the next fight's bill hides the cut
        let now = (w.dim == 0.0 && t >= 0.0).then(|| points.iter().map(|&at| paper(&w, at)).collect::<Vec<_>>());
        if let (Some(a), Some(b)) = (&before, &now) {
            let n = points.len() as f64;
            let by = (a.iter().sum::<f64>() - b.iter().sum::<f64>()).abs() / n;
            let jumped = a.iter().zip(b).filter(|(a, b)| (*a - *b).abs() > 20.0).count() as f64 / n;
            mean = if by > mean.0 { (by, t) } else { mean };
            share = if jumped > share.0 { (jumped, t) } else { share };
        }
        before = now;
    }
    let what = format!(
        "{}: in 4 frames the screen's mean goes {:.1} L* (at {:.2} s), and {:.2} of it more than 20 L* (at {:.2} s)",
        name(pic.record()),
        mean.0,
        mean.1,
        share.0,
        share.1,
    );
    println!("{what}");
    assert!(mean.0 <= 20.0 && share.0 < 0.5, "{what}");
}
