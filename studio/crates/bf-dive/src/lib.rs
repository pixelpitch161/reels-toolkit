//! Stage Dive, the full health fight on a festival stage of any shape: one at a time, a fighter walks up to three
//! squares and hits on the big beat with an ability of its own; at zero health it goes into the crowd, and the last
//! side standing wins (`docs/studio/2026-12-23-stage-dive-full-health-design.md`). This crate turns a set-up and a seed
//! into a typed match; it depends only on `bf-core`.

pub mod clock;
pub mod kit;
mod kits;
pub mod lineup;
pub mod record;
pub mod setup;
pub mod stage;
pub mod tuning;
