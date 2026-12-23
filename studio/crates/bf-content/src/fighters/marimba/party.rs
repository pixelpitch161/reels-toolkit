//! The MARIMBA's second form, NO PEEKING (design `docs/studio/2026-12-23-marimba-rework-design.md`): a piñata party. The
//! Marimba is blindfolded and dizzy, holds one enormous mallet, and is certain that the enemy is the piñata.
//!
//! The kit: `sprites.rs` (people and things in letters), `can.rs` (the paper that props are drawn on), `props.rs` (cone,
//! mallet, bandana, crescent, spiky star), `pot.rs` (the big star, ropes), `marks.rs` (what a blow leaves), `act.rs` (what a
//! turn tells the picture). What is always there: `gear.rs`, `cones.rs`, `sweets.rs`, `dad.rs`, `hung.rs`.
#![allow(dead_code)]

mod act;
mod can;
mod cones;
mod dad;
mod gear;
mod hung;
/// The Vibraphone's drawing kit: places on the picture, eases, chance.
#[path = "../vibraphone/draw.rs"]
#[allow(clippy::duplicate_mod)]
mod kit;
mod marks;
mod pot;
mod props;
#[cfg(test)]
mod sheet;
mod sprites;
mod sweets;
