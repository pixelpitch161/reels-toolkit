use super::hop::Hop;
use super::mutt::Mutt;
use super::story::Fetch;
pub(super) fn hop(_d: &Fetch, _t: f64) -> Hop { Hop::REST }
pub(super) fn mutt(_d: &Fetch, _t: f64, idle: &Mutt, _does: i64, _wind: (f64, f64)) -> Mutt { *idle }
