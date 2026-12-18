//! A Stage Dive's card frames and previews (design 8.2): stills of its own picture, [`DivePicture`], drawn as the
//! render draws them ([`bf_content::build_dive_picture`] at [`FPS`]).
//!
//! The card frames are the match's stills at the three times the desk asks for, each scaled to [`CARD`], as
//! boxing's are. A Stage Dive has one look, the sunset festival stage, so its previews are one still at
//! [`PREVIEW_AT`] (the seed asked for, else the first of seeds 1 to 20 with a K.O.), sent for every arena and mood
//! the desk keeps a preview of: whichever the desk shows, it shows the stage.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_picture::Rgb8;
use bf_picture::dive::DivePicture;
use bf_stagedive::record::Match;

use crate::engine::convert;
use crate::engine::frames::{CARD, PREVIEW, PREVIEW_AT, arenas};
use crate::model::FPS;
use crate::model::draft::Draft;
use crate::model::take::Frame;

/// The draft's fight file for `seed` and the seed's match, recorded, when it has a K.O.
pub(crate) fn fought(draft: &Draft, seed: u64) -> Option<(FightFile, Arc<Match>)> {
    let mut d = draft.clone();
    d.seed = Some(seed);
    let ff = convert::fight_file(&d).ok()?;
    let m = bf_content::dive_match(&ff, seed).ok()?;
    m.t_ko.is_some().then(|| (ff, Arc::new(m)))
}

/// The match's picture as the render builds it, at the preview's frame rate.
pub(crate) fn picture(m: Arc<Match>, ff: &FightFile) -> Option<DivePicture> {
    bf_content::build_dive_picture(m, ff, FPS).ok()
}

/// An image of the picture as a frame.
pub(crate) fn frame_of(img: Rgb8) -> Frame {
    Frame {
        w: u32::try_from(img.w).unwrap_or(u32::MAX),
        h: u32::try_from(img.h).unwrap_or(u32::MAX),
        rgb: img.data.into(),
    }
}

/// The frame at `t` seconds of the video (the last frame past its end).
fn still(picture: &DivePicture, t: f32) -> Frame {
    let at = (t * FPS as f32).round();
    let f = if at.is_finite() && at > 0.0 { at as usize } else { 0 };
    frame_of(picture.frame(f))
}

/// The card's frames, or `Some(None)` when the seed has none to show (no K.O., or no picture); `None` once stopped.
pub(crate) fn card_frames(
    draft: &Draft,
    seed: u64,
    times: [f32; 3],
    stopped: &dyn Fn() -> bool,
) -> Option<Option<Vec<Frame>>> {
    let Some((ff, m)) = fought(draft, seed) else {
        return Some(None);
    };
    if stopped() {
        return None;
    }
    let Some(picture) = picture(m, &ff) else {
        return Some(None);
    };
    let mut frames = Vec::with_capacity(times.len());
    for t in times {
        if stopped() {
            return None;
        }
        frames.push(still(&picture, t).shrink(CARD.0, CARD.1));
    }
    Some(Some(frames))
}

/// The previews of a Stage Dive: its stage at [`PREVIEW_AT`] in the match of the first of `seeds` with a K.O.,
/// scaled to [`PREVIEW`], once for each arena and mood of [`arenas`] (the draft's mood picking the Main Event's);
/// nothing once stopped or when no seed has a K.O.
pub(crate) fn previews(
    draft: &Draft,
    seeds: impl Iterator<Item = u64>,
    stopped: &dyn Fn() -> bool,
) -> Vec<(&'static str, Option<String>, Frame)> {
    let Some((ff, m)) = seeds.take_while(|_| !stopped()).find_map(|s| fought(draft, s)) else {
        return Vec::new();
    };
    let Some(picture) = picture(m, &ff) else {
        return Vec::new();
    };
    if stopped() {
        return Vec::new();
    }
    let frame = still(&picture, PREVIEW_AT).shrink(PREVIEW.0, PREVIEW.1);
    arenas(&draft.venue_mood)
        .into_iter()
        .map(|(venue, mood)| (venue, mood, frame.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::dive::squads_sample;
    use crate::engine::frames::PREVIEWS;
    use crate::engine::{test_engine, wait_for};
    use crate::seam::{Command, Event};

    /// More than one flat colour.
    fn has_detail(f: &Frame) -> bool {
        f.rgb.chunks(3).any(|p| p != &f.rgb[..3])
    }

    /// A Stage Dive's card frames are three small stills of its own picture at the times asked, as boxing's are.
    #[test]
    fn dive_card_frames_are_three_small_stage_stills() {
        let (engine, root) = test_engine();
        let draft = squads_sample();
        let seed = draft.seed.expect("the sample's seed");
        let times = [12.0, 30.0, 50.0];
        engine.send(Command::CardFrames {
            r#gen: 1,
            draft: draft.clone(),
            seed,
            times,
        });
        let is_card = |e: &Event| matches!(e, Event::CardFrames { .. } | Event::CardFramesFailed { .. });
        let Event::CardFrames { r#gen, seed: s, frames } = wait_for(&engine, 120.0, is_card) else {
            panic!("the card frames failed");
        };
        assert_eq!((r#gen, s), (1, seed));
        assert_eq!(frames.len(), 3);
        let (ff, m) = fought(&draft, seed).expect("a K.O.");
        let picture = picture(m, &ff).expect("the picture");
        for (f, t) in frames.iter().zip(times) {
            assert_eq!((f.w, f.h, f.rgb.len()), (120, 214, 120 * 214 * 3));
            assert!(has_detail(f), "a drawn frame");
            assert_eq!(*f, still(&picture, t).shrink(CARD.0, CARD.1), "the stage at {t} s");
        }
        assert_ne!(frames[0], frames[2]);
        drop(engine);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    /// A Stage Dive's previews are its one stage: the same still at 20 s for every arena and mood the desk keeps.
    #[test]
    fn dive_previews_show_the_stage_in_every_arena() {
        let (engine, root) = test_engine();
        let draft = squads_sample();
        let seed = draft.seed.expect("the sample's seed");
        engine.send(Command::ArenaPreviews {
            r#gen: 2,
            draft: draft.clone(),
            seed,
        });
        let mut seen = Vec::new();
        while seen.len() < PREVIEWS {
            let Event::ArenaPreview {
                r#gen,
                venue,
                mood,
                frame,
            } = wait_for(&engine, 120.0, |e| matches!(e, Event::ArenaPreview { .. }))
            else {
                unreachable!()
            };
            assert_eq!(r#gen, 2);
            seen.push(((venue, mood), frame));
        }
        let (ff, m) = fought(&draft, seed).expect("a K.O.");
        let stage = still(&picture(m, &ff).expect("the picture"), PREVIEW_AT).shrink(PREVIEW.0, PREVIEW.1);
        assert!(has_detail(&stage));
        assert!(seen.iter().all(|(_, f)| *f == stage), "the stage everywhere");
        let arenas: Vec<_> = arenas(&draft.venue_mood).into_iter().collect();
        assert_eq!(
            seen.into_iter().map(|(a, _)| a).collect::<Vec<_>>(),
            arenas.into_iter().map(|(v, m)| (v.to_string(), m)).collect::<Vec<_>>()
        );
        drop(engine);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }
}
