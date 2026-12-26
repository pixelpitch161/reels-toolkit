//! Where the app keeps what must survive a restart (its settings, the render queue, the shortlist cache), and the
//! one background thread that writes it, so the interface never waits on a disk.
//!
//! Every file is written whole to `<name>.tmp` in the same folder and then renamed over the old one, so a crash or a
//! power cut in the middle of a write leaves the previous file as it was. A file the app cannot use is moved aside
//! (`settings.toml` -> `settings.corrupt-1.toml`), never deleted.

pub mod autopilot;
pub mod health;
pub mod history;
pub mod library;
pub mod queue_file;
pub mod requests;
pub mod settings;
pub mod shortlist_cache;
pub mod stages;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::model::Settings;
use crate::model::autopilot::AutopilotBook;
use crate::model::health::HealthBook;
use crate::model::history::History;
use crate::model::queue::Queue;
use crate::model::stages::StageBook;

/// The app's storage folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    /// Settings and the render queue.
    pub config: PathBuf,
    /// What can be rebuilt (the shortlists).
    pub cache: PathBuf,
    /// Fault reports and the record of the last start (see `report`).
    pub logs: PathBuf,
}

impl Paths {
    /// The per-user folders: on Windows `%APPDATA%\BALLFIGHT Studio\config`,
    /// `%LOCALAPPDATA%\BALLFIGHT Studio\cache` and `%LOCALAPPDATA%\BALLFIGHT Studio\data\logs`. Only works out the
    /// paths; nothing is created.
    pub fn system() -> Option<Paths> {
        let dirs = directories::ProjectDirs::from("", "", "BALLFIGHT Studio")?;
        Some(Paths {
            config: dirs.config_dir().to_path_buf(),
            cache: dirs.cache_dir().to_path_buf(),
            logs: dirs.data_local_dir().join("logs"),
        })
    }

    /// `<root>/config`, `<root>/cache` and `<root>/logs`: for tests and `--data-dir`.
    pub fn under(root: &Path) -> Paths {
        Paths {
            config: root.join("config"),
            cache: root.join("cache"),
            logs: root.join("logs"),
        }
    }

    /// `config/settings.toml`.
    pub fn settings(&self) -> PathBuf {
        self.config.join("settings.toml")
    }

    /// `config/queue.json`.
    pub fn queue(&self) -> PathBuf {
        self.config.join("queue.json")
    }

    /// `config/history.toml`.
    pub fn history(&self) -> PathBuf {
        self.config.join("history.toml")
    }

    /// `config/requests.json`: the saved copy of the fight request list.
    pub fn requests(&self) -> PathBuf {
        self.config.join("requests.json")
    }

    /// `config/health.toml`: each requested pair's last health check.
    pub fn health(&self) -> PathBuf {
        self.config.join("health.toml")
    }

    /// `config/autopilot.toml`: the autopilot's house rules, usual run and run.
    pub fn autopilot(&self) -> PathBuf {
        self.config.join("autopilot.toml")
    }

    /// `config/stages.toml`: Stage Dive's stages of the user's own.
    pub fn stages(&self) -> PathBuf {
        self.config.join("stages.toml")
    }

    /// `cache/shortlists`.
    pub fn shortlists(&self) -> PathBuf {
        self.cache.join("shortlists")
    }
}

/// How many times a file that another program holds open (an antivirus scan, an editor) is tried again. The pauses
/// before the tries are 25, 50, 100 and 200 ms, so at most 375 ms of waiting before the write is given up.
const BUSY_RETRIES: u32 = 4;

/// The default wait between tries of a busy file: sleeps, and says whether to try again.
fn pause_before_retry(attempt: u32) -> bool {
    if attempt >= BUSY_RETRIES {
        return false;
    }
    std::thread::sleep(Duration::from_millis(25 << attempt));
    true
}

/// Whether an error means "another program has the file open right now", which a short wait may cure.
fn is_busy(err: &io::Error) -> bool {
    if err.kind() == io::ErrorKind::PermissionDenied {
        return true;
    }
    // ERROR_SHARING_VIOLATION and ERROR_LOCK_VIOLATION.
    cfg!(windows) && matches!(err.raw_os_error(), Some(32 | 33))
}

/// Runs `op`, trying again while it fails because the file is busy and `wait(attempt)` says to go on.
fn retry_busy<T>(mut op: impl FnMut() -> io::Result<T>, wait: &mut dyn FnMut(u32) -> bool) -> io::Result<T> {
    let mut attempt = 0;
    loop {
        match op() {
            Err(err) if is_busy(&err) && wait(attempt) => attempt += 1,
            result => return result,
        }
    }
}

/// Reads a whole file, trying again for a moment if another program has it open.
pub(crate) fn read_patiently(path: &Path) -> io::Result<Vec<u8>> {
    retry_busy(|| fs::read(path), &mut pause_before_retry)
}

/// `<name>.<process>-<n>.tmp` beside `path`: a name of its own for every write, so two copies of the app (or two
/// writes in one) never write into the same temporary file.
fn tmp_path(path: &Path) -> io::Result<PathBuf> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the path has no file name"))?;
    let mut tmp = OsString::from(name);
    tmp.push(format!(
        ".{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    Ok(path.with_file_name(tmp))
}

/// Files that `load_settings` or `load_queue` could not open, so the app is running on its defaults (or an empty
/// queue) while the owner's own file is still there. Before the writer saves over one of these, it moves the old
/// file aside as `settings.unread-N.toml` or `queue.unread-N.json` (ruling M2-R9).
static UNREAD: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

fn unread() -> MutexGuard<'static, BTreeSet<PathBuf>> {
    UNREAD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The record's key for `path`, so one file is one key however it was written: made absolute against the current
/// folder (with `.` and `..` worked out and, on Windows, `/` read as `\`), and on Windows lower-cased, since its
/// file names ignore letter case. Never touches the disk: the file may be locked or missing.
fn unread_key(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if cfg!(windows) {
        PathBuf::from(absolute.to_string_lossy().to_lowercase())
    } else {
        absolute
    }
}

/// Records that the file at `path` exists but could not be read.
pub(crate) fn mark_unread(path: &Path) {
    unread().insert(unread_key(path));
}

/// Records that the file at `path` was read (or is not there), so it may be written over.
pub(crate) fn clear_unread(path: &Path) {
    unread().remove(&unread_key(path));
}

/// Before a file is saved to `path`: if the file there could not be read at start, moves it aside under `tag`
/// (`settings.unread-N.toml`, `queue.unread-N.json`) first. An error means the old file could not be kept, and the
/// save must not happen.
fn keep_unread(path: &Path, tag: &str) -> io::Result<()> {
    if !unread().contains(&unread_key(path)) {
        return Ok(());
    }
    if !path.try_exists()? {
        clear_unread(path);
        return Ok(());
    }
    move_aside(path, tag)?;
    clear_unread(path);
    Ok(())
}

/// How the writer speaks of one kind of file it saves.
struct Kind {
    /// The set-aside tag for a file that could not be read at start.
    unread_tag: &'static str,
    /// "Your settings were not saved to".
    not_saved: &'static str,
    /// "the old settings file".
    old_file: &'static str,
    /// "Change a setting again to try once more."
    try_again: &'static str,
    /// "Your settings could not be saved to".
    could_not: &'static str,
}

const SETTINGS_FILE: Kind = Kind {
    unread_tag: "unread",
    not_saved: "Your settings were not saved to",
    old_file: "the old settings file",
    try_again: "Change a setting again to try once more.",
    could_not: "Your settings could not be saved to",
};

const QUEUE_FILE: Kind = Kind {
    unread_tag: "unread",
    not_saved: "The render queue was not saved to",
    old_file: "the old queue file",
    try_again: "Change the queue again to try once more.",
    could_not: "The render queue could not be saved to",
};

const HISTORY_FILE: Kind = Kind {
    unread_tag: "unread",
    not_saved: "The matchup history was not saved to",
    old_file: "the old history file",
    try_again: "Change the history again to try once more.",
    could_not: "The matchup history could not be saved to",
};

const STAGES_FILE: Kind = Kind {
    unread_tag: "unread",
    not_saved: "Your stages were not saved to",
    old_file: "the old stages file",
    try_again: "Change a stage again to try once more.",
    could_not: "Your stages could not be saved to",
};

/// Saves one file to `path` with `save`, first keeping aside an old file there that could not be read at start.
/// Returns what went wrong, in words, or None when the file was saved.
fn save_keeping_unread(path: &Path, kind: &Kind, save: impl FnOnce() -> io::Result<()>) -> Option<String> {
    if let Err(err) = keep_unread(path, kind.unread_tag) {
        return Some(format!(
            "{} {}, because {} there could not be kept safe first. {} {}",
            kind.not_saved,
            path.display(),
            kind.old_file,
            plain_reason(&err),
            kind.try_again
        ));
    }
    save()
        .err()
        .map(|err| format!("{} {}. {}", kind.could_not, path.display(), plain_reason(&err)))
}

/// Writes `bytes` to `path` so that the file is either the old one or the new one, never half of each: creates the
/// folder if it is missing, writes a temporary file of its own beside it (`<name>.<process>-<n>.tmp`), flushes it to
/// the disk and renames it over `path`. A file that another program holds open is tried again for up to 375 ms. On
/// failure no temporary file is left behind.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic_with(path, bytes, &mut pause_before_retry)
}

/// `write_atomic` with the wait between tries of a busy file given by the caller (tests drive it).
fn write_atomic_with(path: &Path, bytes: &[u8], wait: &mut dyn FnMut(u32) -> bool) -> io::Result<()> {
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let tmp = tmp_path(path)?;
    let result = retry_busy(
        || {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, path)
        },
        wait,
    );
    if result.is_err() && tmp.is_file() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// The most numbers a set-aside name tries before it gives up.
const MAX_ASIDE: u32 = 9_999;

/// `settings.toml` with `tag` "corrupt" and `n` 1 -> `settings.corrupt-1.toml` (a name without an extension gets
/// `name.corrupt-1`).
fn aside_path(path: &Path, tag: &str, n: u32) -> PathBuf {
    let mut name = OsString::from(path.file_stem().unwrap_or_default());
    name.push(format!(".{tag}-{n}"));
    if let Some(ext) = path.extension() {
        name.push(".");
        name.push(ext);
    }
    path.with_file_name(name)
}

/// The first set-aside name not taken, as a name only (for a notice that says where a file would go).
pub(crate) fn next_aside_name(path: &Path, tag: &str) -> String {
    let n = (1..=MAX_ASIDE)
        .find(|&n| !aside_path(path, tag, n).exists())
        .unwrap_or(1);
    aside_path(path, tag, n)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Tests only: a hook called with a set-aside name just before it is claimed.
#[cfg(test)]
type ClaimHook = Option<Box<dyn FnMut(&Path)>>;

#[cfg(test)]
thread_local! {
    /// Tests only: called with each set-aside name just before it is claimed, to play another program taking it.
    static BEFORE_CLAIM: std::cell::RefCell<ClaimHook> = const { std::cell::RefCell::new(None) };
    /// Tests only: while set, every claim of a set-aside name on this thread fails, as on a drive that refuses new
    /// files, so neither `move_aside` nor `keep_copy` can keep a file.
    pub(crate) static CLAIMS_FAIL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Claims the first free set-aside name by creating it empty with `create_new`, which fails if the name exists,
/// even if another program made it a moment ago. Returns the name and the new, empty file.
fn claim_aside(path: &Path, tag: &str) -> io::Result<(PathBuf, fs::File)> {
    #[cfg(test)]
    if CLAIMS_FAIL.with(std::cell::Cell::get) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "a test refused the claim",
        ));
    }
    for n in 1..=MAX_ASIDE {
        let candidate = aside_path(path, tag, n);
        #[cfg(test)]
        BEFORE_CLAIM.with(|hook| {
            if let Some(hook) = hook.borrow_mut().as_mut() {
                hook(&candidate);
            }
        });
        match fs::OpenOptions::new().write(true).create_new(true).open(&candidate) {
            Ok(file) => return Ok((candidate, file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "every set-aside name is taken",
    ))
}

/// Moves a file the app cannot use out of the way without deleting it: `settings.toml` with `tag` "corrupt"
/// becomes `settings.corrupt-1.toml`, or the first free number after it. The name is claimed first, so a file of
/// that name made by anyone else is never written over. Returns the new path.
pub fn move_aside(path: &Path, tag: &str) -> io::Result<PathBuf> {
    let (target, claimed) = claim_aside(path, tag)?;
    drop(claimed);
    // The rename replaces only the empty file claimed above.
    match retry_busy(|| fs::rename(path, &target), &mut pause_before_retry) {
        Ok(()) => Ok(target),
        Err(err) => {
            let _ = fs::remove_file(&target);
            Err(err)
        }
    }
}

/// When `move_aside` fails (another program holds the file), keeps the bytes the app already read under the
/// set-aside name instead, so they are not lost when the file is written over later. Returns the new path.
pub(crate) fn keep_copy(path: &Path, tag: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let (target, mut file) = claim_aside(path, tag)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    match written {
        Ok(()) => Ok(target),
        Err(err) => {
            let _ = fs::remove_file(&target);
            Err(err)
        }
    }
}

/// Why a write failed, in words the owner can act on.
fn plain_reason(err: &io::Error) -> &'static str {
    if is_busy(err) {
        return "The file may be open in another program, or the file or its folder may be read-only.";
    }
    match err.kind() {
        io::ErrorKind::NotFound => "The folder could not be found.",
        io::ErrorKind::StorageFull => "The drive is full.",
        _ => "Check that the folder can be written to and that the drive has free space.",
    }
}

/// What the writer was asked to write and what it has done.
#[derive(Default)]
struct State {
    /// The newest settings not yet taken by the thread.
    settings: Option<Settings>,
    /// The newest queue not yet taken by the thread.
    queue: Option<Queue>,
    /// The newest matchup history not yet taken by the thread.
    history: Option<History>,
    /// The newest request list not yet taken by the thread.
    requests: Option<String>,
    /// The newest request health book not yet taken by the thread.
    health: Option<HealthBook>,
    /// The newest autopilot book not yet taken by the thread.
    autopilot: Option<AutopilotBook>,
    /// The newest stages not yet taken by the thread.
    stages: Option<StageBook>,
    /// How many writes have been asked for.
    asked: u64,
    /// `asked` as it was when the newest finished round of writes began.
    written: u64,
    /// The writer is being dropped: finish what is pending, then stop.
    closing: bool,
    /// The thread has ended (or never started); `flush` must not wait for it.
    stopped: bool,
    /// What could not be written since `problems` was last called, one sentence each.
    problems: Vec<String>,
    /// Tests only: while set, the thread leaves pending values alone.
    #[cfg(test)]
    held: bool,
    /// Tests only: how many files the writer has written.
    #[cfg(test)]
    files_written: u64,
    /// Tests only: the next settings write panics, as a bug in the writer would.
    #[cfg(test)]
    panic_next: bool,
}

struct Shared {
    state: Mutex<State>,
    /// Woken when there is something to write or the writer closes.
    work: Condvar,
    /// Woken when a round of writes finishes or the thread stops.
    done: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Writes the settings and the queue on its own thread. Of each kind only the newest value is written: values asked
/// for while a write is under way replace one another, and the newest of them is written next. Dropping the writer
/// finishes every pending write and then ends the thread.
pub struct Writer {
    shared: Arc<Shared>,
    paths: Paths,
    thread: Option<JoinHandle<()>>,
}

impl Writer {
    /// Starts the writer's thread. If the system refuses a thread, the writer writes on the caller's thread when it
    /// is flushed or dropped instead.
    pub fn start(paths: Paths) -> Writer {
        let shared = Arc::new(Shared {
            state: Mutex::new(State::default()),
            work: Condvar::new(),
            done: Condvar::new(),
        });
        let thread = {
            let shared = Arc::clone(&shared);
            let paths = paths.clone();
            std::thread::Builder::new()
                .name("bf-store-writer".to_string())
                .spawn(move || run(&shared, &paths))
                .ok()
        };
        if thread.is_none() {
            shared.lock().stopped = true;
        }
        Writer { shared, paths, thread }
    }

    /// Asks for the settings to be saved. Returns at once.
    pub fn settings(&self, s: &Settings) {
        let mut state = self.shared.lock();
        state.settings = Some(s.clone());
        state.asked += 1;
        self.shared.work.notify_one();
    }

    /// Asks for the render queue to be saved. Returns at once.
    pub fn queue(&self, q: &Queue) {
        let mut state = self.shared.lock();
        state.queue = Some(q.clone());
        state.asked += 1;
        self.shared.work.notify_one();
    }

    /// Asks for the matchup history to be saved. Returns at once.
    pub fn history(&self, h: &History) {
        let mut state = self.shared.lock();
        state.history = Some(h.clone());
        state.asked += 1;
        self.shared.work.notify_one();
    }

    /// Asks for the fight request list to be saved. Returns at once.
    pub fn requests(&self, json: &str) {
        let mut state = self.shared.lock();
        state.requests = Some(json.to_string());
        state.asked += 1;
        self.shared.work.notify_one();
    }

    /// Asks for the request health book to be saved. Returns at once.
    pub fn health(&self, book: &HealthBook) {
        let mut state = self.shared.lock();
        state.health = Some(book.clone());
        state.asked += 1;
        self.shared.work.notify_one();
    }

    /// Asks for the autopilot's book to be saved. Returns at once.
    pub fn autopilot(&self, book: &AutopilotBook) {
        let mut state = self.shared.lock();
        state.autopilot = Some(book.clone());
        state.asked += 1;
        self.shared.work.notify_one();
    }

    /// Asks for the user's own stages to be saved. Returns at once.
    pub fn stages(&self, book: &StageBook) {
        let mut state = self.shared.lock();
        state.stages = Some(book.clone());
        state.asked += 1;
        self.shared.work.notify_one();
    }

    /// Waits until everything asked for so far is on disk, or has failed and is in `problems`.
    pub fn flush(&self) {
        let mut state = self.shared.lock();
        let target = state.asked;
        while state.written < target && !state.stopped {
            state = self
                .shared
                .done
                .wait(state)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        let stopped = state.stopped;
        drop(state);
        if stopped {
            write_pending(&self.shared, &self.paths);
        }
    }

    /// What could not be written since the last call, one sentence each; empty when all went well.
    pub fn problems(&self) -> Vec<String> {
        std::mem::take(&mut self.shared.lock().problems)
    }

    /// Tests only: while held, the thread leaves pending values alone, so a test can pile several up.
    #[cfg(test)]
    fn hold(&self, held: bool) {
        self.shared.lock().held = held;
        self.shared.work.notify_all();
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        {
            let mut state = self.shared.lock();
            state.closing = true;
            #[cfg(test)]
            {
                state.held = false;
            }
        }
        self.shared.work.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // Only does anything if the thread never started or died: it finishes its own work before it ends.
        write_pending(&self.shared, &self.paths);
    }
}

/// Marks the writer's thread as stopped when it ends, even by a panic, so `flush` never waits for a dead thread.
struct StopGuard<'a>(&'a Shared);

/// Said when the writer's thread ends by a fault rather than by the writer being dropped.
const WRITER_STOPPED: &str = "Saving in the background stopped because of a fault in the app, so your latest settings \
                              or render queue may not have been saved yet. Close the app and start it again: it saves \
                              them as it closes.";

impl Drop for StopGuard<'_> {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        state.stopped = true;
        if std::thread::panicking() {
            state.problems.push(WRITER_STOPPED.to_string());
        }
        drop(state);
        self.0.done.notify_all();
    }
}

/// The writer's thread: waits for work, writes the newest of each kind, and repeats until the writer is dropped.
fn run(shared: &Shared, paths: &Paths) {
    let _guard = StopGuard(shared);
    loop {
        {
            let mut state = shared.lock();
            loop {
                let pending = state.settings.is_some()
                    || state.queue.is_some()
                    || state.history.is_some()
                    || state.requests.is_some()
                    || state.health.is_some()
                    || state.autopilot.is_some()
                    || state.stages.is_some();
                #[cfg(test)]
                let pending = pending && !state.held;
                if pending || state.closing {
                    break;
                }
                state = shared.work.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
            }
            if state.closing
                && state.settings.is_none()
                && state.queue.is_none()
                && state.history.is_none()
                && state.requests.is_none()
                && state.health.is_none()
                && state.autopilot.is_none()
                && state.stages.is_none()
            {
                return;
            }
        }
        write_pending(shared, paths);
    }
}

/// The values a round of writes has taken and not yet finished writing. If the round ends by a fault, each one goes
/// back into its slot (unless a newer value has arrived there), so the next `flush` or the drop still writes it.
struct InFlight<'a> {
    shared: &'a Shared,
    settings: Option<Settings>,
    queue: Option<Queue>,
    history: Option<History>,
    requests: Option<String>,
    health: Option<HealthBook>,
    autopilot: Option<AutopilotBook>,
    stages: Option<StageBook>,
}

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            return;
        }
        let mut state = self.shared.lock();
        if state.settings.is_none() {
            state.settings = self.settings.take();
        }
        if state.queue.is_none() {
            state.queue = self.queue.take();
        }
        if state.history.is_none() {
            state.history = self.history.take();
        }
        if state.requests.is_none() {
            state.requests = self.requests.take();
        }
        if state.health.is_none() {
            state.health = self.health.take();
        }
        if state.autopilot.is_none() {
            state.autopilot = self.autopilot.take();
        }
        if state.stages.is_none() {
            state.stages = self.stages.take();
        }
    }
}

/// Takes what is pending, writes it and records how it went.
fn write_pending(shared: &Shared, paths: &Paths) {
    let mut in_flight = InFlight {
        shared,
        settings: None,
        queue: None,
        history: None,
        requests: None,
        health: None,
        autopilot: None,
        stages: None,
    };
    let mark = {
        let mut state = shared.lock();
        in_flight.settings = state.settings.take();
        in_flight.queue = state.queue.take();
        in_flight.history = state.history.take();
        in_flight.requests = state.requests.take();
        in_flight.health = state.health.take();
        in_flight.autopilot = state.autopilot.take();
        in_flight.stages = state.stages.take();
        state.asked
    };
    let mut problems = Vec::new();
    let mut files = 0u64;
    if let Some(s) = &in_flight.settings {
        let path = paths.settings();
        #[cfg(test)]
        if std::mem::take(&mut shared.lock().panic_next) {
            panic!("a test asked the writer to stop");
        }
        match save_keeping_unread(&path, &SETTINGS_FILE, || settings::save_settings(&path, s)) {
            None => files += 1,
            Some(problem) => problems.push(problem),
        }
        in_flight.settings = None;
    }
    if let Some(q) = &in_flight.queue {
        let path = paths.queue();
        match save_keeping_unread(&path, &QUEUE_FILE, || queue_file::save_queue(&path, q)) {
            None => files += 1,
            Some(problem) => problems.push(problem),
        }
        in_flight.queue = None;
    }
    if let Some(h) = &in_flight.history {
        let path = paths.history();
        match save_keeping_unread(&path, &HISTORY_FILE, || history::save_history(&path, h)) {
            None => files += 1,
            Some(problem) => problems.push(problem),
        }
        in_flight.history = None;
    }
    if let Some(json) = &in_flight.requests {
        let path = paths.requests();
        match requests::save_requests(&path, json) {
            Ok(()) => files += 1,
            Err(e) => problems.push(format!(
                "The request list could not be saved in {}: {}.",
                path.display(),
                crate::seam::upkeep::without_os_errors(&e.to_string())
            )),
        }
        in_flight.requests = None;
    }
    if let Some(book) = &in_flight.health {
        let path = paths.health();
        match health::save_health(&path, book) {
            Ok(()) => files += 1,
            Err(e) => problems.push(format!(
                "The request health could not be saved in {}: {}.",
                path.display(),
                crate::seam::upkeep::without_os_errors(&e.to_string())
            )),
        }
        in_flight.health = None;
    }
    if let Some(book) = &in_flight.autopilot {
        let path = paths.autopilot();
        // a book that could not be read at start is kept aside first, never written over (as `save_keeping_unread`)
        if let Err(err) = keep_unread(&path, "unread") {
            problems.push(format!(
                "The autopilot's run was not saved to {}, because the old autopilot file there could not be kept safe \
                 first. {} Change the autopilot again to try once more.",
                path.display(),
                plain_reason(&err)
            ));
        } else {
            match autopilot::save_autopilot(&path, book) {
                Ok(()) => files += 1,
                Err(e) => problems.push(format!(
                    "The autopilot's run could not be saved in {}: {}.",
                    path.display(),
                    crate::seam::upkeep::without_os_errors(&e.to_string())
                )),
            }
        }
        in_flight.autopilot = None;
    }
    if let Some(book) = &in_flight.stages {
        let path = paths.stages();
        match save_keeping_unread(&path, &STAGES_FILE, || stages::save_stages(&path, book)) {
            None => files += 1,
            Some(problem) => problems.push(problem),
        }
        in_flight.stages = None;
    }
    let mut state = shared.lock();
    for problem in problems {
        if !state.problems.contains(&problem) {
            state.problems.push(problem);
        }
    }
    #[cfg(test)]
    {
        state.files_written += files;
    }
    #[cfg(not(test))]
    let _ = files;
    state.written = state.written.max(mark);
    shared.done.notify_all();
}

/// A fresh folder for one test under the system temp folder, removed when dropped. Its name holds spaces and letters
/// outside ASCII, as the owner's own folders may.
#[cfg(test)]
pub(crate) struct TempRoot(pub PathBuf);

#[cfg(test)]
impl TempRoot {
    pub(crate) fn new(test: &str) -> TempRoot {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("bf-app store Zoë Ångström {test} {}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        TempRoot(root)
    }

    pub(crate) fn paths(&self) -> Paths {
        Paths::under(&self.0)
    }
}

#[cfg(test)]
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
pub(crate) fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::settings::load_settings;
    use super::*;

    fn sample_settings(workers: usize) -> Settings {
        Settings {
            output_folder: PathBuf::from(r"D:\Vidéos du studio\BALLFIGHT"),
            workers,
            encode: crate::model::EncodeChoice::Best,
            search_stop: crate::model::SearchStop::Fits1000,
            frame_rate: crate::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
            bar: Default::default(),
        }
    }

    #[test]
    fn the_folders_sit_under_the_root() {
        let root = Path::new(r"C:\data dir");
        let paths = Paths::under(root);
        assert_eq!(paths.config, root.join("config"));
        assert_eq!(paths.cache, root.join("cache"));
        assert_eq!(paths.settings(), root.join("config").join("settings.toml"));
        assert_eq!(paths.queue(), root.join("config").join("queue.json"));
        assert_eq!(paths.history(), root.join("config").join("history.toml"));
        assert_eq!(paths.shortlists(), root.join("cache").join("shortlists"));
    }

    #[test]
    fn paths_hold_logs() {
        let root = Path::new(r"C:\data dir");
        assert_eq!(Paths::under(root).logs, root.join("logs"));
        // Works the paths out only: nothing is read or created.
        let system = Paths::system().expect("this PC has per-user folders");
        assert!(system.logs.to_string_lossy().contains("BALLFIGHT Studio"), "{system:?}");
        assert_eq!(system.logs.file_name(), Some("logs".as_ref()));
        // `data\logs` sits beside `cache`, in the per-PC folder, never among the settings.
        let data = system.logs.parent().expect("logs has a parent");
        assert_eq!(data.parent(), system.cache.parent(), "{system:?}");
        assert_ne!(system.logs.parent(), system.config.parent());
    }

    #[test]
    fn the_system_folders_are_named_for_the_app() {
        // Works the paths out only: nothing is read or created.
        let paths = Paths::system().expect("this PC has per-user folders");
        assert!(paths.config.to_string_lossy().contains("BALLFIGHT Studio"));
        assert!(paths.cache.to_string_lossy().contains("BALLFIGHT Studio"));
    }

    #[test]
    fn write_atomic_leaves_no_tmp_file() {
        let root = TempRoot::new("write_atomic_leaves_no_tmp_file");
        let path = root.0.join("not yet").join("made é").join("file.json");
        write_atomic(&path, b"first").unwrap();
        write_atomic(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert_eq!(files_in(path.parent().unwrap()), vec!["file.json"]);
    }

    #[test]
    fn every_write_has_its_own_temporary_name() {
        let path = Path::new(r"C:\data dir\config\settings.toml");
        let first = tmp_path(path).unwrap();
        let second = tmp_path(path).unwrap();
        assert_ne!(first, second);
        for tmp in [&first, &second] {
            assert_eq!(tmp.parent(), path.parent());
            let name = tmp.file_name().unwrap().to_string_lossy().into_owned();
            let prefix = format!("settings.toml.{}-", std::process::id());
            assert!(name.starts_with(&prefix) && name.ends_with(".tmp"), "{name}");
        }
    }

    #[test]
    fn write_atomic_replaces_an_existing_file() {
        let root = TempRoot::new("write_atomic_replaces_an_existing_file");
        let path = root.0.join("file.json");
        write_atomic(&path, b"a longer first version").unwrap();
        write_atomic(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert_eq!(files_in(&root.0), vec!["file.json"]);
    }

    #[test]
    fn a_write_that_cannot_happen_leaves_what_was_there() {
        let root = TempRoot::new("a_write_that_cannot_happen_leaves_what_was_there");
        // A folder with something in it where the file should go: the rename fails.
        let path = root.0.join("file.json");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("inside"), b"old").unwrap();
        assert!(write_atomic_with(&path, b"new", &mut |_| false).is_err());
        assert_eq!(fs::read(path.join("inside")).unwrap(), b"old");
        assert_eq!(files_in(&root.0), vec!["file.json"]);
    }

    #[cfg(windows)]
    fn lock_exclusively(path: &Path) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn a_briefly_locked_file_is_written_on_a_later_try() {
        let root = TempRoot::new("a_briefly_locked_file_is_written_on_a_later_try");
        let path = root.0.join("settings.toml");
        fs::write(&path, b"old").unwrap();
        let mut lock = Some(lock_exclusively(&path));
        let mut tries = Vec::new();
        // The scanner lets go after the first failed try.
        let result = write_atomic_with(&path, b"new", &mut |attempt| {
            tries.push(attempt);
            lock = None;
            true
        });
        result.unwrap();
        assert_eq!(tries, vec![0]);
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(files_in(&root.0), vec!["settings.toml"]);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_that_stays_locked_fails_and_keeps_the_old_bytes() {
        let root = TempRoot::new("a_file_that_stays_locked_fails_and_keeps_the_old_bytes");
        let path = root.0.join("settings.toml");
        fs::write(&path, b"old").unwrap();
        let lock = lock_exclusively(&path);
        let mut tries = 0;
        let result = write_atomic_with(&path, b"new", &mut |attempt| {
            tries += 1;
            attempt < BUSY_RETRIES
        });
        assert!(is_busy(&result.unwrap_err()));
        assert_eq!(tries, BUSY_RETRIES + 1);
        drop(lock);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(files_in(&root.0), vec!["settings.toml"]);
    }

    #[test]
    fn move_aside_takes_the_first_free_number() {
        let root = TempRoot::new("move_aside_takes_the_first_free_number");
        let path = root.0.join("settings.toml");
        fs::write(&path, b"one").unwrap();
        assert_eq!(
            move_aside(&path, "corrupt").unwrap(),
            root.0.join("settings.corrupt-1.toml")
        );
        fs::write(&path, b"two").unwrap();
        assert_eq!(
            move_aside(&path, "corrupt").unwrap(),
            root.0.join("settings.corrupt-2.toml")
        );
        fs::write(&path, b"three").unwrap();
        assert_eq!(
            move_aside(&path, "newer").unwrap(),
            root.0.join("settings.newer-1.toml")
        );
        assert_eq!(fs::read(root.0.join("settings.corrupt-1.toml")).unwrap(), b"one");
        assert_eq!(fs::read(root.0.join("settings.corrupt-2.toml")).unwrap(), b"two");
        assert_eq!(fs::read(root.0.join("settings.newer-1.toml")).unwrap(), b"three");
        assert!(!path.exists());
        let bare = root.0.join("queue");
        fs::write(&bare, b"q").unwrap();
        assert_eq!(move_aside(&bare, "corrupt").unwrap(), root.0.join("queue.corrupt-1"));
    }

    #[test]
    fn move_aside_never_writes_over_a_file_already_there() {
        let root = TempRoot::new("move_aside_never_writes_over_a_file_already_there");
        let path = root.0.join("settings.toml");
        fs::write(root.0.join("settings.corrupt-1.toml"), b"kept before").unwrap();
        fs::write(&path, b"now").unwrap();
        assert_eq!(
            move_aside(&path, "corrupt").unwrap(),
            root.0.join("settings.corrupt-2.toml")
        );
        assert_eq!(
            fs::read(root.0.join("settings.corrupt-1.toml")).unwrap(),
            b"kept before"
        );
        assert_eq!(fs::read(root.0.join("settings.corrupt-2.toml")).unwrap(), b"now");
    }

    #[test]
    fn a_name_taken_at_the_last_moment_is_skipped() {
        let root = TempRoot::new("a_name_taken_at_the_last_moment_is_skipped");
        let path = root.0.join("settings.toml");
        fs::write(&path, b"mine").unwrap();
        // Another copy of the app makes settings.corrupt-1.toml just as this one is about to claim it.
        let mut first = true;
        BEFORE_CLAIM.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move |candidate: &Path| {
                if std::mem::take(&mut first) {
                    fs::write(candidate, b"theirs").unwrap();
                }
            }));
        });
        let moved = move_aside(&path, "corrupt");
        BEFORE_CLAIM.with(|hook| *hook.borrow_mut() = None);
        assert_eq!(moved.unwrap(), root.0.join("settings.corrupt-2.toml"));
        assert_eq!(fs::read(root.0.join("settings.corrupt-1.toml")).unwrap(), b"theirs");
        assert_eq!(fs::read(root.0.join("settings.corrupt-2.toml")).unwrap(), b"mine");
        assert!(!path.exists());
    }

    #[cfg(windows)]
    #[test]
    fn a_move_that_fails_gives_back_the_name_it_claimed() {
        let root = TempRoot::new("a_move_that_fails_gives_back_the_name_it_claimed");
        let path = root.0.join("settings.toml");
        fs::write(&path, b"old").unwrap();
        let lock = lock_exclusively(&path);
        assert!(move_aside(&path, "unread").is_err());
        drop(lock);
        assert_eq!(files_in(&root.0), vec!["settings.toml"]);
    }

    #[test]
    fn a_fault_in_the_writer_is_reported_in_words() {
        let root = TempRoot::new("a_fault_in_the_writer_is_reported_in_words");
        let paths = root.paths();
        let writer = Writer::start(paths.clone());
        writer.shared.lock().panic_next = true;
        writer.settings(&sample_settings(2));
        writer.flush();
        assert_eq!(writer.problems(), vec![WRITER_STOPPED.to_string()]);
        // The value the thread held when it failed went back into its slot, and the flush wrote it on this thread.
        assert_eq!(load_settings(&paths.settings(), 8).0, sample_settings(2));
        // Later saves are written on this thread too.
        writer.settings(&sample_settings(3));
        writer.flush();
        assert_eq!(load_settings(&paths.settings(), 8).0, sample_settings(3));
    }

    #[test]
    fn a_value_in_flight_at_a_fault_is_written_at_drop() {
        let root = TempRoot::new("a_value_in_flight_at_a_fault_is_written_at_drop");
        let paths = root.paths();
        let writer = Writer::start(paths.clone());
        writer.shared.lock().panic_next = true;
        writer.settings(&sample_settings(2));
        // No flush: dropping joins the failed thread, then writes what it gave back.
        drop(writer);
        assert_eq!(load_settings(&paths.settings(), 8).0, sample_settings(2));
    }

    #[test]
    fn a_relative_path_and_its_absolute_form_are_one_key() {
        let relative = Path::new("some folder").join(".").join("config").join("settings.toml");
        let absolute = std::env::current_dir()
            .unwrap()
            .join("some folder")
            .join("other")
            .join("..")
            .join("config")
            .join("settings.toml");
        assert_eq!(unread_key(&relative), unread_key(&absolute));
        assert_ne!(unread_key(&relative), unread_key(Path::new("config/settings.toml")));
    }

    #[cfg(windows)]
    #[test]
    fn letter_case_and_slashes_do_not_change_the_key() {
        assert_eq!(
            unread_key(Path::new(r"C:\Users\Zoë\Config\Settings.TOML")),
            unread_key(Path::new("c:/users/ZOË/config/settings.toml"))
        );
    }

    #[test]
    fn the_writer_writes_the_newest() {
        let root = TempRoot::new("the_writer_writes_the_newest");
        let paths = root.paths();
        let writer = Writer::start(paths.clone());
        writer.settings(&sample_settings(1));
        writer.settings(&sample_settings(2));
        writer.settings(&sample_settings(3));
        writer.flush();
        assert_eq!(load_settings(&paths.settings(), 8), (sample_settings(3), None));
        assert!(writer.problems().is_empty());
    }

    #[test]
    fn rapid_saves_become_one_write() {
        let root = TempRoot::new("rapid_saves_become_one_write");
        let paths = root.paths();
        let writer = Writer::start(paths.clone());
        writer.hold(true);
        for workers in 1..=5 {
            writer.settings(&sample_settings(workers));
        }
        writer.hold(false);
        writer.flush();
        assert_eq!(writer.shared.lock().files_written, 1);
        assert_eq!(load_settings(&paths.settings(), 8).0, sample_settings(5));
    }

    #[test]
    fn the_writer_saves_the_queue() {
        let root = TempRoot::new("the_writer_saves_the_queue");
        let paths = root.paths();
        let writer = Writer::start(paths.clone());
        let queue = Queue {
            jobs: Vec::new(),
            paused: true,
            next_id: 4,
        };
        writer.queue(&queue);
        writer.flush();
        assert_eq!(queue_file::load_queue(&paths.queue()), (queue, None));
        assert_eq!(files_in(&paths.config), vec!["queue.json"]);
    }

    #[test]
    fn the_writer_saves_the_history() {
        let root = TempRoot::new("the_writer_saves_the_history");
        let paths = root.paths();
        let writer = Writer::start(paths.clone());
        let mut h = history::starter();
        h.record(["FLUTE".to_string(), "TROMBONE".to_string()], 2210, None, 1_763_208_000);
        writer.history(&h);
        writer.flush();
        assert_eq!(history::load_history(&paths.history()), (h, None));
        assert_eq!(files_in(&paths.config), vec!["history.toml"]);
    }

    #[test]
    fn dropping_the_writer_finishes_its_writes_and_ends_the_thread() {
        let root = TempRoot::new("dropping_the_writer_finishes_its_writes_and_ends_the_thread");
        let paths = root.paths();
        let writer = Writer::start(paths.clone());
        writer.hold(true);
        writer.settings(&sample_settings(6));
        let shared = Arc::clone(&writer.shared);
        drop(writer);
        // The thread held the only other reference; it has let go of it, so it has ended.
        assert_eq!(Arc::strong_count(&shared), 1);
        assert!(shared.lock().stopped);
        assert_eq!(load_settings(&paths.settings(), 8).0, sample_settings(6));
    }

    #[test]
    fn a_write_that_fails_is_reported_in_words() {
        let root = TempRoot::new("a_write_that_fails_is_reported_in_words");
        let paths = root.paths();
        // The config folder is a plain file, so nothing can be written under it.
        fs::write(&paths.config, b"not a folder").unwrap();
        let writer = Writer::start(paths.clone());
        writer.settings(&sample_settings(3));
        writer.flush();
        let problems = writer.problems();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("Your settings could not be saved to"),
            "{}",
            problems[0]
        );
        assert!(
            problems[0].contains(&paths.settings().display().to_string()),
            "{}",
            problems[0]
        );
        assert!(writer.problems().is_empty());
        assert_eq!(fs::read(&paths.config).unwrap(), b"not a folder");
    }

    #[test]
    fn the_same_problem_twice_is_said_once() {
        let root = TempRoot::new("the_same_problem_twice_is_said_once");
        let paths = root.paths();
        fs::write(&paths.config, b"not a folder").unwrap();
        let writer = Writer::start(paths.clone());
        writer.settings(&sample_settings(3));
        writer.flush();
        writer.settings(&sample_settings(4));
        writer.flush();
        assert_eq!(writer.problems().len(), 1);
    }
}
