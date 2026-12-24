//! The last blow once more. Where a match ends early enough, the video has some beats between the winners' headline and
//! their photo in which nothing new would happen: there it goes back and shows the blow that ended the match again, in slow
//! motion and with nothing written over it (the first time K.O.! lies on it a frame after it lands).
//!
//! A walnut board with the winners' glass on it sweeps across the screen as the picture goes back, and another as it
//! returns; between them the picture stands between two dark bars, REPLAY and a red lamp on the upper one, so that nobody
//! takes it for one more turn. What is seen is the room itself at another time ([`Replay::room`]): a frame of it costs what
//! every frame costs.

use bf_core::dmath;

use super::BarPicture;
use super::paint::{self, CREAM, Glass, INK, Ink, Letters, RED, Stand, disc, fat, mix, over};
use crate::config::{H, W, lerp, ss};
use crate::img::Rgb8;
use crate::ui::{DrawLog, Kind};

/// How many beats after the winners' headline it comes and how many it takes until their photo: the first of these that
/// leaves the photo its [`PHOTO`]. A match that ends too late for them all has no replay.
const ROOMS: [(f64, f64); 4] = [(4.0, 8.0), (4.0, 6.0), (4.0, 4.0), (3.0, 4.0)];
/// How many beats the photo lies there at the least before the ask comes.
const PHOTO: f64 = 2.0;
/// How fast it runs, 1 the match's own pace: far from the blow, and on it; and how many beats from the blow it is halfway
/// between the two.
const PACE: (f64, f64, f64) = (0.9, 0.12, 1.2);
/// How much closer the camera comes over all of it than it was the first time.
const CLOSER: f64 = 1.10;
/// How hard the blow shakes the picture as it lands again, in pixels.
const SHAKES: f64 = 5.0;

/// The dark bars: the upper one's foot and the lower one's top; and the line in the winners' colour along each.
const BARS: (usize, usize) = (134, 524);
const LINE: usize = 3;
const DARK: [u8; 3] = [13, 9, 15];
/// How many beats they take to close in on the picture once it has gone back: at once they would be a flash.
const CLOSES: f64 = 0.9;
/// REPLAY's upper left, the size of its letters, and the lamp beside it: its middle and its radius.
const WORD_AT: (f64, f64) = (48.0, 99.0);
const WORD_SIZE: u32 = 4;
const LAMP: ((f64, f64), f64) = ((31.0, 113.0), 8.0);

/// The board: how many beats it takes to cross, how many beats before the photo the second one is over the middle; how far
/// it leans (columns a row), half as wide as it is and how far its middle is off the screen's where it is gone.
const CROSSES: f64 = 0.9;
const BACK: f64 = 0.5;
const BOARD: (f64, f64, f64) = (0.35, 300.0, 592.0);
/// Its wood, and the winners' glass on it: its radius and its ring's width.
const WALNUT: [f64; 3] = [120.0, 70.0, 40.0];
const ON_BOARD: (f64, f64) = (45.0, 8.0);

/// When the last blow is shown again, on the video's time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Replay {
    /// When the picture goes back, and when it is the present again.
    from: f64,
    to: f64,
    /// When the blow landed, and when it lands again.
    ko: f64,
    again: f64,
    beat: f64,
}

impl Replay {
    /// The replay of the K.O. at `ko` between the winners' headline at `won` and the ask, which has to come at `by`, the
    /// beats `beat` seconds long; and when the photo lands after it. `None` where there is no room for one.
    pub(super) fn new(ko: f64, won: f64, by: f64, beat: f64) -> Option<(Replay, f64)> {
        let fits = |&(after, long): &(f64, f64)| won + (after + long + PHOTO) * beat <= by;
        let (after, long) = ROOMS.into_iter().find(fits)?;
        let from = won + after * beat;
        let photo = from + long * beat;
        let replay = Replay {
            from,
            to: photo - BACK * beat,
            ko,
            again: from + long / 2.0 * beat,
            beat,
        };
        Some((replay, photo))
    }

    /// Whether the picture shows the past at the video's time `t`.
    pub(crate) fn on(&self, t: f64) -> bool {
        (self.from..self.to).contains(&t)
    }

    /// The time of the match the room is seen at, at the video's time `t`: slow, and slowest as the blow lands.
    pub(crate) fn room(&self, t: f64) -> f64 {
        let (fast, slow, half) = PACE;
        let x = (t - self.again) / self.beat;
        self.ko + self.beat * (fast * x - (fast - slow) * half * dmath::atan2(x, half))
    }

    /// How much closer the camera is at `t` than it was the first time.
    pub(crate) fn closer(&self, t: f64) -> f64 {
        lerp(1.0, CLOSER, ((t - self.from) / (self.to - self.from)).clamp(0.0, 1.0))
    }

    /// What lies over the picture at `t`: the bars with REPLAY while it shows the past, and the boards.
    pub(super) fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64) {
        let Some(side) = pic.m.winner.map(|side| side.index()) else {
            return;
        };
        let ink = Ink::of(pic.art.colors)[side];
        if self.on(t) {
            let (dx, dy) = paint::shake(t - self.again, SHAKES, 1);
            paint::jolt(img, (dx.round() as i32, dy.round() as i32));
            self.bars(img, log, &ink, t);
        }
        for cut in [self.from, self.to] {
            let v = 2.0 * (t - cut) / (CROSSES * self.beat);
            if v.abs() < 1.0 {
                board(img, &ink, v);
                let glass = Glass {
                    sprites: &pic.art.sprites[side],
                    ink,
                    r: ON_BOARD.0,
                    ring: ON_BOARD.1,
                    bright: 1.05,
                    out: false,
                };
                let c = (W as f64 / 2.0 + v * BOARD.2, H as f64 / 2.0);
                if c.0.abs() < 2.0 * W as f64 {
                    glass.draw(img, c, (5.0, 9.0), 0.5);
                }
                // (nothing under a board that sweeps by can be read)
                log.clear();
            }
        }
    }

    /// The bars over and under the picture, with REPLAY and the lamp that blinks on every beat.
    fn bars(&self, img: &mut Rgb8, log: &mut DrawLog, ink: &Ink, t: f64) {
        let k = ss(0.0, CLOSES, (t - self.from) / self.beat);
        let top = (BARS.0 as f64 * k).round() as usize;
        let foot = H - ((H - BARS.1) as f64 * k).round() as usize;
        for y in (0..top).chain(foot..H) {
            let line = (y + LINE >= top && y < top) || (foot..foot + LINE).contains(&y);
            let col = if line { ink.col.map(|c| c as u8) } else { DARK };
            img.row_mut(y)
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .for_each(|px| *px = col);
        }
        let lit = ((t - self.again) / self.beat).rem_euclid(1.0) < 0.55;
        let (m, n) = disc(LAMP.1);
        // (they come down with the bar they stand on)
        let up = (BARS.0 - top) as f64;
        let at = (LAMP.0.0.round() as i32 - n, (LAMP.0.1 - up).round() as i32 - n);
        over(img, &fat(&m, 1), (at.0 - 1, at.1 - 1), mix(RED, INK, 0.5), 1.0);
        over(img, &m, at, if lit { RED } else { mix(RED, INK, 0.65) }, 1.0);
        let letters = Letters::plain(WORD_SIZE, CREAM);
        let on = letters.write(img, "REPLAY", (WORD_AT.0, WORD_AT.1 - up), Stand::Left, 1.0);
        if top == BARS.0 {
            log.note(on[0], on[1], on[2], on[3], Kind::Label, "REPLAY");
        }
    }
}

/// The board across the screen, its middle `v` of its way from the screen's: walnut, an edge in the winners' ink `ink` on
/// either side.
fn board(img: &mut Rgb8, ink: &Ink, v: f64) {
    let (lean, half, way) = BOARD;
    let c = W as f64 / 2.0 + v * way;
    for y in 0..H {
        let down = y as f64 - H as f64 / 2.0;
        for (x, px) in img.row_mut(y).as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let q = x as f64 + lean * down - c;
            let into = half - q.abs();
            if into < 0.0 {
                continue;
            }
            let col = match into {
                i if i < 3.0 => INK,
                i if i < 17.0 => ink.col,
                i if i < 20.0 => INK,
                _ => paint::wood(WALNUT, down, q, 21),
            };
            for (o, c) in px.iter_mut().zip(col) {
                *o = c.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}
