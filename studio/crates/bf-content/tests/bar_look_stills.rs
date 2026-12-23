//! The stills of Bar Fight's look (the Bar Fight look plan's Task V11): the sample at the five moments look spike 2's
//! own stills show (`docs/studio/bar-fight/look-spike2.md`), three times as big as they are drawn, to look at beside
//! those after a change to the look. From `studio/`:
//!
//! `BF_STILLS_OUT=/tmp/bar-look cargo test --release -p bf-content --test bar_look_stills -- --ignored`

use std::path::PathBuf;
use std::sync::Arc;

use bf_content::bar_match;
use bf_core::fightfile::FightFile;
use bf_picture::ring::upscale3;
use bf_shows::build_bar_picture_at;

/// The Bar Fight sample: TRUMPET against TUBA, three a side.
const SAMPLE: &str = include_str!("../../../fights/bar/trumpet_vs_tuba.toml");

/// The moments by the letters of the spike's stills, on the video's time: a ball aims, its shot has landed, the K.O.'s
/// close-up with the glass of the last ball on the page, the line-up card and the winner photo.
const MOMENTS: [(char, f64); 5] = [('a', 23.50), ('b', 24.433), ('c', 53.733), ('d', 0.80), ('e', 57.00)];

/// The five stills, `a.png` to `e.png`, into the folder `BF_STILLS_OUT` names (made if it is not there); without it
/// nothing is written.
#[test]
#[ignore = "draws five stills to look at, into the folder BF_STILLS_OUT names"]
fn bar_look_stills() {
    let ff = FightFile::parse(SAMPLE).expect("the sample");
    let m = bar_match(&ff, ff.seed.expect("the sample's seed")).expect("the sample's match");
    let video = build_bar_picture_at(Arc::new(m), &ff, 30).expect("the sample's picture");
    let out = std::env::var_os("BF_STILLS_OUT").map(PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    }
    for (moment, t) in MOMENTS {
        let still = video.frame((t * f64::from(video.fps())).round() as usize);
        if let Some(dir) = &out {
            let big = upscale3(&still);
            bf_testdata::write_png_rgb(&dir.join(format!("{moment}.png")), big.w, big.h, &big.data);
        }
    }
}
