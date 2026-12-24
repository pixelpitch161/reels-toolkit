//! What a move can do beyond the shapes of [`Fx`](super::fx::Fx): one line brings all of it into a fighter's file,
//! `use bf_picture::dive::tricks::*;`.
//!
//! - [`Card`]: a fighter's picture, or its instrument alone, as a flat thing on any plane: paper, crayon, cut, torn, laid on
//!   the floor as a film; and its instrument as a firework ([`Sparks`]).
//! - [`Viewer`] and [`Crack`]: a fighter that flies at whoever watches, and the cracks in the glass before the picture.
//! - [`Tear`] and the other things done to the whole picture ([`whole`]).
//! - [`Bar`]: a health bar as a thing.
//! - [`Moved`]: the stage, or a piece cut out of it, tipped, dropped, lifted or turned.
//! - [`Tumble`]: a block that tips over its edge.
//! - [`Lamps`]: what a move shows on the LED wall, and the big sun behind it.
//!
//! Nothing here is drawn unless a move asks for it, and a frame without any of it is the frame it always was.

pub mod bar;
pub mod card;
pub mod inside;
pub mod lamps;
pub mod piece;
pub mod tumble;
pub mod whole;

pub use self::bar::Bar;
pub use self::card::{Card, Dot, Sparks};
pub use self::inside::Filling;
pub use self::lamps::Lamps;
pub use self::piece::Moved;
pub use self::tumble::Tumble;
pub use self::whole::{Crack, Tear, Viewer};

use super::air::P3;
use super::hud::InBall;
use crate::boxlook::Kit;
use crate::camera::V3;

/// The look kit with the fighters' art in it: what shows one of them anywhere.
#[derive(Clone, Copy)]
pub struct Pictures<'a> {
    pub(super) kit: &'a Kit,
    pub(super) stands: &'a [InBall],
    pub(super) colors: &'a [V3],
}

impl Pictures<'_> {
    /// The look kit's art of fighter `f`, drawn from its model at every size.
    fn art(&self, f: usize) -> usize {
        self.stands.get(f).map_or(f, |s| s.big)
    }

    /// Fighter `f`'s colour.
    fn color(&self, f: usize) -> V3 {
        self.colors.get(f).copied().unwrap_or([200.0; 3])
    }
}

/// What the moves of a frame do to the picture as a whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tricks {
    /// How grey the picture is, 0 to 1...
    pub(super) grey: f64,
    /// ...but for these fighters...
    pub(super) keeps: Vec<usize>,
    /// ...and for what is sorted in the air at these points.
    pub(super) kept: Vec<P3>,
    /// The second at which the lights and the crowd stand still.
    pub(super) still: Option<f64>,
    /// The second the world is shown at instead of now.
    pub(super) again: Option<f64>,
    pub(super) tears: Vec<Tear>,
    /// How much of the picture snow covers, how many pixels the colours are apart, how strong the marks of a tape are.
    pub(super) snow: f64,
    pub(super) apart: f64,
    pub(super) tape: f64,
    pub(super) viewers: Vec<Viewer>,
    pub(super) cracks: Vec<Crack>,
    pub(super) bars: Vec<Bar>,
    pub(super) lamps: Lamps,
    /// How the stage has moved, the pieces cut out of it, and the points of what goes along with neither.
    pub(super) stage: Option<Moved>,
    pub(super) pieces: Vec<piece::Piece>,
    pub(super) loose: Vec<P3>,
}

impl Tricks {
    /// Adds what another part did.
    pub(super) fn join(&mut self, o: Tricks) {
        self.grey = self.grey.max(o.grey);
        self.keeps.extend(o.keeps);
        self.kept.extend(o.kept);
        self.still = o.still.or(self.still);
        self.again = o.again.or(self.again);
        self.tears.extend(o.tears);
        self.snow = self.snow.max(o.snow);
        self.apart = self.apart.max(o.apart);
        self.tape = self.tape.max(o.tape);
        self.viewers.extend(o.viewers);
        self.cracks.extend(o.cracks);
        self.bars.extend(o.bars);
        self.lamps.join(o.lamps);
        self.stage = o.stage.or(self.stage);
        self.pieces.extend(o.pieces);
        self.loose.extend(o.loose);
    }
}
