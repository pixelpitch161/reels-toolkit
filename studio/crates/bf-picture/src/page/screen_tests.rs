//! What must stay true of the screen over the page (the better version's review, r10): its words can be read and lie
//! over nothing that matters, the ask is there long enough, and the last frame meets the first. (That it says what the
//! record says, [`super::hud`] tests itself.)

use std::collections::BTreeSet;
use std::sync::Arc;

use bf_barfight::Side;
use bf_barfight::time::clock_of;
use bf_core::dmath;

use super::balls::drawn_r;
use super::camera::to_screen;
use super::cards::{FILLS_AT, Times};
use super::hud::UNDER_RAIL;
use super::tests::{MATCHES, art, name, picture_of, request_art};
use super::{BarArt, BarPicture};
use crate::config::{DUR, H, W, safe_overshoot};
use crate::ui::Kind;

/// How many pixels of a ball's rim a word's box may cover: less than a quarter of the ball, whose instrument stands clear.
const RIM: f64 = 12.0;
/// How many pixels a word's box may reach into another's: their ink.
const COVERS: i32 = 6;

/// The sample's `k`th match drawn with `art`.
fn picture(k: usize, art: BarArt) -> BarPicture {
    picture_of(Arc::new(MATCHES[k].clone()), art)
}

/// The last frame meets the first: over the video's last bar the room is drawn as it is before the video starts, on a
/// clean page with nobody on it, and by its last frame the next fight's bill has filled up into frame 0 but for its
/// title, which falls to hit on frame 0.
#[test]
fn the_last_frame_meets_the_first() {
    for k in [0, 2, 3, 13] {
        let pic = picture(k, art(30));
        let m = pic.record();
        let last = f64::from(m.clock.bars - 1) * m.clock.bar;
        let times = &pic.screen.times;
        assert_eq!((times.room(last - 0.01), times.room(last)), (last - 0.01, last - DUR));
        let (first, end) = (pic.frame(0), pic.frame(pic.nf() - 1));
        let under_the_title = 200 * 3 * W..;
        let off = (first.data[under_the_title.clone()]
            .iter()
            .zip(&end.data[under_the_title]))
        .map(|(&a, &b)| f64::from(a.abs_diff(b)))
        .sum::<f64>();
        let mean = off / (3 * W * (H - 200)) as f64;
        assert!(mean < 3.0, "{}: the last frame is {mean:.2} off the first", name(m));
    }
}

/// Every word on the screen can be read on a phone and hides nothing that matters: it is 14 pixels high at the least with
/// its ink, inside the phone's safe zone and clear of its buttons, and through the match no word lies over another, and no
/// number, slip or NEXT over a ball that shoots or is aimed at, then over one struck a moment ago, nor over the one that
/// comes next once NEXT says so. Read off the draw log every quarter second of matches of 1 to 4 a side, with and without a
/// request; all there is to read is met.
#[test]
fn words_can_be_read() {
    let mut seen = BTreeSet::new();
    let mut bad: Vec<String> = Vec::new();
    for (k, art) in [
        (0, art(30)),
        (13, request_art(30)),
        (2, art(30)),
        (3, request_art(30)),
        (58, art(30)),
    ] {
        let pic = picture(k, art);
        let m = pic.record();
        let beat = m.clock.bar / 4.0;
        for q in 0..=244 {
            let t = f64::from(q) * 0.25;
            let log = pic.log_at(t);
            for b in &log.boxes {
                for (wrong, how) in [
                    (b.kind != Kind::Label, "no word"),
                    (b.y1 - b.y0 < 14, "too small"),
                    (safe_overshoot(b.x0, b.y0, b.x1, b.y1) != 0, "outside the safe zone"),
                ] {
                    if wrong {
                        bad.push(format!("{} at {t}: {b:?} is {how}", name(m)));
                    }
                }
                seen.insert(b.info.clone());
            }
            let Some(turn) = (m.turns.iter()).find(|turn| turn.t_aim <= t && t < turn.t_end) else {
                continue;
            };
            // (not under the opening's bill, nor under the last bar's in a match without a K.O.)
            if t < m.clock.bar || !pic.screen.times.matched(t) || m.t_ko.is_some_and(|ko| t >= ko) {
                continue;
            }
            for (i, b) in log.boxes.iter().enumerate() {
                for o in &log.boxes[..i] {
                    let across = b.x1.min(o.x1) - b.x0.max(o.x0);
                    let down = b.y1.min(o.y1) - b.y0.max(o.y0);
                    if across.min(down) > COVERS {
                        bad.push(format!("{} at {t}: {b:?} covers {o:?}", name(m)));
                    }
                }
            }
            // (a number goes along with a ball that is knocked away, past its mates)
            if turn.knocks.iter().any(|k| k.t <= t && t < k.t + beat) {
                continue;
            }
            // the balls that matter now, as they are drawn
            let next = m.turns.get(turn.index() + 1).and_then(|next| next.ball);
            let next = next.filter(|_| t >= turn.t_aim + 6.0 * beat);
            let aimed = turn.aim.as_ref().map(|aim| aim.ball);
            let before = turn.ball.into_iter().chain(aimed).filter(|_| t < turn.t_one);
            let struck = (turn.hits.iter())
                .filter(|h| h.t <= t && t < h.t + 2.0 * beat && !h.popped)
                .map(|h| h.ball);
            let view = pic.camera(t);
            for ball in struck.chain(before).chain(next) {
                let (x, y) = pic.scene.lives.place(ball, t);
                let (x, y) = to_screen(view, x, y);
                for b in log.boxes.iter().filter(|b| b.y0 >= UNDER_RAIL) {
                    let across = x - x.clamp(f64::from(b.x0), f64::from(b.x1));
                    let down = y - y.clamp(f64::from(b.y0), f64::from(b.y1));
                    let off = dmath::hypot(across, down) - drawn_r(view.2);
                    if off < -RIM {
                        bad.push(format!(
                            "{} at {t}: {b:?} is {:.0} pixels over the ball {ball}",
                            name(m),
                            -off
                        ));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} words cannot be read: {bad:#?}", bad.len());
    let words = [
        "BAR FIGHT",
        "VS",
        "K.O.!",
        "FLUTE",
        "CLARINET",
        "LV2",
        "2",
        "3",
        "!",
        "NEXT",
        "DAMAGE DONE",
        "WANT A FIGHT?",
    ];
    for word in words {
        assert!(seen.contains(word), "no {word} in {seen:?}");
    }
    assert!(seen.iter().any(|w| w.starts_with("K.O. -")), "no K.O. number");
    assert!(seen.iter().any(|w| w.starts_with('-')), "no number");
}

/// The ask can be read: at every tempo, with the K.O. on any eighth inside its window, it is on the screen for three
/// seconds at the least, and before it the winners' headline has a beat of its own. And nothing stands still for long before
/// it: a photo that would lie there alone for four seconds waits for the last blow's second showing, which runs from
/// before the K.O. to after it, never backwards and always slower than life.
#[test]
fn the_ask_can_be_read() {
    let (from, to) = bf_barfight::time::KO_WINDOW;
    let mut m = MATCHES[0].clone();
    m.winner = Some(Side::A);
    let (mut n, mut shown) = (0, 0);
    for bars in 24..=44 {
        m.clock = clock_of(bars);
        for (turn, eighth) in (1..=m.clock.max_turns()).flat_map(|turn| (0..8).map(move |e| (turn, e))) {
            let ko = m.clock.eighth(turn, eighth);
            if !(from..=to).contains(&ko) {
                continue;
            }
            m.t_ko = Some(ko);
            let times = Times::new(&m);
            let (won, photo, ask) = (times.won, times.photo, times.ask);
            let (won, photo, ask) = (won.expect("a headline"), photo.expect("a photo"), ask.expect("an ask"));
            let gone = times.last + FILLS_AT * times.bar / 4.0;
            assert!(
                gone - ask >= 3.0 && won <= photo && photo < ask && ask - won >= times.bar / 4.0 - 1e-9,
                "{bars} bars, a K.O. at {ko:.2}: headline {won:.2}, photo {photo:.2}, ask {ask:.2} to {gone:.2}"
            );
            n += 1;
            let beat = times.bar / 4.0;
            assert!(
                ask - photo < 4.0,
                "{bars} bars, a K.O. at {ko:.2}: the photo lies there alone"
            );
            let on: Vec<f64> = (0..1830)
                .map(|f| f64::from(f) / 30.0)
                .filter(|&t| times.replay.is_some_and(|replay| replay.on(t)))
                .collect();
            let (Some(replay), Some(&first), Some(&last)) = (times.replay, on.first(), on.last()) else {
                continue;
            };
            shown += 1;
            assert!(won + 3.0 * beat - 1e-6 <= first && last < photo && photo + 2.0 * beat - 1e-6 <= ask);
            assert!(replay.room(first) < ko - 0.6 * beat && replay.room(last) > ko + 0.4 * beat);
            for t in on.windows(2) {
                let step = replay.room(t[1]) - replay.room(t[0]);
                assert!(step > 0.0 && step < t[1] - t[0], "{bars} bars: {step} at {}", t[0]);
            }
        }
    }
    println!("{shown} of {n} K.O.s are shown again");
    assert!(n >= 100 && 2 * shown > n, "{shown} of {n} K.O.s are shown again");
}
