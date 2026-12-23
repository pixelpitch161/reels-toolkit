//! ON POINTE, its standard attack: tiny steps on its toes, a hop and a plié in a chalk circle, then one of three figures (it
//! whirls round on its peg, it leaps, it bows) and the shoe. The leg stays out, and the enemy comes back off the ropes and
//! meets it with its face.

use bf_core::event::Event;

use super::act::{Act, Scene};
use super::body::Body;

/// Its standard attacks in this fight.
#[derive(Default)]
pub(super) struct Toe {}

/// How it stands when no move says anything: on its way in tiny steps.
pub(super) fn walk(s: &Scene<'_>) -> Body {
    Body::tiptoe(s.pose.layers.max(1) as f64, 4.0 * s.t / s.beat)
}

impl Act for Toe {
    fn read(&mut self, _e: &Event) {}
}
