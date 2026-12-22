//! CONTRA-ALTO CLARINET's look (first cut: the ball alone).

use bf_picture::look::Look;

/// CONTRA-ALTO CLARINET's look.
#[derive(Clone, Debug, Default)]
pub struct ContraAltoLook {
    /// Its side.
    pub(super) k: usize,
}

impl Look for ContraAltoLook {}
