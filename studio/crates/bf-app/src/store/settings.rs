//! The settings file, `config/settings.toml`: where videos are saved, how many threads the engine may use and how
//! videos are encoded.
//!
//! The `encode` key (`"best"` or `"faster"`, plan M6 Task 13) came without a new format number: an older app reads
//! only `format`, `output_folder` and `workers`, so it ignores the key, and a file without it, or with any other
//! value, reads as Best with no notice.

use std::io;
use std::path::{Path, PathBuf};

use bf_core::fightfile::BarSettings;
use serde::Serialize;

use super::{clear_unread, keep_copy, mark_unread, move_aside, next_aside_name, read_patiently, write_atomic};
use crate::model::{EncodeChoice, FrameRate, Notice, SearchStop, Settings};

/// The settings file's format. A file with a higher number was written by a newer app and is moved aside.
pub const SETTINGS_FORMAT: u32 = 1;

/// The settings as the file holds them.
#[derive(Serialize)]
struct SettingsFile<'a> {
    format: u32,
    output_folder: &'a Path,
    workers: usize,
    encode: &'a str,
    search_stop: &'a str,
    frame_rate: &'a str,
    rematch_text: bool,
    intro_together: bool,
    intro_question: bool,
    intro_records: bool,
    number_size: u32,
    bar_balls: u8,
    bar_cover: f64,
    bar_mix: f64,
}

/// The settings a first run starts with: videos go in `<Videos>/BALLFIGHT` (else `<home>/Videos/BALLFIGHT`), and
/// the engine uses every core but one, and at least one.
pub fn default_settings(cores: usize) -> Settings {
    Settings {
        output_folder: default_output_folder(),
        workers: cores.saturating_sub(1).max(1),
        encode: EncodeChoice::Best,
        search_stop: crate::model::SearchStop::Fits1000,
        frame_rate: FrameRate::Fps30,
        rematch_text: true,
        intro: Default::default(),
        number_size: 100,
        bar: Default::default(),
    }
}

/// `<Videos>/BALLFIGHT`; without a Videos folder `<home>/Videos/BALLFIGHT`; without a home `Videos/BALLFIGHT`
/// beside the app. Only works the path out: the folder is made when the first video is saved.
fn default_output_folder() -> PathBuf {
    let videos = directories::UserDirs::new().and_then(|dirs| {
        dirs.video_dir()
            .map(Path::to_path_buf)
            .or_else(|| Some(dirs.home_dir().join("Videos")))
    });
    videos.unwrap_or_else(|| PathBuf::from("Videos")).join("BALLFIGHT")
}

/// What a settings file turned out to hold.
enum Read {
    Good(Settings),
    /// Written by a newer app.
    Newer,
    /// Not text, not TOML, or missing a value.
    Corrupt,
}

/// Reads the file's text. `cores` bounds `workers`.
fn parse(bytes: &[u8], cores: usize) -> Read {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Read::Corrupt;
    };
    let Ok(table) = text.parse::<toml::Table>() else {
        return Read::Corrupt;
    };
    // The format is looked at first: a newer file may hold its other values differently.
    match table.get("format").and_then(toml::Value::as_integer) {
        Some(format) if format > i64::from(SETTINGS_FORMAT) => return Read::Newer,
        Some(format) if format == i64::from(SETTINGS_FORMAT) => {}
        _ => return Read::Corrupt,
    }
    let (Some(folder), Some(workers)) = (
        table.get("output_folder").and_then(toml::Value::as_str),
        table.get("workers").and_then(toml::Value::as_integer),
    ) else {
        return Read::Corrupt;
    };
    let output_folder = if folder.is_empty() {
        default_output_folder()
    } else {
        PathBuf::from(folder)
    };
    let most = i64::try_from(cores.max(1)).unwrap_or(i64::MAX);
    let workers = usize::try_from(workers.clamp(1, most)).unwrap_or(1);
    // Not a required key: a file without it (from 0.1.0), or with a value this app does not know, is Best.
    // An unknown value is not kept (the next save writes "best"), so a version that adds a value must raise
    // SETTINGS_FORMAT, which moves its file aside here instead of losing the value.
    let encode = table
        .get("encode")
        .and_then(toml::Value::as_str)
        .and_then(EncodeChoice::from_name)
        .unwrap_or_default();
    // Not a required key either (from 1.13): a file without it, or with a value this app does not know, stops at
    // 1,000 fits, by the same rule as `encode`.
    let search_stop = table
        .get("search_stop")
        .and_then(toml::Value::as_str)
        .and_then(SearchStop::from_name)
        .unwrap_or_default();
    // Not a required key either (from 1.16): a file without it, or with a value this app does not know, is 30 fps,
    // by the same rule as `encode`.
    let frame_rate = table
        .get("frame_rate")
        .and_then(toml::Value::as_str)
        .and_then(FrameRate::from_name)
        .unwrap_or_default();
    // Not a required key either (from 1.18): a file without it, or with a value that is not true or false, is on.
    let rematch_text = table.get("rematch_text").and_then(toml::Value::as_bool).unwrap_or(true);
    // Not required keys either (from 1.19): each is on unless the file says false.
    let flag = |key: &str| table.get(key).and_then(toml::Value::as_bool).unwrap_or(true);
    let intro = crate::model::IntroCard {
        together: flag("intro_together"),
        question: flag("intro_question"),
        records: flag("intro_records"),
    };
    // Not a required key either (from 1.23): a file without it, or with a value that is not a whole number, is
    // 100%; any other number is kept inside 50% to 150% on a step of 5.
    let number_size = table
        .get("number_size")
        .and_then(toml::Value::as_integer)
        .map_or(100, |n| {
            crate::model::fit_number_size(u32::try_from(n.max(0)).unwrap_or(u32::MAX))
        });
    // Not required keys either (from 1.33): a file without one, or with a value that is not a number, has the game's own
    // start there; any other number is kept in range.
    let own = BarSettings::DEFAULT;
    let share = |key: &str, own: f64| {
        let value = table.get(key);
        value
            .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|n| n as f64)))
            .unwrap_or(own)
    };
    let balls = table.get("bar_balls").and_then(toml::Value::as_integer);
    let bar = crate::model::fit_bar(BarSettings {
        balls: balls.map_or(own.balls, |n| u8::try_from(n.max(0)).unwrap_or(u8::MAX)),
        cover: share("bar_cover", own.cover),
        mix: share("bar_mix", own.mix),
    });
    Read::Good(Settings {
        output_folder,
        workers,
        encode,
        search_stop,
        frame_rate,
        rematch_text,
        intro,
        number_size,
        bar,
    })
}

/// Reads the settings file. A missing file gives the defaults and no notice. A file that cannot be understood or was
/// written by a newer app gives the defaults and a notice in words, and is moved aside as `settings.corrupt-N.toml`
/// or `settings.newer-N.toml` rather than deleted (or, if another program holds it, copied there). A file that
/// cannot be opened at all, or one that could be neither moved nor copied, gives the defaults and a notice, and is
/// left where it is; the writer moves it aside as
/// `settings.unread-N.toml` before it saves settings over it (or refuses to save). `workers` is kept between 1 and
/// `cores`. The output folder is not looked at: a missing one is reported where videos are saved.
pub fn load_settings(path: &Path, cores: usize) -> (Settings, Option<Notice>) {
    let defaults = default_settings(cores);
    let bytes = match read_patiently(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            clear_unread(path);
            return (defaults, None);
        }
        Err(_) => {
            // Kept where it is; the writer moves it aside before it saves settings over it.
            mark_unread(path);
            let text = format!(
                "Your settings file could not be opened, so the app is using its defaults for now. It may be open in \
                 another program: close that program and start the app again to get your settings back. If you \
                 change a setting first, the old file is kept as {}.",
                next_aside_name(path, "unread")
            );
            return (defaults, Some(Notice { text }));
        }
    };
    clear_unread(path);
    let (tag, lead, kept_as) = match parse(&bytes, cores) {
        Read::Good(settings) => return (settings, None),
        Read::Newer => (
            "newer",
            "Your settings were saved by a newer version of BALLFIGHT Studio, so the app is using its defaults.",
            "The file was kept as",
        ),
        Read::Corrupt => (
            "corrupt",
            "Your settings file could not be read, so the app is using its defaults.",
            "The old file was kept as",
        ),
    };
    let text = match move_aside(path, tag).or_else(|_| keep_copy(path, tag, &bytes)) {
        Ok(kept) => format!(
            "{lead} {kept_as} {}.",
            kept.file_name().unwrap_or_default().to_string_lossy()
        ),
        Err(_) => {
            // Ruling M2-R10: the writer keeps it aside (or refuses to save) before it saves settings over it.
            mark_unread(path);
            format!(
                "{lead} The old file could not be moved aside, so it stays where it is for now. Before any settings \
                 are saved over it, it is kept as {}; if that cannot be done, your settings are not saved and the app \
                 says so.",
                next_aside_name(path, "unread")
            )
        }
    };
    (defaults, Some(Notice { text }))
}

/// Writes the settings file (`format`, `output_folder`, `workers`, `encode`, `search_stop`, `frame_rate`,
/// `rematch_text`, the intro switches, `number_size`, a new Bar Fight's `bar_balls`, `bar_cover` and `bar_mix`)
/// atomically, making its folder if needed.
pub fn save_settings(path: &Path, s: &Settings) -> io::Result<()> {
    let file = SettingsFile {
        format: SETTINGS_FORMAT,
        output_folder: &s.output_folder,
        workers: s.workers,
        encode: s.encode.name(),
        search_stop: s.search_stop.name(),
        frame_rate: s.frame_rate.name(),
        rematch_text: s.rematch_text,
        intro_together: s.intro.together,
        intro_question: s.intro.question,
        intro_records: s.intro.records,
        number_size: s.number_size,
        bar_balls: s.bar.balls,
        bar_cover: s.bar.cover,
        bar_mix: s.bar.mix,
    };
    let text = toml::to_string(&file).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    write_atomic(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::store::{TempRoot, Writer, files_in};

    fn mine() -> Settings {
        Settings {
            output_folder: PathBuf::from(r"C:\Users\Zoë Ångström\Videos\My BALLFIGHT 動画"),
            workers: 5,
            encode: EncodeChoice::Best,
            search_stop: crate::model::SearchStop::Fits1000,
            frame_rate: crate::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
            bar: Default::default(),
        }
    }

    fn notice(text: &str) -> Option<Notice> {
        Some(Notice { text: text.to_string() })
    }

    /// `notice`, for tests with a local of that name.
    #[cfg(windows)]
    fn notice_of(text: &str) -> Option<Notice> {
        notice(text)
    }

    #[test]
    fn defaults_leave_one_core_free() {
        assert_eq!(default_settings(8).workers, 7);
        assert_eq!(default_settings(1).workers, 1);
        assert_eq!(default_settings(0).workers, 1);
        assert!(default_settings(8).output_folder.ends_with("BALLFIGHT"));
    }

    #[test]
    fn settings_round_trip() {
        let root = TempRoot::new("settings_round_trip");
        let path = root.paths().settings();
        save_settings(&path, &mine()).unwrap();
        assert_eq!(load_settings(&path, 8), (mine(), None));
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("format = 1"), "{text}");
        assert_eq!(files_in(&root.paths().config), vec!["settings.toml"]);
    }

    #[test]
    fn the_damage_number_size_is_kept_and_is_100_when_the_file_has_none() {
        let root = TempRoot::new("the_damage_number_size_is_kept");
        let path = root.paths().settings();
        let mut s = mine();
        s.number_size = 65;
        save_settings(&path, &s).unwrap();
        assert_eq!(load_settings(&path, 8), (s.clone(), None));
        let text = fs::read_to_string(&path).unwrap();
        let without: String = text
            .lines()
            .filter(|line| !line.starts_with("number_size"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(without, text);
        for (written, read) in [
            ("", 100),
            ("number_size = 3\n", 50),
            ("number_size = 133\n", 135),
            ("number_size = \"big\"\n", 100),
        ] {
            fs::write(&path, format!("{without}{written}")).unwrap();
            s.number_size = read;
            assert_eq!(load_settings(&path, 8), (s.clone(), None), "{written}");
        }
    }

    /// What a new Bar Fight starts with, key by key: a file from before it, or with a value that is no number, has the
    /// game's own start there, and a number out of range is kept inside it.
    #[test]
    fn a_new_bar_fights_start_is_kept_and_is_the_games_own_when_the_file_has_none() {
        let root = TempRoot::new("a_new_bar_fights_start_is_kept");
        let path = root.paths().settings();
        let mut s = mine();
        s.bar = BarSettings {
            balls: 2,
            cover: 0.15,
            mix: 1.0,
        };
        save_settings(&path, &s).unwrap();
        assert_eq!(load_settings(&path, 8), (s.clone(), None));
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("bar_cover = 0.15"), "{text}");
        let without: String = text
            .lines()
            .filter(|line| !line.starts_with("bar_"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(without, text);
        let own = BarSettings::DEFAULT;
        for (written, read) in [
            ("", own),
            ("bar_balls = 1\n", BarSettings { balls: 1, ..own }),
            (
                "bar_balls = 9\nbar_cover = 7\n",
                BarSettings {
                    balls: 4,
                    cover: 1.0,
                    ..own
                },
            ),
            (
                "bar_balls = -2\nbar_mix = 0.31\n",
                BarSettings {
                    balls: 1,
                    mix: 0.3,
                    ..own
                },
            ),
            ("bar_balls = \"many\"\nbar_cover = nan\nbar_mix = \"all\"\n", own),
        ] {
            fs::write(&path, format!("{without}{written}")).unwrap();
            s.bar = read;
            assert_eq!(load_settings(&path, 8), (s.clone(), None), "{written}");
        }
    }

    #[test]
    fn the_intro_switches_are_kept_and_are_on_when_the_file_has_none() {
        let root = TempRoot::new("the_intro_switches_are_kept");
        let path = root.paths().settings();
        let mut s = mine();
        s.intro = crate::model::IntroCard {
            together: false,
            question: true,
            records: false,
        };
        save_settings(&path, &s).unwrap();
        assert_eq!(load_settings(&path, 8), (s.clone(), None));
        // a file written before the switches has none of the keys: all on
        let text = fs::read_to_string(&path).unwrap();
        let older: String = text
            .lines()
            .filter(|line| !line.starts_with("intro_"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(older, text);
        fs::write(&path, older).unwrap();
        s.intro = crate::model::IntroCard::default();
        assert_eq!(load_settings(&path, 8), (s, None));
    }

    #[test]
    fn a_missing_file_gives_defaults_and_no_notice() {
        let root = TempRoot::new("a_missing_file_gives_defaults_and_no_notice");
        let path = root.paths().settings();
        assert_eq!(load_settings(&path, 8), (default_settings(8), None));
        assert!(!root.paths().config.exists());
    }

    #[test]
    fn a_missing_output_folder_is_kept_and_not_made() {
        let root = TempRoot::new("a_missing_output_folder_is_kept_and_not_made");
        let path = root.paths().settings();
        let gone = Settings {
            output_folder: root.0.join("unplugged drive").join("BALLFIGHT"),
            workers: 3,
            encode: EncodeChoice::Best,
            search_stop: crate::model::SearchStop::Fits1000,
            frame_rate: crate::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
            bar: Default::default(),
        };
        save_settings(&path, &gone).unwrap();
        assert_eq!(load_settings(&path, 8), (gone.clone(), None));
        assert!(!gone.output_folder.exists());
    }

    #[test]
    fn a_corrupt_file_is_moved_aside() {
        let root = TempRoot::new("a_corrupt_file_is_moved_aside");
        let config = root.paths().config;
        let path = root.paths().settings();
        fs::create_dir_all(&config).unwrap();
        fs::write(&path, "output_folder = [[[").unwrap();
        assert_eq!(
            load_settings(&path, 8),
            (
                default_settings(8),
                notice(
                    "Your settings file could not be read, so the app is using its defaults. The old file was kept \
                     as settings.corrupt-1.toml."
                )
            )
        );
        assert_eq!(
            fs::read(config.join("settings.corrupt-1.toml")).unwrap(),
            b"output_folder = [[["
        );
        assert!(!path.exists());
        fs::write(&path, "workers = ").unwrap();
        let (settings, second) = load_settings(&path, 8);
        assert_eq!(settings, default_settings(8));
        assert!(
            second
                .unwrap()
                .text
                .ends_with("The old file was kept as settings.corrupt-2.toml.")
        );
        assert_eq!(fs::read(config.join("settings.corrupt-2.toml")).unwrap(), b"workers = ");
        assert_eq!(
            files_in(&config),
            vec!["settings.corrupt-1.toml", "settings.corrupt-2.toml"]
        );
    }

    #[test]
    fn a_half_written_file_is_corrupt() {
        let root = TempRoot::new("a_half_written_file_is_corrupt");
        let config = root.paths().config;
        let path = root.paths().settings();
        save_settings(&path, &mine()).unwrap();
        let good = fs::read(&path).unwrap();
        fs::write(&path, &good[..10]).unwrap();
        let (settings, notice) = load_settings(&path, 8);
        assert_eq!(settings, default_settings(8));
        assert!(notice.unwrap().text.starts_with("Your settings file could not be read"));
        assert_eq!(fs::read(config.join("settings.corrupt-1.toml")).unwrap(), &good[..10]);
        assert!(!path.exists());
    }

    #[test]
    fn a_file_that_is_not_text_is_corrupt() {
        let root = TempRoot::new("a_file_that_is_not_text_is_corrupt");
        let path = root.paths().settings();
        fs::create_dir_all(root.paths().config).unwrap();
        fs::write(&path, [0xff, 0xfe, 0x00, 0x66]).unwrap();
        let (settings, notice) = load_settings(&path, 8);
        assert_eq!(settings, default_settings(8));
        assert!(notice.unwrap().text.starts_with("Your settings file could not be read"));
    }

    #[test]
    fn a_newer_file_is_moved_aside() {
        let root = TempRoot::new("a_newer_file_is_moved_aside");
        let config = root.paths().config;
        let path = root.paths().settings();
        fs::create_dir_all(&config).unwrap();
        let newer = "format = 2\noutput_folder = 'E:\\\\Clips'\nworkers = 3\nlanguage = 'fr'\n";
        fs::write(&path, newer).unwrap();
        assert_eq!(
            load_settings(&path, 8),
            (
                default_settings(8),
                notice(
                    "Your settings were saved by a newer version of BALLFIGHT Studio, so the app is using its \
                     defaults. The file was kept as settings.newer-1.toml."
                )
            )
        );
        assert_eq!(fs::read_to_string(config.join("settings.newer-1.toml")).unwrap(), newer);
        assert!(!path.exists());
    }

    /// Loads `path` while no set-aside name can be claimed, so the bad file can be neither moved nor copied.
    fn load_while_nothing_can_be_kept(path: &Path) -> (Settings, Option<Notice>) {
        crate::store::CLAIMS_FAIL.with(|fail| fail.set(true));
        let loaded = load_settings(path, 8);
        crate::store::CLAIMS_FAIL.with(|fail| fail.set(false));
        loaded
    }

    // M2-R10
    #[test]
    fn a_corrupt_file_that_cannot_be_kept_says_what_happens_next() {
        let root = TempRoot::new("a_corrupt_file_that_cannot_be_kept_says_what_happens_next");
        let config = root.paths().config;
        let path = root.paths().settings();
        fs::create_dir_all(&config).unwrap();
        fs::write(&path, "workers = [").unwrap();
        assert_eq!(
            load_while_nothing_can_be_kept(&path),
            (
                default_settings(8),
                notice(
                    "Your settings file could not be read, so the app is using its defaults. The old file could not \
                     be moved aside, so it stays where it is for now. Before any settings are saved over it, it is \
                     kept as settings.unread-1.toml; if that cannot be done, your settings are not saved and the app \
                     says so."
                )
            )
        );
        assert_eq!(fs::read(&path).unwrap(), b"workers = [");
        assert_eq!(files_in(&config), vec!["settings.toml"]);
        // Once the obstacle is gone, the first save keeps the old bytes aside before it writes.
        let writer = Writer::start(root.paths());
        writer.settings(&mine());
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(fs::read(config.join("settings.unread-1.toml")).unwrap(), b"workers = [");
        assert_eq!(load_settings(&path, 8), (mine(), None));
    }

    // M2-R10
    #[test]
    fn a_newer_file_that_cannot_be_kept_says_what_happens_next() {
        let root = TempRoot::new("a_newer_file_that_cannot_be_kept_says_what_happens_next");
        let path = root.paths().settings();
        fs::create_dir_all(root.paths().config).unwrap();
        fs::write(&path, "format = 2\n").unwrap();
        let (settings, said) = load_while_nothing_can_be_kept(&path);
        assert_eq!(settings, default_settings(8));
        assert_eq!(
            said.unwrap().text,
            "Your settings were saved by a newer version of BALLFIGHT Studio, so the app is using its defaults. The \
             old file could not be moved aside, so it stays where it is for now. Before any settings are saved over \
             it, it is kept as settings.unread-1.toml; if that cannot be done, your settings are not saved and the \
             app says so."
        );
        let writer = Writer::start(root.paths());
        writer.settings(&mine());
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(
            fs::read(root.paths().config.join("settings.unread-1.toml")).unwrap(),
            b"format = 2\n"
        );
    }

    // M2-R10 (a) then (b)
    #[cfg(windows)]
    #[test]
    fn a_corrupt_file_that_cannot_be_kept_is_protected_from_the_next_save() {
        let root = TempRoot::new("a_corrupt_file_that_cannot_be_kept_is_protected_from_the_next_save");
        let paths = root.paths();
        let path = paths.settings();
        fs::create_dir_all(&paths.config).unwrap();
        fs::write(&path, "workers = [[").unwrap();
        assert!(load_while_nothing_can_be_kept(&path).1.is_some());
        // (a) Another program now holds the file, so it still cannot be kept: the save is refused.
        let writer = Writer::start(paths.clone());
        let held = open_shared(&path, 0);
        writer.settings(&default_settings(8));
        writer.flush();
        let problems = writer.problems();
        drop(held);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with(&format!("Your settings were not saved to {}", path.display())),
            "{}",
            problems[0]
        );
        assert_eq!(fs::read(&path).unwrap(), b"workers = [[");
        assert_eq!(files_in(&paths.config), vec!["settings.toml"]);
        // (b) The program lets go: the next save keeps the old bytes aside and writes the new file.
        writer.settings(&mine());
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(
            fs::read(paths.config.join("settings.unread-1.toml")).unwrap(),
            b"workers = [["
        );
        assert_eq!(load_settings(&path, 8), (mine(), None));
    }

    #[cfg(windows)]
    fn open_shared(path: &Path, share: u32) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new().read(true).share_mode(share).open(path).unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn a_corrupt_file_held_open_is_kept_as_a_copy() {
        const FILE_SHARE_READ: u32 = 1;
        let root = TempRoot::new("a_corrupt_file_held_open_is_kept_as_a_copy");
        let config = root.paths().config;
        let path = root.paths().settings();
        fs::create_dir_all(&config).unwrap();
        fs::write(&path, "workers = [").unwrap();
        // Another program reads the file and refuses to let it be moved.
        let held = open_shared(&path, FILE_SHARE_READ);
        let (settings, notice) = load_settings(&path, 8);
        drop(held);
        assert_eq!(settings, default_settings(8));
        assert!(
            notice
                .unwrap()
                .text
                .ends_with("The old file was kept as settings.corrupt-1.toml.")
        );
        assert_eq!(
            fs::read(config.join("settings.corrupt-1.toml")).unwrap(),
            b"workers = ["
        );
        assert_eq!(fs::read(&path).unwrap(), b"workers = [");
    }

    #[cfg(windows)]
    #[test]
    fn a_file_that_cannot_be_opened_is_left_alone() {
        let root = TempRoot::new("a_file_that_cannot_be_opened_is_left_alone");
        let config = root.paths().config;
        let path = root.paths().settings();
        save_settings(&path, &mine()).unwrap();
        let before = fs::read(&path).unwrap();
        let held = open_shared(&path, 0);
        let (settings, notice) = load_settings(&path, 8);
        drop(held);
        assert_eq!(settings, default_settings(8));
        assert_eq!(
            notice,
            notice_of(
                "Your settings file could not be opened, so the app is using its defaults for now. It may be open in \
                 another program: close that program and start the app again to get your settings back. If you \
                 change a setting first, the old file is kept as settings.unread-1.toml."
            )
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(files_in(&config), vec!["settings.toml"]);
    }

    /// Loads `path` while another program holds it with no sharing, so it cannot be opened; returns the old bytes.
    #[cfg(windows)]
    fn load_while_locked(path: &Path) -> Vec<u8> {
        let before = fs::read(path).unwrap();
        let held = open_shared(path, 0);
        let (settings, notice) = load_settings(path, 8);
        drop(held);
        assert_eq!(settings, default_settings(8));
        assert!(
            notice
                .unwrap()
                .text
                .starts_with("Your settings file could not be opened")
        );
        before
    }

    // M2-R9 (a)
    #[cfg(windows)]
    #[test]
    fn an_unread_file_is_kept_before_the_first_save() {
        let root = TempRoot::new("an_unread_file_is_kept_before_the_first_save");
        let paths = root.paths();
        let path = paths.settings();
        save_settings(&path, &mine()).unwrap();
        let before = load_while_locked(&path);
        let writer = Writer::start(paths.clone());
        let changed = Settings {
            workers: 2,
            ..default_settings(8)
        };
        writer.settings(&changed);
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(fs::read(paths.config.join("settings.unread-1.toml")).unwrap(), before);
        assert_eq!(load_settings(&path, 8), (changed.clone(), None));
        // Kept once: the next save simply writes.
        writer.settings(&changed);
        writer.flush();
        assert_eq!(files_in(&paths.config), vec!["settings.toml", "settings.unread-1.toml"]);
    }

    // M2-R9 (b)
    #[cfg(windows)]
    #[test]
    fn a_save_is_refused_while_the_unread_file_cannot_be_kept() {
        let root = TempRoot::new("a_save_is_refused_while_the_unread_file_cannot_be_kept");
        let paths = root.paths();
        let path = paths.settings();
        save_settings(&path, &mine()).unwrap();
        let before = fs::read(&path).unwrap();
        let held = open_shared(&path, 0);
        assert!(load_settings(&path, 8).1.is_some());
        let writer = Writer::start(paths.clone());
        writer.settings(&default_settings(8));
        writer.flush();
        let problems = writer.problems();
        drop(held);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with(&format!("Your settings were not saved to {}", path.display())),
            "{}",
            problems[0]
        );
        assert!(problems[0].contains("could not be kept safe"), "{}", problems[0]);
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(files_in(&paths.config), vec!["settings.toml"]);
        // Once the other program lets go, the next save keeps the old file aside and goes ahead.
        let changed = Settings {
            workers: 4,
            ..default_settings(8)
        };
        writer.settings(&changed);
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(fs::read(paths.config.join("settings.unread-1.toml")).unwrap(), before);
        assert_eq!(load_settings(&path, 8), (changed, None));
    }

    /// The same file written differently: through `..`, with `/` between names and in capitals.
    #[cfg(windows)]
    fn another_spelling(path: &Path) -> PathBuf {
        let dir = path.parent().unwrap();
        let roundabout = dir.join("..").join(dir.file_name().unwrap()).join("SETTINGS.TOML");
        PathBuf::from(roundabout.to_string_lossy().to_uppercase().replace('\\', "/"))
    }

    #[cfg(windows)]
    #[test]
    fn an_unread_file_is_kept_however_its_path_was_written() {
        let root = TempRoot::new("an_unread_file_is_kept_however_its_path_was_written");
        let paths = root.paths();
        let path = paths.settings();
        save_settings(&path, &mine()).unwrap();
        // Read through another spelling of the path; the writer saves through `paths.settings()`.
        let other = another_spelling(&path);
        assert_ne!(other, path);
        let before = load_while_locked(&other);
        let writer = Writer::start(paths.clone());
        writer.settings(&default_settings(8));
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(fs::read(paths.config.join("settings.unread-1.toml")).unwrap(), before);
    }

    // M2-R9 (c)
    #[test]
    fn a_file_that_loaded_is_never_moved_by_a_save() {
        let root = TempRoot::new("a_file_that_loaded_is_never_moved_by_a_save");
        let paths = root.paths();
        let path = paths.settings();
        save_settings(&path, &mine()).unwrap();
        assert_eq!(load_settings(&path, 8), (mine(), None));
        let writer = Writer::start(paths.clone());
        writer.settings(&default_settings(8));
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(files_in(&paths.config), vec!["settings.toml"]);
    }

    // M2-R9 (d)
    #[cfg(windows)]
    #[test]
    fn unread_files_are_kept_per_path() {
        let a = TempRoot::new("unread_files_are_kept_per_path a");
        let b = TempRoot::new("unread_files_are_kept_per_path b");
        save_settings(&a.paths().settings(), &mine()).unwrap();
        save_settings(&b.paths().settings(), &mine()).unwrap();
        load_while_locked(&a.paths().settings());
        assert_eq!(load_settings(&b.paths().settings(), 8), (mine(), None));
        let writer_b = Writer::start(b.paths());
        writer_b.settings(&default_settings(8));
        writer_b.flush();
        assert_eq!(files_in(&b.paths().config), vec!["settings.toml"]);
        let writer_a = Writer::start(a.paths());
        writer_a.settings(&default_settings(8));
        writer_a.flush();
        assert!(writer_a.problems().is_empty());
        assert_eq!(
            files_in(&a.paths().config),
            vec!["settings.toml", "settings.unread-1.toml"]
        );
    }

    #[test]
    fn workers_stay_between_1_and_the_cores() {
        let root = TempRoot::new("workers_stay_between_1_and_the_cores");
        let path = root.paths().settings();
        fs::create_dir_all(root.paths().config).unwrap();
        for (written, loaded) in [("0", 1), ("999", 8), ("-4", 1), ("8", 8), ("2", 2)] {
            fs::write(
                &path,
                format!("format = 1\noutput_folder = 'E:\\Clips'\nworkers = {written}\n"),
            )
            .unwrap();
            assert_eq!(
                load_settings(&path, 8),
                (
                    Settings {
                        output_folder: PathBuf::from(r"E:\Clips"),
                        workers: loaded,
                        encode: EncodeChoice::Best,
                        search_stop: crate::model::SearchStop::Fits1000,
                        frame_rate: crate::model::FrameRate::Fps30,
                        rematch_text: true,
                        intro: Default::default(),
                        number_size: 100,
                        bar: Default::default(),
                    },
                    None
                ),
                "workers = {written}"
            );
        }
    }

    #[test]
    fn unknown_keys_are_ignored() {
        let root = TempRoot::new("unknown_keys_are_ignored");
        let path = root.paths().settings();
        fs::create_dir_all(root.paths().config).unwrap();
        fs::write(
            &path,
            "format = 1\ntheme = 'dark'\noutput_folder = 'E:\\Clips'\nworkers = 4\n[window]\nwidth = 1440\n",
        )
        .unwrap();
        assert_eq!(
            load_settings(&path, 8),
            (
                Settings {
                    output_folder: PathBuf::from(r"E:\Clips"),
                    workers: 4,
                    encode: EncodeChoice::Best,
                    search_stop: crate::model::SearchStop::Fits1000,
                    frame_rate: crate::model::FrameRate::Fps30,
                    rematch_text: true,
                    intro: Default::default(),
                    number_size: 100,
                    bar: Default::default(),
                },
                None
            )
        );
        assert_eq!(files_in(&root.paths().config), vec!["settings.toml"]);
    }

    /// A format 1 file with keys this app does not read loads with no notice and nothing moved aside, which is how an
    /// older app (reading only `format`, `output_folder` and `workers`) reads a file with the new `encode` key.
    #[test]
    fn an_unknown_settings_key_is_ignored() {
        let root = TempRoot::new("an_unknown_settings_key_is_ignored");
        let path = root.paths().settings();
        fs::create_dir_all(root.paths().config).unwrap();
        fs::write(
            &path,
            "format = 1\noutput_folder = 'E:\\Clips'\nworkers = 4\nencode = 'faster'\nlanguage = 'fr'\n",
        )
        .unwrap();
        let (settings, notice) = load_settings(&path, 8);
        assert_eq!(notice, None);
        assert_eq!(
            (settings.output_folder, settings.workers),
            (PathBuf::from(r"E:\Clips"), 4)
        );
        assert_eq!(files_in(&root.paths().config), vec!["settings.toml"]);
    }

    #[test]
    fn the_encode_key_round_trips() {
        let root = TempRoot::new("the_encode_key_round_trips");
        let path = root.paths().settings();
        for choice in EncodeChoice::ALL {
            let s = Settings {
                encode: choice,
                ..mine()
            };
            save_settings(&path, &s).unwrap();
            let text = fs::read_to_string(&path).unwrap();
            assert!(text.contains(&format!("encode = \"{}\"", choice.name())), "{text}");
            assert!(text.contains("format = 1"), "the format number stays: {text}");
            assert_eq!(load_settings(&path, 8), (s, None));
        }
        assert_eq!(EncodeChoice::from_name("best"), Some(EncodeChoice::Best));
        assert_eq!(EncodeChoice::from_name("faster"), Some(EncodeChoice::Faster));
    }

    #[test]
    fn the_search_stop_key_round_trips() {
        let root = TempRoot::new("the_search_stop_key_round_trips");
        let path = root.paths().settings();
        for choice in SearchStop::ALL {
            let s = Settings {
                search_stop: choice,
                frame_rate: crate::model::FrameRate::Fps30,
                rematch_text: true,
                intro: Default::default(),
                ..default_settings(8)
            };
            save_settings(&path, &s).unwrap();
            let text = fs::read_to_string(&path).unwrap();
            assert!(text.contains(&format!("search_stop = \"{}\"", choice.name())), "{text}");
            assert_eq!(load_settings(&path, 8), (s, None));
        }
    }

    #[test]
    fn no_or_an_unknown_search_stop_is_1000_fits() {
        let root = TempRoot::new("no_or_an_unknown_search_stop_is_1000_fits");
        let path = root.paths().settings();
        fs::create_dir_all(root.paths().config).unwrap();
        for extra in [
            "",
            "search_stop = 'all'\n",
            "search_stop = 1000\n",
            "search_stop = ''\n",
        ] {
            fs::write(
                &path,
                format!("format = 1\noutput_folder = 'E:\\Clips'\nworkers = 4\n{extra}"),
            )
            .unwrap();
            let (settings, notice) = load_settings(&path, 8);
            assert_eq!(
                (settings.search_stop, notice),
                (SearchStop::Fits1000, None),
                "{extra:?}"
            );
            assert_eq!(settings.search_stop.fits(), Some(1_000));
        }
        assert_eq!(default_settings(8).search_stop, SearchStop::Fits1000);
        assert_eq!(SearchStop::Never.fits(), None);
    }

    #[test]
    fn no_encode_key_is_best() {
        let root = TempRoot::new("no_encode_key_is_best");
        let path = root.paths().settings();
        fs::create_dir_all(root.paths().config).unwrap();
        for extra in [
            "",
            "encode = 'fastest'\n",
            "encode = 3\n",
            "encode = 'Faster'\n",
            "encode = ''\n",
        ] {
            let text = format!("format = 1\noutput_folder = 'E:\\Clips'\nworkers = 4\n{extra}");
            fs::write(&path, text).unwrap();
            let (settings, notice) = load_settings(&path, 8);
            assert_eq!((settings.encode, notice), (EncodeChoice::Best, None), "{extra:?}");
        }
        assert_eq!(files_in(&root.paths().config), vec!["settings.toml"]);
        assert_eq!(default_settings(8).encode, EncodeChoice::Best);
    }
}
