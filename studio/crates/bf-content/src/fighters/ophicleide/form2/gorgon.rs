use super::actor::{Actor, Goal, Scene};
use super::show::Hair;

pub(super) fn goal(a: &mut Actor, s: &Scene<'_>, _q: &Hair) -> Option<Goal> {
    Some(a.rests(s))
}
