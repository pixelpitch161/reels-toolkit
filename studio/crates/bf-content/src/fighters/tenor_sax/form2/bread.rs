//! STUB of `bread.rs`.

use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;

use super::scene::Prop;

/// Every one of the fight, worked out once.
#[derive(Clone, Debug, Default)]
pub(super) struct Feed {}

impl Feed {
    /// Reads them from the fight's events; `k` is the goose's side.
    pub fn read(p: &PictureCtx, k: usize) -> Feed {
        let _ = (p, k);
        Feed {}
    }

    /// What lies flat on the floor: shadows, prints.
    pub fn floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let _ = (p, f, arr);
    }

    /// What stands among the balls.
    pub fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<Prop> {
        let _ = (p, f);
        Vec::new()
    }

    /// What goes over everything in the ring: words, what flies in front of the ropes.
    pub fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let _ = (p, f, arr);
    }
}
