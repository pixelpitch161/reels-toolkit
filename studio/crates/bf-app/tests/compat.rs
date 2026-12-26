//! Files saved by earlier versions of the app still read (packaging, Task 15).
//!
//! `tests/compat/<version>/` holds the three files a version of the app writes, exactly as that version wrote them:
//! `settings.toml` and `queue.json` (saved through the store's own `Writer`, as the app saves them) and `fight.toml`
//! (the fight file a render leaves in a video's folder). Each folder is made once, by
//! `make_this_versions_files` run with `BF_BLESS=1`, and then frozen: its files' SHA-256s are written below, and no
//! folder is ever made again or changed. Every release adds a folder for its own version.
//!
//! The tests read the frozen files with the code as it is now: the settings and the queue through the store, the
//! fight file through the real engine (the Library's scan and "Open", as the app does). They also show what happens
//! to a file the app cannot use: one from a newer version, and one that is cut short. Both are kept aside, byte for
//! byte, and never written over or deleted.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use bf_app::engine::{self, EngineConfig};
use bf_app::model::draft::Draft;
use bf_app::model::queue::{JobSpec, JobState, JobUpdate, Queue, STEP_ORDER, StepState};
use bf_app::model::{Notice, Settings};
use bf_app::seam::{Command, EngineHandle, Event};
use bf_app::store::queue_file::{QUEUE_FORMAT, load_queue};
use bf_app::store::settings::{SETTINGS_FORMAT, default_settings, load_settings};
use bf_app::store::{Paths, Writer};
use bf_core::fightfile::{BarSettings, FIGHT_FORMAT, FightFile, Game};
use sha2::{Digest, Sha256};

/// This build's version.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The frozen files of each version: (version, [(file, SHA-256)]). A folder under `tests/compat` that is not listed
/// here, or a file that does not match, fails `the_frozen_files_are_unchanged`. Keep the list in the order the folders
/// sort as text (`saved_versions` sorts the names as strings, so "1.10.0" comes before "1.9.0").
const FROZEN: &[(&str, &[(&str, &str)])] = &[
    (
        "0.1.0",
        &[
            (
                "settings.toml",
                "77e34f78e6869735c75c11c83b3dc231dbec92dc5cc44d7596b8d5c171ec6c55",
            ),
            (
                "queue.json",
                "3ac384f3072a5a848d33b730e515c203808d0d3d37283f63ac6b8e7e4e46793b",
            ),
            (
                "fight.toml",
                "62e8d3080e2b91150374049254c1f549c4097af8b4c35564e66e5b008673e6ef",
            ),
        ],
    ),
    (
        "1.10.0",
        &[
            (
                "settings.toml",
                "89bfd7fe9988f751eb734ae3bf5fa7ea8ab7f4205102110134ae9153f82b43b3",
            ),
            (
                "queue.json",
                "1a2670d8527c69665157bf7c85379631ea75958d8ac5199965e74f11d8179211",
            ),
            (
                "fight.toml",
                "e63bf7b99e7c30a00d1733bc30a375057512a215820c8b88e2e2982e27d15092",
            ),
        ],
    ),
    (
        "1.11.0",
        &[
            (
                "settings.toml",
                "89bfd7fe9988f751eb734ae3bf5fa7ea8ab7f4205102110134ae9153f82b43b3",
            ),
            (
                "queue.json",
                "235bd4de0082f4510ab6e72a0ca901260ea61409839859ee03f61f19f15aa710",
            ),
            (
                "fight.toml",
                "651c6c414d8118c5f8063e103a7c34037dab8c583ec336b0be839ca28510115c",
            ),
        ],
    ),
    (
        "1.12.0",
        &[
            (
                "settings.toml",
                "89bfd7fe9988f751eb734ae3bf5fa7ea8ab7f4205102110134ae9153f82b43b3",
            ),
            (
                "queue.json",
                "4a68bcc00187ce01a1742d522140391c009ed896aa8470cf9f0cb82b1970cccf",
            ),
            (
                "fight.toml",
                "087af5af1c90ea140ed86d34c1acf2c0c856978c45fe43a43cc06c73f5cd071c",
            ),
        ],
    ),
    (
        "1.13.0",
        &[
            (
                "settings.toml",
                "989ec8807e4d0f7632a860fbe8839a1a710581084fab7c544afd69c8a7388eff",
            ),
            (
                "queue.json",
                "c34667541cc18edb40a423ff9feeb0b2f54e1d6e1bc0f90eea4d14539774b6d0",
            ),
            (
                "fight.toml",
                "2b2eca979dd3363f6d311036738220b5a8ef78e8c752d701bce3d01124cfa79e",
            ),
        ],
    ),
    (
        "1.14.0",
        &[
            (
                "settings.toml",
                "989ec8807e4d0f7632a860fbe8839a1a710581084fab7c544afd69c8a7388eff",
            ),
            (
                "queue.json",
                "b7961af6136931a32b8ded7384b0b60591551b1a6b254d2833755d77e877b1a8",
            ),
            (
                "fight.toml",
                "57b94a9a438a76e261e6fdd742298253172ed1a5d8ea9753955c208d6386b6da",
            ),
        ],
    ),
    (
        "1.15.0",
        &[
            (
                "settings.toml",
                "989ec8807e4d0f7632a860fbe8839a1a710581084fab7c544afd69c8a7388eff",
            ),
            (
                "queue.json",
                "2d4f73d9737e78698dc005343563950b5aad56cbfb4a12b602678eb271261bcc",
            ),
            (
                "fight.toml",
                "a23898c7cbb1341f97663d55200b503f24d8526b53e764b09c4d8330c727de5b",
            ),
        ],
    ),
    (
        "1.16.0",
        &[
            (
                "settings.toml",
                "bad2542f15c9efefb83d069883c76bc855aacfcdff5edc7ec1eacfc7746d6f31",
            ),
            (
                "queue.json",
                "88c297905a4183b6cc20bd218d5c90358bb21ca280b094e28589ec2a4d854108",
            ),
            (
                "fight.toml",
                "862c638a169d656400f468b4bdd2e0b334be4236c56e9a133237da100a4725f1",
            ),
        ],
    ),
    (
        "1.17.0",
        &[
            (
                "settings.toml",
                "bad2542f15c9efefb83d069883c76bc855aacfcdff5edc7ec1eacfc7746d6f31",
            ),
            (
                "queue.json",
                "4b48d2e82c87b6583a60a66dab2148accdfef0ff852ed3b10dbbbde69e7fdcdb",
            ),
            (
                "fight.toml",
                "2790b5d14309bd4d54d02bed27d7fccd67099a703239be98ee5c49b523cd8df1",
            ),
        ],
    ),
    (
        "1.17.1",
        &[
            (
                "settings.toml",
                "bad2542f15c9efefb83d069883c76bc855aacfcdff5edc7ec1eacfc7746d6f31",
            ),
            (
                "queue.json",
                "680fd2a8dc1c31464f19fb6e7c9abc226489307d1e1f6e12064d3d5b57d8f779",
            ),
            (
                "fight.toml",
                "11368ed84f58b05878d96420633cafa6cd2f9e2041d8cb69d64595b7a3ecc34b",
            ),
        ],
    ),
    (
        "1.17.2",
        &[
            (
                "settings.toml",
                "bad2542f15c9efefb83d069883c76bc855aacfcdff5edc7ec1eacfc7746d6f31",
            ),
            (
                "queue.json",
                "34a4e85dc326b302abb74f2027746d639b9c89a29a0e98d4c9e38466691ed20d",
            ),
            (
                "fight.toml",
                "9937e38e63af4143d1e7ea1b1bd8b885212b12ec358d05f33a408d54dc8a6d0f",
            ),
        ],
    ),
    (
        "1.18.0",
        &[
            (
                "settings.toml",
                "9f3d2a142f6ab5bcdb7360aa02ab2ab3198ba1bf63cdcf59e4826808785e8c65",
            ),
            (
                "queue.json",
                "c510522a57b10883b0ee53506968d7cd2365fe2dfc2ba6c626f31f51a150bb02",
            ),
            (
                "fight.toml",
                "e13d77b8e1693e5fdbedb471374b19ab4caa58a705a6321a694d9b30bf0dc38d",
            ),
        ],
    ),
    (
        "1.18.1",
        &[
            (
                "settings.toml",
                "9f3d2a142f6ab5bcdb7360aa02ab2ab3198ba1bf63cdcf59e4826808785e8c65",
            ),
            (
                "queue.json",
                "1c90fee036bd18a4b8cf30598c9f699b4c0762bd7ddb8d573d65d39f84759f6e",
            ),
            (
                "fight.toml",
                "b0803d99e5900d1ad642f03d42b427dc649bb6a186b5b5cc698c1885f3712363",
            ),
        ],
    ),
    (
        "1.19.0",
        &[
            (
                "settings.toml",
                "4550b0847ac4b65b06264a23c72d20cccfe4881fcc70849e0c800175a64c56eb",
            ),
            (
                "queue.json",
                "874ae1e213a37081e7756d0701ff9c38fc4c8cf6cf8750080529dd1316d4efd1",
            ),
            (
                "fight.toml",
                "05131be579f60387415ba634b05504d5fb5972f3b7bed1c4084bcd093c1451f3",
            ),
        ],
    ),
    (
        "1.20.0",
        &[
            (
                "settings.toml",
                "4550b0847ac4b65b06264a23c72d20cccfe4881fcc70849e0c800175a64c56eb",
            ),
            (
                "queue.json",
                "efca143e8d330b36817e725c68c259b5227d1cc2981fedfa749ae214db2170e4",
            ),
            (
                "fight.toml",
                "6bc2278fa35bbaec6babe77b9a80267467c01ae456c872880b13734dd8888fee",
            ),
        ],
    ),
    (
        "1.21.0",
        &[
            (
                "settings.toml",
                "4550b0847ac4b65b06264a23c72d20cccfe4881fcc70849e0c800175a64c56eb",
            ),
            (
                "queue.json",
                "e7efd9bfd5cf41d684a39269d3db357a3027317b7437f7c3f461845f9ff661a8",
            ),
            (
                "fight.toml",
                "dd892aa234cdd7806392f9273a52d6d4968ad18d17c0a11c428d577cb8b3b88c",
            ),
        ],
    ),
    (
        "1.22.0",
        &[
            (
                "settings.toml",
                "4550b0847ac4b65b06264a23c72d20cccfe4881fcc70849e0c800175a64c56eb",
            ),
            (
                "queue.json",
                "283ab14165790118f24241ca9328844b82bf68f4c5dd73429e7e7528cf444d5b",
            ),
            (
                "fight.toml",
                "f28e0954c0d1180bbb72c1b6574cd2eb658e82749b9538371f5214f9a3b728e2",
            ),
        ],
    ),
    (
        "1.23.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "5b52005171e9773d71a720f1f5dc6275e7bdf218a06c22a64107da2d4101e8b6",
            ),
            (
                "fight.toml",
                "ae6c0d25046f495754379ee33065e66196dc7f89b7fdeb7b50b1bd0e54aa4c11",
            ),
        ],
    ),
    (
        "1.24.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "e3b59ccc38a7d82bf22823dd880654727aab1b45dda6cb199eada33926776fbe",
            ),
            (
                "fight.toml",
                "85d71334191c7f215ac3ec5ecb85fe78276d62013c4cf1e350ac2e85beb5d00d",
            ),
        ],
    ),
    (
        "1.25.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "46c297d3933a013b899f1f59236fa8a2b32ba1e427e21998a5cbaf2fe14219f4",
            ),
            (
                "fight.toml",
                "48748a65b2f724e58d489fde3788afe2b8bbddda386131ca1bea78639fa703da",
            ),
        ],
    ),
    (
        "1.26.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "d6bdffe71f9f1afc422211ead61170f6e6de0e8d6e439ef4e8b0e6eac2efd103",
            ),
            (
                "fight.toml",
                "69a5dbe31764151853a5cc15aab9b78e0a95c829f73bde1ea3f10603f3d772fd",
            ),
        ],
    ),
    (
        "1.27.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "d48e57653d3f91a3aeaeed77402916c052f0f4f86fd9552133bcd7c333bfa169",
            ),
            (
                "fight.toml",
                "4ea3de13d28b7924051cff5e3118beb90e9d738bb77e86ccfb149e78c5d5a6f3",
            ),
        ],
    ),
    (
        "1.28.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "2ef9bc3049b60dc0966ba7100688d50ca531a709e973dbf115aaf929a3d4220e",
            ),
            (
                "fight.toml",
                "980fa696c3ce6b5d332b54c158cb1720f944274c53d1069eef2e6160e0193d90",
            ),
        ],
    ),
    (
        "1.29.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "1fb77d6d623f66744be6f7d90c300442113bb1f6c77f0602451ddcb4f12d4460",
            ),
            (
                "fight.toml",
                "b2b630523df525acf3db0e4f7d70c54975803ff82aff5b6b83a28b718e3e8ce9",
            ),
        ],
    ),
    (
        "1.30.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "2fd9c70bd30f3bb9fbe4964b8d26ac741ee974d721b4ea97881f1dfc29509ffb",
            ),
            (
                "fight.toml",
                "da2dbb7d5cb2b01f3b21f52679892806b29beb072af7c8d4f39e78a4689de6e4",
            ),
        ],
    ),
    (
        "1.31.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "1f7c7896430a3bfe2394378899e6b4cab805562006ec6e7234af83683bcc59e7",
            ),
            (
                "fight.toml",
                "7ece217b7a8ac417867e99e652db93df6a7c9b1467ba870c29b01df704b9357a",
            ),
        ],
    ),
    (
        "1.32.0",
        &[
            (
                "settings.toml",
                "df5c2b477b6ab0d52cea0563285af27feef8e6485583ce149fbd75f137f72e2a",
            ),
            (
                "queue.json",
                "f0f3075f28fe54afd4af954ea9ab3559f81f4f52e94bdd7a60a07b6104fdcd71",
            ),
            (
                "fight.toml",
                "70939e13078fcbe553b1c61f45749d59d8d84f9b39bbcef7dcc6fdcca64212ee",
            ),
        ],
    ),
    (
        "1.33.0",
        &[
            (
                "settings.toml",
                "e7e4a446df6050d5efc848588ff46a792e4477411bc8850b74be25f0e0c0a817",
            ),
            (
                "queue.json",
                "b693d1b77a5e0300fccc37fd4f601f4d8185ccc357391558e318267079ebc429",
            ),
            (
                "fight.toml",
                "e3c8b09b4c58a86951a6f025ffc8efb0ff294e444c264c5b66cb21a705b97ad6",
            ),
        ],
    ),
    (
        "1.33.1",
        &[
            (
                "settings.toml",
                "e7e4a446df6050d5efc848588ff46a792e4477411bc8850b74be25f0e0c0a817",
            ),
            (
                "queue.json",
                "28d7f12a27427de13f2ea6ae6544c3ef9521b39f6183ffd846ec401591f08d95",
            ),
            (
                "fight.toml",
                "446395e15ec9a7c5c3aaa0777d0353d80afbb9a7eb065070145d45a49ff9131f",
            ),
        ],
    ),
    (
        "1.33.2",
        &[
            (
                "settings.toml",
                "e7e4a446df6050d5efc848588ff46a792e4477411bc8850b74be25f0e0c0a817",
            ),
            (
                "queue.json",
                "ff5e4a6bc9c420313966576bbefeb05bbbc4fab0d87ac984f27f958f52d56074",
            ),
            (
                "fight.toml",
                "4cdd225c7e8a00a198da18764ae71556da5000f6a7fc308f4b27fd7d1c291aa8",
            ),
        ],
    ),
    (
        "1.34.0",
        &[
            (
                "settings.toml",
                "e7e4a446df6050d5efc848588ff46a792e4477411bc8850b74be25f0e0c0a817",
            ),
            (
                "queue.json",
                "3161d92b5be3a24993f98ee202eecc3e37560e6148b36fe6e03e5ed1781d0f1e",
            ),
            (
                "fight.toml",
                "26587a199525fbf222b789763d4814c8291d599fbdddd392f95dd73801d76b58",
            ),
        ],
    ),
    (
        "1.9.0",
        &[
            (
                "settings.toml",
                "89bfd7fe9988f751eb734ae3bf5fa7ea8ab7f4205102110134ae9153f82b43b3",
            ),
            (
                "queue.json",
                "3e0a3da44d51dbb6571493fbbe524f7a833c2a4220e12e7edc8c3e0cbcafbebd",
            ),
            (
                "fight.toml",
                "f3e190b0193e8e3d029e4abc4374898e1ab1a8daa825afc367d9280a746e792c",
            ),
        ],
    ),
];

/// The three files of a version's folder.
const FILES: [&str; 3] = ["settings.toml", "queue.json", "fight.toml"];

/// Said when the queue was saved by another version and a video waits in it (`store::queue_file`).
const OTHER_VERSION: &str = "The queue was saved by another version of BALLFIGHT Studio. A queued video may come out \
                             as a different fight, so look at it before you render.";

// What `make_this_versions_files` saves, and so what the files of 0.1.0 mean.

/// The settings saved.
const OUTPUT_FOLDER: &str = r"D:\Vidéos du studio\BALLFIGHT";
const WORKERS: usize = 3;
/// The cores the settings are read with: more than `WORKERS`, so the value is not cut down.
const CORES: usize = 8;
/// The finished video's seed (its folder holds `fight.toml`) and the waiting video's seed.
const DONE_SEED: u64 = 20418;
const WAITING_SEED: u64 = 18433;
/// How long the finished video took, and where it was saved.
const DONE_SECONDS: f64 = 82.25;
const VIDEO_FOLDER: &str = "flute_vs_trombone";

/// The fighters' colours, from the roster.
const FLUTE: [u8; 3] = [222, 232, 246];
const TROMBONE: [u8; 3] = [120, 240, 184];

/// The folder of every version's files.
fn compat_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("compat")
}

/// The folder of one version's files.
fn folder_of(version: &str) -> PathBuf {
    compat_root().join(version)
}

/// The version folders under `tests/compat`, in name order.
fn saved_versions() -> Vec<String> {
    let mut versions: Vec<String> = fs::read_dir(compat_root())
        .map(|dir| {
            dir.filter_map(Result::ok)
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    versions.sort();
    versions
}

/// One of a version's frozen files.
fn frozen(version: &str, file: &str) -> Vec<u8> {
    let path = folder_of(version).join(file);
    fs::read(&path).unwrap_or_else(|err| panic!("{} cannot be read: {err}", path.display()))
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// A fresh folder for one test under the system temp folder, removed when dropped. Its name holds spaces and letters
/// outside ASCII, as the owner's own folders may.
struct Temp(PathBuf);

impl Temp {
    fn new(test: &str) -> Temp {
        let root = std::env::temp_dir().join(format!("bf-app compat Zoë {test} {}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Temp(root)
    }

    fn paths(&self) -> Paths {
        Paths::under(&self.0)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The names in `dir`, sorted.
fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The real engine, keeping what it needs under `root`.
fn start_engine(root: &Path) -> EngineHandle {
    engine::spawn(
        Arc::new(|| {}),
        EngineConfig {
            workers: 1,
            paths: Paths::under(root),
            clip: None,
            search_limit: None,
            search_stop: Some(200),
        },
    )
}

/// The first event `pick` takes, waiting up to 60 s; other events are passed over.
fn wait_for(engine: &EngineHandle, what: &str, pick: impl Fn(&Event) -> bool) -> Event {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        while let Some(event) = engine.poll() {
            if pick(&event) {
                return event;
            }
        }
        assert!(Instant::now() < deadline, "{what} did not come within 60 s");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What opening a fight answers: the draft and title, or the problem in words.
fn open(engine: &EngineHandle, command: Command) -> Result<(Draft, String), String> {
    engine.send(command);
    match wait_for(engine, "the answer to an open", |e| {
        matches!(e, Event::FightOpened { .. } | Event::Problem { .. })
    }) {
        Event::FightOpened { draft, title } => Ok((*draft, title)),
        Event::Problem { text } => Err(text),
        _ => unreachable!(),
    }
}

/// The Library of `root`: its entries, or its problem.
fn library(engine: &EngineHandle, root: &Path) -> Vec<bf_app::model::library::LibraryEntry> {
    engine.send(Command::ScanLibrary {
        root: root.to_path_buf(),
    });
    let Event::Library { entries, problem, .. } = wait_for(
        engine,
        "the Library",
        |e| matches!(e, Event::Library { root: r, .. } if r == root),
    ) else {
        unreachable!()
    };
    assert_eq!(problem, None);
    entries
}

/// A video folder as a render leaves it, under `videos`: a cover and the fight file.
fn video_folder(videos: &Path, fight: &[u8]) -> PathBuf {
    let folder = videos.join(VIDEO_FOLDER);
    fs::create_dir_all(&folder).unwrap();
    // The Library lists a folder with a `cover.png`; the picture itself is not needed to list it.
    fs::write(folder.join("cover.png"), b"a cover").unwrap();
    fs::write(folder.join(format!("{VIDEO_FOLDER}.toml")), fight).unwrap();
    folder
}

/// Checks the draft a 0.1.0 fight of seed `seed` opens as.
fn check_draft_0_1_0(draft: &Draft, title: &str, seed: u64) {
    assert_eq!(draft.fighters, ["FLUTE", "TROMBONE"]);
    assert_eq!(draft.theme, THEME_0_1_0);
    assert_eq!(draft.bars, BARS_0_1_0);
    assert_eq!(draft.handicap, [1.0, 1.0]);
    assert_eq!(draft.seed, Some(seed));
    assert_eq!(draft.chord_loop, 0);
    assert_eq!(draft.bass, BASS_0_1_0);
    assert_eq!(draft.music_seed, 1);
    assert_eq!(draft.captions.instagram, INSTAGRAM_0_1_0);
    assert_eq!(draft.captions.tiktok, TIKTOK_0_1_0);
    assert_eq!(draft.captions.shorts, SHORTS_0_1_0);
    assert_eq!(title, format!("Flute vs Trombone, seed {seed}"));
}

/// What the fight of 0.1.0 opens as, beyond its seed (the starting pair's first theme, as a new match-up starts).
const THEME_0_1_0: &str = "big_top";
const BARS_0_1_0: u32 = 34;
/// The trombone plays bass.
const BASS_0_1_0: Option<usize> = Some(1);
const INSTAGRAM_0_1_0: &str = "Flute vs Trombone 🪈🎺 Comment the next match-up 👇\n#ballfight #flute #trombone \
                               #bandkids #marchingband #musicmemes #musician #pixelart #lowpoly #gamedev #satisfying \
                               #music";
const TIKTOK_0_1_0: &str = "Flute vs Trombone 🪈🎺 Comment the next match-up 👇\n#fyp #ballfight #flute #trombone \
                            #bandkid #musictok #pixelart #satisfying #bandtok #music";
const SHORTS_0_1_0: &str = "Flute vs Trombone\nFlute vs Trombone, every hit in key. Comment the next match-up\n#shorts \
                            #ballfight #flute #trombone #music #pixelart";

#[test]
fn the_frozen_files_are_unchanged() {
    let listed: Vec<&str> = FROZEN.iter().map(|(version, _)| *version).collect();
    assert_eq!(
        saved_versions(),
        listed,
        "every folder under tests/compat has its SHA-256s in FROZEN"
    );
    for (version, files) in FROZEN {
        let names: Vec<&str> = files.iter().map(|(file, _)| *file).collect();
        assert_eq!(names, FILES, "{version}");
        for (file, sum) in *files {
            assert_eq!(sha256(&frozen(version, file)), *sum, "{version}/{file} was changed");
        }
    }
}

#[test]
fn settings_from_0_1_0_read() {
    let temp = Temp::new("settings_from_0_1_0_read");
    let path = temp.paths().settings();
    fs::create_dir_all(temp.paths().config).unwrap();
    fs::write(&path, frozen("0.1.0", "settings.toml")).unwrap();
    assert_eq!(
        load_settings(&path, CORES),
        (
            Settings {
                output_folder: PathBuf::from(OUTPUT_FOLDER),
                workers: WORKERS,
                encode: bf_app::model::EncodeChoice::Best,
                search_stop: bf_app::model::SearchStop::Fits1000,
                frame_rate: bf_app::model::FrameRate::Fps30,
                rematch_text: true,
                intro: Default::default(),
                number_size: 100,
                bar: Default::default(),
            },
            None
        )
    );
    // Read, so it stays where it is.
    assert_eq!(files_in(&temp.paths().config), vec!["settings.toml"]);
}

#[test]
fn a_queue_from_0_1_0_reads_with_its_warning() {
    let temp = Temp::new("a_queue_from_0_1_0_reads_with_its_warning");
    let path = temp.paths().queue();
    fs::create_dir_all(temp.paths().config).unwrap();
    fs::write(&path, frozen("0.1.0", "queue.json")).unwrap();
    let (mut queue, notice) = load_queue(&path);
    // Only a version other than 0.1.0 warns that the waiting video may come out as a different fight.
    let warning = (VERSION != "0.1.0").then(|| Notice {
        text: OTHER_VERSION.to_string(),
    });
    assert_eq!(notice, warning);
    assert_eq!(queue.jobs.len(), 2, "{queue:?}");
    assert!(!queue.paused);
    assert_eq!(queue.next_id, 3);
    let spec = |seed| JobSpec {
        fighters: None,
        title: "Flute vs Trombone".to_string(),
        colors: [FLUTE, TROMBONE],
        theme: THEME_DISPLAY_0_1_0.to_string(),
        seed,
        // Checked below by opening it.
        fight_toml: String::new(),
        out_root: PathBuf::from(OUTPUT_FOLDER),
        facts: None,
        show: None,
        hold: None,
    };
    let done = queue.job(1).expect("the finished video").clone();
    assert_eq!(
        done.state,
        JobState::Done {
            winner: None,
            finished_at: 0,
            folder: Path::new(OUTPUT_FOLDER).join(VIDEO_FOLDER),
            seconds: DONE_SECONDS,
        }
    );
    assert_eq!(
        JobSpec {
            fight_toml: String::new(),
            ..done.spec.clone()
        },
        spec(DONE_SEED)
    );
    // saved with the ten lines of its day (Focus and Flashes have not been checked since 2026-12-18)
    assert_eq!(done.steps.len(), 10);
    assert!(
        done.steps.iter().all(|line| line.state == StepState::Done),
        "{:?}",
        done.steps
    );
    assert!(!done.interrupted);
    let waiting = queue.job(2).expect("the waiting video").clone();
    assert_eq!(waiting.state, JobState::Waiting);
    assert_eq!(
        JobSpec {
            fight_toml: String::new(),
            ..waiting.spec.clone()
        },
        spec(WAITING_SEED)
    );
    assert!(waiting.steps.is_empty());
    assert!(!waiting.interrupted);
    // The queue shows the waiting video first, and after a restart it waits for the owner.
    assert_eq!(queue.shown(), vec![2, 1]);
    assert_eq!(queue.after_restart(), 0);
    assert!(queue.paused);
    // Both jobs' fights still open, as the same fights.
    let engine_home = Temp::new("a_queue_from_0_1_0_reads_with_its_warning engine");
    let engine = start_engine(&engine_home.0);
    for (job, seed) in [(&done, DONE_SEED), (&waiting, WAITING_SEED)] {
        let (draft, title) = open(
            &engine,
            Command::OpenFightText {
                toml: job.spec.fight_toml.clone(),
            },
        )
        .unwrap_or_else(|problem| panic!("seed {seed}: {problem}"));
        check_draft_0_1_0(&draft, &title, seed);
    }
    // The finished video's fight is the one its folder holds.
    let fight = String::from_utf8(frozen("0.1.0", "fight.toml")).unwrap();
    assert_eq!(
        FightFile::parse(&done.spec.fight_toml).unwrap(),
        FightFile::parse(&fight).unwrap()
    );
    engine.send(Command::Shutdown);
    // Read, so it stays where it is.
    assert_eq!(files_in(&temp.paths().config), vec!["queue.json"]);
}

/// The theme's shown name, as the queue holds it.
const THEME_DISPLAY_0_1_0: &str = "Big top";

#[test]
fn a_fight_file_from_0_1_0_reopens() {
    let temp = Temp::new("a_fight_file_from_0_1_0_reopens");
    let videos = temp.0.join("Vidéos ! BALLFIGHT");
    let bytes = frozen("0.1.0", "fight.toml");
    let folder = video_folder(&videos, &bytes);
    let engine_home = Temp::new("a_fight_file_from_0_1_0_reopens engine");
    let engine = start_engine(&engine_home.0);
    // The Library lists it as a video that can be reopened.
    let entries = library(&engine, &videos);
    assert_eq!(entries.len(), 1, "{entries:?}");
    let entry = &entries[0];
    assert_eq!(entry.problem, None);
    assert_eq!(entry.title, "Flute vs Trombone");
    assert_eq!(entry.seed, Some(DONE_SEED));
    assert_eq!(entry.colors, [FLUTE, TROMBONE]);
    let path = folder.join(format!("{VIDEO_FOLDER}.toml"));
    assert_eq!(entry.fight_path.as_deref(), Some(path.as_path()));
    // "Open" gives the fight back.
    let (draft, title) = open(&engine, Command::OpenFight { path: path.clone() }).unwrap();
    check_draft_0_1_0(&draft, &title, DONE_SEED);
    assert_eq!(draft.base.as_deref().map(str::as_bytes), Some(bytes.as_slice()));
    assert!(draft.captions_edited);
    engine.send(Command::Shutdown);
    // Nothing was written.
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

/// Every version's files read with this build, whatever version saved them: the settings with no notice, the queue
/// with its jobs (and at most the other-version warning), and the fight files of the queue and of the video folder.
#[test]
fn every_saved_version_still_reads() {
    let engine_home = Temp::new("every_saved_version_still_reads engine");
    let engine = start_engine(&engine_home.0);
    let versions = saved_versions();
    assert!(versions.iter().any(|v| v == "0.1.0"), "{versions:?}");
    for version in &versions {
        let temp = Temp::new(&format!("every_saved_version_still_reads {version}"));
        let paths = temp.paths();
        fs::create_dir_all(&paths.config).unwrap();
        fs::write(paths.settings(), frozen(version, "settings.toml")).unwrap();
        fs::write(paths.queue(), frozen(version, "queue.json")).unwrap();
        let (settings, notice) = load_settings(&paths.settings(), CORES);
        assert_eq!(notice, None, "{version}");
        assert_ne!(settings, default_settings(CORES), "{version}");
        let (queue, notice) = load_queue(&paths.queue());
        assert!(!queue.jobs.is_empty(), "{version}");
        for job in &queue.jobs {
            // Nothing saved before the autopilot waits for a time, belongs to a run or has a posting day.
            assert_eq!(job.spec.hold, None, "{version}, job {}", job.id);
            if let Some(facts) = &job.spec.facts {
                assert_eq!((facts.run, facts.post_day), (None, None), "{version}, job {}", job.id);
            }
        }
        if let Some(notice) = notice {
            assert_eq!(notice.text, OTHER_VERSION, "{version}");
            assert_ne!(version, VERSION);
        }
        for job in &queue.jobs {
            let opened = open(
                &engine,
                Command::OpenFightText {
                    toml: job.spec.fight_toml.clone(),
                },
            );
            assert!(opened.is_ok(), "{version}, job {}: {opened:?}", job.id);
        }
        let videos = temp.0.join("videos");
        let bytes = frozen(version, "fight.toml");
        let folder = video_folder(&videos, &bytes);
        let entries = library(&engine, &videos);
        assert_eq!(entries.len(), 1, "{version}");
        assert_eq!(entries[0].problem, None, "{version}");
        let path = folder.join(format!("{VIDEO_FOLDER}.toml"));
        assert!(open(&engine, Command::OpenFight { path }).is_ok(), "{version}");
        assert_eq!(
            files_in(&paths.config),
            vec!["queue.json", "settings.toml"],
            "{version}"
        );
    }
    engine.send(Command::Shutdown);
}

/// The two files of the app's config folder after a save: the settings and the queue are saved again through the
/// `Writer`, as the app saves them when anything changes.
fn save_both(paths: &Paths) {
    let writer = Writer::start(paths.clone());
    writer.settings(&default_settings(CORES));
    writer.queue(&Queue::new());
    writer.flush();
    assert_eq!(writer.problems(), Vec::<String>::new());
}

/// A file the app cannot use is kept aside under `kept` with its bytes as they were, and the next saves never write
/// over it or delete it; a fight file in a video folder is never written at all.
fn check_kept(test: &str, settings: &[u8], queue: &[u8], fight: &[u8], tag: &str) {
    let temp = Temp::new(test);
    let paths = temp.paths();
    fs::create_dir_all(&paths.config).unwrap();
    fs::write(paths.settings(), settings).unwrap();
    fs::write(paths.queue(), queue).unwrap();
    let (loaded, notice) = load_settings(&paths.settings(), CORES);
    assert_eq!(loaded, default_settings(CORES));
    let kept_settings = format!("settings.{tag}-1.toml");
    assert!(notice.expect("a notice").text.ends_with(&format!(" {kept_settings}.")));
    let (loaded, notice) = load_queue(&paths.queue());
    assert_eq!(loaded, Queue::new());
    let kept_queue = format!("queue.{tag}-1.json");
    assert!(notice.expect("a notice").text.contains(&kept_queue));
    assert_eq!(files_in(&paths.config), vec![kept_queue.clone(), kept_settings.clone()]);
    // The app saves over the places they were, twice; the kept files stay as they were.
    save_both(&paths);
    save_both(&paths);
    let mut expected = vec![
        "queue.json".to_string(),
        kept_queue.clone(),
        "settings.toml".to_string(),
        kept_settings.clone(),
    ];
    expected.sort();
    assert_eq!(files_in(&paths.config), expected);
    assert_eq!(fs::read(paths.config.join(&kept_settings)).unwrap(), settings);
    assert_eq!(fs::read(paths.config.join(&kept_queue)).unwrap(), queue);
    // The fight file: the Library names the problem, "Open" refuses it in words, and the file is left as it was.
    let videos = temp.0.join("videos");
    let folder = video_folder(&videos, fight);
    let engine_home = Temp::new(&format!("{test} engine"));
    let engine = start_engine(&engine_home.0);
    let entries = library(&engine, &videos);
    assert_eq!(entries.len(), 1);
    assert!(entries[0].problem.is_some(), "{entries:?}");
    let path = folder.join(format!("{VIDEO_FOLDER}.toml"));
    let refused = open(&engine, Command::OpenFight { path: path.clone() }).unwrap_err();
    assert!(
        refused.starts_with(&format!("{VIDEO_FOLDER}.toml cannot be opened: ")),
        "{refused}"
    );
    engine.send(Command::Shutdown);
    assert_eq!(fs::read(&path).unwrap(), fight);
    assert_eq!(
        files_in(&folder),
        vec!["cover.png".to_string(), format!("{VIDEO_FOLDER}.toml")]
    );
}

/// Replaces the first `from` in `bytes` with `to`, which must be there.
fn replaced(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(text.contains(from), "{from:?} is not in {text}");
    text.replacen(from, to, 1).into_bytes()
}

/// A newer version's files (0.1.0's, with a format number above the newest this build reads): the app runs on its
/// defaults, keeps them aside as `*.newer-1.*`, and never writes over them.
#[test]
fn files_from_a_newer_version_are_kept_and_never_written_over() {
    let above = |n: u32| n + 1;
    check_kept(
        "files_from_a_newer_version_are_kept_and_never_written_over",
        &replaced(
            &frozen("0.1.0", "settings.toml"),
            "format = 1",
            &format!("format = {}", above(SETTINGS_FORMAT)),
        ),
        &replaced(
            &frozen("0.1.0", "queue.json"),
            "\"format\": 1",
            &format!("\"format\": {}", above(QUEUE_FORMAT)),
        ),
        &replaced(
            &frozen("0.1.0", "fight.toml"),
            "format = 1",
            &format!("format = {}", above(FIGHT_FORMAT)),
        ),
        "newer",
    );
}

/// Files cut short, as a full drive or a crash in another program could leave them: kept aside as
/// `*.corrupt-1.*`, and never written over.
#[test]
fn files_cut_short_are_kept_and_never_written_over() {
    let half = |file: &str| {
        let bytes = frozen("0.1.0", file);
        bytes[..bytes.len() / 2].to_vec()
    };
    check_kept(
        "files_cut_short_are_kept_and_never_written_over",
        &half("settings.toml"),
        &half("queue.json"),
        &half("fight.toml"),
        "corrupt",
    );
}

/// Makes this version's folder of files, once, with the app's own code: run with `BF_BLESS=1`
/// (`cargo test -p bf-app --test compat make_this_versions_files`). Without it, does nothing. Refuses to touch a
/// folder that is already there: a version's files are made once and then frozen.
///
/// The fight is made as the app makes a new match-up: the roster's starting pair and first theme, the drafted
/// captions, then a seed, queued with the engine's `Enqueue`. The settings and the queue (the first seed's video
/// finished, the second's waiting) are saved by the store's `Writer`. The video folder's fight file is what a render
/// writes there: the queued fight file read and written out again (`bf_export::run_job` writes `ff.to_toml()` of the
/// fight it was given).
#[test]
fn make_this_versions_files() {
    if std::env::var_os("BF_BLESS").is_none_or(|v| v != "1") {
        return;
    }
    let target = folder_of(VERSION);
    assert!(
        FILES.iter().all(|file| !target.join(file).exists()),
        "{} already holds saved files: they are frozen and are never made again",
        target.display()
    );
    let engine_home = Temp::new("make_this_versions_files engine");
    let engine = start_engine(&engine_home.0);
    // A new match-up, as the interface starts one when the roster arrives.
    engine.send(Command::LoadRoster);
    let Event::Roster(roster) = wait_for(&engine, "the roster", |e| matches!(e, Event::Roster(_))) else {
        unreachable!()
    };
    let theme = roster.themes.first().expect("a theme");
    let can_bass = |side: usize| {
        roster
            .fighters
            .iter()
            .find(|f| f.name == roster.start[side])
            .and_then(|f| f.card.as_ref())
            .is_some_and(|card| card.can_play_bass)
    };
    let mut draft = Draft {
        fighters: roster.start.clone(),
        game: Game::Boxing,
        bar: BarSettings::DEFAULT,
        dive: Default::default(),
        theme: theme.name.clone(),
        bars: 34u32.max(theme.bars.0).min(theme.bars.1),
        handicap: [1.0, 1.0],
        seed: None,
        chord_loop: 0,
        bass: (0..2).find(|&side| can_bass(side)),
        music_seed: 1,
        captions: bf_app::model::draft::CaptionTexts {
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
        pinned: None,
        tuning: Vec::new(),
        base: None,
        show: None,
        venue: bf_app::model::draft::new_venue(),
        venue_mood: bf_app::model::draft::new_venue_mood(),
    };
    assert_eq!(draft.fighters, ["FLUTE", "TROMBONE"], "the starting pair");
    engine.send(Command::DescribeFight {
        r#gen: 1,
        draft: draft.clone(),
        rematch: false,
        intro: Default::default(),
    });
    let Event::FightInfo { captions, problem, .. } = wait_for(&engine, "the fight's description", |e| {
        matches!(e, Event::FightInfo { .. })
    }) else {
        unreachable!()
    };
    assert_eq!(problem, None);
    draft.captions = captions;
    let out_root = PathBuf::from(OUTPUT_FOLDER);
    let mut queue_spec = |seed: u64| {
        draft.seed = Some(seed);
        // The seed has a K.O., so its video can be made.
        let ff = bf_app::engine::convert::fight_file(&draft).unwrap();
        let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).unwrap();
        let rec = bf_sim::run(&setup, true).unwrap();
        assert!(rec.winner.is_some() && rec.t_ko.is_some(), "seed {seed} has no K.O.");
        engine.send(Command::Enqueue {
            draft: draft.clone(),
            out_root: out_root.clone(),
            facts: None,
            hold: None,
        });
        match wait_for(&engine, "the queued job", |e| {
            matches!(e, Event::Enqueued { .. } | Event::EnqueueFailed { .. })
        }) {
            Event::Enqueued { spec } => spec,
            other => panic!("seed {seed}: {other:?}"),
        }
    };
    let done_spec = queue_spec(DONE_SEED);
    let waiting_spec = queue_spec(WAITING_SEED);
    engine.send(Command::Shutdown);
    let mut queue = Queue::new();
    let done = queue.add(done_spec.clone());
    queue.start(done);
    for key in STEP_ORDER {
        queue.apply(
            done,
            JobUpdate::Step {
                key,
                state: StepState::Done,
                note: None,
            },
        );
    }
    queue.apply(
        done,
        JobUpdate::Done {
            winner: None,
            finished_at: 0,
            folder: out_root.join(VIDEO_FOLDER),
            seconds: DONE_SECONDS,
        },
    );
    queue.add(waiting_spec);
    // Saved as the app saves them.
    let temp = Temp::new("make_this_versions_files");
    let paths = temp.paths();
    let writer = Writer::start(paths.clone());
    writer.settings(&Settings {
        output_folder: out_root.clone(),
        workers: WORKERS,
        encode: bf_app::model::EncodeChoice::Best,
        search_stop: bf_app::model::SearchStop::Fits1000,
        frame_rate: bf_app::model::FrameRate::Fps30,
        rematch_text: true,
        intro: Default::default(),
        number_size: 100,
        bar: Default::default(),
    });
    writer.queue(&queue);
    writer.flush();
    assert_eq!(writer.problems(), Vec::<String>::new());
    drop(writer);
    let fight = FightFile::parse(&done_spec.fight_toml).unwrap().to_toml();
    fs::create_dir_all(&target).unwrap();
    fs::copy(paths.settings(), target.join("settings.toml")).unwrap();
    fs::copy(paths.queue(), target.join("queue.json")).unwrap();
    fs::write(target.join("fight.toml"), fight).unwrap();
    for file in FILES {
        println!("{file} {}", sha256(&fs::read(target.join(file)).unwrap()));
    }
}
