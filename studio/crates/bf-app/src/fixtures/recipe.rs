//! View models of the recipe, the fight cards and More, and the Queue drawer (Tasks 9, 10 and 14). They start from
//! the desk's base (`fixtures::desk`); every requester handle in them is an invented sample.

use std::sync::Arc;

use crate::model::history::VideoFacts;
use crate::model::requests::Ask;
use crate::model::take::{CardPics, Frame};
use crate::seam::sample;
use crate::state::ViewModel;

/// The desk's base: FLUTE vs TROMBONE, big_top, nothing open.
pub fn vm() -> ViewModel {
    super::desk::vm()
}

/// A plain picture `w` x `h` of one colour.
pub fn solid(w: u32, h: u32, rgb: [u8; 3]) -> Frame {
    let bytes: Vec<u8> = std::iter::repeat_n(rgb, (w * h) as usize).flatten().collect();
    Frame {
        w,
        h,
        rgb: Arc::from(bytes),
    }
}

/// The desk started from the sample request "Flute vs Tuba" with `asks` asks (invented sample handles), the first
/// one's words `said_len` characters long, the request fields filled.
pub fn asked(asks: usize, said_len: usize) -> ViewModel {
    let mut vm = vm();
    let fight = "Flute vs Tuba";
    let row = vm
        .requests
        .rows
        .iter_mut()
        .find(|r| r.fight == fight)
        .expect("the sample list asks for Flute vs Tuba");
    let platforms = ["YT", "IG", "TT"];
    row.asks = (0..asks)
        .map(|i| Ask {
            platform: platforms[i % 3].to_string(),
            handle: format!("@sample_fan_{i:02}"),
            said: if i == 0 {
                "Flute would win this, no question. ".repeat(said_len / 35 + 1)[..said_len].to_string()
            } else {
                format!("Flute vs Tuba please ({i})")
            },
            pick: None,
        })
        .collect();
    row.people = asks as u32;
    vm.draft.fighters = ["FLUTE".to_string(), "TUBA".to_string()];
    vm.draft.request.fight = Some(fight.to_string());
    vm.draft.request.by = row.asks.iter().map(|a| a.handle.clone()).collect::<Vec<_>>().join(", ");
    vm.draft.request.comment = row.asks.first().map(|a| a.said.clone()).unwrap_or_default();
    vm.draft.request.count = Some(asks as u32);
    vm
}

/// The base with the arena previews half drawn: every arena but the Colosseum and the Ice Rink, and the Main
/// Event's moods, each a plain grey of its own.
pub fn arenas() -> ViewModel {
    let mut vm = vm();
    let pics = crate::engine::frames::arenas(&vm.draft.venue_mood);
    for (i, (venue, mood)) in pics.into_iter().enumerate() {
        if venue == "colosseum" || venue == "ice_rink" {
            continue;
        }
        let g = 60 + 8 * i as u8;
        vm.pictures
            .arenas
            .insert((venue.to_string(), mood), solid(180, 320, [g, g, g]));
    }
    vm
}

/// The base whose balance says the pair is uneven: Trombone wins 70%.
pub fn uneven() -> ViewModel {
    let mut vm = vm();
    let mut stats = sample::stats();
    stats.win_share = 0.30;
    vm.balance.stats = Some(stats);
    vm
}

/// The base with an uploaded Flute vs Trombone fight that Flute won in the Colosseum.
pub fn rematch() -> ViewModel {
    let mut vm = vm();
    let id = vm
        .history
        .record(vm.draft.fighters.clone(), 77, Some("FLUTE".to_string()), 1);
    vm.history.set_video(
        id,
        VideoFacts {
            game: bf_core::fightfile::Game::Boxing,
            page: None,
            venue: "colosseum".to_string(),
            mood: None,
            folder: None,
            winner_hp: Some(4.0),
            t_ko: Some(50.8),
            lead_changes: Some(4),
            tags: Vec::new(),
            request: None,
            run: None,
            post_day: None,
        },
    );
    vm.history.set_uploaded(id, true);
    vm
}

/// The desk with the sample shortlist (`sample::stories()`), its first fight selected with its take, the pictures
/// of the first two cards drawn, the third's failed and the rest still being drawn.
pub fn cards() -> ViewModel {
    let mut vm = super::desk::with_take();
    let rows = sample::stories();
    vm.shortlist.fits_total = rows.iter().filter(|r| r.fits).count() as u32;
    vm.shortlist.checked = 893;
    for (i, row) in rows.iter().enumerate() {
        let pics = match i {
            0 | 1 => CardPics::Ready((0..3).map(|k| solid(120, 214, [70 + 30 * k as u8, 60, 90])).collect()),
            2 => CardPics::Failed,
            _ => CardPics::Asked,
        };
        vm.pictures.cards.insert(row.seed, pics);
    }
    vm.shortlist.rows = rows;
    vm
}

/// A check line's note too long for one line of the check list.
pub const LONG_NOTE: &str = "The opening was 1.4 dB quieter than the ending, so the check lifted it to match and \
     listened to the whole video again: now within 0.6 dB";

/// The Render screen's queue (`fixtures::render::queue`) on the desk, Tuba vs Bass drum rendering with a loudness
/// line whose note takes more than one line.
pub fn queue() -> ViewModel {
    use crate::model::queue::{StepKey, StepLine, StepState};
    let mut vm = vm();
    let fixture = super::render::vm();
    vm.queue = fixture.queue;
    vm.status = fixture.status;
    let id = vm.queue.rendering().expect("one renders");
    let job = vm.queue.jobs.iter_mut().find(|j| j.id == id).expect("its job");
    match job.steps.iter_mut().find(|l| l.key == StepKey::Loudness) {
        Some(line) => line.note = Some(LONG_NOTE.to_string()),
        None => job.steps.push(StepLine {
            key: StepKey::Loudness,
            state: StepState::Done,
            note: Some(LONG_NOTE.to_string()),
        }),
    }
    vm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recipe_fixtures_hold_what_they_say() {
        let many = asked(40, 600);
        assert_eq!(many.draft.request.comment.chars().count(), 600);
        let row = many.requests.rows.iter().find(|r| r.fight == "Flute vs Tuba").unwrap();
        assert_eq!(row.asks.len(), 40);
        assert!(row.asks.iter().all(|a| a.handle.starts_with("@sample_")));
        assert_eq!(arenas().pictures.arenas.len(), crate::engine::frames::PREVIEWS - 2);
        assert!(
            rematch()
                .history
                .has_uploaded(&vm().draft.fighters, vm().draft.game, None)
        );
        assert!(cards().shortlist.rows.len() >= 4);
    }
}
