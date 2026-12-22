//! The mood the page is lit in (look spike 2, the Bar Fight look plan): every number of the page's light that differs
//! between the moods, held as data. [`MOOD_A`] is the spike's desk lamp, [`MOOD_B`] its stage light, and [`MOOD`] the
//! one a Bar Fight is drawn in: the owner picked A (2026-12-18), and a change of mind changes only that line. Nothing
//! else in the picture asks which mood it is.
//!
//! Space is the page's: x across and y down in page units, a height up from the paper.

/// A mood: the light over the page and the desk round it, and how strong the vignette and the glows are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// Its name, for messages: "A" or "B".
    pub tag: &'static str,
    /// The ambient light, a multiplier a channel.
    pub amb: [f64; 3],
    /// The key light's colour and strength, a multiplier a channel.
    pub key: [f64; 3],
    /// Where the key hangs from the pool's aim: across and down the page, and its height over the paper.
    pub key_off: [f64; 3],
    /// The pool the key lights round its aim: all of the key within the first radius, down to [`Mood::spill`] from the
    /// second out (page units).
    pub pool: (f64, f64),
    /// The share of the key that falls outside the pool.
    pub spill: f64,
    /// How far the pool's aim follows the camera's middle from the page's middle: 0 keeps it on the page's middle.
    pub follow: f64,
    /// The two side lights, each in its side's colour: their strength, reach, height over the paper and how far
    /// outside the page's edge they hang (page units).
    pub side_k: f64,
    pub side_r: f64,
    pub side_h: f64,
    pub side_out: f64,
    /// The lacquered desk's colour.
    pub desk: [f64; 3],
    /// The vignette's strength.
    pub vig: f64,
    /// How strong the page's own lights are: each emitter's light (a shooting ball's, each shot's head's, each fresh
    /// hit's, a special's sight's) and each glow the page files (each head's and along each trail, each fresh hit's
    /// flash, each aim ring's, a special's sight's) is this many times its own, applied once, where the frame's world
    /// gathers them ([`World::new`](super::lit::World::new)). The glow a shooting ball wears is the kit's, the same share
    /// of Boxing's in every mood ([`GLOW`](super::balls::GLOW)).
    pub glow_k: f64,
}

/// A: the desk lamp. A warm cream page on a lacquered wood desk, a broad warm key with a gentle falloff, faint side
/// lights.
pub const MOOD_A: Mood = Mood {
    tag: "A",
    amb: [0.30, 0.28, 0.28],
    key: [0.56, 0.52, 0.44],
    key_off: [-420.0, -560.0, 1250.0],
    pool: (330.0, 1150.0),
    spill: 0.30,
    follow: 0.15,
    side_k: 0.30,
    side_r: 380.0,
    side_h: 200.0,
    side_out: 150.0,
    desk: [86.0, 52.0, 38.0],
    vig: 0.40,
    glow_k: 1.0,
};

/// B: the stage light. A dark room and a tight warm spot that follows the camera's middle; short side lights wash the
/// page's edges in the sides' colours; a stronger vignette and brighter glows.
pub const MOOD_B: Mood = Mood {
    tag: "B",
    amb: [0.08, 0.075, 0.12],
    key: [0.74, 0.69, 0.58],
    key_off: [-100.0, -240.0, 1500.0],
    pool: (90.0, 330.0),
    spill: 0.06,
    follow: 0.7,
    side_k: 0.9,
    side_r: 150.0,
    side_h: 50.0,
    side_out: 30.0,
    desk: [58.0, 36.0, 34.0],
    vig: 0.58,
    glow_k: 1.4,
};

/// The mood a Bar Fight is drawn in: the owner's pick, "A: Desk lamp" (2026-12-18).
pub const MOOD: Mood = MOOD_A;
