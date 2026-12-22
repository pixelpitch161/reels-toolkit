//! The name a fighter is drawn with: the VS card's big names and the HUD's labels.
//!
//! The video shows [`bf_core::roster::shown_name`] (HORN is drawn as FRENCH HORN). The Python kit this renderer was
//! ported from writes the roster name, so the harness's gates, which compare frames with the kit's, call
//! [`draw_kit_names`] before they draw.

use std::sync::atomic::{AtomicBool, Ordering};

static KIT_NAMES: AtomicBool = AtomicBool::new(false);

/// From now on, in this process, names are drawn as the Python kit writes them (the roster names). For the
/// harness's reference gates only; nothing turns it off again.
pub fn draw_kit_names() {
    KIT_NAMES.store(true, Ordering::Relaxed);
}

/// The name to draw for the fighter with this roster name.
pub fn drawn(roster_name: &str) -> &str {
    if KIT_NAMES.load(Ordering::Relaxed) {
        roster_name
    } else {
        bf_core::roster::shown_name(roster_name)
    }
}

/// The two lines the VS card writes a long name on when the fight file gives none (`title_lines` wins): only
/// SUB-CONTRABASS SAX, whose name on one line is the smallest on any card. Never with the kit's names.
pub fn card_lines(roster_name: &str) -> Option<(&'static str, &'static str)> {
    if KIT_NAMES.load(Ordering::Relaxed) {
        return None;
    }
    match roster_name {
        "SUB-CONTRABASS SAX" => Some(("SUB-CONTRABASS", "SAX")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_horn_is_drawn_as_the_french_horn() {
        // (no test in this crate turns the kit's names on)
        assert_eq!(super::drawn("HORN"), "FRENCH HORN");
        assert_eq!(super::drawn("TROMBONE"), "TROMBONE");
        assert_eq!(super::drawn("BARITONE HORN"), "BARITONE HORN");
    }

    #[test]
    fn the_voice_is_drawn_as_the_mic() {
        assert_eq!(super::drawn("VOICE"), "MIC");
    }
}
