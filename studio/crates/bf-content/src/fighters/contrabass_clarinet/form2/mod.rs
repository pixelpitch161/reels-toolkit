//! CONTRABASS CLARINET's second form: THE TUGBOAT. (For now only the drawing modules; `show.rs` comes with the fight.)

#[path = "../../harp/form2/canvas.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod canvas;

mod fog;
mod kraken;
mod mine;
mod panel;
mod rope;
#[cfg(test)]
mod sheets;
mod ship;
mod solid;
mod tug;
mod water;

use canvas::Rgb;

/// The outline round everything.
const INK: Rgb = [8, 12, 22];
