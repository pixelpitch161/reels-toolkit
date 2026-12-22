//! GLOCKENSPIEL's look (skeleton).

use bf_picture::look::Look;

/// GLOCKENSPIEL's look.
#[derive(Clone, Debug, Default)]
pub struct GlockenspielLook {
    /// Its side.
    pub(super) k: usize,
}

impl Look for GlockenspielLook {}
