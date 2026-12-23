use bf_picture::ring::PictureCtx;

use super::act::{Body, Scene};
use super::monkey::Pose;
use super::show::Show;

#[derive(Clone, Debug, Default)]
pub(super) struct Ends {}

pub(super) fn read(_show: &mut Show, _p: &PictureCtx) {}
pub(super) fn body(_show: &Show, _t: f64, _b: &mut Body) -> bool {
    false
}
pub(super) fn pose(_p: &PictureCtx, _q: &Scene<'_>, _pose: &mut Pose) -> bool {
    false
}
