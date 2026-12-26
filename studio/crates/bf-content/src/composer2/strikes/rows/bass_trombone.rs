//! BASS TROMBONE's attacks as they are heard, as `bf-shows/src/fighters/bass_trombone.rs` draws them.

use super::P::{C, L};
use super::{Row, n, own, row};

pub(super) const ROWS: [Row; 1] = [row(
    "BASS TROMBONE",
    [
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
    ],
)];
