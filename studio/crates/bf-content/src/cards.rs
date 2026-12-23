//! What the interface shows about fighters and themes (Task 26): the roster's sections in score order, the corner
//! card and the music text of each ported fighter, each theme's card, the words for each pair rule, and note names.
//!
//! Every text is the interface reference's own (sections 5.1 and 5.4).

use crate::themes::{self, PORTED_THEMES, Preset};

/// A section of the band, as the roster groups its fighters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Woodwinds,
    Brass,
    Strings,
    Keys,
    Percussion,
    /// What fits no section of the band, such as the Voice.
    Misc,
}

/// What the Match-up corner card and the Music screen say about a ported fighter.
#[derive(Debug, PartialEq)]
pub struct FighterCard {
    /// The weapon's name, such as "Snake charmer".
    pub weapon: &'static str,
    /// The paragraph under the weapon's name.
    pub text: &'static str,
    /// The line under each ability's name: unlock 1 (LV2), unlock 2 (LV3), low (LOW).
    pub abilities: [&'static str; 3],
    /// The colour's name, such as "Silver".
    pub colour: &'static str,
    /// What it usually plays, such as "Melody".
    pub usually_plays: &'static str,
    /// The Music screen's title line, such as "Flute, the charmer".
    pub music_title: &'static str,
    /// The Music screen's line under it.
    pub music_text: &'static str,
    /// Whether it has a bass part (the other fighter then takes the melody).
    pub can_play_bass: bool,
    /// Its emoji, for the caption drafts.
    pub emoji: &'static str,
    /// Its own tags, for the caption drafts.
    pub tags: &'static [&'static str],
}

/// What the interface says about a theme (each theme's card lives in its own folder, `themes/<name>/mod.rs`).
#[derive(Debug, PartialEq)]
pub struct ThemeCard {
    /// Its name as shown, such as "Big top".
    pub display: &'static str,
    /// The line beside the theme picker.
    pub text: &'static str,
    /// Its key's note name, such as "E" (its first preset's).
    pub key: &'static str,
    /// Its scale's name, such as "harmonic minor".
    pub scale: &'static str,
    /// The chord loops it has, 4 or 8 chords each.
    pub chord_loops: &'static [&'static [&'static str]],
    /// The kit configs it ships with (Table S4 of the milestone 3 plan): their tempo, key and chords.
    pub presets: &'static [Preset],
    /// The fewest and the most bars it can fill 61 s with.
    pub bars: (u32, u32),
}

/// Every roster fighter in score order, with its section.
const SCORE: [(&str, Section); 60] = [
    ("FLUTE", Section::Woodwinds),
    ("OBOE", Section::Woodwinds),
    ("ENGLISH HORN", Section::Woodwinds),
    ("BASS OBOE", Section::Woodwinds),
    ("CLARINET", Section::Woodwinds),
    ("ALTO CLARINET", Section::Woodwinds),
    ("BASS CLARINET", Section::Woodwinds),
    ("CONTRA-ALTO CLARINET", Section::Woodwinds),
    ("CONTRABASS CLARINET", Section::Woodwinds),
    ("CONTRABASSOON", Section::Woodwinds),
    ("BASSOON", Section::Woodwinds),
    ("SARRUSOPHONE", Section::Woodwinds),
    ("ALTO SAX", Section::Woodwinds),
    ("SOPRANO SAX", Section::Woodwinds),
    ("TENOR SAX", Section::Woodwinds),
    ("BARI SAX", Section::Woodwinds),
    ("BASS SAX", Section::Woodwinds),
    ("SUB-CONTRABASS SAX", Section::Woodwinds),
    ("SOPRILLO SAX", Section::Woodwinds),
    ("BAGPIPES", Section::Woodwinds),
    ("PICCOLO", Section::Woodwinds),
    ("BASS RECORDER", Section::Woodwinds),
    ("BASS FLUTE", Section::Woodwinds),
    ("TRUMPET", Section::Brass),
    ("CORNET", Section::Brass),
    ("FLUGELHORN", Section::Brass),
    ("HORN", Section::Brass),
    ("MELLOPHONE", Section::Brass),
    ("TROMBONE", Section::Brass),
    ("BASS TRUMPET", Section::Brass),
    ("BASS TROMBONE", Section::Brass),
    ("BARITONE HORN", Section::Brass),
    ("EUPHONIUM", Section::Brass),
    ("OPHICLEIDE", Section::Brass),
    ("CIMBASSO", Section::Brass),
    ("TUBA", Section::Brass),
    ("SOUSAPHONE", Section::Brass),
    ("VIOLIN", Section::Strings),
    ("VIOLA", Section::Strings),
    ("CELLO", Section::Strings),
    ("CONTRABASS", Section::Strings),
    ("OCTOBASS", Section::Strings),
    ("HARP", Section::Strings),
    ("ACOUSTIC", Section::Strings),
    ("UKULELE", Section::Strings),
    ("ELECTRIC", Section::Strings),
    ("BASS GUITAR", Section::Strings),
    ("PIANO", Section::Keys),
    ("ORGAN", Section::Keys),
    ("ACCORDION", Section::Keys),
    ("SYNTH", Section::Keys),
    ("TURNTABLES", Section::Percussion),
    ("DRUMS", Section::Percussion),
    ("MARIMBA", Section::Percussion),
    ("GLOCKENSPIEL", Section::Percussion),
    ("VIBRAPHONE", Section::Percussion),
    ("TIMPANI", Section::Percussion),
    ("SNARE DRUM", Section::Percussion),
    ("BASS DRUM", Section::Percussion),
    ("VOICE", Section::Misc),
];

/// The tags both ported fighters carry.
const BAND_TAGS: [&str; 2] = ["#bandkids", "#marchingband"];

/// The weapon and its abilities are the reworked Flute's (its second form,
/// `docs/studio/2026-12-09-flute-rework-design.md`), the one a new fight gets.
pub(crate) static FLUTE: FighterCard = FighterCard {
    weapon: "Snake charmer",
    text: "A trapper: it circles the enemy and every four beats throws a basket into its path, three on the floor at \
           most. A cobra rears for a beat when the enemy comes within its reach, locks its aim, and bites along that \
           line. A small cobra rides on the Flute and bites whoever touches it.",
    abilities: [
        "Blowpipe: it stands still and blows 16 snake darts in 4 beats, one on every sixteenth note",
        "The cobras leave their baskets and ring the enemy for 3 beats, then all strike inward at once",
        "A king cobra bursts out of the floor for 8 beats, with a longer reach and a far harder bite, below 250 HP",
    ],
    colour: "Silver",
    usually_plays: "Melody",
    music_title: "Flute, the charmer",
    music_text: "High and ornamented. Runs of eighths that fall back to the home note.",
    can_play_bass: false,
    emoji: "\u{1FA88}",
    tags: &BAND_TAGS,
};

/// The weapon and its abilities are the reworked Trombone's (its second form,
/// `docs/studio/2026-12-23-trombone-rework-design.md`), the one a new fight gets.
pub(crate) static TROMBONE: FighterCard = FighterCard {
    weapon: "Giant paintbrush",
    text: "An artist whose brush has a trombone slide for a handle. In four beats it turns the wrong way, paints the \
           enemy, thinks about it, and knocks it across the ring with the other end. The enemy's flight is the next \
           stroke of its painting, and every third one bounces rope to rope to rope.",
    abilities: [
        "It dips the enemy in blue and draws a sad face across the ring with it, a stroke on each of the four sad notes",
        "It paints a hole and drags it under the enemy, which falls through the floor and comes down from the top",
        "It paints a tunnel, throws the enemy against it and walks in itself, and a real train comes out, below 250 HP",
    ],
    colour: "Mint",
    usually_plays: "Bass",
    music_title: "Trombone, the slide",
    music_text: "Smears up into notes, oom-pah struts, low fanfares.",
    can_play_bass: true,
    // The series uses the trumpet: there is no trombone emoji.
    emoji: "\u{1F3BA}",
    tags: &BAND_TAGS,
};

/// The section a roster fighter sits in, or `None` for a name that is not in the roster.
pub fn section(name: &str) -> Option<Section> {
    SCORE.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}

/// Every roster fighter once, in score order (woodwinds, brass, strings, keys, percussion, then misc).
pub fn shown_order() -> Vec<&'static str> {
    SCORE.iter().map(|(n, _)| *n).collect()
}

/// The card of a fighter whose card is written (each in its own folder: `fighters/<slug>/card.rs`, the two
/// milestone 1 fighters' here), or `None` for any other name.
pub fn card(name: &str) -> Option<&'static FighterCard> {
    crate::fighters::card(name)
}

/// The card of a theme the app offers (by its name in a fight file, one of [`crate::theme_names`]), or `None` for
/// any other name.
pub fn theme_card(name: &str) -> Option<&'static ThemeCard> {
    if !PORTED_THEMES.contains(&name) {
        return None;
    }
    themes::theme(name).map(|t| t.card)
}

/// What a pair rule does, in words, or `None` for a rule this app has no words for.
pub fn pair_rule_text(key: &str) -> Option<&'static str> {
    match key {
        "swat_cobras" => Some("A live lance knocks a risen cobra flat."),
        "swat_shells" => Some("A live lance knocks a falling shell out of the air."),
        "swallow_rollers" => Some("The bell can swallow a rolling drum."),
        _ => None,
    }
}

/// A MIDI note's name with its octave, sharps for the black keys: 72 is "C5", 61 is "C#4".
pub fn note_name(midi: i32) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let octave = i64::from(midi.div_euclid(12)) - 1;
    // rem_euclid of 12 is always 0 to 11
    let pitch = NAMES[midi.rem_euclid(12) as usize];
    format!("{pitch}{octave}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PORTED, roster, theme_names};

    #[test]
    fn every_offered_fighter_has_a_section() {
        // the fighters the app offers (the roster's older ten are not offered until their ports)
        let r: Vec<_> = roster().iter().filter(|f| PORTED.contains(&f.name.as_str())).collect();
        assert_eq!(r.len(), PORTED.len());
        for f in &r {
            assert!(section(&f.name).is_some(), "{} has no section", f.name);
        }
        let order = shown_order();
        assert_eq!(order.len(), PORTED.len());
        for f in &r {
            assert_eq!(order.iter().filter(|n| **n == f.name).count(), 1, "{}", f.name);
        }
        assert_eq!(&order[..2], &["FLUTE", "OBOE"]);
        assert_eq!(order.last(), Some(&"VOICE"));
        // sections come in order, each in one block
        let sections: Vec<Section> = order.iter().filter_map(|n| section(n)).collect();
        let mut blocks = sections.clone();
        blocks.dedup();
        assert_eq!(
            blocks,
            [
                Section::Woodwinds,
                Section::Brass,
                Section::Strings,
                Section::Keys,
                Section::Percussion,
                Section::Misc
            ]
        );
    }

    /// A card tells of the fight the app makes today: 1000 HP (`FightFile::hp_shown`), so the last move comes below
    /// 250 of them, the engine's 25.
    #[test]
    fn every_card_counts_hp_as_a_new_fight_shows_it() {
        let mut ff = crate::starter("FLUTE", "TROMBONE").expect("a fight");
        let edition = bf_core::event::Value::Int(bf_core::fightfile::REWORK);
        ff.pair_rules.insert("rework".to_string(), edition);
        let mark = format!("below {:.0} HP", 25.0 * ff.hp_shown());
        assert_eq!(mark, "below 250 HP");
        let wrong: Vec<&str> = PORTED
            .into_iter()
            .filter(|name| {
                let c = card(name).expect("a card");
                let told = [c.text, c.abilities[0], c.abilities[1]];
                !c.abilities[2].contains(&mark) || told.iter().any(|t| t.contains(" HP"))
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn ported_fighters_have_cards() {
        for name in PORTED {
            assert!(card(name).is_some(), "{name} has no card");
        }
        // the two band fighters carry the band's tags
        for name in ["FLUTE", "TROMBONE"] {
            assert_eq!(card(name).expect(name).tags, ["#bandkids", "#marchingband"], "{name}");
        }
        let flute = card("FLUTE").expect("flute");
        assert_eq!(flute.weapon, "Snake charmer");
        // its card is the reworked Flute's: the trapper, and what its three moves do now
        assert!(flute.text.starts_with("A trapper: ") && flute.text.contains("throws a basket"));
        assert!(flute.abilities[0].starts_with("Blowpipe: ") && flute.abilities[0].contains("16 snake darts"));
        assert!(flute.abilities[1].contains("ring the enemy for 3 beats"));
        assert!(flute.abilities[2].starts_with("A king cobra") && flute.abilities[2].ends_with("below 250 HP"));
        assert_eq!((flute.colour, flute.usually_plays), ("Silver", "Melody"));
        assert_eq!(flute.music_title, "Flute, the charmer");
        assert_eq!(
            flute.music_text,
            "High and ornamented. Runs of eighths that fall back to the home note."
        );
        assert!(!flute.can_play_bass);
        assert_eq!(flute.emoji, "\u{1FA88}");

        let trombone = card("TROMBONE").expect("trombone");
        assert_eq!(trombone.weapon, "Giant paintbrush");
        assert!(
            trombone
                .text
                .starts_with("An artist whose brush has a trombone slide for a handle.")
        );
        assert!(trombone.abilities[2].ends_with("a real train comes out, below 250 HP"));
        assert_eq!((trombone.colour, trombone.usually_plays), ("Mint", "Bass"));
        assert_eq!(trombone.music_title, "Trombone, the slide");
        assert_eq!(
            trombone.music_text,
            "Smears up into notes, oom-pah struts, low fanfares."
        );
        assert!(trombone.can_play_bass);
        assert_eq!(trombone.emoji, "\u{1F3BA}");

        // the ranges the corner cards show come from the roster's registers
        for (name, range) in [("FLUTE", "C5 to A6"), ("TROMBONE", "E2 to F4")] {
            let f = roster().iter().find(|f| f.name == name).expect("in the roster");
            let (lo, hi) = f.register;
            assert_eq!(format!("{} to {}", note_name(lo), note_name(hi)), range);
        }
    }

    /// Every written card, in the interface's style: each text says something, starts in upper case (or a digit)
    /// and does not shout; it has an emoji and its own hashtags, one lower-case word each. A few fighters' own facts
    /// sit in the tables below.
    #[test]
    fn every_card_is_written() {
        let mut seen = 0;
        for f in roster() {
            let name = f.name.as_str();
            let Some(c) = card(name) else { continue };
            seen += 1;
            let texts = [
                c.weapon,
                c.text,
                c.abilities[0],
                c.abilities[1],
                c.abilities[2],
                c.colour,
                c.usually_plays,
                c.music_title,
                c.music_text,
            ];
            for text in texts {
                assert!(!text.trim().is_empty(), "{name}: an empty text");
                assert!(
                    !text.starts_with(char::is_lowercase),
                    "{name}: {text:?} starts in lower case"
                );
                assert_ne!(text, text.to_uppercase(), "{name}: {text:?} shouts");
            }
            assert!(!c.emoji.is_empty(), "{name} has no emoji");
            assert!(!c.tags.is_empty(), "{name} has no tags");
            for tag in c.tags {
                assert!(
                    tag.len() > 1
                        && tag.starts_with('#')
                        && !tag.contains(char::is_whitespace)
                        && *tag == tag.to_lowercase(),
                    "{name}: {tag:?}"
                );
            }
        }
        assert!(seen >= PORTED.len(), "only {seen} cards");
        // who carries a bass line
        for (name, bass) in [
            ("ACOUSTIC", false),
            ("BARITONE HORN", false),
            ("BASS CLARINET", true),
            ("BASS DRUM", false),
            ("BASS TROMBONE", true),
            ("BASS TRUMPET", true),
            ("CELLO", false),
            ("CIMBASSO", true),
            ("CLARINET", false),
            ("CONTRABASS", true),
            ("ELECTRIC", false),
            ("ENGLISH HORN", false),
            ("EUPHONIUM", false),
            ("HORN", false),
            ("OBOE", false),
            ("SOPRILLO SAX", false),
            ("SOUSAPHONE", true),
            ("SUB-CONTRABASS SAX", true),
            ("SYNTH", false),
            ("TENOR SAX", false),
            ("TUBA", true),
            ("VIOLA", false),
        ] {
            assert_eq!(card(name).expect(name).can_play_bass, bass, "{name}");
        }
        // abilities named on the card
        for (name, i, start) in [
            ("HORN", 2, "Flashover: "),
            ("PICCOLO", 0, "Birdsong: "),
            ("PICCOLO", 1, "Echo canon: "),
            ("PICCOLO", 2, "The shattered floor: "),
        ] {
            assert!(
                card(name).expect(name).abilities[i].starts_with(start),
                "{name}: {start}"
            );
        }
        assert_eq!(card("PICCOLO").expect("piccolo").weapon, "Bank shot");
    }

    #[test]
    fn every_theme_has_a_card() {
        // every offered theme's card is filled in: a name, words, a key and scale, a tempo range, and every chord
        // loop (its own and its presets') of 4 or 8 chords
        for name in theme_names() {
            let t = theme_card(name).unwrap_or_else(|| panic!("{name} has no card"));
            assert!(!t.display.is_empty() && !t.text.is_empty(), "{name}");
            assert!(!t.key.is_empty() && !t.scale.is_empty(), "{name}");
            assert!(0 < t.bars.0 && t.bars.0 <= t.bars.1, "{name}: {:?}", t.bars);
            assert!(!t.chord_loops.is_empty(), "{name} has no chord loop");
            for l in t
                .chord_loops
                .iter()
                .copied()
                .chain(t.presets.iter().map(|p| p.chord_loop))
            {
                assert!([4, 8].contains(&l.len()), "{name}: {l:?}");
            }
        }
        let mut shown: Vec<&str> = theme_names().iter().map(|n| theme_card(n).unwrap().display).collect();
        shown.sort_unstable();
        shown.dedup();
        assert_eq!(shown.len(), theme_names().len(), "two themes show the same name");
        let t = theme_card("big_top").expect("the big top");
        assert_eq!(t.display, "Big top");
        assert_eq!(
            t.text,
            "A sinister circus in a minor key. Leaves the bass and the top line to the fighters."
        );
        assert_eq!((t.key, t.scale), ("E", "harmonic minor"));
        let loops: Vec<&[&str]> = t.chord_loops.to_vec();
        assert_eq!(loops, [&["Em", "Am", "B7", "Em", "C", "Am", "B7", "B7"][..]]);
        assert_eq!(t.bars, (24, 42));
        // its presets are the kit configs that play it; every loop is 4 or 8 chords
        let configs: Vec<&str> = t.presets.iter().map(|p| p.config).collect();
        assert_eq!(
            configs,
            [
                "examples/flute_vs_trombone",
                "examples/trombone_vs_tuba",
                "examples/bassclarinet_vs_euphonium"
            ]
        );
        for l in t
            .chord_loops
            .iter()
            .copied()
            .chain(t.presets.iter().map(|p| p.chord_loop))
        {
            assert!([4, 8].contains(&l.len()), "{l:?}");
        }
        // a kit theme that is not offered yet has no card (whichever are left; once every theme is offered, a name the
        // registry does not know stands in, so the check never passes on nothing)
        let unoffered: Vec<&str> = themes::all_themes()
            .iter()
            .map(|t| t.name)
            .filter(|n| !PORTED_THEMES.contains(n))
            .collect();
        if unoffered.is_empty() {
            assert!(themes::theme("not_a_kit_theme").is_none());
            assert!(theme_card("not_a_kit_theme").is_none());
        }
        for name in unoffered {
            assert!(themes::theme(name).is_some(), "{name}");
            assert!(theme_card(name).is_none(), "{name} has a card but is not offered");
        }
        for name in ["", "polka", "Big top", "big top"] {
            assert!(theme_card(name).is_none(), "{name:?}");
        }
    }

    #[test]
    fn pair_rules_have_words() {
        assert_eq!(
            pair_rule_text("swat_cobras"),
            Some("A live lance knocks a risen cobra flat.")
        );
        assert_eq!(pair_rule_text(""), None);
        assert_eq!(pair_rule_text("swat cobras"), None);
        assert_eq!(
            pair_rule_text("swat_shells"),
            Some("A live lance knocks a falling shell out of the air.")
        );
        assert_eq!(
            pair_rule_text("swallow_rollers"),
            Some("The bell can swallow a rolling drum.")
        );
        // every rule the table switches on has words
        for (a, b) in [("FLUTE", "TROMBONE"), ("EUPHONIUM", "TROMBONE"), ("BASS DRUM", "TUBA")] {
            let keys = crate::pair_rules(a, b);
            assert_eq!(keys.len(), 1, "{a} vs {b}");
            for key in keys.keys() {
                assert!(pair_rule_text(key).is_some(), "{key}");
            }
        }
    }

    #[test]
    fn note_names() {
        let names: Vec<String> = [72, 93, 40, 65, 61].into_iter().map(note_name).collect();
        assert_eq!(names, ["C5", "A6", "E2", "F4", "C#4"]);
        assert_eq!(note_name(0), "C-1");
        assert_eq!(note_name(127), "G9");
        assert_eq!(note_name(-1), "B-2");
        // no panic at the ends of the range
        assert_eq!(note_name(i32::MIN), "E-178956972");
        assert_eq!(note_name(i32::MAX), "G178956969");
    }
}
