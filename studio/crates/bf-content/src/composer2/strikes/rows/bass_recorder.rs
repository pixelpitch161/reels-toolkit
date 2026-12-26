//! BASS RECORDER's attacks as they are heard, as `bf-shows/src/fighters/bass_recorder.rs` draws them.

use super::P::{C, L};
use super::{Row, n, own, row};

pub(super) const ROWS: [Row; 1] = [row(
    "BASS RECORDER",
    [
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
        own(&[n(-4.0, 0.4, C(0))], &[&[n(0.0, 0.5, L(0))]]),
    ],
)];
