//! SARRUSOPHONE, the T. rex.

use crate::fight::Fight;
use crate::roster::{AbilityCfg, AbilityKind};

/// The fighter.
pub const NAME: &str = "SARRUSOPHONE";

/// What a SARRUSOPHONE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {}

/// Whether fighter `k` is a SARRUSOPHONE.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// `fire`'s branch for the SARRUSOPHONE.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    on(f, k)
        && matches!(
            ab.kind,
            AbilityKind::Hatchling | AbilityKind::Amber | AbilityKind::Meteor
        )
}

/// Whether its ability `ab` must wait.
pub fn taken(_f: &Fight, _k: usize, _ab: &AbilityCfg) -> bool {
    false
}

/// Its beat.
pub fn beat(_f: &mut Fight, _k: usize, _kb: i64) {}

/// Its step.
pub fn step(_f: &mut Fight, _k: usize, _dt: f64) {}
