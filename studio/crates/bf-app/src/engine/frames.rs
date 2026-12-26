//! Card frames, arena previews and a Bar Fight's empty page (UM4, US15, design 8.2): small stills drawn by the render's
//! own picture.
//!
//! `CardFrames` fights one seed with recording on, builds its picture as a take does ([`bf_content::build_picture`],
//! focus widened as the render does) and draws the frames at the three times the state worked out
//! (`story::card_times`), each scaled to 120 x 214; a Bar Fight's seed is played by `bf_barfight` and drawn by its own
//! picture ([`bf_shows::build_bar_picture`]), as its take and its video are. `ArenaPreviews` fights one seed (if it
//! has no K.O., the first of seeds 1 to 20 that has one; a fight is the same in every arena) and draws its frame at
//! 20 s in every arena of [`VENUES`], one with moods in the draft's, and then in its other moods: 24 pictures of
//! 180 x 320, each sent as soon as it is drawn. A Bar Fight is played on paper, in no arena: it has none
//! to preview (its desk shows its page instead), so nothing is drawn for it. `PagePreview` draws the page a Bar Fight
//! of the draft's settings is fought on with one seed, before its first turn
//! ([`bf_picture::page::preview::empty_page`], the fighters' colours from the roster), 360 x 196; nothing is fought
//! for it. A Stage Dive's cards and previews are its own picture's stills ([`dive::frames`]).
//!
//! **One lane.** All run on one thread at a time, the newest request first. A request for an older generation than
//! the newest one asked is dropped before it starts, and a newer generation stops the running one before its next
//! picture; `StopPictures` stops the running one and drops every request waiting. A page, once drawn, is sent even
//! when it was stopped meanwhile: the desk shows it until a newer page comes (`state/pictures.rs`), so the Page row's
//! preview follows a drag on Cover or Mix, a page as often as one is drawn. A frame the render would refuse
//! (a shape that could not be drawn the way the reference does) is left out, never shown. A panic while drawing a
//! card answers `CardFramesFailed`; the lane goes on with the next request.

use std::ops::RangeInclusive;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use bf_core::fightfile::{FightFile, Game, VENUES, venue_moods};
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_picture::page::BarPicture;
use bf_picture::ring::Picture;

use super::{Ctx, convert, dive, files, problem};
use crate::model::draft::{Draft, mood_in};
use crate::model::take::Frame;
use crate::model::{FPS, Gen};
use crate::seam::{Command, Event};

/// A card frame's size: a third of the video's 360 x 640.
pub const CARD: (u32, u32) = (120, 214);
/// An arena preview's size: half the video's.
pub const PREVIEW: (u32, u32) = (180, 320);
/// Where an arena preview is taken, in seconds of the video: the fight is on by then.
pub const PREVIEW_AT: f32 = 20.0;
/// How many previews `ArenaPreviews` draws: every arena, and the other moods of the two that have six.
pub const PREVIEWS: usize = VENUES.len() + 2 * 5;
/// The seeds tried when the one asked for has no K.O.
const SPARE_SEEDS: RangeInclusive<u64> = 1..=20;
/// What the lane does, in the panic sentence.
const WHAT: &str = "drawing the fight cards";

/// What one request draws.
enum Job {
    Cards { seed: u64, times: [f32; 3] },
    Previews { seed: u64 },
    Page { seed: u64 },
}

struct Request {
    r#gen: Gen,
    draft: Draft,
    job: Job,
}

/// The requests waiting (oldest first), the newest generation asked, and the request being drawn.
#[derive(Default)]
struct Lane {
    waiting: Vec<Request>,
    newest: Gen,
    /// The running request's generation and its stop flag.
    running: Option<(Gen, Arc<AtomicBool>)>,
    /// A thread is drawing (or about to): a new request joins its queue.
    busy: bool,
}

/// What the lane keeps between commands.
#[derive(Default)]
pub struct State {
    lane: Arc<Mutex<Lane>>,
}

/// A lock that a panic elsewhere cannot poison for good.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Takes one command and returns at once; the pictures are drawn on the lane's thread.
pub fn handle(state: &mut State, ctx: &Ctx, command: Command) {
    let request = match command {
        Command::CardFrames {
            r#gen,
            draft,
            seed,
            times,
        } => Request {
            r#gen,
            draft,
            job: Job::Cards { seed, times },
        },
        Command::ArenaPreviews { r#gen, draft, seed } => Request {
            r#gen,
            draft,
            job: Job::Previews { seed },
        },
        Command::PagePreview { r#gen, draft, seed } => Request {
            r#gen,
            draft,
            job: Job::Page { seed },
        },
        Command::StopPictures => {
            let mut lane = lock(&state.lane);
            lane.waiting.clear();
            if let Some((_, stop)) = &lane.running {
                stop.store(true, Ordering::SeqCst);
            }
            return;
        }
        _ => return,
    };
    let start = {
        let mut lane = lock(&state.lane);
        if request.r#gen < lane.newest {
            return;
        }
        lane.newest = request.r#gen;
        let newest = lane.newest;
        if let Some((running, stop)) = &lane.running
            && *running < newest
        {
            stop.store(true, Ordering::SeqCst);
        }
        lane.waiting.retain(|r| r.r#gen >= newest);
        lane.waiting.push(request);
        !std::mem::replace(&mut lane.busy, true)
    };
    if start {
        let (lane, again) = (state.lane.clone(), state.lane.clone());
        let started = ctx.spawn(
            "engine: pictures",
            WHAT,
            move |ctx| run(&ctx, &lane),
            move |sentence| {
                let mut lane = lock(&again);
                lane.busy = false;
                lane.running = None;
                problem(sentence)
            },
        );
        if !started {
            lock(&state.lane).busy = false;
        }
    }
}

/// Draws the newest request, again and again, until none is waiting or the engine is ending.
fn run(ctx: &Ctx, lane: &Mutex<Lane>) {
    loop {
        let (request, stop) = {
            let mut l = lock(lane);
            let newest = l.newest;
            l.waiting.retain(|r| r.r#gen >= newest);
            match l.waiting.pop() {
                Some(request) if !ctx.stopping() => {
                    let stop = ctx.cancel_flag();
                    l.running = Some((request.r#gen, stop.clone()));
                    (request, stop)
                }
                _ => {
                    l.waiting.clear();
                    l.running = None;
                    l.busy = false;
                    return;
                }
            }
        };
        let stopped = || stop.load(Ordering::SeqCst) || ctx.stopping();
        let drawn = catch_unwind(AssertUnwindSafe(|| draw(ctx, &request, &stopped)));
        if drawn.is_err()
            && !stopped()
            && let Job::Cards { seed, .. } = request.job
        {
            ctx.emit(Event::CardFramesFailed {
                r#gen: request.r#gen,
                seed,
            });
        }
        lock(lane).running = None;
    }
}

/// Draws one request and sends what it drew, unless it is stopped first.
fn draw(ctx: &Ctx, r: &Request, stopped: &dyn Fn() -> bool) {
    let r#gen = r.r#gen;
    match r.job {
        Job::Cards { seed, times } => {
            let Some(frames) = card_frames(&r.draft, seed, times, stopped) else {
                return;
            };
            if stopped() {
                return;
            }
            ctx.emit(match frames {
                Some(frames) if !frames.is_empty() => Event::CardFrames { r#gen, seed, frames },
                _ => Event::CardFramesFailed { r#gen, seed },
            });
        }
        // a Bar Fight has no arena: nothing to preview
        Job::Previews { .. } if r.draft.game == Game::BarFight => {}
        Job::Previews { seed } => {
            let seeds = std::iter::once(seed).chain(SPARE_SEEDS.filter(|s| *s != seed));
            if r.draft.game == Game::StageDive {
                for (venue, mood, frame) in dive::frames::previews(&r.draft, seeds, stopped) {
                    if stopped() {
                        return;
                    }
                    let venue = venue.to_string();
                    ctx.emit(Event::ArenaPreview {
                        r#gen,
                        venue,
                        mood,
                        frame,
                    });
                }
                return;
            }
            let Some((ff, rec)) = seeds.take_while(|_| !stopped()).find_map(|s| fought(&r.draft, s)) else {
                return;
            };
            for (venue, mood) in arenas(&r.draft.venue_mood) {
                if stopped() {
                    return;
                }
                let mut ff = ff.clone();
                ff.picture.venue = venue.to_string();
                if let Some(mood) = &mood {
                    ff.picture.venue_mood = mood.clone();
                }
                let Some(frame) = picture(Arc::clone(&rec), &ff).and_then(|p| still(&p, PREVIEW_AT)) else {
                    continue;
                };
                if stopped() {
                    return;
                }
                ctx.emit(Event::ArenaPreview {
                    r#gen,
                    venue: venue.to_string(),
                    mood,
                    frame: frame.shrink(PREVIEW.0, PREVIEW.1),
                });
            }
        }
        Job::Page { seed } => {
            let colors = r.draft.fighters.each_ref().map(|name| files::color_of(name));
            let page = bf_picture::page::preview::empty_page(seed, &r.draft.bar, colors);
            // sent even when a newer request stopped it: the desk shows it until a newer page comes
            if ctx.stopping() {
                return;
            }
            let frame = Frame {
                w: u32::try_from(page.w).unwrap_or(u32::MAX),
                h: u32::try_from(page.h).unwrap_or(u32::MAX),
                rgb: page.data.into(),
            };
            ctx.emit(Event::PagePreview { r#gen, seed, frame });
        }
    }
}

/// The card's frames, or `Some(None)` when the seed has none to show; `None` once stopped.
fn card_frames(draft: &Draft, seed: u64, times: [f32; 3], stopped: &dyn Fn() -> bool) -> Option<Option<Vec<Frame>>> {
    if draft.game == Game::StageDive {
        return dive::frames::card_frames(draft, seed, times, stopped);
    }
    if draft.game == Game::BarFight {
        return bar_card_frames(draft, seed, times, stopped);
    }
    let Some((ff, rec)) = fought(draft, seed) else {
        return Some(None);
    };
    if stopped() {
        return None;
    }
    let Some(picture) = picture(rec, &ff) else {
        return Some(None);
    };
    let mut frames = Vec::with_capacity(times.len());
    for t in times {
        if stopped() {
            return None;
        }
        if let Some(frame) = still(&picture, t) {
            frames.push(frame.shrink(CARD.0, CARD.1));
        }
    }
    Some(Some(frames))
}

/// A Bar Fight card's frames, as [`card_frames`]'s: the draft's match of `seed` drawn by its picture, when it has a
/// K.O. (a match with none has no video, so no card).
fn bar_card_frames(
    draft: &Draft,
    seed: u64,
    times: [f32; 3],
    stopped: &dyn Fn() -> bool,
) -> Option<Option<Vec<Frame>>> {
    let Some(picture) = bar_picture(draft, seed) else {
        return Some(None);
    };
    let mut frames = Vec::with_capacity(times.len());
    for t in times {
        if stopped() {
            return None;
        }
        frames.push(bar_still(&picture, t).shrink(CARD.0, CARD.1));
    }
    Some(Some(frames))
}

/// The draft's Bar Fight match of `seed`, drawn as its take and its video draw it, when it has a K.O.
fn bar_picture(draft: &Draft, seed: u64) -> Option<BarPicture> {
    let mut d = draft.clone();
    d.seed = Some(seed);
    let ff = convert::fight_file(&d).ok()?;
    let m = bf_content::bar_match(&ff, seed).ok()?;
    if m.winner.is_none() || m.t_ko.is_none() {
        return None;
    }
    bf_shows::build_bar_picture(Arc::new(m), &ff).ok()
}

/// The Bar Fight frame at `t` seconds of the video (the first or the last frame outside it).
fn bar_still(picture: &BarPicture, t: f32) -> Frame {
    let at = (t * FPS as f32).round();
    let f = if at.is_finite() && at > 0.0 { at as usize } else { 0 };
    let img = picture.frame(f.min(picture.nf().saturating_sub(1)));
    Frame {
        w: u32::try_from(img.w).unwrap_or(u32::MAX),
        h: u32::try_from(img.h).unwrap_or(u32::MAX),
        rgb: img.data.into(),
    }
}

/// Every arena once, those with moods in `mood` (their usual mood when `mood` is none of their own), then the other
/// moods of each: [`PREVIEWS`] in all, each with its mood, `None` in an arena without moods.
pub fn arenas(mood: &str) -> Vec<(&'static str, Option<String>)> {
    let first = |v: &'static str| (v, mood_in(v, mood));
    let mut out: Vec<(&'static str, Option<String>)> = VENUES.iter().map(|v| first(v)).collect();
    for v in VENUES {
        for m in venue_moods(v) {
            let one = (v, Some(m.to_string()));
            if one != first(v) {
                out.push(one);
            }
        }
    }
    out
}

/// The draft's fight file for `seed` and the seed's fight, recorded, when it makes a show (a K.O. before 58 s).
fn fought(draft: &Draft, seed: u64) -> Option<(FightFile, Arc<Recording>)> {
    let mut d = draft.clone();
    d.seed = Some(seed);
    let ff = convert::fight_file(&d).ok()?;
    let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).ok()?;
    let rec = bf_sim::run(&setup, true).ok()?;
    Show::new(&rec, &ff).ok()?;
    Some((ff, Arc::new(rec)))
}

/// The fight's picture as the render builds it.
fn picture(rec: Arc<Recording>, ff: &FightFile) -> Option<Picture> {
    let mut picture = bf_content::build_picture(rec, ff).ok()?;
    picture.widen_focus();
    Some(picture)
}

/// The frame at `t` seconds of the video, unless the render would refuse it.
fn still(picture: &Picture, t: f32) -> Option<Frame> {
    let at = (t * FPS as f32).round();
    let f = if at.is_finite() && at > 0.0 { at as usize } else { 0 };
    let (img, _, report) = picture.frame_reported(f.min(picture.nf().saturating_sub(1)));
    (report.hull_errors == 0).then(|| Frame {
        w: u32::try_from(img.w).unwrap_or(u32::MAX),
        h: u32::try_from(img.h).unwrap_or(u32::MAX),
        rgb: img.data.into(),
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeSet;

    use bf_story::BeatSheet;

    use super::*;
    use crate::engine::tests::posted_draft;
    use crate::engine::{test_engine, wait_for};

    /// The posted draft under the kit's handicap for this pair (2.0 and 0.4), and its first seed with a K.O.
    fn draft_and_seed() -> (Draft, u64) {
        let mut d = posted_draft();
        d.handicap = [2.0, 0.4];
        let ff = convert::fight_file(&d).expect("a fight file");
        let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).expect("a set-up");
        let sheet = BeatSheet::for_fight(base.fighters, ff.bold()).shown_hp(ff.hp_shown());
        let seed = (1..2_000)
            .find(|&seed| {
                bf_story::fight(&bf_sim::Setup { seed, ..base.clone() }, &sheet).is_ok_and(|c| c.story.winner.is_some())
            })
            .expect("a seed with a K.O.");
        (d, seed)
    }

    fn is_card(e: &Event) -> bool {
        matches!(e, Event::CardFrames { .. } | Event::CardFramesFailed { .. })
    }

    /// More than one flat colour.
    fn has_detail(f: &Frame) -> bool {
        f.rgb.chunks(3).any(|p| p != &f.rgb[..3])
    }

    #[test]
    fn card_frames_are_three_small_frames() {
        let (engine, root) = test_engine();
        let (draft, seed) = draft_and_seed();
        engine.send(Command::CardFrames {
            r#gen: 1,
            draft,
            seed,
            times: [10.0, 20.0, 30.0],
        });
        match wait_for(&engine, 60.0, is_card) {
            Event::CardFrames { r#gen, seed: s, frames } => {
                assert_eq!((r#gen, s), (1, seed));
                assert_eq!(frames.len(), 3);
                for f in &frames {
                    assert_eq!((f.w, f.h, f.rgb.len()), (120, 214, 120 * 214 * 3));
                    assert!(has_detail(f), "a drawn frame");
                }
            }
            _ => panic!("the card frames failed"),
        }
        drop(engine);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    #[test]
    fn arena_previews_cover_every_venue_and_mood() {
        let (engine, root) = test_engine();
        let (draft, seed) = draft_and_seed();
        engine.send(Command::ArenaPreviews { r#gen: 1, draft, seed });
        let mut seen = BTreeSet::new();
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
            assert_eq!(r#gen, 1);
            assert_eq!((frame.w, frame.h, frame.rgb.len()), (180, 320, 180 * 320 * 3));
            assert!(has_detail(&frame), "a drawn frame");
            assert!(seen.insert((venue, mood)), "each arena once");
        }
        assert!(
            VENUES.iter().all(|v| seen.iter().any(|(s, _)| s.as_str() == *v)),
            "every venue"
        );
        assert!(seen.contains(&("original".to_string(), None)));
        for v in VENUES {
            let moods = venue_moods(v).len();
            assert_eq!(seen.iter().filter(|(s, _)| s == v).count(), moods.max(1), "{v}");
            assert!(
                seen.iter()
                    .filter(|(s, _)| s == v)
                    .all(|(_, m)| m.is_some() == (moods > 0))
            );
        }
        drop(engine);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    #[test]
    fn an_older_generation_is_dropped() {
        let (engine, root) = test_engine();
        let (draft, seed) = draft_and_seed();
        let times = [10.0, 20.0, 30.0];
        engine.send(Command::ArenaPreviews {
            r#gen: 1,
            draft: draft.clone(),
            seed,
        });
        engine.send(Command::CardFrames {
            r#gen: 1,
            draft: draft.clone(),
            seed,
            times,
        });
        engine.send(Command::CardFrames {
            r#gen: 2,
            draft,
            seed,
            times,
        });
        let previews = Cell::new(0);
        wait_for(&engine, 60.0, |e| {
            if matches!(e, Event::ArenaPreview { .. }) {
                previews.set(previews.get() + 1);
            }
            if let Event::CardFrames { r#gen, .. } | Event::CardFramesFailed { r#gen, .. } = e {
                assert_eq!(*r#gen, 2, "an older generation's card was drawn");
                return true;
            }
            false
        });
        assert!(previews.get() < PREVIEWS, "the older previews were stopped");
        // nothing of generation 1 comes after
        engine.send(Command::LoadRoster);
        wait_for(&engine, 5.0, |e| {
            assert!(
                !matches!(e, Event::ArenaPreview { .. } | Event::CardFrames { .. }),
                "a late picture"
            );
            matches!(e, Event::Roster(_))
        });
        drop(engine);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    /// A Bar Fight's card frames are its own picture's (`build_bar_picture`), at the story's card times.
    #[test]
    fn bar_card_frames_are_the_pages() {
        let d = crate::engine::tests::bar_draft();
        let seed = d.seed.expect("the sample's seed");
        let ff = convert::fight_file(&d).expect("a fight file");
        let m = bf_content::bar_match(&ff, seed).expect("the match");
        let c = bf_story::bar::judge(&m, &bf_story::BarSheet::new());
        let story = super::super::search::story_view(&c, m.clock.t_aim(1), 10.0, ff.game, None);
        let times = crate::model::story::card_times(&story).expect("a K.O.");
        let pic = bf_shows::build_bar_picture(Arc::new(m), &ff).expect("the picture");
        let (engine, root) = test_engine();
        engine.send(Command::CardFrames {
            r#gen: 1,
            draft: d,
            seed,
            times,
        });
        let Event::CardFrames { frames, .. } = wait_for(&engine, 60.0, is_card) else {
            panic!("the card frames failed");
        };
        assert_eq!(frames.len(), 3);
        for (frame, t) in frames.iter().zip(times) {
            let img = pic.frame((t * FPS as f32).round() as usize);
            let full = Frame {
                w: 360,
                h: 640,
                rgb: img.data.into(),
            };
            assert_eq!(*frame, full.shrink(CARD.0, CARD.1), "the frame at {t} s");
        }
        drop(engine);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    /// The Page row's preview (design 8.2) is the empty page of the draft's settings and seed, in its fighters'
    /// colours from the roster, 360 x 196, with the generation and the seed it was asked for.
    #[test]
    fn the_page_preview_is_the_empty_page() {
        use bf_core::fightfile::{BarSettings, Game};

        let (engine, root) = test_engine();
        let mut draft = posted_draft();
        draft.game = Game::BarFight;
        draft.bar = BarSettings {
            balls: 2,
            cover: 0.8,
            mix: 0.3,
        };
        engine.send(Command::PagePreview {
            r#gen: 3,
            draft: draft.clone(),
            seed: 42,
        });
        let Event::PagePreview { r#gen, seed, frame } =
            wait_for(&engine, 60.0, |e| matches!(e, Event::PagePreview { .. }))
        else {
            unreachable!()
        };
        assert_eq!((r#gen, seed), (3, 42));
        assert_eq!((frame.w, frame.h, frame.rgb.len()), (360, 196, 360 * 196 * 3));
        let colors = draft.fighters.each_ref().map(|name| files::color_of(name));
        assert_ne!(colors[0], colors[1]);
        let page = bf_picture::page::preview::empty_page(42, &draft.bar, colors);
        assert!(*frame.rgb == *page.data, "the draft's page");
        let other = bf_picture::page::preview::empty_page(42, &BarSettings::DEFAULT, colors);
        assert!(*frame.rgb != *other.data, "another page for other settings");
        drop(engine);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    /// A page is sent once drawn even when a newer request or `StopPictures` stopped it meanwhile (the desk shows it
    /// until a newer page comes, so the Page row's preview follows a drag), but not once the engine is ending.
    #[test]
    fn a_stopped_page_is_still_sent() {
        let (handle, side) = crate::seam::channel(Arc::new(|| {}));
        let config = crate::engine::EngineConfig {
            workers: 1,
            paths: crate::store::Paths::under(std::path::Path::new("unused")),
            clip: None,
            search_limit: None,
            search_stop: Some(200),
        };
        let ctx = Ctx::new(side.events.clone(), config);
        let mut draft = posted_draft();
        draft.game = bf_core::fightfile::Game::BarFight;
        let page = Request {
            r#gen: 2,
            draft,
            job: Job::Page { seed: 5 },
        };
        let stopped = || true;
        draw(&ctx, &page, &stopped);
        assert!(
            matches!(handle.poll(), Some(Event::PagePreview { r#gen: 2, seed: 5, .. })),
            "a stopped page is sent"
        );
        ctx.shutdown();
        draw(&ctx, &page, &stopped);
        assert!(handle.poll().is_none(), "nothing once the engine is ending");
    }
}
