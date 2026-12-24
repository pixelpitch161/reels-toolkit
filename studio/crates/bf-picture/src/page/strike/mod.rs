//! Bar Fight's strikes: how a fighter's four attacks are drawn on the page of music, in the bold look of Boxing's
//! attacks and Stage Dive's strikes (whose engine this is, brought to a camera that looks straight down with a zoom).
//! `docs/studio/bar-fight/shows.md` is the guide for whoever writes one, with a picture of every verb; this page says
//! how the parts fit.
//!
//! - A **show** ([`Show`]) is a fighter's four attacks, each an [`Act`]: a function that is given the turn ([`Strike`])
//!   and something to draw with ([`Fx`]) for every frame from the turn's aim to its end. A frame is drawn afresh from
//!   nothing: a show keeps nothing from one frame to the next, and what chance decides comes from [`Strike::seed`].
//! - **Lengths are in balls**, points too: 1 is the radius the balls are drawn with, whatever the zoom, so a show stays
//!   right however big the balls are made. **Times** are seconds or beats from the one, the hit ([`Strike::age`],
//!   [`Strike::b`]). Everything is redrawn at the frame's own 360 x 640 pixels with hard edges, never scaled.
//! - **A height over the page** ([`up`]) says which side of the balls a thing passes ([`MID`] is their middle), how much
//!   bigger it is drawn and how far its shadow lies from it. It never moves a thing on the screen: the camera looks
//!   straight down.
//! - **The passes**, from the bottom up: the paper itself, bent, moved or torn ([`Fx::ripple`], [`Fx::slide`],
//!   [`Fx::hole`]); what soaks into it ([`Fx::stain`]); paint on it ([`Fx::paper`]); light on the page ([`Fx::light`]);
//!   things in the air under the balls; the balls; things in the air over them; glows. Within a pass things lie in the
//!   order they are drawn. A strike's light ([`Fx::lit`], [`Fx::flash`]) falls on the paper, the notes and the balls.
//! - **What every hit has in common**, on a ball ([`land`]) and on a note that it tears, is drawn for every show by
//!   [`hit`]; an act says how much of it it wants ([`Hit`]).
//! - The shows themselves are not here: they are content (`bf-shows`), and a match is given its two fighters' as a
//!   [`Shows`] in its art. A fighter without one is drawn by its shots' forms, as before.

pub mod geom;

mod air;
mod burst;
mod fx;
mod hit;
pub(crate) mod litter;
mod pen;
pub(crate) mod plot;
mod scene;
mod show;
pub(crate) mod signs;
mod struck;
#[cfg(test)]
mod tests;
mod tool;

pub use self::air::{Finish, HIGH, INK, LOW, MID, P3, WHITE, grow, heats, hex, luma, mix};
pub use self::fx::{
    BRASS, BRASS_HI, BRASS_LO, DUST, FLASH_S, FRIENDLY, Fx, Pose, SCRAP, SILVER, SILVER_HI, SILVER_LO, SMOKE, STAR_S,
    blob, inside, jagged, up,
};
pub use self::hit::{Hit, charge, colour, jolt, land, thud};
pub use self::pen::Pen;
pub use self::scene::{Blow, Given, Kept, On, Shot, Size, Spot, Stand, Strike, Wall, Wear, Worn, nth};
pub(crate) use self::show::show_of;
pub use self::show::{Act, Show, Shows};
pub use self::tool::{Place, Tool};
pub use crate::camera::V3 as Col;
pub use crate::page::camera::{Wants, Wish};
pub use bf_barfight::HitKind;

pub(crate) use self::air::Eye;
pub(crate) use self::fx::Struck;
pub(crate) use self::hit::{DOME, ring_reach};
pub(crate) use self::scene::{driven, size_of};
pub(crate) use self::show::gather;
pub(crate) use self::struck::{DESK, alone, on_balls, over, under};

/// How long a show is drawn: beats after the one (half a beat past the turn's end, so what still stands can go).
pub const LAST: f64 = 4.5;
