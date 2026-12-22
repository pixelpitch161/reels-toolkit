//! (to come)
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::{Hold, Stage};

#[derive(Clone, Debug)]
pub struct Show {
    pub t0: f64,
    pub t_end: f64,
}

pub fn read(_mine: &[&Event]) -> Vec<Show> {
    Vec::new()
}

impl Show {
    pub fn stage(&self, _p: &PictureCtx, _k: usize, _t: f64, _out: &mut Stage) {}
    pub fn foe(&self, _p: &PictureCtx, _k: usize, _t: f64) -> Option<Hold> {
        None
    }
    pub fn me(&self, _p: &PictureCtx, _k: usize, _t: f64) -> Option<Hold> {
        None
    }
}
