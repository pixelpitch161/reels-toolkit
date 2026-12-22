//! ALTO CLARINET's look (to come).

use bf_picture::look::Look;

/// ALTO CLARINET's look.
#[derive(Clone, Debug, Default)]
pub struct AltoClarinetLook {
    k: usize,
}

impl Look for AltoClarinetLook {}
