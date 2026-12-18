//! Crowd figures: [`Person`] and [`CrowdNow`]. The kit's frame does not draw them yet: the people, their placing
//! in rows and their place in the painter join with the kit's crowd task.

use crate::camera::V3;

/// A crowd figure, drawn as Boxing draws a person in its stands: an ellipse body, a head, a rim light on the head,
/// a phone held up, a flashbulb, the hop on the beat, arms thrown up. Its size follows the camera (a head is
/// 0.15 world units across, as Boxing's).
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    /// Where it stands, floor point (the head is 0.55 `ht` world units above).
    pub at: (f64, f64, f64),
    /// Its shirt (an index into `scene::CROWD_COLS`).
    pub shirt: usize,
    /// Its tone (a multiplier: Boxing tints each side's half of the crowd by that side's colour).
    pub tone: V3,
    /// Its phase, 0..1.
    pub ph: f64,
    /// Its height (Boxing: 0.92 to 1.1).
    pub ht: f64,
}

/// What the crowd does this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrowdNow {
    /// The winner's glow 0..1 (more people hop and hold phones up; Boxing's `win_k`).
    pub wk: f64,
    /// Arms up 0..1 (every third person; Boxing's final stretch).
    pub arms: f64,
    /// Everyone hops on the beat (Boxing's final stretch); otherwise every other person.
    pub all_hop: bool,
    /// A burst of flashbulbs: the time of the last flash and how many in the last 0.1 s (Boxing's `FLASH_T`).
    pub flash: Option<(f64, usize)>,
}
