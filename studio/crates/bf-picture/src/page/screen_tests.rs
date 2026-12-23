//! What must stay true of the screen over the page (the better version's review, r10): its words can be read and lie
//! over nothing that matters, the ask is there long enough, and the last frame meets the first. (That it says what the
//! record says, [`super::hud`] tests itself.)

use std::collections::BTreeSet;
use std::sync::Arc;

use bf_barfight::kit::kit;
use bf_barfight::time::clock_at;
use bf_barfight::{Match, Setup, run};

use super::balls::drawn_r;
use super::camera::to_screen;
use super::hud::UNDER_RAIL;
use super::tests::{MATCHES, art, name, picture_of, request_art};
use super::{BarArt, BarPicture};
use crate::config::{DUR, H, W, safe_overshoot};
use crate::ui::Kind;

/// The match `m` of the sample played again on the clock the videos have: turn 1 aims while the card is still there. (The
/// sample's own has a bar before it.)
fn on_air(m: &Match) -> Match {
    let kits = [0, 1].map(|i| kit(&m.names[i]).expect("a kit"));
    let setup = Setup {
        names: m.names.clone(),
        kits,
        bar: m.settings,
        clock: clock_at(m.clock.bpm),
        handicap: [1.0; 2],
        dmg_scale: 1.0,
        seed: m.seed,
    };
    run(&setup, true)
}

/// The sample's `k`th match on the videos' clock drawn with `art`.
fn picture(k: usize, art: BarArt) -> BarPicture {
    picture_of(Arc::new(on_air(&MATCHES[k])), art)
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
/// its ink, inside the phone's safe zone and clear of its buttons, and through the match no number, slip or NEXT lies over
/// a ball that shoots or is aimed at, then over one struck a moment ago, nor over the one that comes next once NEXT says
/// so. Read off the draw log every quarter second of matches of 1 to 4 a side, with and without a request; all there is to
/// read is met.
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
            if t < m.clock.bar || m.t_ko.is_some_and(|ko| t >= ko) {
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
                let (x, y) = to_screen(view, m.balls[ball].x, m.balls[ball].y);
                for b in log.boxes.iter().filter(|b| b.y0 >= UNDER_RAIL) {
                    let across = x - x.clamp(f64::from(b.x0), f64::from(b.x1));
                    let down = y - y.clamp(f64::from(b.y0), f64::from(b.y1));
                    let off = across.hypot(down) - drawn_r(view.2);
                    if off < -3.0 {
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

/// The ask can be read: in every match of the sample that ends inside the K.O.'s window it is on the screen for three
/// seconds at the least, and before it the winners' headline has a beat of its own.
#[test]
fn the_ask_can_be_read() {
    let (from, to) = bf_barfight::time::KO_WINDOW;
    let in_window = |m: &&Match| m.t_ko.is_some_and(|ko| (from..=to).contains(&ko));
    let mut n = 0;
    let matches: Vec<Match> = MATCHES.iter().map(on_air).collect();
    for m in matches.iter().filter(in_window) {
        let times = super::cards::Times::new(m);
        let (won, ask) = (times.won.expect("a headline"), times.ask.expect("an ask"));
        let gone = times.last + super::cards::FILLS_AT * times.bar / 4.0;
        assert!(
            gone - ask >= 3.0 - 1e-6 && ask - won >= times.bar / 4.0 - 1e-6,
            "{}: {ask} to {gone}",
            name(m)
        );
        n += 1;
    }
    assert!(n >= 10, "{n} matches end in the window");
}
