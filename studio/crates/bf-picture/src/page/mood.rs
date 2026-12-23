//! The mood the page is lit in: every number of the place's light when nothing happens in it. A Bar Fight is fought on
//! the counter of a soda bar at closing time, under one warm lamp, with violet night outside the lamp's pool; a tube of
//! neon runs along the counter's edge, and each side's half of it lights that side of the page in its colour. What the
//! lamp does over a match (whom it stands over, how it is knocked, how it dims for a special) is
//! [`Lamp`](super::lamp::Lamp)'s, which starts from these numbers.
//!
//! Space is the page's: x across and y down in page units, a height up from the paper. The lamp's pool is measured on
//! the screen instead, so it lies as wide round a ball however near the camera is.

/// A mood: the light over the page and the counter round it, and how strong the vignette and the glows are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// Its name, for messages.
    pub tag: &'static str,
    /// The ambient light, a multiplier a channel: the night in the room.
    pub amb: [f64; 3],
    /// The key light's colour and strength, a multiplier a channel: the lamp.
    pub key: [f64; 3],
    /// Where the lamp hangs from the pool's aim: across and down the page, and its height over the paper.
    pub key_off: [f64; 3],
    /// The pool the lamp lights round its aim: all of the key within the first radius, down to [`Mood::spill`] from the
    /// second out, in pixels of the 360 wide frame.
    pub pool: (f64, f64),
    /// The share of the pool's light that ends at the edge of the lamp's shade: a step seen in the pool, a little inside
    /// its second radius.
    pub shade: f64,
    /// The share of the key that falls outside the pool.
    pub spill: f64,
    /// The two side lights, each in its side's colour: how strong side A's and side B's is, their reach, their height
    /// over the paper and how far in from the page's short edges they stand, where the field ends (page units).
    pub side_k: [f64; 2],
    pub side_r: f64,
    pub side_h: f64,
    pub side_in: f64,
    /// The vignette's strength.
    pub vig: f64,
    /// How strong the page's own lights are: each emitter's light (a shooting ball's, each shot's head's, each fresh
    /// hit's, a special's sight's) and each glow the page files (each head's and along each trail, each fresh hit's
    /// flash, each aim ring's, a special's sight's) is this many times its own, applied once, where the frame's world
    /// gathers them ([`World::new`](super::lit::World::new)). The glow a shooting ball wears is the kit's, the same share
    /// of Boxing's in every mood ([`GLOW`](super::balls::GLOW)).
    pub glow_k: f64,
}

/// The mood a Bar Fight is drawn in, "last call": the look critic's (r01 3.2 to 3.4), whose lengths were painted for a
/// camera half as near and are half as long here.
pub const MOOD: Mood = Mood {
    tag: "last call",
    amb: [0.165, 0.125, 0.30],
    key: [0.70, 0.615, 0.375],
    key_off: [-25.0, -40.0, 310.0],
    pool: (66.0, 228.0),
    shade: 0.22,
    spill: 0.13,
    side_k: [0.40, 0.42],
    side_r: 150.0,
    side_h: 45.0,
    side_in: 160.0,
    vig: 0.42,
    glow_k: 1.0,
};
