//! One moment of the video ([`Now`]) and what the picture draws of it inside the look kit's frame ([`Scene`]).

use super::crowd::draw_hands;
use super::festival::{self, Festival};
use super::fx::Struck;
use super::led::Led;
use super::sheet::Sheet;
use super::show::ShowNow;
use crate::boxlook::{DrawnBall, Hooks, Item, Rig, SurfaceOut, SurfacePx, View};
use crate::img::Img;
use crate::raster::Frame;
use bf_core::dmath;

/// One moment of the video, as every part draws it.
#[derive(Clone, Debug)]
pub struct Now {
    /// The video's time, seconds.
    pub t: f64,
    /// The play's time: it stands still for the hit stops ([`super::picture_time`]).
    pub tp: f64,
    /// A beat's length, seconds.
    pub beat: f64,
    /// The camera.
    pub view: View,
    /// The show's lights.
    pub show: ShowNow,
}

impl Now {
    /// The beat's pulse: 1 on the beat, falling away until the next.
    pub fn pulse(&self) -> f64 {
        let u = self.t / self.beat;
        dmath::exp(-(u - u.floor()) * 3.0)
    }
}

/// The picture's own parts of the kit's frame: the festival round the stage, the stage's top, and the hands that hold
/// the fallen up.
pub struct Scene<'a> {
    /// The place.
    pub place: &'a Festival,
    /// The stage's top this frame.
    pub sheet: &'a Sheet,
    /// The LED wall's page this frame.
    pub led: &'a Led,
    /// The moment.
    pub now: &'a Now,
    /// Each caught fighter the hands hold: its ball's middle, and how long since the catch.
    pub hands: Vec<((f64, f64, f64), f64)>,
    /// What the strikes show off the boards.
    pub struck: &'a Struck,
}

/// The keys of the strikes' shapes in the painter, from here up.
const AIR: u64 = 1 << 32;

impl Hooks for Scene<'_> {
    fn backdrop(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View) {
        self.place.backdrop(arr, depth, view);
    }

    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        match key {
            festival::STAGE => self.sheet.fill(px, out),
            _ => self.place.field(px, out),
        }
    }

    fn items(&self, _view: &View) -> Vec<Item> {
        let mut items = self.place.items();
        for (i, &((x, y, h), _)) in self.hands.iter().enumerate() {
            // just in front of the ball they hold
            let key = festival::OWN + i as u64;
            items.push(Item {
                at: (x, y + 8.0, h),
                key,
            });
        }
        for (i, air) in self.struck.air.iter().enumerate() {
            items.push(Item {
                at: air.at,
                key: AIR + i as u64,
            });
        }
        items
    }

    fn draw_item(&self, item: &Item, fr: &mut Frame, view: &View, _rig: &Rig) {
        if let Some(i) = item.key.checked_sub(AIR) {
            self.struck.air[i as usize].draw(fr, view);
            return;
        }
        match item.key.checked_sub(festival::OWN) {
            Some(i) => {
                let (at, age) = self.hands[i as usize];
                draw_hands(fr, view, at, age);
            }
            None => self
                .place
                .draw_item(item.key, fr, view, &self.now.show, self.led, self.now.pulse()),
        }
    }

    fn glows(&self, fr: &mut Frame, view: &View, _drawn: &[DrawnBall]) {
        self.place.glows(fr, view, &self.now.show, self.now.pulse());
        self.struck.draw_glows(fr, view);
    }

    fn air(&self, img: &mut Img<f64>, view: &View) {
        self.place.air(img, view, &self.now.show, self.now.t);
    }
}
