use super::actor::{Actor, Goal, Scene};
use super::show::Apple;

pub(super) fn goal(a: &mut Actor, s: &Scene<'_>, _q: &Apple) -> Option<Goal> {
    Some(a.rests(s))
}
