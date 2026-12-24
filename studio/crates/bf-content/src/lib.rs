//! Every fighter and every theme, plus the registry and the pair-rule table.
//!
//! Milestone 1 holds the registry (the kit roster from `data/roster.json`, the fighters the app offers, which
//! fighters' music feeds their fight), the pair-rule table, the fighters themselves ([`fighters`]: the
//! instrument voices, the parts in the score and the looks of the two ported ones: [`look_for`]), the themes
//! ([`themes`]: the big top), the soundtrack of a fight ([`build_soundtrack`]) and its picture
//! ([`build_picture`]). Milestone 2 adds what the interface shows about them ([`card`], [`theme_card`],
//! [`shown_order`]), the fight a new match-up begins from ([`starter`], [`draft_captions`]) and its VS title card
//! before any fight exists ([`title_preview`]).

pub mod arena_check;
mod bar_heard;
mod bar_picture;
pub mod bar_soundtrack;
mod cards;
pub mod composed_parts;
pub mod composer;
pub mod composer2;
pub mod designs;
mod dive_picture;
pub mod dive_soundtrack;
mod error;
pub mod fighters;
pub mod fit;
pub mod levels_table;
mod moves;
mod pair_rules;
pub mod personality;
mod picture;
mod registry;
mod soundtrack;
mod starter;
pub mod themes;

pub use bar_heard::{Alike, BarHeard, TurnHeard, bar_heard};
pub use bar_picture::{FighterBall, build_bar_picture_with};
pub use bar_soundtrack::{BarSound, bar_fighter_buses, bar_match, bar_opening, build_bar_soundtrack};
pub use cards::{FighterCard, Section, ThemeCard, card, note_name, pair_rule_text, section, shown_order, theme_card};
pub use designs::latest_design;
pub use dive_picture::build_dive_picture;
pub use dive_soundtrack::{DiveLevels, DiveSound, build_dive_soundtrack, dive_levels, dive_match};
pub use error::ContentError;
pub use fighters::look_for;
pub use moves::{check_moves, has_moves, offered, without_moves};
pub use pair_rules::pair_rules;
pub use personality::{Ornament, Personality, Role, Step, personality};
pub use picture::{ball_art, build_picture, mesh, title_preview};
pub use registry::{PORTED, RETIRED, available, music_feeds_fight, name_status, roster};
pub use soundtrack::{
    PlayedNotes, SoundBuild, build_soundtrack, build_soundtrack_played, fighter_buses, measure_level, validate,
};
pub use starter::{
    draft_captions, draft_captions_in, draft_dive_captions, episode_pairs, home_config, home_fight, kit_pair_fights,
    starter, unique_tags,
};
pub use themes::{theme_names, themes_for};
