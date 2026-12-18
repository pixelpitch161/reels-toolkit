//! The glass balls: [`BallArt`] (once per video) and [`Ball`] (each frame). The kit's frame does not draw them yet:
//! the ball's pixels, its depth test and its shadows join with the kit's glass-ball task.

use crate::look::Look;
use crate::sprite::Mesh;

/// One fighter's glass ball, as Boxing draws it: its look (only the look's fixed answers are read: `glass`,
/// `sprite_k`, `sprite`; never a per-frame hook), its model, its colours and its roster view.
pub struct BallArt {
    pub look: Box<dyn Look>,
    pub mesh: Mesh,
    pub color: [u8; 3],
    pub dark: [u8; 3],
    /// (yaw centre, yaw swing, roll) in degrees: the roster's `view`.
    pub view: (f64, f64, f64),
}

/// A ball this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Ball {
    /// Which `BallArt` (index into `Kit::new`'s `balls`).
    pub art: usize,
    /// Its centre, floor point (x, y, h of the centre). Anywhere: over the floor, off it, below it.
    pub at: (f64, f64, f64),
    /// Drawn size times this (Boxing's `scale`: the pop-in, the shrink).
    pub scale: f64,
    /// Boxing's `glow` (0 at rest; lights the instrument and the rim, and files a glow).
    pub glow: f64,
    /// The instrument's yaw in degrees; `None`: Boxing's wobble from the position.
    pub yaw: Option<f64>,
    /// Added to the art's roll (a tilt).
    pub roll: f64,
    /// Boxing's `sink` (0..1: sinks, darkens).
    pub sink: f64,
    /// Squash and stretch about its bottom (Boxing's `sx`, `sy`), or `None`.
    pub squash: Option<(f64, f64)>,
    /// A tint over its colour (multiplier), or `None`.
    pub tint: Option<[f64; 3]>,
    /// Casts the spot's shadow on the surfaces under it.
    pub shadow: bool,
    /// A soft contact shadow on the surface under it (for a ball that floats; within 1.9 radii, ambient x 0.5).
    pub contact: bool,
    pub visible: bool,
}

impl Ball {
    /// A visible ball of art `art` at `at`: scale 1, glow 0, shadow and contact shadow on.
    pub fn new(art: usize, at: (f64, f64, f64)) -> Ball {
        Ball {
            art,
            at,
            scale: 1.0,
            glow: 0.0,
            yaw: None,
            roll: 0.0,
            sink: 0.0,
            squash: None,
            tint: None,
            shadow: true,
            contact: true,
            visible: true,
        }
    }
}
