//! The stages a Stage Dive can be on, as the desk shows them: the ready ones with a line each, and the user's own, which
//! `config/stages.toml` keeps ([`StageBook`]).

use bf_core::fightfile::{OWN_STAGE, PLAIN_STAGE};
use bf_dive::setup::Pick;
use bf_dive::stage::{StageMap, ready, that_fit};
use serde::{Deserialize, Serialize};

/// The plain stage's name.
pub const PLAIN_NAME: &str = "The plain square";
/// The longest name one of the user's stages can have, in letters.
pub const NAME_MAX: usize = 24;

/// The ready stages in the menu's order, by key, with a line each.
pub const MENU: [(&str, &str); 13] = [
    (PLAIN_STAGE, "No gaps and no surprises"),
    ("twin", "Two islands, with a bridge on either side"),
    ("wide", "Two islands, left against right"),
    ("club", "Everyone is close to everyone"),
    ("catwalk", "A square with a long runway into the crowd"),
    ("pit", "A hole in the middle, lit from below"),
    ("corners", "Four islands in a ring, made for a Free For All"),
    ("bridge", "Two islands and only one way over"),
    ("lookouts", "A middle with four small balconies"),
    ("sbend", "One long way round two gaps"),
    ("stones", "Nine little islands joined by planks"),
    ("field", "Room to run, and far shots"),
    ("alley", "Three squares wide, so everyone stands in a row"),
];

/// What people call the ready stages in a comment, in lower case and without "the": a request that names one is fought on
/// it ([`spoken`]).
pub const SPOKEN: [(&str, &[&str]); 13] = [
    (
        PLAIN_STAGE,
        &["plain square", "plain stage", "square", "normal stage", "flat stage"],
    ),
    ("twin", &["twin islands", "two islands", "islands", "twins"]),
    (
        "wide",
        &[
            "twin islands side by side",
            "islands side by side",
            "side by side islands",
            "wide islands",
        ],
    ),
    ("club", &["club", "small stage", "little stage"]),
    ("catwalk", &["catwalk", "cat walk", "runway"]),
    ("pit", &["pit", "mosh pit", "hole"]),
    (
        "corners",
        &["four corners", "4 corners", "corners", "four islands", "4 islands"],
    ),
    ("bridge", &["one bridge", "1 bridge", "bridge", "single bridge"]),
    ("lookouts", &["four lookouts", "4 lookouts", "lookouts", "balconies"]),
    ("sbend", &["s bend", "sbend", "s curve", "s shape"]),
    ("stones", &["stepping stones", "stones", "nine islands", "9 islands"]),
    ("field", &["big field", "field", "big stage"]),
    ("alley", &["alley", "alleyway", "narrow stage"]),
];

/// The key of the ready stage that `words` (in any case, with or without "the" and "stage") are the name of.
pub fn spoken(words: &str) -> Option<&'static str> {
    let bare = words.to_lowercase().replace(['-', ','], " ");
    let bare: Vec<&str> = bare
        .split_whitespace()
        .skip_while(|w| matches!(*w, "the" | "a"))
        .collect();
    let whole = bare.join(" ");
    let less = whole.strip_suffix(" stage").unwrap_or(&whole);
    let is = |name: &&str| *name == whole || *name == less;
    SPOKEN
        .iter()
        .find(|(_, names)| names.iter().any(is))
        .map(|&(key, _)| key)
}

/// A ready stage's name, "plain" too; `None` for a key no stage has.
pub fn ready_name(key: &str) -> Option<&'static str> {
    if key == PLAIN_STAGE {
        Some(PLAIN_NAME)
    } else {
        ready(key).map(|r| r.name)
    }
}

/// One of the user's own stages.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OwnStage {
    /// What the user called it.
    pub name: String,
    /// Its rows (`#` floor, `=` bridge, `.` gap), the first at the back.
    pub rows: Vec<String>,
}

impl OwnStage {
    /// Its shape; or why it is none, in words.
    pub fn map(&self) -> Result<StageMap, String> {
        StageMap::parse(&self.rows).map_err(|e| e.0)
    }
}

/// The stage of a Stage Dive.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageChoice {
    /// The plain square, as big as the fight needs.
    #[default]
    Plain,
    /// One of the ready stages, by its key.
    Ready(String),
    /// One of the user's own, with its rows: the fight keeps it when the stage is changed or deleted later.
    Own(OwnStage),
}

impl StageChoice {
    /// The ready stage of `key`; "plain" is the plain square.
    pub fn of_key(key: &str) -> StageChoice {
        if key == PLAIN_STAGE {
            StageChoice::Plain
        } else {
            StageChoice::Ready(key.to_string())
        }
    }

    /// Its word in a fight file.
    pub fn word(&self) -> &str {
        match self {
            StageChoice::Plain => PLAIN_STAGE,
            StageChoice::Ready(key) => key,
            StageChoice::Own(_) => OWN_STAGE,
        }
    }

    /// Its name as the desk shows it: "The big field", or what the user called it.
    pub fn name(&self) -> &str {
        match self {
            StageChoice::Plain => PLAIN_NAME,
            StageChoice::Ready(key) => ready_name(key).unwrap_or(key),
            StageChoice::Own(own) if own.name.is_empty() => "A stage of your own",
            StageChoice::Own(own) => &own.name,
        }
    }

    /// Its shape for `heads` fighters; or why there is none, in words.
    pub fn map(&self, heads: usize) -> Result<StageMap, String> {
        let rows: &[String] = match self {
            StageChoice::Own(own) => &own.rows,
            _ => &[],
        };
        let pick = Pick::from_words(self.word(), rows).map_err(|e| e.0)?;
        Ok(pick.map(heads))
    }

    /// Whether `heads` fighters can fight on it.
    pub fn takes(&self, heads: usize) -> bool {
        self.map(heads).is_ok_and(|map| map.check(heads).is_ok())
    }
}

/// The fighters (roster keys) this stage helps the most, one on one. None are known for one of the user's own.
pub fn liked(stage: &StageChoice) -> &'static [&'static str] {
    // the table's lists live as long as the app
    static NOBODY: [&str; 0] = [];
    match stage {
        StageChoice::Own(_) => &NOBODY,
        StageChoice::Plain => table::most(PLAIN_STAGE),
        StageChoice::Ready(key) => table::most(key),
    }
}

/// [`bf_dive::tuning::likes`] as lists that can be handed out.
mod table {
    use std::collections::BTreeMap;
    use std::sync::OnceLock;

    pub fn most(key: &str) -> &'static [&'static str] {
        static MOST: OnceLock<BTreeMap<&'static str, [&'static str; 3]>> = OnceLock::new();
        let all = MOST.get_or_init(|| {
            (super::MENU.iter())
                .filter_map(|&(key, _)| Some((key, bf_dive::tuning::likes(key)?.0)))
                .collect()
        });
        all.get(key).map_or(&[], |names| names)
    }
}

/// The keys of the ready stages with a shape of their own that `heads` fighters can fight on (never the plain square).
pub fn shapes_for(heads: usize) -> Vec<&'static str> {
    that_fit(heads).into_iter().map(|r| r.key).collect()
}

/// The user's own stages and the stage menu's switch, as `config/stages.toml` keeps them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StageBook {
    /// "Surprise me for every new fight".
    pub surprise: bool,
    /// The user's stages, the newest last.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<OwnStage>,
}

/// Whether two stage names are the same to a reader.
fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl StageBook {
    /// The stage called `name`, a ready one or one of the user's.
    pub fn called(&self, name: &str) -> Option<StageChoice> {
        let ready = MENU.iter().find(|&&(key, _)| ready_name(key) == Some(name));
        ready
            .map(|&(key, _)| StageChoice::of_key(key))
            .or_else(|| self.get(name).cloned().map(StageChoice::Own))
    }

    /// The user's stage called `name`.
    pub fn get(&self, name: &str) -> Option<&OwnStage> {
        self.stages.iter().find(|s| same(&s.name, name))
    }

    /// Why a stage can't be called `name`, in words; `now` is what it is called already.
    pub fn refused(&self, name: &str, now: Option<&str>) -> Option<&'static str> {
        let taken = |s: &OwnStage| same(&s.name, name) && !now.is_some_and(|now| same(now, &s.name));
        if name.trim().is_empty() {
            Some("Give your stage a name.")
        } else if name.trim().chars().count() > NAME_MAX {
            Some("This name is too long.")
        } else if self.stages.iter().any(taken) {
            Some("You already have a stage with this name.")
        } else if MENU
            .iter()
            .any(|&(key, _)| ready_name(key).is_some_and(|n| same(n, name)))
        {
            Some("One of the ready stages has this name.")
        } else {
            None
        }
    }

    /// A name nothing has yet: "My stage", then "My stage 2".
    pub fn free_name(&self) -> String {
        (1..)
            .map(|n| {
                if n == 1 {
                    "My stage".to_string()
                } else {
                    format!("My stage {n}")
                }
            })
            .find(|name| self.refused(name, None).is_none())
            .expect("there is always a next number")
    }

    /// Keeps `rows` as the stage called `name`, in place of the one called `now` when there is one.
    pub fn keep(&mut self, name: &str, rows: Vec<String>, now: Option<&str>) {
        let stage = OwnStage {
            name: name.trim().to_string(),
            rows,
        };
        match now.and_then(|now| self.stages.iter().position(|s| same(&s.name, now))) {
            Some(i) => self.stages[i] = stage,
            None => self.stages.push(stage),
        }
    }

    /// Deletes the stage called `name`.
    pub fn delete(&mut self, name: &str) {
        self.stages.retain(|s| !same(&s.name, name));
    }
}

#[cfg(test)]
mod tests {
    use bf_dive::stage::READY;

    use super::*;

    fn rows(rows: &[&str]) -> Vec<String> {
        rows.iter().map(|r| (*r).to_string()).collect()
    }

    /// The menu has the plain square and every ready stage, once each.
    #[test]
    fn the_menu_has_every_ready_stage() {
        let keys: Vec<&str> = MENU.iter().map(|&(key, _)| key).collect();
        assert_eq!(keys.len(), READY.len() + 1);
        for r in READY {
            assert_eq!(keys.iter().filter(|&&k| k == r.key).count(), 1, "{}", r.key);
            assert_eq!(StageChoice::of_key(r.key).name(), r.name);
            assert_eq!(StageChoice::of_key(r.key).map(6).unwrap(), r.map());
        }
        assert_eq!(StageChoice::of_key("plain"), StageChoice::Plain);
        assert_eq!(
            [2, 4, 6].map(|heads| StageChoice::Plain.map(heads).unwrap().w()),
            [5, 6, 7]
        );
        assert_eq!(liked(&StageChoice::Plain).len(), 3);
        assert_eq!(liked(&StageChoice::of_key("field")).len(), 3);
    }

    /// Every ready stage has words of its own, its name's among them.
    #[test]
    fn every_ready_stage_can_be_asked_for() {
        for (key, _) in MENU {
            let name = ready_name(key).unwrap();
            assert_eq!(spoken(name), Some(key), "{name}");
            assert_eq!(spoken(&name.to_uppercase()), Some(key), "{name}");
        }
        for (i, (key, names)) in SPOKEN.iter().enumerate() {
            assert_eq!(*key, MENU[i].0);
            for name in *names {
                assert_eq!(spoken(name), Some(*key), "{name}");
                assert_eq!(spoken(&format!("the {name}")), Some(*key), "{name}");
            }
        }
        assert_eq!(spoken("the club stage"), Some("club"));
        assert_eq!(spoken("the moon"), None);
        assert_eq!(spoken(""), None);
    }

    #[test]
    fn a_stage_that_is_gone_is_said_in_words() {
        let gone = StageChoice::of_key("volcano");
        assert_eq!(gone.name(), "volcano");
        assert_eq!(gone.map(6), Err("there is no stage called \"volcano\"".to_string()));
        assert!(!gone.takes(6));
        assert!(liked(&gone).is_empty());
    }

    #[test]
    fn the_book_keeps_names_apart() {
        let mut book = StageBook::default();
        assert_eq!(book.free_name(), "My stage");
        book.keep("  Two rooms ", rows(&["###", "###"]), None);
        assert_eq!(book.stages[0].name, "Two rooms");
        assert!(book.refused("two ROOMS", None).is_some());
        assert_eq!(book.refused("two ROOMS", Some("Two rooms")), None, "its own name");
        assert!(book.refused("The Pit", None).is_some(), "a ready stage's name");
        assert!(book.refused("  ", None).is_some());
        assert!(book.refused(&"x".repeat(NAME_MAX + 1), None).is_some());

        book.keep("My stage", rows(&["####"]), None);
        assert_eq!(book.free_name(), "My stage 2");
        // saved over under a new name: the same place in the list
        book.keep("One room", rows(&["##", "##"]), Some("Two rooms"));
        assert_eq!(
            book.stages.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            ["One room", "My stage"]
        );
        book.delete("one room");
        assert_eq!(book.stages.len(), 1);
        assert!(book.get("MY STAGE").is_some());
    }

    #[test]
    fn the_book_saves_and_loads() {
        let mut book = StageBook {
            surprise: true,
            ..StageBook::default()
        };
        book.keep("Ring", rows(&["####", "#..#", "#==#"]), None);
        let toml = toml::to_string(&book).unwrap();
        assert_eq!(toml::from_str::<StageBook>(&toml).unwrap(), book);
        assert_eq!(toml::from_str::<StageBook>("").unwrap(), StageBook::default());
    }
}
