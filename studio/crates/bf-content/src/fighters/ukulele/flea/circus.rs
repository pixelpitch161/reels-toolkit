use super::hop::Hop;
use super::mutt::Mutt;
use super::story::Circus;
pub(super) fn hop(_d: &Circus, _t: f64) -> Hop { Hop::REST }
pub(super) fn mutt(_d: &Circus, _t: f64, idle: &Mutt, _wind: (f64, f64)) -> Mutt { *idle }
