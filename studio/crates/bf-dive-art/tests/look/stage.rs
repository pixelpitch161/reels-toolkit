//! The fighters' moves one at a time, staged by hand: the scenes of `looks/<fighter>.txt`, one a line,
//!
//! ```text
//! the marcher; EUPHONIUM:2,- + TUBA | FLUTE + HARP:>4,3; twin 1,3 1,5 | 5,3 5,5; 1: -4..12 /0.5
//! ```
//!
//! its name; who fights, the sides parted by `|` and their fighters by `+`, each with what it does on its turns, one after
//! the other (`a` its ability, `2`, `3`, `low`, `-` nothing, `>4,3` walk to column 4, row 3, `2>4,3` walk there and play LV2;
//! no word: nothing); the stage (`plain` or a ready one's key) and where they stand, in the same order (none: the usual
//! line-up); and what is shown: from the big beat of the first turn, from 4 beats before it until 12 after it, a still every
//! half a beat. The first side starts, then the sides take turns. A line that starts with `#` is a remark; a scene whose
//! name starts with `*` is one of the fighter's film (the word `*` asks for those).

use std::path::{Path, PathBuf};

use bf_core::fightfile::FightFile;
use bf_dive::clock::VIDEO;
use bf_dive::kit::Slot;
use bf_dive::play::{Given, Part, staged};
use bf_dive::record::Match;
use bf_dive::setup::Setup;
use bf_dive::stage::Sq;

/// One line of a file of scenes.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// Its file: the fighter.
    pub file: String,
    /// Its file, its number there and its name: `flute_02_the cobra`.
    pub name: String,
    sides: Vec<Vec<(String, Part)>>,
    stage: String,
    /// Where everybody stands, in line-up order.
    at: Vec<[u8; 2]>,
    /// The number of the turn its beats are counted from.
    pub turn: u32,
    /// From which beat to which it is shown, and how far apart the stills are.
    pub beats: (f64, f64),
    pub step: f64,
}

/// `c,r`.
fn square(s: &str) -> Option<[u8; 2]> {
    let (c, r) = s.split_once(',')?;
    Some([c.trim().parse().ok()?, r.trim().parse().ok()?])
}

/// What a fighter does on one turn: `a`, `low>4,3`, `>4,3`, `-`.
fn given(s: &str) -> Option<Given> {
    let (what, to) = match s.split_once('>') {
        Some((what, to)) => (what, Some(square(to)?)),
        None => (s, None),
    };
    let to = to.map(|[c, r]| Sq::new(c as i8, r as i8));
    let slot = match what {
        "a" => Slot::Ability,
        "2" => Slot::Lv2,
        "3" => Slot::Lv3,
        "low" => Slot::Low,
        "-" => return Some(Given::Nothing),
        "" => return to.map(Given::Walk),
        _ => return None,
    };
    Some(Given::Move(slot, to))
}

impl Shown {
    fn parse(file: &str, number: usize, line: &str) -> Option<Shown> {
        let parts: Vec<&str> = line.split(';').map(str::trim).collect();
        let &[name, who, on, show] = parts.as_slice() else {
            return None;
        };
        let fighter = |s: &str| -> Option<(String, Part)> {
            let (key, turns) = s.trim().split_once(':').unwrap_or((s.trim(), ""));
            // (a square has a comma of its own)
            let mut told: Vec<String> = Vec::new();
            for word in turns.split(',').map(str::trim).filter(|w| !w.is_empty()) {
                match told.last_mut() {
                    Some(last) if last.contains('>') && !last.contains(',') => *last += &format!(",{word}"),
                    _ => told.push(word.to_string()),
                }
            }
            let told: Option<Part> = told.iter().map(|w| given(w)).collect();
            Some((key.to_string(), told?))
        };
        let side = |s: &str| s.split('+').map(fighter).collect::<Option<Vec<_>>>();
        let (stage, at) = on.split_once(' ').unwrap_or((on, ""));
        let at = at.split([' ', '|']).filter(|s| !s.is_empty()).map(square);
        let (turn, beats) = show.split_once(':')?;
        let (beats, step) = beats.split_once('/')?;
        let (from, to) = beats.split_once("..")?;
        Some(Shown {
            file: file.to_string(),
            name: format!("{file}_{number:02}_{}", name.to_lowercase()),
            sides: who.split('|').map(side).collect::<Option<_>>()?,
            stage: stage.to_string(),
            at: at.collect::<Option<_>>()?,
            turn: turn.trim().parse().ok()?,
            beats: (from.trim().parse().ok()?, to.trim().parse().ok()?),
            step: step.trim().parse().ok()?,
        })
    }

    /// Its fight file, at 118 beats a minute.
    pub fn file(&self) -> FightFile {
        let base = include_str!("../../../../fights/dive/pairs.toml");
        let mut ff = FightFile::parse(base).expect("a fight file");
        let keys = |s: &Vec<(String, Part)>| s.iter().map(|f| f.0.clone()).collect::<Vec<_>>();
        let sides: Vec<Vec<String>> = self.sides.iter().map(keys).collect();
        ff.fighters = sides.iter().take(2).map(|s| s[0].clone()).collect();
        let most = sides.iter().map(Vec::len).max();
        ff.dive.kind = match (sides.len(), most) {
            (2, Some(1)) => "duel",
            (2, _) => "teams",
            _ => "free_for_all",
        }
        .to_string();
        ff.dive.sides = sides;
        ff.dive.stage.clone_from(&self.stage);
        ff.dive.map = Vec::new();
        ff.dive.squares.clone_from(&self.at);
        ff.dive.start = if self.at.is_empty() { "line" } else { "hand" }.to_string();
        (ff.dive.pace, ff.dive.home) = (0.0, Vec::new());
        ff.tempo_bpm = 30.0 * 240.0 / VIDEO;
        ff.music.roles = Default::default();
        ff
    }

    /// Its fight, and where nobody wins that one, the same with harder hits: a fight without a knock-out has no music and
    /// borrows it from there.
    pub fn fights(&self) -> (Match, Option<Match>) {
        let m = self.fight(1.0);
        let over = |harder| Some(self.fight(harder)).filter(|m| m.ko().is_some());
        let other = m.ko().is_none().then(|| [3.0, 6.0, 12.0].into_iter().find_map(over));
        (m, other.flatten())
    }

    /// Its fight with every hit `harder` times as hard: from the first seed with a knock-out at the end, or the first one.
    fn fight(&self, harder: f64) -> Match {
        let ff = self.file();
        let setup = Setup::from_fight_file(&ff, 0).unwrap_or_else(|e| panic!("{}: {e:?}", self.name));
        let setup = setup.with_dials(harder * setup.pace, &setup.home);
        // (until all is shown, who has nothing to do does nothing)
        let turns = self.turn as usize + (self.beats.1.max(0.0) / 4.0).ceil() as usize + 1;
        let part = |told: &Part| -> Part {
            let rest = turns.saturating_sub(told.len());
            told.iter().copied().chain((0..rest).map(|_| Given::Nothing)).collect()
        };
        let parts: Vec<Part> = self.sides.iter().flatten().map(|f| part(&f.1)).collect();
        let play = |seed| staged(&setup.with_seed(seed), &parts);
        let over = (0..60).map(play).find(|m| m.ko().is_some());
        over.unwrap_or_else(|| play(0))
    }

    /// From when until when it is shown, seconds.
    pub fn times(&self, m: &Match) -> (f64, f64) {
        let one = bf_dive::clock::hit_beat(self.turn);
        (
            m.clock.at(one + self.beats.0).max(0.0),
            m.clock.at(one + self.beats.1).min(VIDEO),
        )
    }
}

/// The scenes asked for: those in the file `DIVE_LOOK_FILE` or in all of them whose names hold one of the words in
/// `DIVE_LOOK`.
pub fn scenes() -> Vec<Shown> {
    let asked = std::env::var("DIVE_LOOK").unwrap_or_default();
    let only: Vec<&str> = asked.split(',').filter(|s| !s.is_empty()).collect();
    let files: Vec<PathBuf> = match std::env::var_os("DIVE_LOOK_FILE") {
        Some(file) => vec![file.into()],
        None => {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("looks");
            let mut all: Vec<PathBuf> = (std::fs::read_dir(dir).expect("the scenes"))
                .map(|e| e.expect("a file").path())
                .collect();
            all.sort();
            all
        }
    };
    let mut scenes = Vec::new();
    for path in files {
        let file = path.file_stem().expect("a name").to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("the file");
        let lines = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'));
        for (i, line) in lines.enumerate() {
            let (best, line) = line.strip_prefix('*').map_or(("", line), |rest| ("*", rest));
            let shown = Shown::parse(&file, i + 1, line).unwrap_or_else(|| panic!("{file}: {line}"));
            let name = format!("{}{best}", shown.name);
            if only.is_empty() || only.iter().any(|o| name.contains(o)) {
                scenes.push(shown);
            }
        }
    }
    scenes
}

#[test]
fn a_scene_is_read() {
    let line =
        "The Marcher; EUPHONIUM:2,- + TUBA | FLUTE + HARP:>4,3,low>1,2,a; twin 1,3 1,5 | 5,3 5,5; 1: -4..12 /0.5";
    let shown = Shown::parse("euphonium", 2, line).expect("a scene");
    let told = |key: &str, part: &[Given]| (key.to_string(), part.to_vec());
    assert_eq!(shown.name, "euphonium_02_the marcher");
    assert_eq!(
        shown.sides,
        [
            vec![
                told("EUPHONIUM", &[Given::Move(Slot::Lv2, None), Given::Nothing]),
                told("TUBA", &[]),
            ],
            vec![
                told("FLUTE", &[]),
                told(
                    "HARP",
                    &[
                        Given::Walk(Sq::new(4, 3)),
                        Given::Move(Slot::Low, Some(Sq::new(1, 2))),
                        Given::Move(Slot::Ability, None),
                    ]
                ),
            ],
        ]
    );
    assert_eq!((shown.stage.as_str(), shown.at.len()), ("twin", 4));
    assert_eq!((shown.turn, shown.beats, shown.step), (1, (-4.0, 12.0), 0.5));
}
