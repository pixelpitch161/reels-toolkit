//! Stage Dive, the full health fight on a festival stage of any shape: one at a time, a fighter walks up to three
//! squares and hits on the big beat with an ability of its own; at zero health it goes into the crowd, and the last
//! side standing wins (`docs/studio/2026-12-23-stage-dive-full-health-design.md`). This crate turns a set-up and a seed
//! into a typed match; it depends only on `bf-core`.

mod blows;
mod brain;
pub mod clock;
pub mod dial;
mod fighters;
mod floor;
pub mod judge;
pub mod kit;
mod kits;
mod lasting;
mod lights;
pub mod lineup;
mod list;
mod luck;
mod moves;
pub mod play;
pub mod record;
pub mod setup;
mod shoves;
pub mod stage;
mod state;
mod tape;
pub mod tuning;
mod turns;
