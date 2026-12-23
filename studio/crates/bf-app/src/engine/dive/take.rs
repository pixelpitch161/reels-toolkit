//! A Stage Dive take: the fight of the take's seed, its story, its picture and its sound. `engine/takes.rs` makes and
//! sends the take as it does boxing's; this module gives its parts.

use std::sync::Arc;

use bf_core::fightfile::{FightFile, Game};
use bf_dive::record::Match;
use bf_story::Candidate;
use bf_story::stage_dive::{Sheet, judge};

use super::stand_in;
use crate::engine::search::story_view;
use crate::model::story::{StoryView, Told};
use crate::model::take::{AudioTake, FrameSource, MusicView};

/// The fight of `seed` under the Stage Dive `ff` and its story; or why it cannot be a take, in words (a fight nobody
/// wins has no video).
pub(crate) fn fight(ff: &FightFile, seed: u64) -> Result<(Arc<Match>, Candidate), String> {
    let m = super::fight_of(ff, seed)?;
    if m.t_ko().is_none() {
        return Err(format!(
            "Seed {seed} has no winner before the video ends, so it can't be made into one. Pick another seed."
        ));
    }
    let candidate = judge(&m, &Sheet::new());
    Ok((Arc::new(m), candidate))
}

/// The story as the interface shows it.
pub(crate) fn view(m: &Match, candidate: &Candidate) -> StoryView {
    let told = Arc::new(Told::of(m));
    story_view(candidate, m.clock.t_start(1), 1.0, Game::StageDive, Some(told))
}

/// The take's frames.
pub(crate) fn frames(m: &Arc<Match>, ff: &FightFile) -> Result<Arc<dyn FrameSource>, String> {
    stand_in::picture(m, ff)
}

/// The take's sound and what the Music screen shows of it.
pub(crate) fn sound(m: &Match, ff: &FightFile) -> Result<(AudioTake, MusicView), String> {
    stand_in::sound(m, ff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::dive::won_sample;
    use crate::engine::{convert, test_engine, wait_for};
    use crate::seam::{Command, Event, IntroPlan};

    /// A Stage Dive take is its seed's fight with its story; while the picture is a stand-in, the desk is told so in words.
    #[test]
    fn a_dive_take_is_answered() {
        let draft = won_sample();
        let seed = draft.seed.expect("the sample's seed");
        let ff = convert::fight_file(&draft).expect("a fight file");
        let (m, candidate) = fight(&ff, seed).expect("a fight that is won");
        let story = view(&m, &candidate);
        assert_eq!((story.seed, story.t_ko), (seed, m.t_ko()));
        assert_eq!(story.dive.as_deref(), Some(&Told::of(&m)));

        let (engine, root) = test_engine();
        engine.send(Command::LoadTake {
            take: 5,
            draft,
            rematch: false,
            intro: IntroPlan::default(),
            number_size: 1.0,
        });
        let is_take = |e: &Event| matches!(e, Event::TakePicture { .. } | Event::TakeFailed { .. });
        match (wait_for(&engine, 120.0, is_take), frames(&m, &ff)) {
            (Event::TakePicture { take: 5, story: s, .. }, Ok(_)) => assert_eq!(s, story),
            (Event::TakeFailed { take: 5, problem }, Err(why)) => assert_eq!(problem, why),
            (other, _) => panic!("{other:?}"),
        }
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }
}
