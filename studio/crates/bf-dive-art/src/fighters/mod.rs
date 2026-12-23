//! A file for every fighter: how its four moves look.

/// What every file of drawings needs.
#[allow(unused_imports)]
mod prelude {
    pub use bf_core::dmath;
    pub use bf_dive::kit::Slot;
    pub use bf_picture::boxlook::{Ball, Solid};
    pub use bf_picture::camera::V3;
    pub use bf_picture::dive::air::P3;
    pub use bf_picture::dive::cue::{Dir, Sq, Ways as _};
    pub use bf_picture::dive::fx::{
        Fx, MID, Place, Tool, WHITE, along, along_path, angle, behind, bump, dist, ei, eo, lerp, polar, seg, up,
    };
    pub use bf_picture::dive::geo::Geo;
    pub use bf_picture::dive::moves::{Art, Body, Played, Scene, Stay, Told};
    pub use bf_picture::dive::pen::{INK, hex, mix};

    pub use crate::shapes::*;
}

use bf_picture::dive::moves::Art;

/// Everybody's files, and the roster keys they are for.
macro_rules! fighters {
    ($($file:ident $key:literal,)*) => {
        $(mod $file;)*

        /// The drawings of the fighter with the roster key `key`, if it has some.
        pub fn art(key: &str) -> Option<&'static Art> {
            match key {
                $($key => Some(&$file::ART),)*
                _ => None,
            }
        }
    };
}

fighters! {
    euphonium "EUPHONIUM",
    flute "FLUTE",
}
