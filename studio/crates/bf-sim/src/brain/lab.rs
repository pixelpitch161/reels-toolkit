//! The rework's workbench: what a fighter's brainstorm pages need from the engine before its picks are made. A
//! fight asks for it with the pair rule `lab`, a list of codes (`lab = ["EA1", "@low:12"]`). No fight made in the
//! app carries the rule, and without it nothing here does anything.
//!
//! - **Pick codes** (`"EA1"`): the try-out ideas of the fighter being reworked, read by that fighter's own
//!   try-out file with [`has`] while its form is past its merged one. They go when the picks are built.
//! - **Stage directions** (`"@low:12"`, `"@1:12"`, `"@2:12"`): fire the low-HP special or an unlock on beat 12, so
//!   a clip can show a move at a chosen moment ([`stage`]). They are for a fighter in a form past its starter (the
//!   TARGET DUMMY's forms are its behaviours, so never for it).

use super::starter::DUMMY;
use crate::abilities;
use crate::ball::Slot;
use crate::fight::Fight;

/// Whether the code `code` is switched on in this fight.
pub fn has(f: &Fight, code: &str) -> bool {
    f.rules.lab.iter().any(|c| c == code)
}

/// The stage directions for fighter `k` on beat `kb`, from the schedule's beat.
pub fn stage(f: &mut Fight, k: usize, kb: i64) {
    if f.rules.lab.is_empty() || !f.brain.on || f.rules.form(k) < 2 || f.balls[k].cfg.name == DUMMY {
        return;
    }
    for code in f.rules.lab.clone() {
        let Some((slot, at)) = code.strip_prefix('@').and_then(|c| c.split_once(':')) else {
            continue;
        };
        let slot = match slot {
            "1" => Slot::Unlock1,
            "2" => Slot::Unlock2,
            _ => Slot::Low,
        };
        if at.parse::<i64>().ok() == Some(kb) {
            abilities::trigger(f, k, slot);
        }
    }
}
