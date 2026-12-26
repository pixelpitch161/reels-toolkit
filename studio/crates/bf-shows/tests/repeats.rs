//! No special fires its fighter's ordinary attack again, bigger, twice or beside a dome: of what an ordinary attack is
//! drawn with, a special of the same fighter runs less than seven tenths. (An arrow, a cow or a goose that all four share
//! is about half.) It reads the shows' own text: which of its functions each attack calls, and how long those are.

use std::collections::{BTreeMap, BTreeSet};

/// The most of its ordinary attack's drawing that a special may run again.
const AGAIN: f64 = 0.7;

/// The functions of a show's file by their names, and the attacks' own, as its table names them.
struct Read {
    functions: BTreeMap<String, Vec<String>>,
    acts: BTreeMap<&'static str, String>,
}

/// A name of a function from the start of `text`.
fn word(text: &str) -> &str {
    let end = text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
    &text[..end.unwrap_or(text.len())]
}

fn read(text: &str) -> Read {
    let lines: Vec<String> = (text.lines())
        .map(|line| line.split("//").next().unwrap_or("").to_string())
        .collect();
    let mut functions = BTreeMap::new();
    let mut acts = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        let start = line.trim_start_matches("pub(super) ").trim_start_matches("const ");
        if let Some(name) = start.strip_prefix("fn ") {
            let body = lines[i..].iter().take_while(|line| *line != "}").cloned().collect();
            functions.insert(word(name).to_string(), body);
        }
        for act in ["ordinary", "lv2", "lv3", "low"] {
            let set = line
                .trim_start()
                .strip_prefix(act)
                .and_then(|rest| rest.strip_prefix(": Act::new("));
            if let Some(name) = set {
                acts.insert(act, word(name).to_string());
            }
        }
    }
    Read { functions, acts }
}

impl Read {
    /// The functions that `from` calls, itself and what these call among them.
    fn runs(&self, from: &str) -> BTreeSet<&str> {
        let mut runs = BTreeSet::new();
        let mut open: Vec<&str> = self
            .functions
            .keys()
            .map(String::as_str)
            .filter(|name| *name == from)
            .collect();
        while let Some(name) = open.pop() {
            if !runs.insert(name) {
                continue;
            }
            let body = self.functions[name].join("\n");
            open.extend(self.functions.keys().map(String::as_str).filter(|other| {
                body.match_indices(&format!("{other}(")).any(|(at, _)| {
                    let before = body[..at].chars().next_back();
                    before.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
                })
            }));
        }
        runs
    }

    fn long<'a>(&self, names: impl Iterator<Item = &'a &'a str>) -> f64 {
        names.map(|name| self.functions[*name].len() as f64).sum()
    }
}

#[test]
fn the_ordinary_attack_is_not_a_special() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/fighters");
    let (mut again, mut read_all) = (Vec::new(), 0);
    for file in std::fs::read_dir(folder).expect("the shows").flatten() {
        let text = std::fs::read_to_string(file.path()).expect("a show");
        let show = read(&text);
        let Some(ordinary) = show.acts.get("ordinary") else {
            continue;
        };
        read_all += 1;
        let ordinary = show.runs(ordinary);
        for (act, name) in show.acts.iter().filter(|(act, _)| **act != "ordinary") {
            let special = show.runs(name);
            let share = show.long(ordinary.intersection(&special)) / show.long(ordinary.iter());
            if share >= AGAIN {
                let file = file.file_name();
                again.push(format!(
                    "{file:?}, {act}: {:.0} % of the ordinary attack",
                    100.0 * share
                ));
            }
        }
    }
    assert!(read_all >= 45, "only {read_all} shows were read");
    assert!(
        again.is_empty(),
        "specials that are the ordinary attack again:\n{}",
        again.join("\n")
    );
}
