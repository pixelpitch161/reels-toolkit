//! When each thing on the screen comes and goes, and the two cards of a video (r10 3.1 and 3.6 to 3.8): the fight bill
//! it opens on ([`super::bill`]) and the winners' photo it ends on ([`super::photo`]).
//!
//! | When | What |
//! | --- | --- |
//! | bar 1 to its beat 4¼ | the fight bill, played by the music's notes |
//! | then, until the bar's end | it is torn away; its balls drop to the page, the rail comes down |
//! | from bar 2's one | the match: turn 1 aims; the rail, the numbers, the slips ([`super::hud`]) |
//! | the K.O.'s bar | K.O.!, the blow's number, the losers' half of the rail breaks |
//! | then, where there is time | the winners' headline, and a bar later the last blow once more ([`super::replay`]) |
//! | then to the last bar | their photo, on it the ask |
//! | the last bar | the next fight's bill, empty; on its last beat it fills up into frame 0 |

use bf_barfight::Match;
use bf_barfight::time::{VICTORY_AFTER, victory_bar};

use super::bill::{self, Bill};
use super::photo::Photo;
use super::replay::Replay;
use super::{BarArt, BarPicture};
use crate::config::DUR;
use crate::img::Rgb8;
use crate::ui::DrawLog;

/// When the music plays the opening bar's notes (design 7, OP1), in seconds from the start of the video: each ball's
/// note in turn order (the opening side's first ball first), then VS. The music plays the opening through the band's
/// swing, so a swinging theme sounds an off-beat note a little late: the picture is given the times as the music
/// plays them ([`BarArt::opening`]), and without them takes the straight ones ([`OpeningTimes::straight`]).
#[derive(Clone, Debug, PartialEq)]
pub struct OpeningTimes {
    /// Each ball's note, in turn order.
    pub notes: Vec<f64>,
    /// VS, played by both sides together.
    pub vs: f64,
}

impl OpeningTimes {
    /// The opening of `balls` a side on straight sixteenths of bars `bar` seconds long
    /// ([`bf_barfight::time::opening`]).
    pub fn straight(balls: u8, bar: f64) -> OpeningTimes {
        let o = bf_barfight::time::opening(balls);
        let s16 = bar / 16.0;
        OpeningTimes {
            notes: o.notes.iter().map(|&s| f64::from(s) * s16).collect(),
            vs: f64::from(o.vs) * s16,
        }
    }
}

/// When the victory starts after the K.O., as the music plays it ([`victory_bar`]: on the first bar line half a bar or
/// more after the K.O., moved earlier where both its bars would not fit in the video). `None` without a K.O.
pub(crate) fn victory(m: &Match) -> Option<f64> {
    let t_ko = m.t_ko?;
    m.winner?;
    Some(victory_bar(t_ko, &m.clock) as f64 * m.clock.bar)
}

/// How long the ask is on the screen at the least, in seconds: as long as it takes to read it and to think of a fight.
const ASKED_FOR: f64 = 3.0;
/// How many beats after the winners' headline their photo lands, and how many after that the ask may come at the soonest:
/// the first of these that leaves the ask [`ASKED_FOR`] (a K.O. late in its bar at a quick tempo leaves little).
const ENDINGS: [(f64, f64); 3] = [(4.0, 1.0), (4.0, 0.5), (2.0, 1.0)];
/// When in the last bar the next fight's bill fills up and the ask leaves it, in beats.
pub(super) const FILLS_AT: f64 = 3.0;

/// When the screen's parts come and go, on the video's time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Times {
    pub(super) bar: f64,
    /// When the fight bill is torn: a quarter of a beat after bar 1's beat 4; and when its balls have landed on the
    /// page and its halves are gone.
    pub(super) tears: f64,
    pub(crate) landed: f64,
    /// When the video's last bar starts, the next fight's bill.
    pub(crate) last: f64,
    /// When the K.O. lands.
    pub(super) ko: Option<f64>,
    /// When the winners' headline lands: with the victory, half a bar after the K.O. at the soonest. None where that
    /// leaves nothing before the last bar.
    pub(super) won: Option<f64>,
    /// When their photo lands: a bar later, sooner where that leaves too little for the ask ([`ENDINGS`]), or with the
    /// headline where there is no time for either.
    pub(super) photo: Option<f64>,
    /// When the ask lands on the photo: on the photo's last beat that leaves [`ASKED_FOR`] to read it.
    pub(super) ask: Option<f64>,
    /// When the last blow is shown once more, where there is time for it: before the photo, which waits for it.
    pub(crate) replay: Option<Replay>,
}

impl Times {
    /// The times of the match `m`.
    pub(crate) fn new(m: &Match) -> Times {
        let bar = m.clock.bar;
        let beat = bar / 4.0;
        let last = f64::from(m.clock.bars.saturating_sub(1)) * bar;
        let tears = 13.0 / 16.0 * bar;
        // from the victory, never before the K.O. has had half a bar (where the victory bars are moved earlier to fit:
        // a K.O. too late for a fight the search keeps), until the last bar
        let won = (victory(m).zip(m.t_ko))
            .map(|(v, t_ko)| v.max(t_ko + VICTORY_AFTER * bar))
            .filter(|&won| won < last);
        // the last moment the ask can come at
        let by = last + FILLS_AT * beat - ASKED_FOR + 1e-6;
        let ending = won.map(|won| {
            let (photo, soonest) = (ENDINGS.iter())
                .map(|&(photo, ask)| (won + photo * beat, ask * beat))
                .find(|(photo, ask)| photo + ask <= by)
                .unwrap_or((won, beat));
            let whole = |photo: f64| ((by - photo) / beat).floor() * beat;
            match m.t_ko.and_then(|ko| Replay::new(ko, won, by, beat)) {
                Some((replay, photo)) => (photo, photo + whole(photo), Some(replay)),
                None => (photo, photo + whole(photo).max(soonest), None),
            }
        });
        Times {
            bar,
            tears,
            landed: tears + bill::TORN_AFTER * beat,
            last,
            ko: m.t_ko,
            won,
            photo: ending.map(|(photo, ..)| photo),
            ask: ending.map(|(_, ask, _)| ask),
            replay: ending.and_then(|(.., replay)| replay),
        }
    }

    /// The time the room under the screen is drawn at, at the video's time `t`: `t` itself; and in the last bar, where
    /// the next fight's bill lies on a clean page, as long before the video's start as there is left of it. So the
    /// last frame meets the first.
    pub(crate) fn room(&self, t: f64) -> f64 {
        if t < self.last { t } else { t - DUR }
    }

    /// How long the K.O. has the screen for, in seconds from its blow: until the winners' headline.
    pub(super) fn ko_lasts(&self) -> f64 {
        let until = self.won.unwrap_or(self.last);
        self.ko.map_or(0.0, |ko| until - ko)
    }

    /// Whether the match's own screen (the rail, the slips, the numbers and the K.O.) is on at `t`: from the video's start,
    /// where the bill lies over it, until the winners' headline (or the last bar, without one).
    pub(crate) fn matched(&self, t: f64) -> bool {
        t < self.won.unwrap_or(self.last)
    }
}

/// Whether the ball `i` stands on the page at the picture's time `p`: from when it lands there from the fight bill.
pub(crate) fn on_page(pic: &BarPicture, p: f64) -> bool {
    p >= pic.screen.times.landed
}

/// The cards of one match, laid out once.
pub(crate) struct Cards {
    bill: Bill,
    photo: Option<Photo>,
}

impl Cards {
    /// The cards of the match `m` drawn with `art`, on `times`.
    pub(crate) fn new(m: &Match, art: &BarArt, times: &Times) -> Cards {
        Cards {
            bill: Bill::new(m, art),
            photo: Photo::new(m, art, times),
        }
    }

    /// The cards over the finished frame at `t`, through the camera `view`: the fight bill through bar 1 and in the last
    /// bar, and between the K.O. and that the winners' headline and photo.
    pub(crate) fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
        let times = &pic.screen.times;
        if t < times.tears {
            self.bill.show(img, log, pic, t);
        } else if t < times.landed {
            self.bill.tear(img, pic, t, view);
        } else if t >= times.last {
            self.bill.next(img, log, pic, t - times.last);
        } else if let Some(photo) = &self.photo {
            photo.draw(img, log, pic, t);
        }
    }
}
