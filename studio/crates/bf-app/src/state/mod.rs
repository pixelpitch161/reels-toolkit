//! The app's state: what the screens show (the [`ViewModel`]), what the owner does ([`Action`]) and what the state
//! asks of the engine, the preview player and the store in return ([`Effect`]).
//!
//! [`AppState::dispatch`] takes an action and [`AppState::apply`] an engine event; both only change values and
//! return effects, so the interface thread never waits. Both end in one place, `AppState::settle` (in `fight.rs`),
//! which compares what feeds the fight with what fed the current generation: when they differ a new generation
//! begins, and every answer still on its way for the old one is dropped when it lands (Review Focus 3).

pub mod autopilot;
pub mod desk;
pub mod dive_balance;
pub mod episodes;
pub mod events;
pub mod fight;
pub mod health;
pub mod history;
mod kept;
pub mod match_sheet;
pub mod pictures;
pub mod post;
pub mod queue_run;
pub mod recipe;
pub mod requests;
pub mod review;
pub mod seeds;
pub mod timing;
pub mod upkeep;

use std::collections::BTreeMap;
use std::path::PathBuf;

use bf_core::fightfile::{BarSettings, DiveSettings, Game};

use crate::model::balance::{BalanceStats, DiveBalance};
use crate::model::draft::{CaptionTexts, Draft, FighterTuning};
use crate::model::history::History;
use crate::model::library::{FolderState, LibraryEntry};
use crate::model::queue::Queue;
use crate::model::roster::{BASS_ROLE, PairMusic, Roster, RosterEntry, ThemeEntry, bass_can_move, parts_with_bass};
use crate::model::shortlist::{FilterSpec, SearchState, Shortlist};
use crate::model::story::StoryView;
use crate::model::take::{Frame, MusicView, PictureCache, PlayerCmd, SoundState, TransportAction, TransportView};
use crate::model::{EncodeChoice, Gen, JobId, Notice, Platform, SearchStop, Settings, TakeId, View};
use crate::seam::upkeep::{SampleUpkeep, Upkeep};
use crate::seam::{Command, Event};
use crate::update::UpdateView;
use crate::update::worker::Request;
use crate::widgets::ribbon::RibbonScale;
use crate::wording;
use crate::wording::NO_DEVICE;

/// The Balance screen's numbers, or how far a balance run has got.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BalanceView {
    pub stats: Option<BalanceStats>,
    /// A Stage Dive's Balance: its two dials and how its fights go with them, in place of `stats`.
    pub dive: Option<DiveBalance>,
    /// A balance run in progress: steps done, of total (`(0, 0)` until the first progress arrives).
    pub running: Option<(u32, u32)>,
    /// The numbers of the draft's own handicap are asked for and have not come yet.
    pub measuring: bool,
}

/// The take of the chosen seed: its story once the picture is ready, its music once the sound is.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TakeView {
    pub story: Option<StoryView>,
    pub music: Option<MusicView>,
    /// Each lane can be heard alone: its sound came with the lanes' own sounds (`AudioTake::stems`). A take opened
    /// again after a newer one has only the mix.
    pub lanes_alone: bool,
    /// Asked for, and its picture has not arrived yet.
    pub loading: bool,
    /// Why this take cannot be made, in words.
    pub problem: Option<String>,
}

/// The Library: the videos found under the output folder and their covers.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LibraryView {
    pub entries: Vec<LibraryEntry>,
    pub covers: BTreeMap<PathBuf, Frame>,
    pub selected: Option<PathBuf>,
    pub scanning: bool,
    pub problem: Option<String>,
}

/// Everything the screens draw from.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewModel {
    pub view: View,
    pub roster: Option<Roster>,
    pub draft: Draft,
    /// The pair rules switched on for the two fighters, in words.
    pub pair_rules: Vec<String>,
    /// Why these two cannot fight, in words.
    pub fight_problem: Option<String>,
    /// What the fight file the draft is laid over says about its music, as the engine last described the two
    /// fighters (`None` until it has).
    pub pair_music: Option<PairMusic>,
    pub balance: BalanceView,
    /// The pair is the one the app opened with: its balance and search wait until the owner picks a fighter, starts
    /// a request or presses a button that works on the fight ("Find fights").
    pub waiting: bool,
    pub filters: FilterSpec,
    pub shortlist: Shortlist,
    /// The pair's ribbon scale (US6): fixed from the first shortlist that holds 20 fits, kept for the pair, back to
    /// the default when the fighters change.
    pub ribbon: RibbonScale,
    /// The fight cards' frames and the arena previews (UM4, US15).
    pub pictures: PictureCache,
    pub take: TakeView,
    /// The fights whose takes failed a check with this fight and this music, each with the first check it failed,
    /// in the order found. Forgotten when the fight or its music changes.
    pub failed_fits: Vec<(u64, String)>,
    pub transport: TransportView,
    pub caption_tab: Platform,
    pub folder: FolderState,
    /// How many times the draft's two fighters have met before in its game: the video's folder is a rematch's from 1
    /// on ([`ViewModel::video_name`]).
    pub rematches: u32,
    /// ffmpeg's description, or why it was not found; `None` until the engine answers.
    pub ffmpeg: Option<Result<String, String>>,
    pub queue: Queue,
    pub selected_job: Option<JobId>,
    /// Every fight made (`model::history`); Episodes lists it, the roster chips count from it.
    pub history: History,
    pub library: LibraryView,
    pub settings: Settings,
    /// The PC's cores.
    pub cores: usize,
    pub notices: Vec<Notice>,
    /// The left side of the status bar: what the app is doing or last did.
    pub status: String,
    /// Updates, the guide, the fault reports and the closing words, as the upkeep seam last said
    /// (`seam::upkeep`; copied in by `upkeep::sync_upkeep`).
    pub update: UpdateView,
    /// Settings' "Version" row: `version::line()`, such as "0.6.0 (a842e11, 12 Nov 2026)".
    pub app_line: String,
    /// Settings' "Remove" row: the button, the question, or the removal on its way.
    pub removal: upkeep::RemovalView,
    /// The fight request list (UF1).
    pub requests: requests::RequestsView,
    /// Each requested pair's health and the check running now (UF24).
    pub health: health::HealthView,
    /// What the desk shows open (UR1).
    pub desk: crate::model::desk::DeskView,
    /// Stage Dive's stages of the user's own, and the stage menu's switch.
    pub stages: crate::model::stages::StageBook,

    /// The To post drawer: the video its panel shows and what was copied (Task 13).
    pub post: post::PostView,
    /// Episodes: the filter, the search, the selected row and its Delete question (Task 15).
    pub episodes: episodes::EpisodesView,
    /// The autopilot (UR3): its book, the plan being made and the run plan's title cards.
    pub autopilot: autopilot::AutopilotView,
    /// The review wall: the run's pair on it and its three fights.
    pub review: review::ReviewView,
}

/// What to do when every fight tried fails the same check ([`ViewModel::theme_way_out`]).
pub const PICK_THEME_WORDS: &str = "Try another theme.";
/// The button that opens Match-up, where the theme is picked.
pub const PICK_THEME: &str = "Pick another theme";

/// A neutral grey for a fighter the roster does not know (yet).
const NO_COLOR: [u8; 3] = [0x80, 0x80, 0x80];

impl ViewModel {
    /// The roster's entry for the fighter in corner `side` (0 left, 1 right).
    pub fn fighter(&self, side: usize) -> Option<&RosterEntry> {
        let name = self.draft.fighters.get(side)?;
        self.roster.as_ref()?.fighters.iter().find(|f| &f.name == name)
    }

    /// Why `fighters` (roster names, left first) cannot play `game`: the sentence about the first of them that it has
    /// no moves for ([`wording::no_moves`]). `None` when it has moves for them all, before the roster is here, and for a
    /// name the roster lacks (what is wrong with a lost fighter is said elsewhere). A Stage Dive is asked about everyone
    /// in it ([`Draft::everyone_in`]), a fight of the other games is its pair's.
    pub fn no_moves(&self, fighters: &[String], game: Game) -> Option<String> {
        let lacking = self.roster.as_ref()?.without_moves(fighters, game);
        lacking.first().map(|f| wording::no_moves(game, &f.name))
    }

    /// Whether the draft's game has no moves for one of its fighters. The fights panel says why, once on the screen, with
    /// the way out; everything else is short or silent.
    pub fn pair_has_no_moves(&self) -> bool {
        self.no_moves(&self.draft.everyone_in(self.draft.game), self.draft.game)
            .is_some()
    }

    /// [`Self::no_moves`] in a few words, for a line of a list and a switch that cannot turn: who of `fighters` `game`
    /// leaves out ("Trombone is Boxing only for now.").
    pub fn left_out(&self, fighters: &[String], game: Game) -> Option<String> {
        let lacking = self.roster.as_ref()?.without_moves(fighters, game);
        wording::left_out_by_name(&lacking, game)
    }

    /// The two fighters' colours, left then right.
    pub fn colors(&self) -> [[u8; 3]; 2] {
        [0, 1].map(|side| self.fighter(side).map_or(NO_COLOR, |f| f.color))
    }

    /// The kit pair's own handicap for the draft's fighters (ruling M3-R6), offered in boxing only: it was found for
    /// boxing, so a Bar Fight never goes back to it (ruling R47). `None` for a pair with no kit config.
    pub fn series_handicap(&self) -> Option<[f64; 2]> {
        match self.draft.game {
            Game::Boxing | Game::StageDive => self.roster.as_ref()?.series_handicap(&self.draft.fighters),
            Game::BarFight => None,
        }
    }

    /// The draft's theme.
    pub fn theme(&self) -> Option<&ThemeEntry> {
        self.roster.as_ref()?.themes.iter().find(|t| t.name == self.draft.theme)
    }

    /// Whether each fighter's card can play the bass line, left then right.
    pub fn can_play_bass(&self) -> [bool; 2] {
        [0, 1].map(|side| {
            self.fighter(side)
                .and_then(|f| f.card.as_ref())
                .is_some_and(|card| card.can_play_bass)
        })
    }

    /// Each fighter's part as the fight file writes it, left then right: the engine's description, or, before
    /// there is one, the bass for the fighter the draft puts on bass and the melody for the other.
    pub fn written_parts(&self) -> [String; 2] {
        match &self.pair_music {
            Some(m) => m.roles.clone(),
            None => [0, 1].map(|side| {
                if self.draft.bass == Some(side) {
                    BASS_ROLE
                } else {
                    "melody"
                }
                .to_string()
            }),
        }
    }

    /// Each fighter's part in the fight as the draft makes it, left then right: the written parts, swapped when
    /// the draft moves the bass (ruling M3-R8; the engine's `convert::build` applies the same rule).
    pub fn parts(&self) -> [String; 2] {
        parts_with_bass(&self.written_parts(), self.draft.bass, self.can_play_bass())
    }

    /// Whether the owner may say who plays bass: both cards can play it and one of the written parts is the bass.
    pub fn bass_can_move(&self) -> bool {
        bass_can_move(&self.written_parts(), self.can_play_bass())
    }

    /// The draft's theme options in words, read-only: the fight file's own while the draft is in the file's
    /// theme, else the theme's defaults (a plugged fighter is then the left corner's).
    pub fn option_words(&self) -> Vec<String> {
        let Some(theme) = self.theme() else {
            return Vec::new();
        };
        let set = match &self.pair_music {
            Some(m) if m.theme == self.draft.theme => &m.options[..],
            _ => &[],
        };
        theme.option_words(set, &self.draft.fighters)
    }

    /// The key and scale the draft's music is in (`convert::set_music`'s rule): the fight file's own while the draft
    /// is in its theme on its loop, else those the chosen loop comes with. `None` before the roster is here.
    pub fn key_scale(&self) -> Option<(String, String)> {
        let theme = self.theme()?;
        if let Some(m) = self.pair_music.as_ref().filter(|m| m.theme == self.draft.theme) {
            let own = match theme.chord_loops.get(self.draft.chord_loop) {
                Some(chords) => *chords == m.chord_loop,
                None => true,
            };
            if own {
                return Some((m.key.clone(), m.scale.clone()));
            }
        }
        let at = if self.draft.chord_loop < theme.chord_loops.len() {
            self.draft.chord_loop
        } else {
            0
        };
        Some(
            theme
                .loop_keys
                .get(at)
                .cloned()
                .unwrap_or_else(|| (theme.key.clone(), theme.scale.clone())),
        )
    }

    /// The parts each fighter plays in the series' kit configs, left then right (for [`part_words`]).
    ///
    /// [`part_words`]: crate::model::roster::part_words
    pub fn known_parts(&self) -> [Vec<String>; 2] {
        [0, 1].map(|side| self.fighter(side).map(|f| f.parts.clone()).unwrap_or_default())
    }

    /// The fight file's own chord loop when the draft is in the file's theme and that loop is none of the
    /// theme's: the Music screen offers it after the theme's loops (the draft's chord loop one past the last).
    pub fn own_loop(&self) -> Option<&[String]> {
        let theme = self.theme()?;
        let m = self.pair_music.as_ref()?;
        (m.theme == self.draft.theme && !theme.chord_loops.contains(&m.chord_loop)).then_some(&m.chord_loop[..])
    }

    /// The next fight on the shortlist that fits the beat sheet after the draft's seed, in the shortlist's order
    /// (from the top again after the last; the first that fits when the seed is not on it). `None` when no other
    /// fight on it fits, or every other one already failed a check with this music.
    pub fn next_fit(&self) -> Option<u64> {
        let failed = |seed: u64| self.failed_fits.iter().any(|(s, _)| *s == seed);
        let fits: Vec<u64> = self.shortlist.rows.iter().filter(|r| r.fits).map(|r| r.seed).collect();
        let at = self.draft.seed.and_then(|s| fits.iter().position(|&f| f == s));
        let (after, before) = match at {
            Some(i) => (&fits[i + 1..], &fits[..i]),
            None => (&fits[..], &[][..]),
        };
        after
            .iter()
            .chain(before)
            .copied()
            .find(|&s| Some(s) != self.draft.seed && !failed(s))
    }

    /// When the take fails a check, no other fight on the shortlist is left to try, and every fight tried failed
    /// that same check (the draft's own seed among them): the theme is the trouble, so what to say ("Every fight
    /// found so far fails the check "Loudness" with this theme. Try another theme."). `None` otherwise.
    pub fn theme_way_out(&self) -> Option<String> {
        let seed = self.draft.seed?;
        let failed = self.take.music.as_ref()?.checks.iter().find(|c| !c.pass)?;
        let tried = self.failed_fits.iter().any(|(s, _)| *s == seed);
        if !tried || self.next_fit().is_some() || self.failed_fits.iter().any(|(_, title)| *title != failed.title) {
            return None;
        }
        Some(format!(
            "Every fight found so far fails the check \"{}\" with this theme. {PICK_THEME_WORDS}",
            failed.title
        ))
    }

    /// The name of the draft's video, its folder's and its files' ("flute_vs_trombone_rematch_1").
    pub fn video_name(&self) -> String {
        crate::wording::video_name(&self.draft.fighters, self.draft.game, self.rematches)
    }

    /// When the take's soundtrack fails one of its checks (a fit can: the search does not listen to the music,
    /// milestone 3 Task 43), which check, and what to try instead ("Try seed 7731, the next fight that fits.").
    /// `None` while the take passes, or has no sound yet. The real engine lets every take through once the checks'
    /// fixes have run (`engine::takes`), so only the sample engine's takes fail here.
    pub fn failed_take_words(&self) -> Option<String> {
        let seed = self.draft.seed?;
        let failed = self.take.music.as_ref()?.checks.iter().find(|c| !c.pass)?;
        let next = match (self.next_fit(), self.theme_way_out()) {
            (Some(n), _) => format!("Try seed {n}, the next fight that fits."),
            (None, Some(_)) => format!("Every fight found so far fails it with this theme. {PICK_THEME_WORDS}"),
            (None, None) => "Try another seed.".to_string(),
        };
        Some(format!(
            "Seed {seed} fails the check \"{}\", and its fix could not put it right. {next}",
            failed.title
        ))
    }

    /// The two fighters' names as shown: "Flute", "Trombone".
    pub fn names(&self) -> [String; 2] {
        [0, 1].map(|side| {
            self.fighter(side).map_or_else(
                || wording::display_name(&self.draft.fighters[side]),
                |f| f.display.clone(),
            )
        })
    }

    /// Whether the take plays the Composed arrangement: the owner's pick, else the fight file's own (Classic when
    /// it names none). A Bar Fight always does, whatever its file says (`bf_content::bar_soundtrack`).
    pub fn composed(&self) -> bool {
        let written = self.pair_music.as_ref().map(|m| m.arrangement.as_str());
        self.draft.game == Game::BarFight || self.draft.arrangement.as_deref().or(written) == Some(COMPOSED)
    }

    /// Whether the fighter without the tune plays quiet notes on its hits (the Music screen's "Backing hits").
    pub fn backing_hits(&self) -> bool {
        self.draft.backing_hits != Some(false)
    }

    /// The Music screen's tuning of the fighter on `side` (the usual one when the draft holds none).
    pub fn tuning(&self, side: usize) -> FighterTuning {
        let name = &self.draft.fighters[side];
        self.draft
            .tuning
            .iter()
            .find(|t| &t.fighter == name)
            .cloned()
            .unwrap_or_else(|| FighterTuning {
                fighter: name.clone(),
                ..FighterTuning::default()
            })
    }

    /// Whether the fighter on `side` keeps its line and solo as written under Composed: the owner's pick, else the
    /// fight file's own list.
    pub fn pinned(&self, side: usize) -> bool {
        let name = &self.draft.fighters[side];
        match (&self.draft.pinned, &self.pair_music) {
            (Some(list), _) => list.contains(name),
            (None, Some(m)) => m.pinned.contains(name),
            (None, None) => false,
        }
    }

    /// The take's levels in one line: "Levels: pass", or the first failing check's reason. `None` before the
    /// take's sound is built.
    pub fn levels_words(&self) -> Option<String> {
        let checks = &self.take.music.as_ref()?.checks;
        Some(match checks.iter().find(|c| !c.pass) {
            Some(failed) => format!("Levels: {} fails. {}", failed.title, failed.note),
            None => "Levels: pass".to_string(),
        })
    }
}

/// The arrangement played from the theme's classic bed and the fighters' written lines.
pub const CLASSIC: &str = "classic";
/// The arrangement that follows the fight, with lines written for each take.
pub const COMPOSED: &str = "composed";

/// The music seed after `seed` for "Re-roll music": another one from 1 to 9999, the same each time from the same
/// seed.
pub fn next_music_seed(seed: u64) -> u64 {
    let mut x = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    loop {
        x ^= x >> 29;
        let next = x % 9999 + 1;
        if next != seed {
            return next;
        }
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    }
}

/// What the owner does with the render queue.
#[derive(Clone, Debug, PartialEq)]
pub enum QueueAction {
    Pause,
    Resume,
    Cancel(JobId),
    Remove(JobId),
    Move {
        id: JobId,
        to: usize,
    },
    Requeue(JobId),
    Select(JobId),
    OpenFolder(JobId),
    /// A stopped job's fight opened on the desk, with the recipe row `row` open (`None`: the fight cards).
    OpenIn {
        id: JobId,
        row: Option<crate::model::desk::RecipeRow>,
    },
}

/// What the owner does.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Go(View),
    PickFighter {
        side: usize,
        name: String,
    },
    SwapSides,
    SetTheme(String),
    /// The Match-up screen's "Arena" row: a `picture.venue` word (any other word changes nothing).
    SetVenue(String),
    /// The Main Event's mood: a `picture.venue_mood` word (any other word changes nothing).
    SetVenueMood(String),
    SetBars(u32),
    /// The recipe's Mode row: the game the video is (`model::draft::GAMES`).
    SetGame(Game),
    /// A Bar Fight's settings: the Fighters row's Balls a side, the Page row's Cover and Mix. `released` is false
    /// while a slider is held, and nothing starts by itself until it is let go of.
    SetBarSettings {
        bar: BarSettings,
        released: bool,
    },
    /// The fights panel's "Undo" after a change of a Bar Fight's page: the page before it, with all that was found on it.
    UndoPage,
    SetHandicap {
        side: usize,
        value: f64,
        released: bool,
    },
    ResetHandicap,
    /// Back to the series' frozen handicap of a kit pair (ruling M3-R6).
    UseSeriesHandicap,
    AutoBalance,
    StopBalance,
    SetFilters(FilterSpec),
    StopSearch,
    /// Keep searching after a stop; for the pair the app opened with, start its work ("Find fights").
    SearchOn,
    SelectSeed(u64),
    UseSeed,
    SetChordLoop(usize),
    SetBass(usize),
    /// The Music screen's "Arrangement": `classic` or `composed`.
    SetArrangement(String),
    /// The Music screen's "Melody style": a `music.melody_style` word, or `None` for Auto.
    SetMelodyStyle(Option<String>),
    /// The Music screen's "Band" slider let go of: the band this many dB louder (or, below 0, quieter) under the
    /// fighters than the usual mix; 0 is the usual mix.
    SetBandLevel(f64),
    /// A fighter's tuning on the Music screen changed (a slider let go of, a segment or a menu item picked): the
    /// fighter on `side` stands `level` dB louder than usual, plays `showy` and `busy` steps from what the composer
    /// wrote, its backing hits `hits` dB from the backing level, at most one in `limit` sixteenths; all 0 and a
    /// limit of 2 is the usual tuning.
    SetTuning {
        side: usize,
        level: f64,
        showy: i32,
        busy: i32,
        hits: f64,
        limit: u8,
    },
    /// The Music screen's "Backing hits" switch: the fighter without the tune plays quiet notes on its hits.
    SetBackingHits(bool),
    /// "Re-roll music": a new music seed, nothing else.
    RerollMusic,
    /// "Keep this fighter's line": the fighter on `side` keeps its written line and solo under Composed.
    SetPinned {
        side: usize,
        keep: bool,
    },
    /// The Match-up screen's "Request" row: who asked for this fight (handles as typed).
    SetRequestBy(String),
    /// The requester's comment, shown in the bubble on the intro card.
    SetRequestComment(String),
    /// The fighter (0 or 1) the requester said would win, or nobody.
    SetRequestPick(Option<usize>),
    /// How many people asked for this fight, or not known.
    SetRequestCount(Option<u32>),
    SetCaptionTab(Platform),
    SetCaption {
        platform: Platform,
        text: String,
    },
    ChangeFolder,
    CreateFolder,
    AddToQueue,
    Queue(QueueAction),
    Transport(TransportAction),
    /// Highlights (UM5): plays only the take's highlight moments, or the whole video again.
    ToggleHighlights,
    /// The seeds whose fight cards are on screen, pushed by the cards panel each frame (UM4).
    CardsShown(Vec<u64>),
    /// The Show section is open: the arena previews are wanted (US15).
    PreviewsWanted,
    /// The Page section is open: the preview of the page a Bar Fight is fought on is wanted (design 8.2).
    PageWanted,
    /// The Requests drawer's "Refresh": fetch the request list now (UF1).
    RefreshRequests,
    /// Start the request list's row (an index into `RequestsView::rows`) as a new draft (UF1), in the game it asks for
    /// (`RequestRow::asked_game`).
    StartRequest(usize),
    /// Start the request list's row as a new draft in this game, whatever it asks for.
    StartRequestIn(usize, Game),
    /// Start the first open request whose pair is in the app (UF1).
    NextRequest,
    RefreshLibrary,
    SelectVideo(PathBuf),
    Reopen(PathBuf),
    OpenVideoFolder(PathBuf),
    SetWorkers(usize),
    Dismiss(usize),
    /// Settings' "Video encoding": applies to the next video that starts.
    SetEncode(EncodeChoice),
    /// Settings' "Frame rate": 30 or 60 fps for the next video that starts.
    SetFrameRate(crate::model::FrameRate),
    /// Settings' "Rematch intro": REMATCH in place of VS on a rematch's card, for the next video that starts.
    SetRematchText(bool),
    /// Settings' "Intro card" switches, for the next video that starts.
    SetIntroCard(crate::model::IntroCard),
    /// Settings' "Damage numbers", in percent (50 to 150, steps of 5), for the next video that starts and the preview.
    SetNumberSize(u32),
    /// Settings' "Bar Fight": the balls a side and the page a new Bar Fight starts with (`ViewModel::start_bar`). The
    /// fight on the desk keeps its own.
    SetBarStart(BarSettings),
    /// Settings' "Stop the search at": saved, and the engine told for the next search.
    SetSearchStop(SearchStop),
    /// A request for the upkeep seam ("Look again", "Build version {v}", "Restart now", "Remove the app", ...),
    /// unless the rules of `upkeep.rs` refuse it.
    Upkeep(Request),
    /// "Remove BALLFIGHT Studio from this PC": shows what would be removed, and asks.
    AskRemove,
    /// "Keep it": the question goes away and nothing is removed.
    KeepApp,
    /// "Open the reports folder": the fault reports folder in the PC's file browser (`RevealFolder`).
    OpenReports,
    /// A video's Uploaded tick is clicked (To post, Episodes).
    SetUploaded {
        id: u64,
        uploaded: bool,
    },
    // The desk (`desk.rs`, Task 8). None of these starts work.
    /// Opens a recipe row, closing the one that was open; `None` closes it.
    OpenRow(Option<crate::model::desk::RecipeRow>),
    /// A drawer's button or key: opens it, or closes it when it is the one open.
    OpenDrawer(crate::model::desk::Drawer),
    CloseDrawer,
    /// A row's "More": its full controls in the right panel.
    More(crate::model::desk::RecipeRow),
    /// "Back to fights": the fight cards in the right panel.
    BackToFights,
    /// Theatre on or off.
    Theatre(bool),
    /// A fight card's star: on, or off when it was on.
    Star(u64),
    /// S: the selected fight's star.
    StarSelected,
    /// The fight cards' tag chips; `None` is "All".
    TagFilter(Option<crate::model::story::StoryTag>),
    /// The "Starred" chip.
    StarredOnly(bool),
    /// Esc: closes the drawer, else leaves Theatre, else closes More.
    Escape,

    /// The Show section's choices for this video (Settings keeps the defaults). Starts no work.
    SetShow(crate::model::draft::ShowChoices),
    /// The Fighters section's find field, as typed.
    SetFind(String),
    /// The Fighters section's corner to change: the roster fills the right panel for it; `None` puts the fight
    /// cards back. The find field is emptied either way.
    ChangeCorner(Option<usize>),
    /// The Requests drawer's search, by fighter or handle (Task 12).
    RequestSearch(String),
    /// The Requests drawer's filter chips (Task 12).
    FilterRequests(requests::RequestFilter),
    /// A request row clicked: it opens in the drawer (an index into `RequestsView::rows`; Task 12).
    SelectRequest(usize),
    /// A video in To post clicked: the post panel shows it (a history row's id; Task 13).
    SelectPost(u64),
    /// The post panel copied a text of row `id`'s video (the screen copies it): marked Copied, and a caption also
    /// shows the video file (Task 13).
    PostCopied {
        id: u64,
        what: post::PostCopy,
    },
    /// The post panel's "Show file": the video file selected in its folder (Task 13).
    ShowPostFile(u64),
    /// Episodes' search, by fighter, seed or handle (Task 15).
    EpisodeSearch(String),
    /// Episodes' filter chips (Task 15).
    FilterEpisodes(crate::model::episodes::EpisodeFilter),
    /// Episodes' game chips: only the videos of one game, or of both (`None`).
    FilterEpisodeGame(Option<Game>),
    /// Episodes' match chips, with the game chip Stage Dive on: only one kind of match, or every kind (`None`).
    FilterEpisodeKind(Option<crate::model::draft::Kind>),
    /// A row of Episodes clicked (Task 15).
    SelectEpisode(crate::model::episodes::EpisodeKey),
    /// A row's Uploaded tick in Episodes: the history's own; a folder with no row is recorded first (Task 15).
    TickEpisode {
        key: crate::model::episodes::EpisodeKey,
        uploaded: bool,
    },
    /// Double-click or Enter: the row's fight file opened on the desk (Task 15).
    ReopenEpisode(crate::model::episodes::EpisodeKey),
    /// "Rematch": a new draft of the row's pair (Task 15).
    RematchEpisode(crate::model::episodes::EpisodeKey),
    /// "Post": To post open on the row's video, only when it is in To post (Task 15).
    PostEpisode(u64),
    /// "Show file": the row's video file selected in its folder (Task 15).
    ShowEpisodeFile(crate::model::episodes::EpisodeKey),
    /// "Delete": asks before deleting the selected row (Task 15).
    AskDeleteEpisode,
    /// "Keep it": the question goes away (Task 15).
    KeepEpisode,
    /// The question's "Delete": its video folder deleted, then (once the engine says it is gone) the history row
    /// (Task 15).
    DeleteEpisode(crate::model::episodes::EpisodeKey),
    /// The Autopilot view's actions (`autopilot.rs`).
    Autopilot(autopilot::AutopilotAction),
    /// The review wall's actions (`review.rs`).
    Wall(review::WallAction),
    /// A Stage Dive's setup sheet (`match_sheet.rs`).
    Match(match_sheet::MatchAction),
}

/// What the state asks for in return.
#[derive(Clone, Debug)]
#[expect(
    clippy::large_enum_variant,
    reason = "a few effects per action, handled at once; `Send(Command)` is the shape the screens and the shell use"
)]
pub enum Effect {
    /// A command for the engine.
    Send(Command),
    /// A command for the preview player.
    Player(PlayerCmd),
    SaveSettings(Settings),
    SaveQueue(Queue),
    SaveHistory(History),
    /// The request list's text, as fetched (`store::requests`).
    SaveRequests(String),
    /// Each requested pair's last health check (`store::health`).
    SaveHealth(crate::model::health::HealthBook),
    /// The user's own stages (`store::stages`).
    SaveStages(crate::model::stages::StageBook),
    /// Keep the autopilot's book in `config/autopilot.toml`.
    SaveAutopilot(crate::model::autopilot::AutopilotBook),
    /// Keep the PC from sleeping (true) or let it sleep again (false) (`platform::keep_awake`).
    KeepAwake(bool),
    /// Something for the review wall's three players.
    Wall(review::WallCmd),
}

/// What feeds the fight (§4): an answer belongs to the current fight only while this stays the same.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FightKey {
    pub fighters: [String; 2],
    /// The game: another one is another match-up of the same pair (described again, like other fighters).
    pub game: Game,
    /// A Bar Fight's balls a side, cover and mix; `None` in the other games, which they do not feed.
    pub bar: Option<BarSettings>,
    /// A Stage Dive's match as its fight file sets it (`DiveDraft::settings`: the kind, the sides, the stage and the
    /// start), without the dials the app sets; `None` in the other games. Its kind and its fighters are another match-up
    /// (described again).
    pub dive: Option<DiveSettings>,
    /// The bars the game is played at (`Draft::game_bars`: a Bar Fight's 31 is its 32).
    pub bars: u32,
    pub handicap: [f64; 2],
    /// The theme (which gives the key and scale, and whose chord loops `chord_loop` indexes), the chord loop and
    /// the music seed, when either fighter's notes are its weapon (§4, ruling M2-R14).
    pub music: Option<(String, usize, u64)>,
}

/// The music settings a take is made with: changing one asks for a new take of the same seed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MusicKey {
    pub theme: String,
    pub bass: Option<usize>,
    pub chord_loop: usize,
    pub music_seed: u64,
    pub arrangement: Option<String>,
    pub melody_style: Option<String>,
    pub band_level: Option<f64>,
    pub backing_hits: Option<bool>,
    pub tuning: Vec<FighterTuning>,
    pub pinned: Option<Vec<String>>,
}

/// What a [`Action::SetTuning`] asks of one fighter's tuning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TuningAsk {
    pub level: f64,
    pub showy: i32,
    pub busy: i32,
    pub hits: f64,
    pub limit: u8,
}

/// The app's state: the view model plus what the screens never show.
#[derive(Debug)]
pub struct AppState {
    pub vm: ViewModel,
    /// The current generation; 0 until the roster arrives.
    generation: Gen,
    /// What fed the current generation; `None` until the roster arrives.
    fed: Option<FightKey>,
    /// The music settings the draft had when last settled.
    music: Option<MusicKey>,
    /// The take whose answers are wanted; any other take's are late.
    wanted: Option<TakeId>,
    /// The take's card is out of date (the request, the intro switches or a rematch changed since it was asked
    /// for): it is asked for again when a step is opened or the player is used, not on every key typed.
    retake: bool,
    /// The last take number given out.
    last_take: TakeId,
    /// The current pair's VS title card, shown while there is no take.
    title_card: Option<Frame>,
    /// The owner stopped a balance run in this generation, or a balance run or measurement failed
    /// (`Event::BalanceFailed`), so no other starts by itself (`kick`).
    balance_stopped: bool,
    /// A balance run or measurement failed in this generation: neither another nor the search starts by itself.
    balance_failed: bool,
    /// The current fighters were described with no problem (`Event::FightInfo`): until then nothing starts by
    /// itself. A change of fighters clears it.
    fighters_known: bool,
    /// The draft's handicap was set by hand: measured, never balanced away.
    by_hand: bool,
    /// What the pair on the desk had in the game the Mode row left and on the pages it left (`kept.rs`): put back when
    /// they come again; a new match-up (a fighter picked, another draft opened) forgets it.
    kept: kept::Kept,
    /// A control that feeds the fight is held (a handicap slider or field, a Bar Fight's Cover or Mix slider): nothing
    /// starts by itself until it is let go.
    held: bool,
    /// The pair's ribbon scale is fixed (`ViewModel.ribbon`); a change of fighters frees it.
    ribbon_fixed: bool,
    /// The arena previews were asked for in the pictures' generation (`pictures.rs`).
    previews_asked: bool,
    /// The seed whose page the Page row's preview was asked for in the pictures' generation (`pictures.rs`).
    page_asked: Option<u64>,
    /// The pictures' generation the match-up on screen began in: a page drawn for an earlier one is of other fighters,
    /// another order or another game, and never shows (`pictures.rs`).
    page_since: Gen,
    /// The generation the current fighters were described for (`DescribeFight`): a description for it or any
    /// later generation is of these fighters.
    described: Gen,
    /// What the queue, folder and library rules remember (`queue_run.rs`).
    run: queue_run::QueueRun,
    /// The playhead's frame when the preview could not draw it, as the player last said (`player_view`).
    failed_frame: Option<u32>,
    /// What updates and removal go through: a sample that is always what `vm.update` was when the state was made,
    /// until `set_upkeep` gives the real one (`seam::upkeep`).
    upkeep: Box<dyn Upkeep>,
    /// Fetching the request list (`requests.rs`).
    requests: requests::Fetching,
    /// Where the request list's times come from.
    clock: requests::Clock,
    /// Effects a poll gave outside `dispatch` and `apply` (`take_later`).
    later: Vec<Effect>,
    /// The health lane (`health.rs`).
    health: health::Lane,
    /// The autopilot's run (`autopilot.rs`).
    autopilot: autopilot::Lane,
    /// The review wall (`review.rs`).
    wall: review::Wall,
    /// Held videos, idle time and keeping the PC awake (`timing.rs`).
    timing: timing::Timing,
    /// How many times a Stage Dive's dice were rolled: each roll's seed (`match_sheet.rs`).
    dice_rolls: u64,
}

impl AppState {
    /// A new app: Match-up, waiting for the roster. Asks for the roster, ffmpeg and the output folder.
    pub fn new(settings: Settings, queue: Queue, notices: Vec<Notice>, cores: usize) -> (AppState, Vec<Effect>) {
        let effects = vec![
            Effect::Send(Command::LoadRoster),
            Effect::Send(Command::CheckTools),
            Effect::Send(Command::CheckFolder {
                root: settings.output_folder.clone(),
                name: String::new(),
            }),
        ];
        let vm = ViewModel {
            view: View::Desk,
            roster: None,
            draft: empty_draft(),
            pair_rules: Vec::new(),
            fight_problem: None,
            pair_music: None,
            balance: BalanceView::default(),
            waiting: false,
            filters: FilterSpec::default(),
            shortlist: idle_shortlist(settings.workers),
            ribbon: RibbonScale::DEFAULT,
            pictures: PictureCache::default(),
            take: TakeView::default(),
            transport: TransportView {
                enabled: false,
                frame: 0,
                playing: false,
                looping: true,
                safe_zone: false,
                sound: SoundState::None,
                highlights: false,
                solo: None,
            },
            caption_tab: Platform::Instagram,
            folder: FolderState::Unknown,
            rematches: 0,
            ffmpeg: None,
            queue,
            selected_job: None,
            history: History::default(),
            library: LibraryView::default(),
            settings,
            cores,
            notices,
            status: String::new(),
            update: SampleUpkeep::not_installed(None).view(),
            app_line: crate::version::line(),
            removal: upkeep::RemovalView::Closed,
            failed_fits: Vec::new(),
            requests: requests::RequestsView::default(),
            health: health::HealthView {
                version: env!("CARGO_PKG_VERSION").to_string(),
                ..Default::default()
            },
            desk: Default::default(),
            stages: Default::default(),

            post: Default::default(),
            episodes: Default::default(),
            autopilot: Default::default(),
            review: Default::default(),
        };
        let mut state = AppState::bare(vm);
        state.after_restart();
        state.folder_checked_as_shown();
        (state, effects)
    }

    /// A state that shows `vm` as it is, for fixtures and screen tests. Its fight is generation 1 (0 without a
    /// roster), so the next change of what feeds it is generation 2; when it has a seed, its take is take 1.
    pub fn showing(vm: ViewModel) -> AppState {
        let mut state = AppState::bare(vm);
        state.fed = state.fight_key();
        if state.fed.is_some() {
            state.generation = 1;
            state.described = 1;
            state.music = Some(state.music_key());
        }
        if state.vm.draft.seed.is_some() {
            state.last_take = 1;
            state.wanted = Some(1);
        }
        // What `vm.folder` says is taken to be about the folder and pair shown.
        state.folder_checked_as_shown();
        state
    }

    fn bare(vm: ViewModel) -> AppState {
        let upkeep = Box::new(SampleUpkeep::showing(vm.update.clone()));
        AppState {
            upkeep,
            vm,
            generation: 0,
            fed: None,
            music: None,
            wanted: None,
            retake: false,
            last_take: 0,
            title_card: None,
            balance_stopped: false,
            balance_failed: false,
            fighters_known: false,
            by_hand: false,
            kept: kept::Kept::default(),
            held: false,
            ribbon_fixed: false,
            previews_asked: false,
            page_asked: None,
            page_since: 0,
            described: 0,
            run: queue_run::QueueRun::default(),
            failed_frame: None,
            requests: requests::Fetching::default(),
            clock: requests::Clock::system(),
            later: Vec::new(),
            health: health::Lane::default(),
            autopilot: autopilot::Lane::default(),
            wall: review::Wall::default(),
            timing: timing::Timing::default(),
            dice_rolls: 0,
        }
    }

    /// The current generation.
    pub fn generation(&self) -> Gen {
        self.generation
    }

    /// Takes one thing the owner did.
    pub fn dispatch(&mut self, action: Action) -> Vec<Effect> {
        let mut fx = Vec::new();
        let generation = self.generation;
        match action {
            Action::Go(view) => self.go(view, &mut fx),
            Action::PickFighter { side, name } => self.pick_fighter(side, &name),
            Action::SwapSides => self.swap_sides(),
            Action::SetTheme(name) => self.set_theme(&name),
            // the arena: the take's video is drawn in it, so a chosen seed's take is made again once a step opens or
            // the player is used, as for the card
            Action::SetVenue(word) => {
                if bf_core::fightfile::VENUES.contains(&word.as_str()) && word != self.vm.draft.venue {
                    // (a mood of another arena's becomes this one's usual one)
                    if let Some(mood) = crate::model::draft::mood_in(&word, &self.vm.draft.venue_mood) {
                        self.vm.draft.venue_mood = mood;
                    }
                    self.vm.draft.venue = word;
                    self.retake |= self.wanted.is_some();
                    self.new_look(&mut fx);
                }
            }
            Action::SetVenueMood(word) => {
                let own = bf_core::fightfile::venue_moods(&self.vm.draft.venue);
                if own.contains(&word.as_str()) && word != self.vm.draft.venue_mood {
                    self.vm.draft.venue_mood = word;
                    self.retake |= self.wanted.is_some();
                    self.new_look(&mut fx);
                }
            }
            Action::SetBars(bars) => self.set_bars(bars),
            Action::SetGame(game) => self.set_game(game, &mut fx),
            Action::SetBarSettings { bar, released } => self.set_bar_settings(bar, released, &mut fx),
            Action::UndoPage => self.undo_page(&mut fx),
            Action::SetHandicap { side, value, released } => self.set_handicap(side, value, released, &mut fx),
            Action::ResetHandicap => self.reset_handicap(&mut fx),
            Action::UseSeriesHandicap => self.use_series_handicap(&mut fx),
            Action::AutoBalance => self.auto_balance(&mut fx),
            Action::StopBalance => self.stop_balance(&mut fx),
            Action::SetFilters(filters) => self.set_filters(filters, &mut fx),
            Action::StopSearch => self.stop_search(&mut fx),
            Action::SearchOn => self.search_on(&mut fx),
            Action::SelectSeed(seed) => self.select_seed(seed, &mut fx),
            Action::UseSeed => self.use_seed(),
            Action::SetChordLoop(i) => self.set_chord_loop(i),
            Action::SetBass(side) => self.set_bass(side),
            Action::SetArrangement(name) => self.set_arrangement(&name),
            Action::SetMelodyStyle(style) => self.set_melody_style(style),
            Action::SetBandLevel(level) => self.set_band_level(level),
            Action::SetTuning {
                side,
                level,
                showy,
                busy,
                hits,
                limit,
            } => self.set_tuning(
                side,
                TuningAsk {
                    level,
                    showy,
                    busy,
                    hits,
                    limit,
                },
            ),
            Action::SetBackingHits(on) => self.set_backing_hits(on),
            Action::RerollMusic => self.reroll_music(),
            Action::SetPinned { side, keep } => self.set_pinned(side, keep),
            // The request changes no fight and no sound, only words on the opening: nothing is searched or
            // balanced again. The preview card shows the requester's bubble, so the card is drawn again.
            Action::SetRequestBy(text) if text != self.vm.draft.request.by => {
                self.vm.draft.request.by = text;
                self.redraw_card(&mut fx);
            }
            Action::SetRequestComment(text) if text != self.vm.draft.request.comment => {
                self.vm.draft.request.comment = text;
                self.redraw_card(&mut fx);
            }
            Action::SetRequestBy(_) | Action::SetRequestComment(_) => {}
            Action::SetRequestPick(side) => {
                let side = side.filter(|side| *side < 2);
                if side != self.vm.draft.request.pick {
                    self.vm.draft.request.pick = side;
                    self.redraw_card(&mut fx);
                }
            }
            Action::SetRequestCount(count) => self.vm.draft.request.count = count.filter(|n| *n > 0),
            Action::SetCaptionTab(platform) => self.vm.caption_tab = platform,
            Action::SetCaption { platform, text } => self.set_caption(platform, text),
            Action::Transport(a) => {
                self.retake_if_stale(&mut fx);
                fx.push(Effect::Player(PlayerCmd::Transport(a)));
            }
            Action::CardsShown(seeds) => self.cards_shown(&seeds, &mut fx),
            Action::PreviewsWanted => self.previews_wanted(&mut fx),
            Action::PageWanted => self.page_wanted(&mut fx),
            // The request list (`requests.rs`).
            Action::RefreshRequests => self.refresh_requests(),
            Action::StartRequest(i) => self.start_request(i, None, &mut fx),
            Action::StartRequestIn(i, game) => self.start_request(i, Some(game), &mut fx),
            Action::NextRequest => self.next_request(&mut fx),
            Action::ToggleHighlights => {
                self.retake_if_stale(&mut fx);
                let moments = if self.vm.transport.highlights {
                    Some(None)
                } else {
                    let story = self.vm.take.story.as_ref();
                    story
                        .map(crate::model::story::highlights)
                        .filter(|m| !m.is_empty())
                        .map(Some)
                };
                if let Some(moments) = moments {
                    fx.push(Effect::Player(PlayerCmd::Transport(TransportAction::Highlights(
                        moments,
                    ))));
                }
            }
            // The output folder, the queue, the library and the settings (`queue_run.rs`).
            a @ Action::ChangeFolder => self.queue_action(a, &mut fx),
            a @ Action::CreateFolder => self.queue_action(a, &mut fx),
            a @ Action::AddToQueue => self.queue_action(a, &mut fx),
            a @ Action::Queue(_) => self.queue_action(a, &mut fx),
            a @ Action::RefreshLibrary => self.queue_action(a, &mut fx),
            a @ Action::SelectVideo(_) => self.queue_action(a, &mut fx),
            a @ Action::Reopen(_) => self.queue_action(a, &mut fx),
            a @ Action::OpenVideoFolder(_) => self.queue_action(a, &mut fx),
            a @ Action::SetWorkers(_) => self.queue_action(a, &mut fx),
            a @ Action::Dismiss(_) => self.queue_action(a, &mut fx),
            a @ (Action::SetEncode(_) | Action::SetFrameRate(_) | Action::SetRematchText(_)) => {
                self.queue_action(a, &mut fx)
            }
            a @ (Action::SetIntroCard(_) | Action::SetNumberSize(_)) => self.queue_action(a, &mut fx),
            a @ Action::SetBarStart(_) => self.queue_action(a, &mut fx),
            a @ Action::SetSearchStop(_) => self.queue_action(a, &mut fx),
            // Updates, the guide and removal (`upkeep.rs`).
            Action::Upkeep(r) => self.upkeep_request(r),
            Action::AskRemove => self.ask_remove(),
            Action::KeepApp => self.keep_app(),
            // The matchup history (`history.rs`).
            a @ Action::SetUploaded { .. } => self.history_action(a, &mut fx),
            Action::OpenReports => {
                if let Some(path) = self.vm.update.reports.clone() {
                    fx.push(Effect::Send(Command::RevealFolder { path }));
                }
            }
            // The desk (`desk.rs`).
            a @ (Action::OpenRow(_)
            | Action::OpenDrawer(_)
            | Action::CloseDrawer
            | Action::More(_)
            | Action::BackToFights
            | Action::Theatre(_)
            | Action::Star(_)
            | Action::StarSelected
            | Action::TagFilter(_)
            | Action::StarredOnly(_)
            | Action::Escape) => self.desk_action(a, &mut fx),

            a @ (Action::SetShow(_) | Action::SetFind(_) | Action::ChangeCorner(_)) => self.recipe_action(a, &mut fx),
            Action::RequestSearch(text) => self.request_search(text),
            Action::FilterRequests(filter) => self.filter_requests(filter),
            Action::SelectRequest(i) => self.select_request(i),
            Action::SelectPost(id) => self.select_post(id),
            Action::PostCopied { id, what } => self.post_copied(id, what, &mut fx),
            Action::ShowPostFile(id) => self.show_post_file(id, &mut fx),
            a @ (Action::EpisodeSearch(_)
            | Action::FilterEpisodes(_)
            | Action::FilterEpisodeGame(_)
            | Action::FilterEpisodeKind(_)
            | Action::SelectEpisode(_)
            | Action::TickEpisode { .. }
            | Action::ReopenEpisode(_)
            | Action::RematchEpisode(_)
            | Action::PostEpisode(_)
            | Action::ShowEpisodeFile(_)
            | Action::AskDeleteEpisode
            | Action::KeepEpisode
            | Action::DeleteEpisode(_)) => self.episodes_action(a, &mut fx),
            Action::Autopilot(a) => self.autopilot_action(a, &mut fx),
            Action::Wall(a) => self.wall_action(a, &mut fx),
            Action::Match(a) => self.match_action(a, &mut fx),
        }
        // the files shown from To post are counted while it stays open (`post.rs`)
        if self.vm.view != View::Desk || self.vm.desk.drawer != Some(crate::model::desk::Drawer::ToPost) {
            self.vm.post.file_shown.clear();
        }
        self.settle(&mut fx);
        self.after_queue_run(Some(generation), &mut fx);
        self.poll_upkeep();
        fx.append(&mut self.later);
        self.vm.status = self.status();
        fx
    }

    /// Takes one event from the engine.
    pub fn apply(&mut self, event: Event) -> Vec<Effect> {
        let mut fx = Vec::new();
        self.on_event(event, &mut fx);
        self.settle(&mut fx);
        self.after_queue_run(None, &mut fx);
        self.poll_upkeep();
        fx.append(&mut self.later);
        self.vm.status = self.status();
        fx
    }

    /// What the preview player says, once per frame (the shell copies it): the transport as it stands and the
    /// playhead's frame when it could not be drawn. Only the player knows these, so they come in here rather than
    /// through an event; the status line follows them like any other change.
    pub fn player_view(&mut self, transport: TransportView, failed_frame: Option<u32>) {
        if self.vm.transport == transport && self.failed_frame == failed_frame {
            return;
        }
        let playing_changed = self.vm.transport.playing != transport.playing;
        self.vm.transport = transport;
        self.failed_frame = failed_frame;
        self.vm.status = self.status();
        // Playback is foreground work: the health lane stops for it and goes on after it (`health.rs`).
        if playing_changed {
            let mut later = std::mem::take(&mut self.later);
            self.health_tick(&mut later);
            self.later = later;
        }
    }

    /// Puts `view` on screen, and nothing more: the review wall, when it is the one left, pauses and goes silent, and
    /// Stage Dive's setup sheet, when the desk is left, closes as Done.
    /// The app's own changes of view come here (a fight that was opened, an update's closing words), the owner's go
    /// through `go`.
    fn show_view(&mut self, view: View, fx: &mut Vec<Effect>) {
        if self.vm.view == View::Review && view != View::Review {
            self.wall_left(fx);
        }
        if view != View::Desk && self.vm.desk.sheet.is_some() {
            // Stage Dive's setup sheet belongs to the desk: leaving it is Done
            self.match_action(match_sheet::MatchAction::Done, fx);
        }
        self.vm.view = view;
    }

    /// Shows the desk, Episodes or Settings. Opening the desk starts no work (the balance and the search start as
    /// soon as both corners are filled, `kick`, US3) but asks again for a take that went stale; Episodes looks for
    /// the videos on disk each time it opens and drops a delete question left from an earlier visit.
    fn go(&mut self, view: View, fx: &mut Vec<Effect>) {
        self.show_view(view, fx);
        match view {
            View::Desk => self.retake_if_stale(fx),
            View::Autopilot => self.autopilot_opened(fx),
            View::Review => self.wall_opened(fx),
            View::Episodes => {
                self.scan_library(fx);
                self.vm.episodes.asking_delete = false;
            }
            View::Settings => {}
        }
    }

    /// The status line, worked out from the state after every action and event and whenever the player's view
    /// changes (ruling M2-R17). The first of these that holds:
    /// 1. a problem: why the pair cannot fight, else why the take cannot be made;
    /// 2. the preview could not draw the playhead's frame: "Frame {n} could not be drawn. Try another seed." (`n`
    ///    counted from 0, as the transport counts frames; widget rule 11);
    /// 3. a video is rendering: "Rendering {title}, about {n} s left", or "Rendering {title}" until its frame count
    ///    gives a time (a render is the longer, costlier wait, so it comes before the search);
    /// 4. a search is running: "Searching on {workers} cores";
    /// 5. a fight file was opened: "Opened {title}", until the draft or the view changes;
    /// 6. the sound device was not found or was lost: "No sound device was found, so the preview is silent."
    ///    (widget rule 14; it stands where the take's own line would);
    /// 7. a take is loaded: "Seed {n} is ready";
    /// 8. a Stage Dive's balance found something wrong with the match: what;
    /// 9. there are balance numbers (a Stage Dive's too): "Balanced on {n} fights in {s} s", in a Bar Fight "Measured {n}
    ///    fights in {s} s" (without the time when it is not a real one, widget rule 9);
    /// 10. "{Left} vs {Right}, not balanced yet", or the names alone for a pair the game has no moves for
    ///     ([`ViewModel::pair_has_no_moves`]).
    ///
    /// Before the roster arrives it is empty.
    pub(crate) fn status(&self) -> String {
        if self.fed.is_none() {
            return String::new();
        }
        let vm = &self.vm;
        // (why a game has no moves for the pair stands in the fights panel, once)
        let no_moves = vm.pair_has_no_moves();
        let problem = vm.fight_problem.as_ref().filter(|_| !no_moves);
        if let Some(problem) = problem.or(vm.take.problem.as_ref()) {
            return problem.clone();
        }
        if let Some(f) = self.failed_frame {
            return format!("Frame {f} could not be drawn. Try another seed.");
        }
        if let Some(rendering) = self.rendering_status() {
            return rendering;
        }
        if vm.shortlist.state == SearchState::Searching {
            return format!(
                "Searching on {}",
                wording::plural(vm.shortlist.workers as u64, "core", "cores")
            );
        }
        if let Some(opened) = self.opened_status() {
            return opened;
        }
        if vm.transport.sound == SoundState::NoDevice {
            return NO_DEVICE.to_string();
        }
        if let Some(story) = &vm.take.story {
            return format!("Seed {} is ready", story.seed);
        }
        if let Some(trouble) = vm.balance.dive.as_ref().and_then(|d| d.trouble.as_ref()) {
            return trouble.clone();
        }
        let numbers = (vm.balance.stats.as_ref().map(|s| (s.fights, s.seconds)))
            .or_else(|| vm.balance.dive.as_ref().map(|d| (d.fights, d.seconds)));
        if let Some((fights, seconds)) = numbers {
            let n = wording::thousands(u64::from(fights));
            // (a Bar Fight starts from even hands, so its numbers are most often only measured)
            let done = match vm.draft.game {
                Game::Boxing | Game::StageDive => "Balanced on",
                Game::BarFight => "Measured",
            };
            return if seconds.is_finite() && seconds.is_sign_positive() {
                format!("{done} {n} fights in {}", wording::seconds(seconds))
            } else {
                format!("{done} {n} fights")
            };
        }
        let [left, right] = vm.names();
        if no_moves {
            return format!("{left} vs {right}");
        }
        format!("{left} vs {right}, not balanced yet")
    }
}

/// The draft before the roster arrives: nothing chosen yet.
fn empty_draft() -> Draft {
    Draft {
        fighters: [String::new(), String::new()],
        game: Game::Boxing,
        bar: BarSettings::DEFAULT,
        dive: Default::default(),
        theme: String::new(),
        bars: 34,
        handicap: [1.0, 1.0],
        seed: None,
        chord_loop: 0,
        bass: None,
        music_seed: 1,
        captions: CaptionTexts {
            instagram: String::new(),
            tiktok: String::new(),
            shorts: String::new(),
        },
        captions_edited: false,
        request: Default::default(),
        arrangement: None,
        melody_style: None,
        band_level: None,
        backing_hits: None,
        tuning: Vec::new(),
        pinned: None,
        venue: crate::model::draft::new_venue(),
        venue_mood: crate::model::draft::new_venue_mood(),
        base: None,
        show: None,
    }
}

/// A shortlist with nothing in it and no search asked for.
pub(crate) fn idle_shortlist(workers: usize) -> Shortlist {
    Shortlist {
        rows: Vec::new(),
        fits_total: 0,
        checked: 0,
        state: SearchState::Idle,
        workers,
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod autopilot_tests;

#[cfg(test)]
mod desk_tests;

// The desk's state tests by part: the frame and timeline, the recipe and cards, the drawers and Episodes, and the
// three views (they share `tests`'s helpers, which are `pub(super)`).
#[cfg(test)]
mod dive_balance_tests;
#[cfg(test)]
mod dive_moves_tests;
#[cfg(test)]
mod dive_request_tests;
#[cfg(test)]
mod drawer_tests;
#[cfg(test)]
mod frame_tests;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod match_sheet_tests;
#[cfg(test)]
mod moves_tests;
#[cfg(test)]
mod recipe_tests;
#[cfg(test)]
mod review_tests;
#[cfg(test)]
mod views_tests;
