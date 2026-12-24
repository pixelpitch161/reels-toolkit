//! What a drawing sees of the stage at its moment ([`Scene`]).

use bf_core::dmath;
use bf_dive::stage::Sq;

use super::super::air::P3;
use super::super::fighters::Fighters;
use super::super::fx::{MID, Place, dist, polar, up};
use super::super::geo::Geo;
use super::super::numbers::{Health, bar_colour};
use crate::camera::V3;

/// How far from the struck ball's middle a blow lands, floor units: between it and the striker, so the ball still
/// reads.
const OFF: f64 = 54.0;

/// Where a blow that goes `way` over the floor touches the ball that stands at `foot`.
fn touch(foot: (f64, f64), way: f64) -> P3 {
    let s = dmath::sin(way);
    let h = MID * (1.05 + if s < 0.0 { 0.75 } else { 0.2 } * s);
    up(polar(foot, way, -OFF), h)
}

/// The stage at one moment.
pub struct Scene<'a> {
    /// The moment, seconds. (It stands still while the picture holds on a big hit.)
    pub t: f64,
    /// A beat, seconds.
    pub beat: f64,
    /// The stage's measures.
    pub geo: &'a Geo,
    pub(super) colors: &'a [V3],
    pub(super) rings: &'a [V3],
    pub(super) fighters: &'a Fighters,
    pub(super) health: &'a Health,
    /// Whether everybody is where the rules have them, without what the drawings do to them ([`super::Art::body`] sees this:
    /// what it says cannot hang on what it says).
    pub(super) bare: bool,
}

impl Scene<'_> {
    /// The floor point in the middle of square `q`: a ball stands over it there.
    pub fn at(&self, q: Sq) -> (f64, f64) {
        self.geo.tc(f64::from(q.c), f64::from(q.r))
    }

    /// Fighter `f`'s colour.
    pub fn color(&self, f: usize) -> V3 {
        self.colors.get(f).copied().unwrap_or([200.0; 3])
    }

    /// The colour of fighter `f`'s ring: its side's.
    pub fn ring(&self, f: usize) -> V3 {
        self.rings.get(f).copied().unwrap_or([200.0; 3])
    }

    /// How full fighter `f`'s health bar is now, and up to where it is still white from what it just lost, both 0 to 1.
    pub fn health(&self, f: usize) -> (f64, f64) {
        self.health.shown(f, self.t)
    }

    /// The colour of fighter `f`'s health bar now: its ring's, or the red of one that is nearly out.
    pub fn bar_color(&self, f: usize) -> V3 {
        bar_colour(
            self.ring(f),
            self.health.low_since(f, self.t).is_some(),
            self.t,
            self.beat,
        )
    }

    /// The page in fighter `f`'s glass, for what is in it instead of its instrument ([`super::Fx::inside`]): its middle is
    /// the ball's, and it is as big as that ball is now: a thing up to about 26 from the middle of a usual one fits.
    pub fn inside(&self, f: usize) -> Place {
        Place::facing(self.mid(f), 0.0)
    }

    /// The middle of fighter `f`'s ball and its radius, as it is drawn now; none when the crowd has it.
    pub fn ball(&self, f: usize) -> Option<(P3, f64)> {
        self.ball_at(f, self.t)
    }

    /// The same at another time, seconds.
    pub fn ball_at(&self, f: usize, t: f64) -> Option<(P3, f64)> {
        self.fighters.ball_now(f, t, self.bare)
    }

    /// The middle of fighter `f`'s ball now, or the last one there was before the crowd got it.
    pub fn mid(&self, f: usize) -> P3 {
        self.mid_at(f, self.t)
    }

    /// The same at another time, seconds.
    pub fn mid_at(&self, f: usize, t: f64) -> P3 {
        let gone = self.fighters.gone(f) - 1e-6;
        self.ball_at(f, t.min(gone)).map_or((0.0, 0.0, MID), |b| b.0)
    }

    /// The floor point under fighter `f` now.
    pub fn foot(&self, f: usize) -> (f64, f64) {
        self.foot_at(f, self.t)
    }

    /// The same at another time, seconds.
    pub fn foot_at(&self, f: usize, t: f64) -> (f64, f64) {
        let (x, y, _) = self.mid_at(f, t);
        (x, y)
    }

    /// The top of fighter `f`'s ball now.
    pub fn top(&self, f: usize) -> P3 {
        let (x, y, h) = self.mid(f);
        (x, y, h + self.ball(f).map_or(MID, |b| b.1))
    }

    /// Whether fighter `f` still stands on the stage, or is just on its way off it.
    pub fn there(&self, f: usize) -> bool {
        self.ball(f).is_some()
    }

    /// Where a blow that comes from floor point `from` lands on fighter `f`: beside its ball, never over its middle. And the
    /// way it goes over the floor.
    pub fn side(&self, f: usize, from: (f64, f64)) -> (P3, f64) {
        let ((x, y, h), foot) = (self.mid(f), self.foot(f));
        let way = if dist(from, foot) < 1.0 {
            dmath::PI / 2.0
        } else {
            dmath::atan2(y - from.1, x - from.0)
        };
        let at = touch(foot, way);
        ((at.0, at.1, at.2 + h - MID), way)
    }

    /// The fighter whose ball is nearest to floor point `p`, within `far`, but for `not`.
    pub fn nearest(&self, p: (f64, f64), far: f64, not: impl Fn(usize) -> bool) -> Option<usize> {
        let all = (0..self.colors.len()).filter(|&f| !not(f) && self.there(f));
        all.map(|f| (f, dist(self.foot(f), p)))
            .filter(|&(_, d)| d <= far)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(f, _)| f)
    }
}
