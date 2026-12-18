//! A Stage Dive take (design 8.2): the match of the take's seed, recorded ([`bf_content::dive_match`]), its story
//! as Stage Dive's beat sheet judges it ([`bf_story::judge_dive`]), its picture ([`DivePicture`] at [`FPS`], as the
//! preview plays the ring) and its sound ([`bf_content::build_dive_soundtrack`], its loop point joined as the
//! render joins it). `engine/takes.rs` makes and sends the take as it does boxing's; this module gives its parts.
//!
//! Music shows a Stage Dive's own checks (`bf_export::checks::dive`): its loudness and each instrument over the band.
//! Its lanes are one per stem: an instrument's in the colour of the first fighter that plays it, the band's after.
//! Its moments: the line-up card, the first turn, each lead change and the K.O.

use std::collections::BTreeMap;
use std::sync::Arc;

use bf_core::fightfile::{FightFile, Game};
use bf_export::checks::dive::{dive_band_levels, dive_loudness, over_band_aims};
use bf_picture::dive::DivePicture;
use bf_stagedive::record::Match;
use bf_story::{Candidate, DiveSheet, judge_dive};

use super::frames::frame_of;
use crate::engine::convert::plain;
use crate::engine::files::color_of;
use crate::engine::search::story_view;
use crate::engine::takes::sounding;
use crate::model::FPS;
use crate::model::story::StoryView;
use crate::model::take::{AudioTake, CheckLine, Frame, FrameSource, Lane, LaneGroup, MusicView};
use crate::wording;

/// The frames of a Stage Dive take: its picture, drawn on demand on any thread, each frame exactly as the render
/// draws it.
pub struct DiveSource(pub Arc<DivePicture>);

impl FrameSource for DiveSource {
    fn frames(&self) -> u32 {
        u32::try_from(self.0.nf()).unwrap_or(u32::MAX)
    }

    fn draw(&self, f: u32) -> Frame {
        frame_of(self.0.frame(f as usize))
    }
}

/// The match of `seed` under the Stage Dive `ff`, recorded, and its story judged against Stage Dive's beat sheet;
/// or why it cannot be a take, in words (a match with no K.O. has no video).
pub(crate) fn fight(ff: &FightFile, seed: u64) -> Result<(Arc<Match>, Candidate), String> {
    let m = bf_content::dive_match(ff, seed).map_err(|e| plain(&format!("This match cannot be played: {e}")))?;
    if m.t_ko.is_none() {
        return Err(format!(
            "Seed {seed} has no K.O. before the turns run out, so it cannot be made into a video. Pick another seed."
        ));
    }
    let candidate = judge_dive(&m, &DiveSheet::new());
    Ok((Arc::new(m), candidate))
}

/// When a Stage Dive's fight starts: turn 1's start, after the line-up card (as Find fights counts it).
pub(crate) fn t_fight(m: &Match) -> f64 {
    m.clock.t_aim(1)
}

/// The story as the interface shows it (the winners left counted as they are).
pub(crate) fn view(m: &Match, candidate: &Candidate) -> StoryView {
    story_view(candidate, t_fight(m), 1.0, Game::StageDive)
}

/// The take's frames: the match's picture as the render builds it, at the preview's frame rate.
pub(crate) fn frames(m: &Arc<Match>, ff: &FightFile) -> Result<Arc<dyn FrameSource>, String> {
    let picture = bf_content::build_dive_picture(Arc::clone(m), ff, FPS).map_err(|e| plain(&e))?;
    Ok(Arc::new(DiveSource(Arc::new(picture))))
}

/// The take's sound and its Music view: the soundtrack (its loop point joined as the render does), its checks (a
/// failed one only noted, as the render notes it), its lanes and the match's moments.
pub(crate) fn sound(m: &Match, ff: &FightFile, candidate: &Candidate) -> Result<(AudioTake, MusicView), String> {
    let mut st = bf_content::build_dive_soundtrack(m, ff).map_err(|e| plain(&e))?;
    let loop_note = bf_export::fix::join_loop_audio(&mut st.master);
    let mut checks = Vec::new();
    match bf_content::dive_levels(m, ff, &st) {
        Ok(levels) => {
            let loud = dive_loudness(&levels);
            checks.push(line("Perceived loudness", loud.pass, &loud.summary, "Loudness: "));
            match over_band_aims(m, ff, &st) {
                Ok(aims) => {
                    let band = dive_band_levels(&levels, &aims);
                    checks.push(line("Fighters above the music", band.pass, &band.summary, "Levels: "));
                }
                Err(e) => checks.push(unmeasured("Fighters above the music", &e)),
            }
        }
        Err(e) => {
            checks.push(unmeasured("Perceived loudness", &e));
            checks.push(unmeasured("Fighters above the music", &e));
        }
    }
    if let (Some(note), Some(first)) = (loop_note, checks.first_mut()) {
        first.note = format!("{} {}", first.note, plain(&note));
    }
    crate::engine::takes::let_through(&mut checks);
    let buses = bf_content::dive_soundtrack::dive_buses(m, ff).map_err(|e| plain(&e))?;
    let lanes = lanes(&st.stems, &buses, m.clock.bar / 4.0);
    let stems = st
        .stems
        .iter()
        .map(|(stem, samples)| {
            let sound: Arc<[[f32; 2]]> = samples.iter().map(|f| [f[0] as f32, f[1] as f32]).collect();
            (lane_name(stem, &buses), sound)
        })
        .collect();
    let audio = AudioTake {
        samples: st.master.iter().map(|f| [f[0] as f32, f[1] as f32]).collect(),
        stems,
    };
    drop(st);
    let music = MusicView {
        checks,
        lanes,
        markers: markers(m, candidate),
    };
    Ok((audio, music))
}

/// A check's line on Music: `title`, and the check's sentence without its own title (`prefix`) in front.
fn line(title: &str, pass: bool, summary: &str, prefix: &str) -> CheckLine {
    CheckLine {
        title: title.to_string(),
        pass,
        note: plain(&summary.strip_prefix(prefix).unwrap_or(summary)),
    }
}

/// A check that could not be measured: a failed line with the reason.
fn unmeasured(title: &str, e: &dyn std::fmt::Display) -> CheckLine {
    CheckLine {
        title: title.to_string(),
        pass: false,
        note: plain(&format!("The soundtrack could not be measured: {e}")),
    }
}

/// The instrument whose bus a stem is (`buses`: each instrument's roster name and bus, compared without case).
fn instrument_of<'a>(stem: &str, buses: &'a [(String, String)]) -> Option<(usize, &'a str)> {
    buses
        .iter()
        .position(|(_, bus)| bus.to_lowercase() == stem.to_lowercase())
        .map(|i| (i, buses[i].0.as_str()))
}

/// A stem's lane name: the instrument's name as shown, for an instrument's bus; else the stem in sentence case,
/// "Band ..." when that is an instrument's name too.
fn lane_name(stem: &str, buses: &[(String, String)]) -> String {
    if let Some((_, name)) = instrument_of(stem, buses) {
        return wording::display_name(name);
    }
    let shown = |s: &str| wording::display_name(&s.replace('_', " "));
    let name = shown(stem);
    if buses.iter().any(|(n, _)| wording::display_name(n) == name) {
        shown(&format!("band {stem}"))
    } else {
        name
    }
}

/// The Music screen's lanes: one per stem, the instruments first (in `buses`' order, each in its fighter's roster
/// colour), the band's after; where each sounds is read beat by beat (`beat` seconds).
fn lanes(stems: &BTreeMap<String, Vec<[f64; 2]>>, buses: &[(String, String)], beat: f64) -> Vec<Lane> {
    let beat_samples = {
        let n = (beat * bf_sound::SR as f64).round();
        if n.is_finite() && n >= 1.0 { n as usize } else { 0 }
    };
    let mut fighters: Vec<(usize, Lane)> = Vec::new();
    let mut band = Vec::new();
    for (stem, samples) in stems {
        let clips = sounding(samples, beat_samples);
        let name = lane_name(stem, buses);
        match instrument_of(stem, buses) {
            Some((i, instrument)) => fighters.push((
                i,
                Lane {
                    group: LaneGroup::Fighters,
                    name,
                    color: Some(color_of(instrument)),
                    clips,
                },
            )),
            None => band.push(Lane {
                group: LaneGroup::Band,
                name,
                color: None,
                clips,
            }),
        }
    }
    fighters.sort_by_key(|(i, _)| *i);
    fighters.into_iter().map(|(_, lane)| lane).chain(band).collect()
}

/// The match's moments on the Music screen, in time order: the line-up card at 0, "Fight" at turn 1, each lead
/// change and the K.O.
fn markers(m: &Match, candidate: &Candidate) -> Vec<(f32, String)> {
    let mut out: Vec<(f64, &str)> = vec![(0.0, "Line-up card"), (t_fight(m), "Fight")];
    out.extend(candidate.story.lc_t.iter().map(|&t| (t, "Lead change")));
    out.extend(m.t_ko.map(|t| (t, "K.O.")));
    out.retain(|(t, _)| t.is_finite() && *t >= 0.0);
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter()
        .map(|(t, label)| (t as f32, label.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::dive::squads_sample;
    use crate::engine::{convert, test_engine, wait_for};
    use crate::seam::{Command, Event, IntroPlan};

    /// A Stage Dive take plays its own picture and sound: `TakePicture` first, its frames the match's
    /// `DivePicture` at the preview's 30 fps (61 s, 360 x 640, each frame the render's), its story Stage Dive's
    /// verdict of the seed; then `TakeSound`, the soundtrack 61 s long at 48 kHz, Music's two Stage Dive checks, a
    /// lane per instrument in its fighter's colour with the band's after, and the match's moments.
    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "slow in debug: cargo test -p bf-app --release --lib engine::dive"
    )]
    fn dive_take_plays() {
        let (engine, root) = test_engine();
        let draft = squads_sample();
        let seed = draft.seed.expect("the sample's seed");
        engine.send(Command::LoadTake {
            take: 5,
            draft: draft.clone(),
            rematch: false,
            intro: IntroPlan::default(),
            number_size: 1.0,
        });
        let is_take = |e: &Event| {
            matches!(
                e,
                Event::TakePicture { .. } | Event::TakeSound { .. } | Event::TakeFailed { .. }
            )
        };
        let Event::TakePicture { take, story, frames } = wait_for(&engine, 120.0, is_take) else {
            panic!("no picture first");
        };
        assert_eq!(take, 5);
        let ff = convert::fight_file(&draft).expect("a fight file");
        let (m, candidate) = fight(&ff, seed).expect("a match with a K.O.");
        assert_eq!(story, view(&m, &candidate));
        assert_eq!((story.seed, story.t_ko), (seed, m.t_ko));
        assert!((story.t_fight - m.clock.bar).abs() < 1e-9, "{}", story.t_fight);
        assert_eq!(frames.frames(), 61 * FPS);
        let picture = bf_content::build_dive_picture(Arc::clone(&m), &ff, FPS).expect("the picture");
        for f in [0, 900, 1_829] {
            let frame = frames.draw(f);
            assert_eq!((frame.w, frame.h), (360, 640));
            assert!(
                *frame.rgb == *picture.frame(f as usize).data,
                "frame {f} is the render's"
            );
        }

        let Event::TakeSound { take, audio, music } = wait_for(&engine, 300.0, is_take) else {
            panic!("no sound");
        };
        assert_eq!(take, 5);
        assert_eq!(audio.samples.len(), bf_sound::NA);
        assert!(audio.samples.iter().any(|s| s[0] != 0.0), "a sounding soundtrack");
        let titles: Vec<&str> = music.checks.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["Perceived loudness", "Fighters above the music"]);
        assert!(music.checks.iter().all(|c| c.pass), "{:?}", music.checks);
        let instruments: Vec<&Lane> = music.lanes.iter().filter(|l| l.group == LaneGroup::Fighters).collect();
        let names: Vec<&str> = instruments.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(names.contains(&"Flute") && names.contains(&"Euphonium"), "{names:?}");
        for l in &instruments {
            assert_eq!(l.color, Some(color_of(&l.name.to_uppercase())));
            assert!(!l.clips.is_empty(), "{} sounds", l.name);
        }
        assert!(music.lanes.iter().any(|l| l.group == LaneGroup::Band));
        let first_band = music.lanes.iter().position(|l| l.group == LaneGroup::Band).unwrap();
        assert!(music.lanes[first_band..].iter().all(|l| l.group == LaneGroup::Band));
        assert!(
            audio
                .stems
                .iter()
                .all(|(name, _)| music.lanes.iter().any(|l| &l.name == name))
        );
        let labels: Vec<&str> = music.markers.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(labels.first(), Some(&"Line-up card"));
        assert_eq!(labels.last(), Some(&"K.O."));
        assert!(labels.contains(&"Fight"));
        engine.send(Command::Shutdown);
        drop(engine);
        let _ = std::fs::remove_dir_all(&root);
    }
}
