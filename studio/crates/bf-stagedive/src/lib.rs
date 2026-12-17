//! Stage Dive, the turn-based game: fighters on a square festival stage take two-bar turns to walk and push each other
//! off into the crowd. This crate turns a set-up and a seed into a typed match (the turn log); it depends only on
//! `bf-core`.

pub mod brain;
pub mod kit;
pub mod lineup;
pub mod play;
pub mod power;
pub mod record;
pub mod special;
pub mod stage;
pub mod table;
pub mod time;
pub mod walk;
pub mod world;
