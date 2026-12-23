//! CATCH ME, its level 2 special: first it leaps into the enemy's arms, the next time it lifts the enemy and drops it for a
//! bunch of flowers.

use bf_core::event::Event;

use super::act::Act;

/// All of them in this fight.
#[derive(Default)]
pub(super) struct Catch {}

impl Act for Catch {
    fn read(&mut self, _e: &Event) {}
}
