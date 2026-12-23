//! TENOR SAX's second form: THE GOOSE (its rework of Dec 23, 2026, `docs/studio/2026-12-23-tenor-sax-rework-design.md`).
//! The horn that honks is a goose: the glass ball is its body, and it takes things off the screen and hits you with
//! them.
//!
//! `goose.rs` draws the goose itself, `flock.rs` its flock and its children, `loot.rs` the solid things it carries, all
//! with the brushes of `ink.rs`. `sheets.rs` (tests) writes the pictures to check them by.

// nothing calls the drawings until the form's track and look do; take this away then
#![allow(dead_code, unused_imports)]

mod flock;
mod goose;
mod ink;
mod loot;
#[cfg(test)]
mod sheets;
