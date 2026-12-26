//! The plain data the interface shares: what a fight is made of (the draft), what the engine reports (the roster,
//! the shortlist, the balance numbers, a take, the queue, the library) and the app's few settings.
//!
//! Nothing here holds an egui type or does any work; the screens draw from these values and the seam
//! (`crate::seam`) carries them between the interface and the engine.

pub mod autopilot;
pub mod balance;
pub mod bar;
pub mod desk;
pub mod draft;
pub mod episodes;
pub mod health;
pub mod history;
pub mod library;
pub mod queue;
pub mod requests;
pub mod roster;
pub mod shortlist;
pub mod stage_builder;
pub mod stages;
pub mod story;
pub mod take;

use bf_core::fightfile::{BALLS, BarSettings};
use serde::{Deserialize, Serialize};

/// A generation of the fight. It rises by one whenever something that feeds the fight changes; every command about
/// the fight carries it and every answer echoes it, so an answer for an older generation is recognised as late.
pub type Gen = u64;
/// The number of one asked-for take (one seed's picture and sound); an answer for another take is late.
pub type TakeId = u64;
/// The number of one video in the render queue.
pub type JobId = u64;

/// Frames per second of the video.
pub const FPS: u32 = 30;
/// Frames in a video: 61 s at 30 fps.
pub const NF: u32 = 1_830;
/// Sound samples per second.
pub const SR: u32 = 48_000;
/// Sound samples in a soundtrack (61.013 s).
pub const NA: u64 = 2_928_640;
/// Sound samples per video frame.
pub const SAMPLES_PER_FRAME: u64 = 1_600;

/// What the window shows under the toolbar: the desk, the autopilot, the review wall, Episodes or Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum View {
    /// The desk (UR1): the recipe, the stage, the fight cards and the timeline, with its drawers.
    Desk,
    /// The autopilot (UR3): the plan, the run and its summary (`screens::autopilot`).
    Autopilot,
    /// The review wall: three fights of one pair of the run, to pick from (`screens::review`).
    Review,
    /// Every video made, with its Uploaded tick (`screens::episodes`).
    Episodes,
    Settings,
}

/// The platform a caption is written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    Instagram,
    TikTok,
    Shorts,
}

/// A line the app tells the owner (a file it could not read, a queue that was interrupted).
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub text: String,
}

/// The app's settings, kept between runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// Where videos are saved.
    pub output_folder: std::path::PathBuf,
    /// Threads the engine may use for searching, balancing and rendering.
    pub workers: usize,
    /// How videos are encoded (Settings' "Video encoding"); a change applies to the next video that starts.
    #[serde(default)]
    pub encode: EncodeChoice,
    /// When a seed search stops on its own (Settings' "Stop the search at"); a change applies to the next search.
    #[serde(default)]
    pub search_stop: SearchStop,
    /// Frames a second of a video (Settings' "Frame rate"); a change applies to the next video that starts.
    #[serde(default)]
    pub frame_rate: FrameRate,
    /// A rematch's intro card shows REMATCH along the divider in place of VS (Settings' "Rematch intro"; on by
    /// default). A rematch is a pairing (either sides) with a fight ticked as uploaded that is not this same
    /// fight. A change applies to the next video that starts.
    #[serde(default = "on")]
    pub rematch_text: bool,
    /// The parts of the new opening a fight made in the app shows (Settings' "Intro card"; all on by default). A
    /// change applies to the next video that starts.
    #[serde(default)]
    pub intro: IntroCard,
    /// The size of the damage numbers and hit counts, in percent of today's (Settings' "Damage numbers", 50 to 150
    /// in steps of 5; 100 by default). The K.O. number keeps its size. A change applies to the next video that
    /// starts and to the preview.
    #[serde(default = "full_size")]
    pub number_size: u32,
    /// What a new Bar Fight starts with (Settings' "Bar Fight"): its balls a side and its page. A rematch takes the
    /// first video's.
    #[serde(default)]
    pub bar: BarSettings,
}

/// The damage numbers' size range in Settings, in percent, and the slider's step.
pub const NUMBER_SIZE_PCT: (u32, u32, u32) = (50, 150, 5);

fn full_size() -> u32 {
    100
}

/// The steps of a Bar Fight's Cover and Note heads: twentieths.
const SHARE_STEPS: f64 = 20.0;

/// A Bar Fight's settings kept in range: 1 to 4 balls a side, and a cover and a share of note heads from 0 to 1, each on
/// the nearest twentieth, so a file says 0.3, not a slider's 0.30000000000000004, and it is the same fight as a file's
/// 0.3 (ruling R45). A share that is no number is the game's own start.
pub fn fit_bar(bar: BarSettings) -> BarSettings {
    let share = |v: f64, own: f64| {
        let v = if v.is_nan() { own } else { v };
        (v.clamp(0.0, 1.0) * SHARE_STEPS).round() / SHARE_STEPS
    };
    BarSettings {
        balls: bar.balls.clamp(BALLS.0, BALLS.1),
        cover: share(bar.cover, BarSettings::DEFAULT.cover),
        mix: share(bar.mix, BarSettings::DEFAULT.mix),
    }
}

/// A "Damage numbers" percent kept inside the range and on a step of 5.
pub fn fit_number_size(pct: u32) -> u32 {
    let (lo, hi, step) = NUMBER_SIZE_PCT;
    let p = pct.clamp(lo, hi);
    ((p + step / 2) / step * step).clamp(lo, hi)
}

/// The fight file's `picture.number_size` for a percent.
pub fn number_scale(pct: u32) -> f64 {
    f64::from(fit_number_size(pct)) / 100.0
}

/// Settings' "Intro card" switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntroCard {
    /// Both names slam in on beat 1, the team and record blocks on beat 2, VS on beat 3.
    #[serde(default = "on")]
    pub together: bool,
    /// WHO WINS? and the section question above the ring through the countdown.
    #[serde(default = "on")]
    pub question: bool,
    /// Each fighter's wins and losses over the fights ticked as uploaded.
    #[serde(default = "on")]
    pub records: bool,
}

impl Default for IntroCard {
    fn default() -> IntroCard {
        IntroCard {
            together: true,
            question: true,
            records: true,
        }
    }
}

fn on() -> bool {
    true
}

/// The frames a second a video is made at: the series' own 30, or 60 for smoother motion (the same fight and
/// sound, its picture drawn twice as often, so it takes about twice as long and the file is larger). The engine
/// hands its number to `bf_export::JobOpts::fps`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FrameRate {
    /// 30 fps, the default.
    #[default]
    Fps30,
    /// 60 fps.
    Fps60,
}

impl FrameRate {
    /// Both, in the order Settings shows them.
    pub const ALL: [FrameRate; 2] = [FrameRate::Fps30, FrameRate::Fps60];

    /// Frames a second.
    pub fn fps(self) -> u32 {
        match self {
            FrameRate::Fps30 => 30,
            FrameRate::Fps60 => 60,
        }
    }

    /// The name the settings file keeps it by: "30" or "60".
    pub fn name(self) -> &'static str {
        match self {
            FrameRate::Fps30 => "30",
            FrameRate::Fps60 => "60",
        }
    }

    /// The choice a settings file names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<FrameRate> {
        FrameRate::ALL.into_iter().find(|c| c.name() == name)
    }

    /// What Settings calls it: "30 fps" or "60 fps".
    pub fn label(self) -> &'static str {
        match self {
            FrameRate::Fps30 => "30 fps",
            FrameRate::Fps60 => "60 fps",
        }
    }
}

/// When a seed search stops on its own: at this many fights that fit, or never (only Stop ends it then). The best
/// fights that do not fit are kept as before, whatever the choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SearchStop {
    /// 200 fits (the stop before 1.13).
    Fits200,
    /// 1,000 fits, the default.
    #[default]
    Fits1000,
    /// 5,000 fits.
    Fits5000,
    /// No limit.
    Never,
}

impl SearchStop {
    /// All of them, in the order Settings shows them.
    pub const ALL: [SearchStop; 4] = [
        SearchStop::Fits200,
        SearchStop::Fits1000,
        SearchStop::Fits5000,
        SearchStop::Never,
    ];

    /// How many fits end the search; `None` for no limit.
    pub fn fits(self) -> Option<usize> {
        match self {
            SearchStop::Fits200 => Some(200),
            SearchStop::Fits1000 => Some(1_000),
            SearchStop::Fits5000 => Some(5_000),
            SearchStop::Never => None,
        }
    }

    /// The name the settings file keeps it by: "200", "1000", "5000" or "none".
    pub fn name(self) -> &'static str {
        match self {
            SearchStop::Fits200 => "200",
            SearchStop::Fits1000 => "1000",
            SearchStop::Fits5000 => "5000",
            SearchStop::Never => "none",
        }
    }

    /// The choice a settings file names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<SearchStop> {
        SearchStop::ALL.into_iter().find(|c| c.name() == name)
    }

    /// What Settings calls it.
    pub fn label(self) -> &'static str {
        match self {
            SearchStop::Fits200 => "200 fits",
            SearchStop::Fits1000 => "1,000 fits",
            SearchStop::Fits5000 => "5,000 fits",
            SearchStop::Never => "No limit",
        }
    }
}

/// How a video is encoded (plan M6, decision D4): the series' own setting, or one that makes the video sooner and
/// the file about a quarter larger. Only the encoder's preset differs; every frame and sample is the same. The
/// engine maps it to `bf_export::EncodeSpeed` (`engine::jobs::encode_speed`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncodeChoice {
    /// "Best quality": the series' own setting, the default.
    #[default]
    Best,
    /// "Faster".
    Faster,
}

impl EncodeChoice {
    /// Both, in the order Settings shows them.
    pub const ALL: [EncodeChoice; 2] = [EncodeChoice::Best, EncodeChoice::Faster];

    /// The name the settings file keeps it by: "best" or "faster" (the names `bf_export::EncodeSpeed` uses too).
    pub fn name(self) -> &'static str {
        match self {
            EncodeChoice::Best => "best",
            EncodeChoice::Faster => "faster",
        }
    }

    /// The choice a settings file names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<EncodeChoice> {
        EncodeChoice::ALL.into_iter().find(|c| c.name() == name)
    }

    /// What Settings calls it: "Best quality" or "Faster".
    pub fn label(self) -> &'static str {
        match self {
            EncodeChoice::Best => "Best quality",
            EncodeChoice::Faster => "Faster",
        }
    }
}
