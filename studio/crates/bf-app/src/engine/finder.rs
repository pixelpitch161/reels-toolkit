//! The autopilot's finding lane (UR3): `FindFights`, `PauseFinding`, `StopFinding` and `PlanCard`.
//!
//! One find at a time, on half the engine's threads, beside any other work, as the health lane (`health.rs`) checks
//! a pair: the pair's handicap (found, or the draft's), then a search until enough fights fit. Built in Task 3 of
//! the autopilot plan; until then it answers nothing.

use super::Ctx;
use crate::seam::Command;

/// What the finding lane keeps between commands.
#[derive(Default)]
pub struct State {}

/// Takes one of the finding lane's commands and returns at once.
pub fn handle(_state: &mut State, _ctx: &Ctx, _command: Command) {}
