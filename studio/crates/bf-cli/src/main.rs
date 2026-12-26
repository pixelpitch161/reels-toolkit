//! `ballfight`: the BALLFIGHT Studio command line, every step without a window.
//!
//! Every command takes a fight file. `--rec <file.bfrec>` uses a recording instead of fighting the seed again,
//! `--workers N` sets the threads of the commands that fight or draw many (search, balance, check, render,
//! bench; the default is all cores but one) and `--json` prints one JSON value on stdout instead of text.
//! Progress goes to stderr.
//!
//! Exit code 0 on success; 1 on bad input, a refused fight, a failed check or a stopped run, with the reason as one
//! line on stderr (`ballfight: ...`). Nothing a person can type makes the program panic; were it to happen, the
//! panic is reported as that one line too. Output files are never replaced: a command refuses a path that exists.

use std::fmt::Display;
use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use bf_barfight::{BarError, Match, Setup as BarSetup};
use bf_content::roster;
use bf_core::fightfile::{FightFile, Game};
use bf_core::recording::Recording;
use bf_core::roster::FighterCfg;
use clap::{CommandFactory, Parser, Subcommand};
use serde_json::Value;
use sha2::{Digest, Sha256};

mod cmd {
    pub mod arenas;
    pub mod balance;
    pub mod bench;
    pub mod check;
    pub mod dive;
    pub mod frame;
    pub mod hash;
    pub mod lab;
    pub mod levels;
    pub mod moves;
    pub mod pairs;
    pub mod render;
    pub mod search;
    pub mod sim;
    pub mod sound;
    pub mod specials;
    pub mod story;
}

/// The most worker threads a command starts.
const MAX_WORKERS: u64 = 256;

#[derive(Parser)]
#[command(
    name = "ballfight",
    version,
    about = "BALLFIGHT Studio without a window: fight, search, balance, draw, sound, check and render a fight file.",
    after_help = "Exit code 0 on success, 1 on bad input or a failed check, with the reason in one line on stderr."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    /// Threads for the commands that fight or draw many (search, balance, check, render, bench); default: all cores but
    /// one.
    #[arg(long, global = true, value_name = "N", value_parser = clap::value_parser!(u64).range(1..=MAX_WORKERS))]
    workers: Option<u64>,
    /// Print one JSON value on stdout instead of text.
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Fight one seed and save its recording (.bfrec).
    Sim(cmd::sim::Args),
    /// Tell the story of one fight and whether it fits the series.
    Story(cmd::story::Args),
    /// Search the seeds for fights that fit and list the best, in either game.
    Search(cmd::search::Args),
    /// Find the damage handicap that makes the pairing even, in either game.
    Balance(cmd::balance::Args),
    /// Draw one frame of the video as a PNG.
    Frame(cmd::frame::Args),
    /// Build the soundtrack and save it as a .wav.
    Sound(cmd::sound::Args),
    /// Measure fighters' levels for the Composed mix (a developer's calibration run).
    Levels(cmd::levels::Args),
    /// Run every check a video must pass before it is rendered.
    Check(cmd::check::Args),
    /// Render the video into a new folder.
    Render(cmd::render::Args),
    /// Print the replay line of each seed: winner, K.O. time, events and the recording's hash.
    Hash(cmd::hash::Args),
    /// Draw contact sheets of a fight's moves, to look at how they read (a dev tool).
    Moves(cmd::moves::Args),
    /// Measure how fast this PC fights, draws and sounds a video (milestone 1's measurements).
    Bench(cmd::bench::Args),
    /// Fight the fighters against each other and print how their fights go (a dev tool of the fight rework).
    Pairs(cmd::pairs::Args),
    /// Listen to every fighter's special moves and list the silent ones (dev).
    Specials(cmd::specials::Args),
    /// Fight a fighter with its rework try-outs switched on and print what happened (dev).
    Lab(cmd::lab::Args),
    /// Fight a fight file and print its events with their video times (dev).
    Events(cmd::lab::EventsArgs),
    /// Check that a fighter's effects read in every arena (dev; every new fighter, attack and effect).
    Arenas(cmd::arenas::Args),
}

/// Why a command did not succeed: one sentence for stderr, exit code 1.
#[derive(Debug)]
pub struct Fail(pub String);

impl Fail {
    pub fn new(why: impl Display) -> Fail {
        Fail(why.to_string())
    }
}

pub type Done = Result<(), Fail>;

/// What every command gets besides its own arguments.
pub struct Ctx {
    /// Worker threads (at least 1).
    pub workers: usize,
    /// `--json`.
    pub json: bool,
    /// Set by Ctrl+C: the long commands stop and clean up.
    pub cancel: &'static AtomicBool,
}

static CANCEL: AtomicBool = AtomicBool::new(false);

/// The message of the last panic (the hook keeps it instead of printing it).
static PANIC: Mutex<Option<String>> = Mutex::new(None);

fn main() -> ExitCode {
    panic::set_hook(Box::new(|info| {
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "no message".to_string());
        let at = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        if let Ok(mut slot) = PANIC.lock() {
            *slot = Some(format!("{what}{at}"));
        }
    }));
    stop_on_ctrl_c();
    match panic::catch_unwind(AssertUnwindSafe(run)) {
        Ok(Ok(())) => ExitCode::SUCCESS,
        Ok(Err(Fail(why))) => {
            note(&format!("ballfight: {}", one_line(&why)));
            ExitCode::FAILURE
        }
        Err(_) => {
            let what = PANIC.lock().ok().and_then(|s| s.clone()).unwrap_or_default();
            note(&format!(
                "ballfight: the program met a fault of its own and stopped ({}); this is a bug, so please report it \
                 with the command you ran.",
                one_line(&what)
            ));
            ExitCode::FAILURE
        }
    }
}

fn run() -> Done {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            use clap::error::ErrorKind;
            if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
                say(e.render().to_string().trim_end());
                return Ok(());
            }
            return Err(Fail(format!("{} (see ballfight --help).", clap_line(&e))));
        }
    };
    let Some(command) = cli.command else {
        let names: Vec<String> = Cli::command()
            .get_subcommands()
            .map(|c| c.get_name().to_string())
            .collect();
        return Err(Fail(format!(
            "give a command ({}); ballfight --help says what each one does.",
            names.join(", ")
        )));
    };
    let workers = match cli.workers {
        Some(n) => usize::try_from(n).unwrap_or(1),
        None => std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1)),
    };
    let ctx = Ctx {
        workers,
        json: cli.json,
        cancel: &CANCEL,
    };
    match command {
        Command::Sim(a) => cmd::sim::run(&a, &ctx),
        Command::Story(a) => cmd::story::run(&a, &ctx),
        Command::Search(a) => cmd::search::run(&a, &ctx),
        Command::Balance(a) => cmd::balance::run(&a, &ctx),
        Command::Frame(a) => cmd::frame::run(&a, &ctx),
        Command::Sound(a) => cmd::sound::run(&a, &ctx),
        Command::Levels(a) => cmd::levels::run(&a, &ctx),
        Command::Check(a) => cmd::check::run(&a, &ctx),
        Command::Render(a) => cmd::render::run(&a, &ctx),
        Command::Hash(a) => cmd::hash::run(&a, &ctx),
        Command::Moves(a) => cmd::moves::run(&a, &ctx),
        Command::Bench(a) => cmd::bench::run(&a, &ctx),
        Command::Pairs(a) => cmd::pairs::run(&a, &ctx),
        Command::Specials(a) => cmd::specials::run(&a, &ctx),
        Command::Lab(a) => cmd::lab::run(&a, &ctx),
        Command::Events(a) => cmd::lab::events(&a, &ctx),
        Command::Arenas(a) => cmd::arenas::run(&a, &ctx),
    }
}

/// A clap error as one line: its text before the usage, without the "error:" mark and the tips.
fn clap_line(e: &clap::Error) -> String {
    let text = e.render().to_string();
    let words: Vec<&str> = text
        .lines()
        .take_while(|l| !l.starts_with("Usage:") && !l.starts_with("For more information"))
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("tip:"))
        .collect();
    let line = words.join(" ");
    let line = line.strip_prefix("error: ").unwrap_or(&line);
    line.trim_end_matches('.').to_string()
}

/// Text as one line.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// On Windows, Ctrl+C (or Ctrl+Break) sets the stop flag the first time, so a render removes its temporary folder
/// and a search shows what it found; a second press ends the program at once.
fn stop_on_ctrl_c() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
        use windows_sys::core::BOOL;

        unsafe extern "system" fn handler(kind: u32) -> BOOL {
            // CTRL_C_EVENT 0, CTRL_BREAK_EVENT 1; the others (closing the window, logging off) end the program
            if kind <= 1 && !CANCEL.swap(true, Ordering::SeqCst) {
                note("ballfight: stopping (press Ctrl+C again to end at once)");
                1
            } else {
                0
            }
        }
        // SAFETY: `handler` is a plain function that only touches an atomic and stderr, as the call requires.
        unsafe {
            SetConsoleCtrlHandler(Some(handler), 1);
        }
    }
}

// ---------------------------------------------------------------- output

/// One line on stdout. A closed pipe ends the program quietly (exit code 0: whoever read the output stopped
/// reading); any other failure to write ends it with exit code 1 and a line on stderr.
pub fn say(text: &str) {
    let mut out = io::stdout().lock();
    let wrote = writeln!(out, "{text}").and_then(|()| out.flush());
    if let Err(e) = wrote {
        if e.kind() == io::ErrorKind::BrokenPipe {
            std::process::exit(0);
        }
        note(&format!("ballfight: the output could not be written ({e})."));
        std::process::exit(1);
    }
}

/// `value` as JSON on stdout: the whole of stdout for a `--json` command.
pub fn say_json(value: &Value) {
    say(&json_text(value));
}

/// `value` as the JSON text `--json` prints.
pub fn json_text(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| "null".to_string())
}

/// One line on stderr (progress and the reason of a failure); a closed stderr is ignored.
pub fn note(text: &str) {
    let mut err = io::stderr().lock();
    let _ = writeln!(err, "{text}");
}

// ---------------------------------------------------------------- inputs

/// The fight file at `path`, read, parsed and checked against what this app has (its game's moves for its fighters, the
/// fighters, the theme, the chords, the parts in the score), with its text. Every command reads its fight file here, or
/// with [`read_fight`] and its game's own check.
pub fn load_fight_text(path: &Path) -> Result<(FightFile, String), Fail> {
    let (ff, text) = read_fight(path)?;
    content_checked(&ff, path)?;
    Ok((ff, text))
}

/// Checks a fight file read with [`read_fight`] as [`load_fight_text`] does.
pub fn content_checked(ff: &FightFile, path: &Path) -> Done {
    bf_content::check_moves(ff)
        .and_then(|()| bf_content::validate(ff))
        .map_err(|e| Fail(format!("{}: {e}.", path.display())))
}

/// The fight file at `path`, read and parsed but not yet checked against what this app has, with its text.
pub fn read_fight(path: &Path) -> Result<(FightFile, String), Fail> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Fail(format!("the fight file {} cannot be read ({e}).", path.display())))?;
    let ff = FightFile::parse(&text).map_err(|e| Fail(format!("{}: {e}.", path.display())))?;
    Ok((ff, text))
}

/// [`load_fight_text`] without the text.
pub fn load_fight(path: &Path) -> Result<FightFile, Fail> {
    load_fight_text(path).map(|(ff, _)| ff)
}

/// The fight file at `path`, read, parsed and checked as its game is, with its text: a boxing fight and a Bar Fight
/// as [`load_fight_text`] checks them (against what this app has, music included), a Stage Dive with
/// [`cmd::dive::checked`] (the fight file's own checks, with this app's fighter names). What the commands that play
/// every game read.
pub fn load_game_text(path: &Path) -> Result<(FightFile, String), Fail> {
    let (ff, text) = read_fight(path)?;
    if ff.game == Game::StageDive {
        cmd::dive::checked(&ff, path)?;
    } else {
        content_checked(&ff, path)?;
    }
    Ok((ff, text))
}

/// [`load_game_text`] without the text.
pub fn load_game(path: &Path) -> Result<FightFile, Fail> {
    load_game_text(path).map(|(ff, _)| ff)
}

/// Refuses the Bar Fight `ff` (read from `path`) for `command`, which works on boxing fights alone, in one line: a
/// Bar Fight is never read as a boxing fight.
pub fn boxing_only(ff: &FightFile, path: &Path, command: &str) -> Done {
    match ff.game {
        Game::Boxing => Ok(()),
        Game::BarFight => Err(Fail(format!(
            "{} is a Bar Fight, and ballfight {command} works on boxing fights only.",
            path.display()
        ))),
        Game::StageDive => Err(Fail(format!(
            "{} is a Stage Dive, and ballfight {command} works on boxing fights only.",
            path.display()
        ))),
    }
}

/// The two fighters' roster entries (the fight file has passed [`load_fight`]).
pub fn fighters(ff: &FightFile) -> Result<[&'static FighterCfg; 2], Fail> {
    let find = |k: usize| {
        let name = ff.fighters.get(k).map(String::as_str).unwrap_or_default();
        roster()
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| Fail(format!("fighters[{k}]: {name:?} is not in the roster.")))
    };
    Ok([find(0)?, find(1)?])
}

/// The seed to fight: `--seed`, else the fight file's.
pub fn seed_of(ff: &FightFile, path: &Path, seed: Option<u64>) -> Result<u64, Fail> {
    seed.or(ff.seed).ok_or_else(|| {
        Fail(format!(
            "the fight file {} has no seed, so give one with --seed N (ballfight search lists seeds that fit).",
            path.display()
        ))
    })
}

/// The fight of `seed` under the fight file.
pub fn fight(ff: &FightFile, path: &Path, seed: u64, record: bool) -> Result<Recording, Fail> {
    let setup = bf_sim::setup_from(ff, roster(), seed).map_err(|e| Fail(format!("{}: {e}.", path.display())))?;
    bf_sim::run(&setup, record).map_err(|e| Fail(format!("{}: seed {seed}: {e}.", path.display())))
}

/// The fight a command works on: the recording `rec` if given (it must be a fight of the fight file's two
/// fighters), else the fight of `seed` (or the fight file's seed).
pub fn the_fight(
    ff: &FightFile,
    path: &Path,
    rec: Option<&Path>,
    seed: Option<u64>,
    record: bool,
) -> Result<Recording, Fail> {
    let Some(file) = rec else {
        return fight(ff, path, seed_of(ff, path, seed)?, record);
    };
    let rec = Recording::read(file).map_err(|e| Fail(format!("{e}.")))?;
    if rec.names != ff.fighters {
        return Err(Fail(format!(
            "the recording {} is a fight of {}, but the fight file {} is {}, so they do not belong together.",
            file.display(),
            rec.names.join(" against "),
            path.display(),
            ff.fighters.join(" against ")
        )));
    }
    Ok(rec)
}

/// Refuses a fight that has no K.O.: it has no show, so no video, sound or checks.
pub fn need_ko(rec: &Recording) -> Done {
    if rec.winner.is_none() || rec.t_ko.is_none() {
        return Err(Fail(format!(
            "seed {} has no K.O. before 58 s, so it has no video; choose another seed (ballfight search lists \
             seeds that fit).",
            rec.seed
        )));
    }
    Ok(())
}

/// The set-up of the Bar Fight `ff` (a fight file whose game is Bar Fight) with `seed`, or why it cannot be played,
/// in a fight file's words (`field: what is wrong`, as `sound` says it).
pub fn bar_setup(ff: &FightFile, path: &Path, seed: u64) -> Result<BarSetup, Fail> {
    BarSetup::from_fight_file(ff, seed).map_err(|e| {
        let field = match e {
            BarError::Boxing => "game",
            BarError::Fighters | BarError::NoKit(_) => "fighters",
            BarError::Tempo => "tempo_bpm",
        };
        Fail(format!("{}: {field}: {e}.", path.display()))
    })
}

/// The Bar Fight match of `seed` under the fight file `ff`, with what only the picture draws where `record` is true.
pub fn bar_match(ff: &FightFile, path: &Path, seed: u64, record: bool) -> Result<Match, Fail> {
    Ok(bf_barfight::run(&bar_setup(ff, path, seed)?, record))
}

/// The refusal of `--rec` for the Bar Fight at `path`: a Bar Fight is fought from its seed, and `--rec` reads a boxing
/// recording.
pub fn bar_rec_refused(path: &Path) -> Fail {
    Fail(format!(
        "{} is a Bar Fight, which is fought from its seed, and --rec reads a boxing recording; give --seed N or \
         leave both out for the fight file's seed.",
        path.display()
    ))
}

/// Refuses a Bar Fight match that has no K.O.: it has no video, so no frame, sound or checks.
pub fn bar_need_ko(m: &Match) -> Done {
    if m.winner.is_none() || m.t_ko.is_none() {
        return Err(Fail(format!(
            "seed {} has no K.O., so it has no video; choose another seed.",
            m.seed
        )));
    }
    Ok(())
}

/// A Bar Fight's K.O. turn as the fight cards and the turn strip name it (from 1): the turn whose shot made the K.O.,
/// its story's K ([`bf_story::TurnMark::ko`], on the story's turns, one a turn from turn 1). Damage left on a ball
/// that goes off at the next turn's aim and makes the K.O. there is the turn's that left it, though the match has
/// the K.O. in the next turn ([`Match::ko_turn`]). None without a K.O.
pub fn ko_turn(st: &bf_story::Story) -> Option<u32> {
    let i = st.turns.iter().position(|t| t.ko)?;
    u32::try_from(i + 1).ok()
}

/// A Bar Fight match as JSON: what `sim --out` writes and `hash` hashes.
pub fn match_json(m: &Match) -> Result<Vec<u8>, Fail> {
    serde_json::to_vec(m).map_err(|e| Fail(format!("the match of seed {} cannot be written as JSON ({e}).", m.seed)))
}

/// The content hash of a Bar Fight match's JSON ([`match_json`]): the first 16 lowercase hex digits of its SHA-256,
/// as a recording's is of its canonical bytes.
pub fn match_hash(json: &[u8]) -> String {
    Sha256::digest(json)
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ---------------------------------------------------------------- files

/// Refuses an output path that already exists, or whose folder does not.
pub fn new_file(path: &Path) -> Done {
    if std::fs::symlink_metadata(path).is_ok() {
        return Err(Fail(format!(
            "{} already exists, and ballfight never replaces a file; choose another name or delete it first.",
            path.display()
        )));
    }
    let dir = folder_of(path);
    if !dir.is_dir() {
        return Err(Fail(format!(
            "the folder {} does not exist, so {} cannot be written there.",
            dir.display(),
            path.display()
        )));
    }
    Ok(())
}

/// The folder a file goes in (`.` for a bare name).
fn folder_of(path: &Path) -> PathBuf {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// A temporary name beside `path`, for writing it whole before it appears.
pub fn temp_beside(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    folder_of(path).join(format!(".{name}.{}.tmp", std::process::id()))
}

/// Writes a new file at `path` whole or not at all, never replacing one: `write` fills a temporary file beside
/// it, which then gets the final name only if that is still free.
pub fn write_new_with(path: &Path, write: impl FnOnce(&Path) -> Result<(), String>) -> Done {
    new_file(path)?;
    let tmp = temp_beside(path);
    let failed = |why: String| Fail(format!("{} could not be written ({why}).", path.display()));
    if let Err(why) = write(&tmp) {
        let _ = std::fs::remove_file(&tmp);
        return Err(failed(why));
    }
    // a hard link never replaces anything; where the drive has none (FAT), check the name, then rename
    let placed = match std::fs::hard_link(&tmp, path) {
        Ok(()) => std::fs::remove_file(&tmp).or(Ok(())),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(e),
        Err(_) if std::fs::symlink_metadata(path).is_ok() => Err(io::Error::from(io::ErrorKind::AlreadyExists)),
        Err(_) => std::fs::rename(&tmp, path),
    };
    match placed {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            if e.kind() == io::ErrorKind::AlreadyExists {
                Err(Fail(format!(
                    "{} appeared while ballfight was working, and ballfight never replaces a file; nothing was \
                     written.",
                    path.display()
                )))
            } else {
                Err(failed(e.to_string()))
            }
        }
    }
}

/// [`write_new_with`] for bytes.
pub fn write_new(path: &Path, bytes: &[u8]) -> Done {
    write_new_with(path, |tmp| write_whole(tmp, bytes))
}

/// Writes `bytes` to a new file at `path` and makes sure they are on the disk.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    f.write_all(bytes)
        .and_then(|()| f.sync_all())
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- shared wording

/// A time in seconds with two decimals.
pub fn secs(t: f64) -> String {
    format!("{t:.2} s")
}

/// A finite number as JSON (`null` otherwise).
pub fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}

/// `--arrangement classic|composed` (sound and render).
pub fn arrangement(text: &str) -> Result<String, String> {
    let t = text.trim();
    if bf_core::fightfile::ARRANGEMENTS.contains(&t) {
        Ok(t.to_string())
    } else {
        Err(format!(
            "{text} is not an arrangement; give classic (the theme's own bed) or composed (the layered bed and \
             composed lines)"
        ))
    }
}

/// The fight file's music with `--arrangement` and `--music-seed` put in (each only when given), checked again.
pub fn music_flags(ff: &mut FightFile, path: &Path, arrangement: Option<&String>, music_seed: Option<u64>) -> Done {
    if arrangement.is_none() && music_seed.is_none() {
        return Ok(());
    }
    if let Some(a) = arrangement {
        ff.music.arrangement = a.clone();
    }
    if let Some(s) = music_seed {
        ff.music.music_seed = s;
    }
    bf_content::validate(ff).map_err(|e| Fail(format!("{}: {e}.", path.display())))
}

/// `--encode best|faster` (render and bench) as the encoder setting.
pub fn encode_speed(text: &str) -> Result<bf_export::EncodeSpeed, String> {
    bf_export::EncodeSpeed::from_name(text.trim()).ok_or_else(|| {
        format!(
            "{text} is not an encoder setting; give best (the series' own setting, the default) or faster (the \
             Faster setting: a quicker encode and a larger file)"
        )
    })
}

/// `--fps`: 30 (the series' own rate) or 60.
pub fn frame_rate(text: &str) -> Result<u32, String> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|fps| bf_export::FRAME_RATES.contains(fps))
        .ok_or_else(|| format!("{text} is not a frame rate a video is made at; give 30 (the default) or 60"))
}

/// Stops with the stop message when Ctrl+C was pressed.
pub fn stopped(ctx: &Ctx, what: &str) -> Done {
    if ctx.cancel.load(Ordering::SeqCst) {
        return Err(Fail(format!("{what} was stopped (Ctrl+C).")));
    }
    Ok(())
}

/// Bar Fight matches for the tests: the sample's, and one of a fighter whose damage goes off later.
#[cfg(test)]
pub(crate) mod bar_matches {
    use std::path::{Path, PathBuf};

    use bf_barfight::Match;

    /// The sample Bar Fight (`studio/fights/bar/trumpet_vs_tuba.toml`): three TRUMPETs against three TUBAs at 118 bpm,
    /// 30 bars, whose K.O. window holds the ones of turns 12 and 13 (48.8 and 52.87 s).
    pub fn sample_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights/bar/trumpet_vs_tuba.toml")
    }

    /// The sample's match of `seed`.
    pub fn sample(seed: u64) -> Match {
        let path = sample_path();
        let ff = crate::load_fight(&path).expect("the sample loads");
        crate::bar_match(&ff, &path, seed, true).expect("the sample is fought")
    }

    /// SUB-CONTRABASS SAX against FLUTE on the sample's page, at 126 bpm (32 bars: the K.O. window holds turn 13's one,
    /// 49.56 s, and turn 14's aim, 51.47 s) and even handicaps: the match of `seed`. SUB-CONTRABASS SAX's attack sticks:
    /// the damage it leaves on a ball goes off at the next turn's aim, and there it ends one match in six inside the window.
    pub fn sticky(seed: u64) -> Match {
        let path = sample_path();
        let mut ff = crate::load_fight(&path).expect("the sample loads");
        ff.fighters = vec!["SUB-CONTRABASS SAX".to_string(), "FLUTE".to_string()];
        ff.tempo_bpm = 126.0;
        ff.handicap = vec![1.0, 1.0];
        crate::bar_match(&ff, &path, seed, true).expect("SUB-CONTRABASS SAX against FLUTE is fought")
    }

    /// The first of the matches `of` makes, seed by seed, that is as `wanted`. (No seeds are pinned: they would change
    /// with every number of the rules.)
    pub fn first(of: fn(u64) -> Match, wanted: impl Fn(&Match) -> bool) -> Match {
        (1..3000)
            .map(of)
            .find(wanted)
            .expect("one of 3000 matches is like that")
    }

    /// Whether the damage left on a ball ended the match `m`, going off at a turn's aim.
    pub fn went_off(m: &Match) -> bool {
        m.turns.last().is_some_and(|t| t.play == bf_barfight::Play::Over)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arguments as `ballfight` would be given them, parsed.
    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("ballfight").chain(args.iter().copied()))
    }

    #[test]
    fn the_command_line_takes_encode() {
        use bf_export::EncodeSpeed;
        let speed = |args: &[&str]| match parse(args).map(|c| c.command) {
            Ok(Some(Command::Render(a))) => a.encode,
            Ok(Some(Command::Bench(a))) => a.encode,
            Ok(_) => panic!("{args:?}: not render or bench"),
            Err(e) => panic!("{args:?}: {}", clap_line(&e)),
        };
        assert_eq!(speed(&["render", "f.toml", "--out", "o"]), EncodeSpeed::Best);
        assert_eq!(
            speed(&["render", "f.toml", "--out", "o", "--encode", "best"]),
            EncodeSpeed::Best
        );
        assert_eq!(
            speed(&["render", "f.toml", "--out", "o", "--encode", "faster"]),
            EncodeSpeed::Faster
        );
        assert_eq!(speed(&["bench", "f.toml"]), EncodeSpeed::Best);
        assert_eq!(
            speed(&["bench", "f.toml", "--out", "o", "--encode", "faster"]),
            EncodeSpeed::Faster
        );
        for bad in ["fast", "Faster", "slow", ""] {
            let e = parse(&["render", "f.toml", "--out", "o", "--encode", bad])
                .err()
                .unwrap_or_else(|| panic!("--encode {bad:?} is refused"));
            let line = clap_line(&e);
            assert!(line.contains("best") && line.contains("faster"), "{line}");
            assert!(!line.contains('\n'), "{line}");
        }
    }
}
