//! The big top under the general theme model (milestone 3, Task 2).

mod common;

use bf_content::themes::{self, ThemeOptions};
use bf_sound::traits::{BaseSound, BedHook, Sound};

use common::EPISODE;

/// The general model's pieces for the big top: it is ported and offered, has no options, plays no fighter's
/// voice, and its bed has the one optional hook its class defines.
#[test]
fn the_big_top_in_the_model() {
    let t = themes::theme("big_top").unwrap();
    assert!(t.ported && themes::PORTED_THEMES.contains(&t.name));
    assert!(t.options.is_empty() && t.voices.is_empty());
    let bed = t.bed(themes::CLASSIC, &ThemeOptions::new()).unwrap();
    assert_eq!(bed.hooks(), [BedHook::Boom]);
    // the TROMBONE's part calls its boom; the FLUTE's calls none
    let trombone = bf_content::fighters::sound("TROMBONE", 1, &EPISODE.ff).unwrap();
    assert_eq!(trombone.bed_calls(), [BedHook::Boom]);
    assert!(
        bf_content::fighters::sound("FLUTE", 0, &EPISODE.ff)
            .unwrap()
            .bed_calls()
            .is_empty()
    );
    let _: &dyn Sound = &BaseSound { k: 0 };
}
