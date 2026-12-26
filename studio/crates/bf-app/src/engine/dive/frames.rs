//! A Stage Dive's card frames and previews: stills of its own picture.
//!
//! The card frames are the fight's stills at the three times the desk asks for, each scaled to [`CARD`], as boxing's are.
//! A Stage Dive has one look, the festival at sunset, so its previews are one still at [`PREVIEW_AT`] (the seed asked
//! for, else the first one that is won), sent for every arena and mood the desk keeps a preview of: whichever the desk
//! shows, it shows the stage.

use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_dive::record::Match;

use super::take;
use crate::engine::convert;
use crate::engine::frames::{CARD, PREVIEW, PREVIEW_AT, arenas};
use crate::model::FPS;
use crate::model::draft::Draft;
use crate::model::take::{Frame, FrameSource};

/// The draft's fight file for `seed` and the seed's fight, when somebody wins it.
pub(crate) fn fought(draft: &Draft, seed: u64) -> Option<(FightFile, Arc<Match>)> {
    let mut d = draft.clone();
    d.seed = Some(seed);
    let ff = convert::fight_file(&d).ok()?;
    let m = super::fight_of(&ff, seed).ok()?;
    m.t_ko().is_some().then(|| (ff, Arc::new(m)))
}

/// The frame at `t` seconds of the video (the last frame past its end).
fn still(picture: &dyn FrameSource, t: f32) -> Frame {
    let at = (t * FPS as f32).round();
    let f = if at.is_finite() && at > 0.0 { at as u32 } else { 0 };
    picture.draw(f.min(picture.frames().saturating_sub(1)))
}

/// The card's frames, or `Some(None)` when the seed has none to show (nobody wins it, or no picture); `None` once
/// stopped.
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
    let Ok(picture) = take::frames(&m, &ff) else {
        return Some(None);
    };
    let mut frames = Vec::with_capacity(times.len());
    for t in times {
        if stopped() {
            return None;
        }
        frames.push(still(&*picture, t).shrink(CARD.0, CARD.1));
    }
    Some(Some(frames))
}

/// The previews of a Stage Dive: its stage at [`PREVIEW_AT`] in the first fight of `seeds` that is won, scaled to
/// [`PREVIEW`], once for each arena and mood of [`arenas`] (the draft's mood picking the Main Event's); nothing once
/// stopped or when none is won.
pub(crate) fn previews(
    draft: &Draft,
    seeds: impl Iterator<Item = u64>,
    stopped: &dyn Fn() -> bool,
) -> Vec<(&'static str, Option<String>, Frame)> {
    let Some((ff, m)) = seeds.take_while(|_| !stopped()).find_map(|s| fought(draft, s)) else {
        return Vec::new();
    };
    let Ok(picture) = take::frames(&m, &ff) else {
        return Vec::new();
    };
    if stopped() {
        return Vec::new();
    }
    let frame = still(&*picture, PREVIEW_AT).shrink(PREVIEW.0, PREVIEW.1);
    arenas(&draft.venue_mood)
        .into_iter()
        .map(|(venue, mood)| (venue, mood, frame.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::dive::won_sample;
    use crate::engine::{test_engine, wait_for};
    use crate::seam::{Command, Event};

    /// Card frames are three small stills of the fight's own picture; a seed that nobody wins is answered without any,
    /// so the desk is never left waiting.
    #[test]
    fn dive_card_frames_are_stills_of_its_picture() {
        let (engine, root) = test_engine();
        let draft = won_sample();
        let seed = draft.seed.expect("the sample's seed");
        engine.send(Command::CardFrames {
            r#gen: 1,
            draft: draft.clone(),
            seed,
            times: [12.0, 30.0, 50.0],
        });
        let is_card = |e: &Event| matches!(e, Event::CardFrames { .. } | Event::CardFramesFailed { .. });
        let Event::CardFrames { r#gen, seed: s, frames } = wait_for(&engine, 120.0, is_card) else {
            panic!("no card frames");
        };
        assert_eq!((r#gen, s, frames.len()), (1, seed, 3));
        assert!(frames.iter().all(|f| (f.w, f.h) == CARD), "small stills");
        let (ff, m) = fought(&draft, seed).expect("a fight that is won");
        let picture = take::frames(&m, &ff).expect("its picture");
        assert_eq!(frames[1], still(&*picture, 30.0).shrink(CARD.0, CARD.1));

        // (somebody wins every fight of the sample, but not when a hit does a tenth of what it should)
        let mut weak = draft;
        weak.dive.pace = 0.1;
        let lost = (1..500)
            .find(|&s| fought(&weak, s).is_none())
            .expect("one that nobody wins");
        engine.send(Command::CardFrames {
            r#gen: 2,
            draft: weak,
            seed: lost,
            times: [12.0, 30.0, 50.0],
        });
        let answer = wait_for(&engine, 120.0, is_card);
        assert!(
            matches!(answer, Event::CardFramesFailed { r#gen: 2, seed: s, .. } if s == lost),
            "{answer:?}"
        );
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }
}
