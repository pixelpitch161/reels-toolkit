//! Shared text formatters, so every screen writes names, counts and numbers the same way.

use bf_core::fightfile::Game;

use crate::model::draft::game_name;
use crate::model::roster::RosterEntry;

/// What the preview says when the PC has no sound output that works, or the one it had was lost: the transport, the
/// status bar and `open_audio` all use it.
pub const NO_DEVICE: &str = "No sound device was found, so the preview is silent.";

/// A roster name as shown, in sentence case: "BASS CLARINET" -> "Bass clarinet".
pub fn display_name(roster_name: &str) -> String {
    let lower = bf_core::roster::shown_name(roster_name).to_lowercase();
    let mut chars = lower.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A pair as every screen writes it: "Flute vs French horn".
pub fn pair(fighters: &[String; 2]) -> String {
    let [a, b] = fighters;
    format!("{} vs {}", display_name(a), display_name(b))
}

/// The moves whose names are not plain words in sentence case: a note, a letter, an abbreviation and proper names.
const MOVES_AS_WRITTEN: [&str; 5] = [
    "High C",
    "LFO",
    "Neither English nor a horn",
    "Press F",
    "River of Tuonela",
];

/// A move's name as shown, in sentence case: "DRUM ROLL" -> "Drum roll", "HIGH C" -> "High C".
pub fn move_name(name: &str) -> String {
    let written = MOVES_AS_WRITTEN.iter().find(|m| m.eq_ignore_ascii_case(name));
    written.map_or_else(|| display_name(name), |m| (*m).to_string())
}

/// A side of `balls` balls of the fighter shown as `name`, in sentence case: ("Tuba", 3) -> "Tubas".
pub fn team(name: &str, balls: usize) -> String {
    display_name(&bf_core::roster::team_name(&name.to_uppercase(), balls))
}

/// A count with a comma between thousands: 18240 -> "18,240".
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// A share as a whole percentage: 0.47 -> "47%".
pub fn percent(share: f64) -> String {
    format!("{:.0}%", share * 100.0)
}

/// A multiplier with two decimals: 2.0 -> "×2.00".
pub fn times(x: f64) -> String {
    format!("×{x:.2}")
}

/// Seconds with one decimal: 50.6 -> "50.6 s".
pub fn seconds(x: f64) -> String {
    format!("{x:.1} s")
}

/// A count and the word for it: (1, "video", "videos") -> "1 video". The count is written with [`thousands`].
pub fn plural(n: u64, one: &str, many: &str) -> String {
    format!("{} {}", thousands(n), if n == 1 { one } else { many })
}

/// How long something took, from its whole seconds: 24 -> "24 s", 324 -> "5 min 24 s", 3840 -> "1 h 4 min".
pub fn took(seconds: u64) -> String {
    let (hours, minutes, rest) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match (hours, minutes) {
        (0, 0) => format!("{rest} s"),
        (0, m) => format!("{m} min {rest} s"),
        (h, m) => format!("{} h {m} min", thousands(h)),
    }
}

/// What is missing while a Stage Dive has a spot that nobody has yet.
pub const EVERY_SPOT: &str = "Pick a fighter for every spot.";
/// What a fight file of the first Stage Dive is answered with.
pub const FIRST_DIVE: &str =
    "This is a fight of the old Stage Dive. Its rules are gone, so it can't be played any more.";

/// More than one of the instrument with this roster name: "Flutes", "Bari saxes", "Drums".
pub fn several(name: &str) -> String {
    let one = display_name(name);
    let lower = one.to_lowercase();
    if ["ss", "x", "sh", "ch"].iter().any(|end| lower.ends_with(end)) {
        format!("{one}es")
    } else if lower.ends_with('s') {
        one
    } else {
        format!("{one}s")
    }
}

/// A side of a fight by its fighters' roster names: "Flute" alone, "Flutes" for a team of them, "Flute's team" for a
/// mixed one.
pub fn side_name(side: &[impl AsRef<str>]) -> String {
    match side {
        [] => String::new(),
        [one] => display_name(one.as_ref()),
        [first, rest @ ..] if rest.iter().all(|n| n.as_ref() == first.as_ref()) => several(first.as_ref()),
        [first, ..] => format!("{}'s team", display_name(first.as_ref())),
    }
}

/// Several as one says them: "Flute", "Flute and Tuba", "Flute, Tuba and Harp".
pub fn list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_string(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// The engine's words as a sentence: "9 squares are too few" -> "9 squares are too few."
pub fn sentence(words: &str) -> String {
    let mut chars = words.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    let end = if words.ends_with(['.', '!', '?']) { "" } else { "." };
    format!("{first}{}{end}", chars.as_str())
}

/// The name of a match-up's folder and files: ["BASS CLARINET", "BASSOON"] -> "bass_clarinet_vs_bassoon".
pub fn folder_stem(names: &[String; 2]) -> String {
    let stem = |name: &str| name.to_lowercase().split_whitespace().collect::<Vec<_>>().join("_");
    format!("{}_vs_{}", stem(&names[0]), stem(&names[1]))
}

/// The name of a video's folder and files: the match-up's, its game when that is not Boxing, and its rematch number
/// when the two have met `rematches` times before in that game ("flute_vs_trombone_bar_fight_rematch_1").
pub fn video_name(names: &[String; 2], game: bf_core::fightfile::Game, rematches: u32) -> String {
    bf_export::video_name([&names[0], &names[1]], game, rematches)
}

/// A match-up as shown: ["FLUTE", "TROMBONE"] -> "Flute vs Trombone".
pub fn versus(names: &[String; 2]) -> String {
    format!("{} vs {}", display_name(&names[0]), display_name(&names[1]))
}

/// What a new fighter is until another game gets its moves.
const BOXING_ONLY: &str = "Boxing only for now";
/// The most fighters a line names; the rest are a number.
const NAMED: usize = 3;

/// Why a fight with the fighter `name` (its roster name) cannot be played as `game`, which has no moves for it, with
/// the two ways out: "Cornet has no Bar Fight moves yet, so it cannot play a Bar Fight. Pick another fighter, or set the
/// Mode to Boxing." The Desk, the queue, the autopilot and the engine all say it so. A new game adds its own words here.
pub fn no_moves(game: Game, name: &str) -> String {
    let who = display_name(name);
    match game {
        // (no fighter is without them: every new one goes to Boxing first)
        Game::Boxing => format!("{who} has no Boxing moves yet, so it cannot box. Pick another fighter."),
        Game::BarFight => format!(
            "{who} has no Bar Fight moves yet, so it cannot play a Bar Fight. Pick another fighter, or set the Mode to \
             Boxing."
        ),
        Game::StageDive => format!(
            "{who} has no Stage Dive moves yet, so it cannot play a Stage Dive. Pick another fighter, or set the Mode \
             to Boxing."
        ),
    }
}

/// Who `game` leaves out, by name, in one line: "Cornet is Boxing only for now.", "Cornet and Tuba are Boxing only for
/// now.", and for more than three "Cornet, Tuba, Oboe and 7 more are Boxing only for now." `None` for nobody.
pub fn left_out_by_name(fighters: &[&RosterEntry], game: Game) -> Option<String> {
    let names: Vec<&str> = fighters.iter().map(|f| f.display.as_str()).collect();
    let who = match &names[..] {
        [] => return None,
        few if few.len() <= NAMED => list(few),
        many => format!("{} and {} more", many[..NAMED].join(", "), many.len() - NAMED),
    };
    Some(left_out(&who, fighters, game))
}

/// How many `game` leaves out, in one line: "10 fighters are Boxing only for now." `None` for nobody.
pub fn left_out_by_number(fighters: &[&RosterEntry], game: Game) -> Option<String> {
    let n = fighters.len() as u64;
    (n > 0).then(|| left_out(&plural(n, "fighter", "fighters"), fighters, game))
}

/// "{who} are Boxing only for now.", for the `fighters` that `who` names. When some other game has moves for one of
/// them that would not be true, so the line says what `game` lacks: "{who} have no Bar Fight moves yet."
fn left_out(who: &str, fighters: &[&RosterEntry], game: Game) -> String {
    let one = fighters.len() == 1;
    if fighters.iter().all(|f| f.moves == [Game::Boxing]) {
        format!("{who} {} {BOXING_ONLY}.", if one { "is" } else { "are" })
    } else {
        format!(
            "{who} {} no {} moves yet.",
            if one { "has" } else { "have" },
            game_name(game)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(a: &str, b: &str) -> [String; 2] {
        [a.to_string(), b.to_string()]
    }

    #[test]
    fn the_wording_helpers() {
        assert_eq!(display_name("BASS CLARINET"), "Bass clarinet");
        assert_eq!(thousands(18240), "18,240");
        assert_eq!(percent(0.47), "47%");
        assert_eq!(times(2.0), "×2.00");
        assert_eq!(seconds(50.6), "50.6 s");
        assert_eq!(plural(1, "video", "videos"), "1 video");
        assert_eq!(
            folder_stem(&pair("BASS CLARINET", "BASSOON")),
            "bass_clarinet_vs_bassoon"
        );
        assert_eq!(versus(&pair("FLUTE", "TROMBONE")), "Flute vs Trombone");
        assert_eq!(sentence("9 squares are too few"), "9 squares are too few.");
        assert_eq!(list(&["Flute", "Tuba", "Harp"]), "Flute, Tuba and Harp");
    }

    /// A Stage Dive's sides by name: one of them, a team of one instrument, a mixed team.
    #[test]
    fn a_side_has_a_name() {
        for (one, more) in [
            ("FLUTE", "Flutes"),
            ("BARI SAX", "Bari saxes"),
            ("DRUMS", "Drums"),
            ("CONTRABASS", "Contrabasses"),
            ("BAGPIPES", "Bagpipes"),
        ] {
            assert_eq!(side_name(&[one, one, one]), more);
            assert_eq!(side_name(&[one]), display_name(one));
        }
        assert_eq!(side_name(&["FLUTE", "FLUTE", "TUBA"]), "Flute's team");
    }

    /// Moves and teams in sentence case, with the four names a plain sentence case would break.
    #[test]
    fn moves_and_teams_read_as_words() {
        for (name, shown) in [
            ("DRUM ROLL", "Drum roll"),
            ("Drum roll", "Drum roll"),
            ("HIGH C", "High C"),
            ("High C", "High C"),
            ("LFO", "LFO"),
            ("NEITHER ENGLISH NOR A HORN", "Neither English nor a horn"),
            ("PRESS F", "Press F"),
            ("RIVER OF TUONELA", "River of Tuonela"),
        ] {
            assert_eq!(move_name(name), shown);
        }
        for (name, balls, shown) in [
            ("Tuba", 3, "Tubas"),
            ("Tuba", 1, "Tuba"),
            ("French horn", 2, "French horns"),
            ("Mic", 4, "Mics"),
            ("Contrabass", 2, "Contrabasses"),
            ("Drums", 3, "Drums"),
            ("Sub-contrabass sax", 3, "Sub-contrabass saxes"),
        ] {
            assert_eq!(team(name, balls), shown);
        }
    }

    /// A game that has no moves for a fighter: why, with the two ways out, and the short lines of the lists. The owner's
    /// words are "Boxing only for now"; they are said of a fighter only while Boxing is the one game it is in.
    #[test]
    fn a_fighter_without_moves_is_said_in_plain_words() {
        assert_eq!(
            no_moves(Game::BarFight, "BASS CLARINET"),
            "Bass clarinet has no Bar Fight moves yet, so it cannot play a Bar Fight. Pick another fighter, or set the \
             Mode to Boxing."
        );
        // by its shown name, never its roster name
        assert_eq!(
            no_moves(Game::StageDive, "VOICE"),
            "Mic has no Stage Dive moves yet, so it cannot play a Stage Dive. Pick another fighter, or set the Mode to \
             Boxing."
        );
        let mut r = crate::seam::sample::roster();
        let new = ["FLUTE", "TUBA", "OBOE", "HORN", "PIANO"];
        crate::seam::sample::boxing_only(&mut r, &new);
        let some = |names: &[&str]| -> Vec<&RosterEntry> {
            let find = |name: &&str| r.fighters.iter().find(|f| f.name == **name).unwrap();
            names.iter().map(find).collect()
        };
        let named = |names: &[&str]| left_out_by_name(&some(names), Game::BarFight);
        assert_eq!(named(&[]), None);
        assert_eq!(named(&new[..1]).as_deref(), Some("Flute is Boxing only for now."));
        assert_eq!(
            named(&new[..2]).as_deref(),
            Some("Flute and Tuba are Boxing only for now.")
        );
        assert_eq!(
            named(&new[..3]).as_deref(),
            Some("Flute, Tuba and Oboe are Boxing only for now.")
        );
        assert_eq!(
            named(&new).as_deref(),
            Some("Flute, Tuba, Oboe and 2 more are Boxing only for now.")
        );
        let number = |names: &[&str]| left_out_by_number(&some(names), Game::BarFight);
        assert_eq!(number(&[]), None);
        assert_eq!(number(&new[..1]).as_deref(), Some("1 fighter is Boxing only for now."));
        assert_eq!(number(&new).as_deref(), Some("5 fighters are Boxing only for now."));
        // one that Bar Fight has moves for is not Boxing only, though Stage Dive has none: the line says what is lacking
        let mut mic = r.fighters.iter().find(|f| f.name == "TUBA").unwrap().clone();
        mic.display = "Mic".to_string();
        mic.moves = vec![Game::Boxing, Game::BarFight];
        let flute = r.fighters.iter().find(|f| f.name == "FLUTE").unwrap();
        assert_eq!(
            left_out_by_name(&[&mic], Game::StageDive).as_deref(),
            Some("Mic has no Stage Dive moves yet.")
        );
        assert_eq!(
            left_out_by_name(&[flute, &mic], Game::StageDive).as_deref(),
            Some("Flute and Mic have no Stage Dive moves yet.")
        );
        // a fighter with moves in a game that is not Boxing is not Boxing only: this one has none for it
        let mut trumpet = r.fighters.iter().find(|f| f.name == "TRUMPET").unwrap().clone();
        trumpet.moves = vec![Game::BarFight];
        assert_eq!(
            left_out_by_name(&[&trumpet], Game::Boxing).as_deref(),
            Some("Trumpet has no Boxing moves yet.")
        );
        assert_eq!(
            left_out_by_number(&[&trumpet, &trumpet], Game::Boxing).as_deref(),
            Some("2 fighters have no Boxing moves yet.")
        );
    }

    #[test]
    fn the_wording_helpers_at_their_edges() {
        assert_eq!(display_name("FLUTE"), "Flute");
        assert_eq!(display_name("HORN"), "French horn");
        assert_eq!(
            super::pair(&["ALTO SAX", "HORN"].map(String::from)),
            "Alto sax vs French horn"
        );
        assert_eq!(display_name("ALTO SAX"), "Alto sax");
        assert_eq!(display_name(""), "");
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000), "1,000");
        assert_eq!(thousands(3_000), "3,000");
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(percent(0.0), "0%");
        assert_eq!(percent(1.0), "100%");
        assert_eq!(percent(0.6), "60%");
        assert_eq!(times(0.4), "×0.40");
        assert_eq!(times(12.0), "×12.00");
        assert_eq!(seconds(49.0), "49.0 s");
        assert_eq!(plural(0, "video", "videos"), "0 videos");
        assert_eq!(plural(2, "video", "videos"), "2 videos");
        assert_eq!(plural(3_000, "fight", "fights"), "3,000 fights");
        assert_eq!(folder_stem(&pair("TUBA", "BASS DRUM")), "tuba_vs_bass_drum");
        assert_eq!(versus(&pair("ALTO SAX", "TENOR SAX")), "Alto sax vs Tenor sax");
        assert_eq!(versus(&pair("TUBA", "BASS DRUM")), "Tuba vs Bass drum");
    }
}
