use super::actor::{Actor, Goal, Scene};
use super::show::Game;

pub(super) fn goal(a: &mut Actor, s: &Scene<'_>, _q: &Game) -> Option<Goal> {
    Some(a.rests(s))
}
