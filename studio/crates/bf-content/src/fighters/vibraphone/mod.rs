//! VIBRAPHONE's sound: `voice.rs` its instrument, `bars.rs` its bars as its moves strike, bow and bend them,
//! `personality.rs` its musical personality.

pub mod bars;
pub mod personality;
pub mod voice;

pub use voice::VibraphoneVoice;
