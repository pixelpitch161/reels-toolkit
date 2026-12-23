use super::acts::World;
use super::hop::{self, Hop};
use super::mutt::Mutt;
use super::story::Sneeze;
pub(super) fn hop(_d: &Sneeze, _t: f64) -> Hop { Hop::with(hop::NOSE) }
pub(super) fn mutt(_d: &Sneeze, _w: &World<'_>, _t: f64, idle: &Mutt, _wind: (f64, f64)) -> Mutt { *idle }
