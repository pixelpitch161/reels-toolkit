//! The ways of playing the rows share, by what they are heard as.

use bf_sound::voice::engine2::play::{Mute, Technique};

use crate::composer2::idiom::Way;

/// Cut dead: a click, a knock, a tap.
pub(super) const STOP: &[Way] = &[Way::Stop];
/// Short, with air after it: a step, a drop.
pub(super) const STAC: &[Way] = &[Way::Staccato];
/// Out of nothing: something comes.
pub(super) const COMES: &[Way] = &[Way::Hairpin(0.12, 1.0)];
/// Into nothing: something goes.
pub(super) const GOES: &[Way] = &[Way::Hairpin(1.0, 0.1)];
/// Sliding up a fourth, and down one: something is thrown, something falls.
pub(super) const RISES: &[Way] = &[Way::Slide(500.0)];
pub(super) const FALLS: &[Way] = &[Way::Slide(-500.0), Way::Hairpin(1.0, 0.3)];
/// Sagging by a whole step: a disappointment.
pub(super) const SAGS: &[Way] = &[Way::Slide(-200.0)];
/// Off the end and away.
pub(super) const DROPS: &[Way] = &[Way::Fall(-600.0)];
/// A spring: it wobbles wide and dies away.
pub(super) const BOING: &[Way] = &[Way::Wobble(170.0, 8.0), Way::Hairpin(1.0, 0.12)];
/// Something thin and stiff that quivers: a blade in the wood, a ruler over the edge.
pub(super) const QUIVERS: &[Way] = &[Way::Wobble(60.0, 14.0), Way::Hairpin(1.0, 0.1)];
/// A coin that wobbles to rest: round, faster, and flat.
pub(super) const COIN: &[Way] = &[Way::Wobble(45.0, 6.0)];
pub(super) const COIN_FAST: &[Way] = &[Way::Wobble(45.0, 13.0), Way::Hairpin(0.9, 0.2)];
/// The throat in it, the tongue rolled in it, two notes shaken.
pub(super) const GROWL: &[Way] = &[Way::Tech(Technique::Growl)];
pub(super) const FLUTTER: &[Way] = &[Way::Tech(Technique::Flutter)];
pub(super) const SHAKE: &[Way] = &[Way::Tech(Technique::Shake)];
/// A splash, a splat: the tongue rolled, and it drops off.
pub(super) const SPLAT: &[Way] = &[Way::Tech(Technique::Flutter), Way::Fall(-500.0)];
/// A growl that rises, and one that scoops into its note.
pub(super) const ROARS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(400.0), Way::Hairpin(0.4, 1.0)];
pub(super) const HAULS: &[Way] = &[Way::Tech(Technique::Growl), Way::Scoop(-300.0)];
/// A soft start, and one of breath alone: a pillow, a shadow, a sigh.
pub(super) const SOFT: &[Way] = &[Way::Tongue(Technique::SoftTongue)];
pub(super) const SIGH: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Slide(-300.0),
    Way::Hairpin(0.8, 0.05),
];
/// Keys without a tone, and air without one.
pub(super) const CLICK: &[Way] = &[Way::Tech(Technique::KeyClick)];
pub(super) const AIR: &[Way] = &[Way::Tech(Technique::AirTone)];
/// A reed or a string slapped.
pub(super) const SLAP: &[Way] = &[Way::Tech(Technique::Slap)];
/// Brass: valves half down (a pop), the back of the tongue, a plunger opening, one held shut.
pub(super) const POP: &[Way] = &[Way::Tech(Technique::HalfValve), Way::Stop];
pub(super) const KA: &[Way] = &[Way::Tongue(Technique::BackTongue), Way::Stop];
pub(super) const WAH: &[Way] = &[Way::Plunger(0.0, 1.0)];
pub(super) const SHUT: &[Way] = &[Way::Plunger(0.0, 0.0), Way::Staccato];
/// Brass with a tin sound: a cup in the bell, cut short.
pub(super) const TIN: &[Way] = &[Way::Mute(Mute::Straight), Way::Stop];
