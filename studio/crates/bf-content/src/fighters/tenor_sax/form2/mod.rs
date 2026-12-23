//! TENOR SAX's second form: THE GOOSE (its rework of Dec 23, 2026, `docs/studio/2026-12-23-tenor-sax-rework-design.md`).
//! The horn that honks is a goose: the glass ball is its body, and it takes things off the screen and hits you with
//! them.
//!
//! `goose.rs` draws the goose itself, `flock.rs` its flock and its children, `loot.rs` the solid things it carries, all
//! with the brushes of `ink.rs`. What it does is worked out once, in `track.rs`, from the fight's events; `things.rs` are
//! the things it leaves lying about, swings and breaks, `kids.rs` MY KIDS!, `bread.rs` DO NOT FEED, `board.rs` what it takes off
//! the score board and out of the words. `sheets.rs` (tests) writes the pictures to check the drawings by.

use std::sync::Arc;

use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx, Look, Payload};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;

mod board;
mod bread;
mod flock;
mod goose;
mod ink;
mod kids;
mod loot;
mod scene;
#[cfg(test)]
mod sheets;

use scene::Prop;

/// Everything worked out once from the fight.
#[derive(Debug)]
struct Show {
    kids: kids::Kids,
    feed: bread::Feed,
    board: board::Board,
}

/// The goose's look: [`super::look::TenorSaxLook`] hands every hook to it in a fight that gives the Tenor its second form.
#[derive(Clone, Debug)]
pub struct GooseLook {
    /// Its side.
    k: usize,
    show: Arc<Show>,
}

impl GooseLook {
    /// The goose of side `k`, if that fighter is a TENOR SAX in its second form. (EUPHONIUM copies a look for its own ball: no
    /// goose round that.)
    pub fn of(p: &PictureCtx, k: usize) -> Option<GooseLook> {
        let on = p.cfg[k].name == "TENOR SAX" && p.rec.form(k) >= 2 && scene::mine(p, k, "tn_f").next().is_some();
        on.then(|| GooseLook {
            k,
            show: Arc::new(Show {
                kids: kids::Kids::read(p, k),
                feed: bread::Feed::read(p, k),
                board: board::Board::read(p, k),
            }),
        })
    }
}

impl Look for GooseLook {
    /// Feathers, for its K.O.
    fn shards(&self) -> Vec<String> {
        std::iter::repeat_n("feather".to_string(), 22).collect()
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "tn_whack" if e.i(4) != 0 => Some(1.2),
            "tn_ram" => Some(2.6),
            "tn_letgo" => Some(2.6),
            "tn_rip" => Some(1.6),
            "tn_bonk" => Some(1.0),
            "tn_pop" => Some(0.6),
            _ => None,
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.t >= p.show.grid.t_glide {
            return;
        }
        self.show.kids.floor(p, f, arr);
        self.show.feed.floor(p, f, arr);
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<Prop> = self.show.kids.items(p, f);
        out.extend(self.show.feed.items(p, f));
        out.into_iter().map(|q| (q.z, Box::new(q) as Payload)).collect()
    }

    fn draw_item(&self, _p: &PictureCtx, _f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        if let Some(q) = payload.downcast_ref::<Prop>() {
            q.lay(fr);
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, _depth: &mut Img<f32>) {
        self.show.kids.over(p, f, arr);
        self.show.feed.over(p, f, arr);
    }

    fn glows(&self, _p: &PictureCtx, _f: &FrameCtx<'_>, _fr: &mut Frame, _drawn: &[DrawnBall]) {}
}
