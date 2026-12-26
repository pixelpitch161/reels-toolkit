//! The card of the Main Event, "The entrance": nothing slides and nothing breaks. The two halves of the card are the
//! mouths of the two tunnels; they shrink into the hall's entrances while the balls roll down the ways to the ring, and
//! at the end of the video they grow back into the card. The hall draws it (`ring::entrance`); here is when all of it
//! happens, and what the card's own parts give to it.

use super::{OPEN_PX, TitleCard, layout};
use crate::config::{H, W};
use crate::img::{Img, RgbF};
use bf_core::grid::Grid;

/// The radius of the two balls on this card.
pub(crate) const BALL_R: f64 = 60.0;

/// How many beats into the first bar the balls have landed, at the latest.
const BY: f64 = 1.3;

/// When what happens, in seconds of the video.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Walk {
    /// The halves let go; they are as small as the entrances and gone.
    pub open: f64,
    pub small: f64,
    /// The balls are at the top of their ways; they hop off the foot; they stand in the ring.
    pub ramp: f64,
    pub hop: f64,
    pub land: f64,
    /// The way back: they hop out of the ring, stand at the foot, are at the top as the halves grow, and the card is
    /// whole.
    pub back_hop: f64,
    pub back_ramp: f64,
    pub back_grow: f64,
    pub back_full: f64,
    pub dur: f64,
}

impl Walk {
    pub(crate) fn new(g: &Grid) -> Walk {
        let open = g.t_doors.0;
        // the balls stand in the ring before the count's 3; a fast tempo leaves them less time
        let long = ((4.0 + BY) * g.beat - open).min(0.87);
        let at = |s: f64| open + s / 0.87 * long;
        Walk {
            open,
            small: at(0.36),
            ramp: at(0.32),
            hop: at(0.66),
            land: at(0.87),
            back_hop: g.dur - 0.88,
            back_ramp: g.dur - 0.70,
            back_grow: g.dur - 0.50,
            back_full: g.dur - 0.12,
            dur: g.dur,
        }
    }

    /// Whether the card covers the whole frame.
    pub(crate) fn covers(&self, t: f64) -> bool {
        t < self.open || t >= self.back_full
    }

    /// Whether the balls of the walk are the fighters, and not the ring's own.
    pub(crate) fn hides_fighters(&self, t: f64) -> bool {
        t < self.land || t >= self.back_hop
    }

    /// How far the card is open, as the classic card's doors say it.
    pub(super) fn door_offset(&self, t: f64) -> f64 {
        let u = if self.covers(t) {
            0.0
        } else if t < self.small {
            (t - self.open) / (self.small - self.open)
        } else if t >= self.back_grow {
            1.0 - (t - self.back_grow) / (self.back_full - self.back_grow)
        } else {
            1.0
        };
        OPEN_PX * u
    }
}

/// The layout of a card whose balls stand in the mouths of the tunnels: as `plain`, with the bigger balls.
pub fn big_balls(plain: layout::Layout) -> layout::Layout {
    layout::Layout {
        balls: layout::BALLS.map(|b| layout::Ball { r: BALL_R, ..b }),
        ..plain
    }
}

impl TitleCard {
    /// This card as the Main Event's. It is drawn by the hall and not by [`TitleCard::draw`].
    #[must_use]
    pub(crate) fn into_walk(mut self) -> TitleCard {
        self.bold = None;
        self.walk = Some(Walk::new(&self.grid));
        self
    }

    /// When the walk in and the way back happen, on the Main Event's card.
    pub(crate) fn walk(&self) -> Option<&Walk> {
        self.walk.as_ref()
    }

    pub(crate) fn grid(&self) -> &Grid {
        &self.grid
    }

    /// The small tag at the top of the card, or nothing.
    pub(crate) fn series(&self) -> &str {
        &self.series
    }

    /// How many pictures the panel of `side` has, and which one is up at `t`: the moving ones play at 15 a second.
    pub(crate) fn pictures(&self, side: usize) -> usize {
        self.panel_frames[side].len().max(1)
    }

    pub(crate) fn picture_at(&self, side: usize, t: f64) -> usize {
        ((t.max(0.0) * 15.0) as usize) % self.pictures(side)
    }

    /// Picture `n` of the panel of `side`, over the whole frame and without the classic card's bright divider.
    pub(crate) fn pattern(&self, side: usize, n: usize) -> RgbF {
        let mut out = match self.panel_frames[side].get(n) {
            Some(f) => Img {
                w: f.w,
                h: f.h,
                c: f.c,
                data: f.data.iter().map(|&v| f64::from(v)).collect(),
            },
            None => self.panels[side].clone(),
        };
        // the divider's edge takes the pattern beside it, on the fighter's own side
        let far = layout::side();
        let n = layout::normal();
        let own = if side == 0 { 1.0 } else { -1.0 };
        for y in 0..H {
            for x in 0..W {
                let s = far.px(x, y)[0];
                if s.abs() < 2.2 {
                    let step = own * 2.6 - s;
                    let sx = (x as f64 + step * n[0]).round().clamp(0.0, (W - 1) as f64) as usize;
                    let sy = (y as f64 + step * n[1]).round().clamp(0.0, (H - 1) as f64) as usize;
                    let c: [f64; 3] = out.px(sx, sy).try_into().expect("three channels");
                    out.px_mut(x, y).copy_from_slice(&c);
                }
            }
        }
        out
    }

    /// The looks' things over their panels that must stay put or cross the classic card's divider, each with its side.
    pub(crate) fn across(&self) -> &[(usize, (RgbF, Img<f64>))] {
        &self.deco
    }

    /// What a requester's card is made of, and the teams and records.
    pub(crate) fn opening(&self) -> Option<&crate::bold::opening::OpeningFx> {
        self.opening.as_deref()
    }

    /// The word that stands where `VS` does and how many degrees it is turned, if the fight file has one (REMATCH).
    pub(crate) fn middle_word(&self) -> Option<&str> {
        self.layout.words[1].middle.as_ref().map(|m| m.0.as_str())
    }

    /// The colour fighter `side`'s name is written in.
    pub(crate) fn name_colour(&self, side: usize) -> [f64; 3] {
        self.name_cols[side]
    }
}
