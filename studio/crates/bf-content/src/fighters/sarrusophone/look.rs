//! SARRUSOPHONE's look.

use bf_core::roster::FighterCfg;
use bf_picture::look::Look;
use bf_picture::ring::PictureCtx;

/// SARRUSOPHONE's look.
#[derive(Clone, Debug, Default)]
pub struct SarrusophoneLook {
    /// Its side.
    pub(super) k: usize,
}

impl Look for SarrusophoneLook {
    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, _p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
    }
}
