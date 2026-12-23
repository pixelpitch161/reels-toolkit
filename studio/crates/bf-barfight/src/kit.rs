//! The 50 kits (design sections 5.4 and 5.6, Appendices A and B): each fighter's normal attack, how it flies and what
//! it does where it lands, and its three specials, LV2, LV3 and the low special, each in one of 17 forms.
//!
//! The table is `table.rs`, which `studio/tools/bar_fight/make_table.py` writes from the design's tables
//! (`docs/studio/bar-fight/attacks.csv` and `specials.csv`); [`KITS`] adds each fighter's tuned power from
//! `data/power.json`. Damage numbers are shown HP at the reference, a K.O. on turn 13 with 3 balls a side; the match
//! scales them for its tempo, team size and handicap, and by the kit's power.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::table::TABLE;

/// How a shot flies to its first contact, which always comes on the one (design 5.4). There is no gravity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Flight {
    /// Straight at its target.
    Straight,
    /// Bending to one side on the way.
    Curve,
    /// Swinging from side to side.
    Wave,
    /// Leaving off its line and curving in on its target.
    Homing,
    /// Out and back to the shooter, hitting going and coming back.
    Boomerang,
    /// Off the page's top or bottom edge.
    Bank,
    /// In steps, up or down and across.
    Steps,
}

/// What a shot does where it lands (design 5.4); what it does to the ball it meets first is [`base_damage`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Landing {
    /// A plain hit on the ball it meets.
    Plain,
    /// A blast that hits everything inside its ring, full at the middle and half at the edge.
    Area {
        /// The ring's radius: 64, or 44 for a small blast.
        r: f64,
    },
    /// Through a ball and on, hitting what is behind it.
    Pierce,
    /// Jumping from ball to ball.
    Chain,
    /// Breaking into three pieces.
    Split,
    /// Staying on the ball and going off at the start of the next turn.
    Sticky,
    /// Writing new cover in front of the ball it hit.
    MakesCover,
    /// Biting deep into cover, through to the ball.
    Dig,
}

/// A special's form, one of 17 (design 5.6, Appendix B).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Form {
    /// Two of its shots in one turn.
    TwoShots,
    /// Three of its shots, one a beat.
    ThreeShots,
    /// A run of small shots through the bar.
    ManyShots,
    /// Lands and rings out wide, like an area blast but much bigger.
    BigRing,
    /// Straight across the whole page, through balls and cover.
    Beam,
    /// Sweeps across the enemy side; cover in the way softens it.
    Wave,
    /// Hits every enemy ball where it floats; cover does not help.
    EveryBall,
    /// A marked spot through the aim bar, then a heavy hit there on the one.
    Crash,
    /// One huge shot that bites a big hole.
    Giant,
    /// A spread of small notes over an area.
    Fan,
    /// Several small pieces that home in on different balls.
    Swarm,
    /// Jumps from ball to ball.
    Chain,
    /// Lands now and goes off at the start of the enemy's next turn.
    Trap,
    /// The ball it hits skips its next turn.
    Freeze,
    /// A dome over each ball of the side.
    Shield,
    /// Writes new cover onto the page.
    Cover,
    /// Bends a rule: which one is the special's [`Trick`].
    Trick,
}

/// The rule a [`Form::Trick`] special bends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trick {
    /// Fires the enemy's last special back.
    Copy,
    /// Undoes the damage its side took in the enemy's last turn.
    Rewind,
    /// Shrinks the ball it hits: that ball's next shot is weaker.
    Shrink,
    /// A shot that slips through all cover.
    SlipThrough,
    /// The page goes dark and a homing blow lands through cover.
    LightsOut,
}

/// Which of a fighter's three specials (design 5.6): LV2 unlocks at 0:12 and LV3 at 0:24, for both sides; the low
/// special once its side's total falls under 250.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Level {
    /// The LV2 special.
    Lv2,
    /// The LV3 special.
    Lv3,
    /// The low special, fired once a match.
    Low,
}

/// A fighter's normal attack (Appendix A).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attack {
    /// Its name, as Appendix A writes it.
    pub name: &'static str,
    /// How it flies.
    pub flight: Flight,
    /// What it does where it lands.
    pub landing: Landing,
    /// How many hits it lands, on consecutive eighths from the one: the count its note names ("three quick blasts"),
    /// else 1. Each hit of a several-hit attack is `base_damage / hits * 1.15`.
    pub hits: u8,
}

/// One of a fighter's three specials (Appendix B).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Special {
    /// Which of the three it is.
    pub level: Level,
    /// Its name, as Appendix B writes it.
    pub name: &'static str,
    /// Its form.
    pub form: Form,
    /// How many shots, pieces, balls or hits. Many shots, a swarm, a crash, a big ring and a freeze take the number
    /// their description names ("five cannon shots", "chase two balls", "two kicks"; for a crash, big ring or freeze
    /// the form's damage is split into that many hits); every form keeps its own number otherwise (two shots 2, three
    /// shots 3, many shots 8 for a run through the bar, a fan 5 whatever its words say, a swarm 4, one piece at each
    /// enemy ball), else 1.
    pub count: u8,
    /// How hard it hits next to its form's numbers: 1.25 for the low special, 1.0 for LV2 and LV3.
    pub power: f64,
    /// Whether it goes over or through all cover, cover neither stopping nor softening it: its form always does (a
    /// beam, every ball, a crash, the slip-through and lights-out tricks) or its description says so ("soars over all
    /// cover").
    pub ignore_cover: bool,
    /// Whether the balls it hits shoot weaker in their next turn ("its next shot is weaker").
    pub weaken: bool,
    /// The rule a [`Form::Trick`] special bends; `None` for every other form.
    pub trick: Option<Trick>,
}

/// A fighter's kit: its normal attack and its three specials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kit {
    /// The fighter's roster key, its name in capitals as fight files write it (French Horn is `HORN`).
    pub fighter: &'static str,
    /// Its normal attack.
    pub attack: Attack,
    /// Its specials: LV2, LV3 and the low special, in that order.
    pub specials: [Special; 3],
    /// How hard all its shots hit next to the reference numbers, tuned in test matches so it wins about half its
    /// fights (design 5.5): its number in `data/power.json`, else 1.0.
    pub power: f64,
}

/// Each fighter's tuned power, an object of roster key to power with its keys sorted; a fighter left out has 1.0.
const POWER_JSON: &str = include_str!("../data/power.json");

/// The 50 kits in Appendix A's order, each with its power from `data/power.json`.
///
/// # Panics
/// On first use, when the compiled-in `data/power.json` is not an object of numbers (the tests read it on every
/// build).
pub static KITS: LazyLock<[Kit; 50]> = LazyLock::new(|| powered(POWER_JSON));

/// The table's kits, each with its fighter's power from `json` (roster key to power), 1.0 where it has none.
fn powered(json: &str) -> [Kit; 50] {
    let powers: BTreeMap<String, f64> =
        serde_json::from_str(json).unwrap_or_else(|e| panic!("data/power.json is not an object of numbers: {e}"));
    TABLE.map(|k| Kit {
        power: powers.get(k.fighter).copied().unwrap_or(1.0),
        ..k
    })
}

/// The kit of the fighter with roster key `name`, or `None` for a fighter with no Bar Fight kit (TARGET DUMMY, or a
/// fighter added since), which cannot play Bar Fight.
pub fn kit(name: &str) -> Option<&'static Kit> {
    KITS.iter().find(|k| k.fighter == name)
}

/// What a shot of this landing does to the first ball it hits, in shown HP at the reference (design 5.4): an area
/// blast's at its middle, a split's on contact before its pieces, a sticky shot's now before it goes off.
pub fn base_damage(l: &Landing) -> f64 {
    match l {
        Landing::Plain => 130.0,
        Landing::Area { .. } => 110.0,
        Landing::Pierce => 115.0,
        Landing::Chain => 100.0,
        Landing::Split => 70.0,
        Landing::Sticky => 55.0,
        Landing::MakesCover => 110.0,
        Landing::Dig => 120.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Appendix A as a CSV file beside the design, read at test time.
    const ATTACKS_CSV: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/studio/bar-fight/attacks.csv"
    );
    /// Appendix B as a CSV file beside the design, read at test time.
    const SPECIALS_CSV: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/studio/bar-fight/specials.csv"
    );

    /// A CSV file's rows after its header, each split into its fields.
    fn rows(path: &str) -> Vec<Vec<String>> {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        text.lines().skip(1).filter(|l| !l.is_empty()).map(fields).collect()
    }

    /// One CSV line's fields: split at commas outside double quotes; a field may sit in quotes, where a doubled quote
    /// stands for one.
    fn fields(line: &str) -> Vec<String> {
        let (mut out, mut field, mut quoted) = (Vec::new(), String::new(), false);
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' if quoted && chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => quoted = !quoted,
                ',' if !quoted => out.push(std::mem::take(&mut field)),
                _ => field.push(c),
            }
        }
        out.push(field);
        out
    }

    /// A fighter's roster key from its name in the tables: in capitals, French Horn as `HORN`.
    fn key(name: &str) -> String {
        if name == "French Horn" {
            "HORN".to_string()
        } else {
            name.to_uppercase()
        }
    }

    /// The flight a table's word names: the test's own reading of the tables, apart from make_table.py's.
    fn flight_of(word: &str) -> Flight {
        match word {
            "Straight" => Flight::Straight,
            "Curve" => Flight::Curve,
            "Wave" => Flight::Wave,
            "Homing" => Flight::Homing,
            "Boomerang" => Flight::Boomerang,
            "Bank" => Flight::Bank,
            "Steps" => Flight::Steps,
            _ => panic!("no flight {word:?}"),
        }
    }

    /// The landing a table's word names.
    fn landing_of(word: &str) -> Landing {
        match word {
            "Plain hit" => Landing::Plain,
            "Area" => Landing::Area { r: 64.0 },
            "Area (small)" => Landing::Area { r: 44.0 },
            "Pierce" => Landing::Pierce,
            "Chain" => Landing::Chain,
            "Split" => Landing::Split,
            "Sticky" => Landing::Sticky,
            "Makes cover" => Landing::MakesCover,
            "Dig" => Landing::Dig,
            _ => panic!("no landing {word:?}"),
        }
    }

    /// The level a table's word names.
    fn level_of(word: &str) -> Level {
        match word {
            "LV2" => Level::Lv2,
            "LV3" => Level::Lv3,
            "LOW" => Level::Low,
            _ => panic!("no level {word:?}"),
        }
    }

    /// The form a table's word names.
    fn form_of(word: &str) -> Form {
        match word {
            "2 SHOTS" => Form::TwoShots,
            "3 SHOTS" => Form::ThreeShots,
            "MANY SHOTS" => Form::ManyShots,
            "BIG RING" => Form::BigRing,
            "BEAM" => Form::Beam,
            "WAVE" => Form::Wave,
            "EVERY BALL" => Form::EveryBall,
            "CRASH" => Form::Crash,
            "GIANT" => Form::Giant,
            "FAN" => Form::Fan,
            "SWARM" => Form::Swarm,
            "CHAIN" => Form::Chain,
            "TRAP" => Form::Trap,
            "FREEZE" => Form::Freeze,
            "SHIELD" => Form::Shield,
            "COVER" => Form::Cover,
            "TRICK" => Form::Trick,
            _ => panic!("no form {word:?}"),
        }
    }

    /// Every special, kit by kit in order.
    fn specials() -> impl Iterator<Item = &'static Special> {
        KITS.iter().flat_map(|k| &k.specials)
    }

    /// The special of `fighter` at `level`.
    fn special(fighter: &str, level: Level) -> Special {
        let k = kit(fighter).unwrap_or_else(|| panic!("no kit {fighter}"));
        *k.specials.iter().find(|s| s.level == level).expect("every level")
    }

    /// The splitter keeps commas and doubled quotes inside quotes.
    #[test]
    fn csv_fields() {
        assert_eq!(fields(r#"a,"b, c","d ""e""",,f"#), ["a", "b, c", "d \"e\"", "", "f"]);
    }

    /// The table is the design's: every fighter by its roster key, once, with its attack's name, flight and landing,
    /// then each special's name, level and form, all in the tables' order. This crate cannot see the roster: that
    /// each is a fighter of it is bf-content's `bar_kits` to test.
    #[test]
    fn table_matches_csv() {
        let attacks = rows(ATTACKS_CSV);
        assert_eq!(attacks.len(), KITS.len());
        for (k, row) in KITS.iter().zip(&attacks) {
            let [_family, fighter, attack, path, landing, _note] = &row[..] else {
                panic!("{row:?}")
            };
            assert_eq!(k.fighter, key(fighter));
            let a = &k.attack;
            assert_eq!(
                (a.name, a.flight, a.landing),
                (attack.as_str(), flight_of(path), landing_of(landing)),
                "{fighter}"
            );
        }
        let mut names: Vec<_> = KITS.iter().map(|k| k.fighter).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), KITS.len());

        let specials_csv = rows(SPECIALS_CSV);
        assert_eq!(specials_csv.len(), 3 * KITS.len());
        let table = KITS.iter().flat_map(|k| k.specials.iter().map(move |s| (k.fighter, s)));
        for (row, (fighter_key, s)) in specials_csv.iter().zip(table) {
            let [_family, fighter, level, name, form, _what] = &row[..] else {
                panic!("{row:?}")
            };
            assert_eq!(fighter_key, key(fighter));
            assert_eq!(
                (s.level, s.name, s.form),
                (level_of(level), name.as_str(), form_of(form)),
                "{fighter}"
            );
        }
    }

    /// The 150 specials by form, as Appendix B counts them.
    #[test]
    fn form_counts() {
        let want = [
            (Form::TwoShots, 23),
            (Form::Wave, 15),
            (Form::Fan, 14),
            (Form::ThreeShots, 13),
            (Form::Crash, 11),
            (Form::BigRing, 10),
            (Form::Trap, 10),
            (Form::Shield, 9),
            (Form::Giant, 8),
            (Form::Beam, 7),
            (Form::Freeze, 6),
            (Form::EveryBall, 6),
            (Form::Swarm, 5),
            (Form::Trick, 5),
            (Form::ManyShots, 4),
            (Form::Chain, 3),
            (Form::Cover, 1),
        ];
        for (form, n) in want {
            assert_eq!(specials().filter(|s| s.form == form).count(), n, "{form:?}");
        }
        assert_eq!(want.iter().map(|&(_, n)| n).sum::<usize>(), specials().count());
    }

    /// The five trick specials, in the table's order, bend the rules their descriptions name; no other special has a
    /// trick.
    #[test]
    fn trick_kinds() {
        let tricks: Vec<_> = specials()
            .filter(|s| s.form == Form::Trick)
            .map(|s| (s.name, s.trick))
            .collect();
        assert_eq!(
            tricks,
            [
                ("IDENTITY CRISIS", Some(Trick::Copy)),
                ("LIGHTS OUT", Some(Trick::LightsOut)),
                ("YOUR OWN SIZE", Some(Trick::Shrink)),
                ("33 CENTIMETRES", Some(Trick::SlipThrough)),
                ("REWIND", Some(Trick::Rewind)),
            ]
        );
        assert!(specials().all(|s| s.trick.is_some() == (s.form == Form::Trick)));
    }

    /// A fighter with no Bar Fight kit (TARGET DUMMY) has none, so the match can refuse it in plain words.
    #[test]
    fn fighter_without_kit_refused() {
        assert_eq!(kit("TARGET DUMMY"), None);
        assert_eq!(kit("HORN").map(|k| k.attack.name), Some("Flamethrower"));
    }

    /// What each landing does to the first ball it hits.
    #[test]
    fn base_damage_by_landing() {
        let want = [
            (Landing::Plain, 130.0),
            (Landing::Area { r: 64.0 }, 110.0),
            (Landing::Area { r: 44.0 }, 110.0),
            (Landing::Pierce, 115.0),
            (Landing::Chain, 100.0),
            (Landing::Split, 70.0),
            (Landing::Sticky, 55.0),
            (Landing::MakesCover, 110.0),
            (Landing::Dig, 120.0),
        ];
        for (landing, damage) in want {
            assert_eq!(base_damage(&landing), damage, "{landing:?}");
        }
    }

    /// An attack's note sets its hits: Trumpet's "three quick blasts", Snare Drum's four, Acoustic's "six lines",
    /// Timpani's "two at once" (the one hand-listed row). A special's words set its count only where its form uses one
    /// (many shots, swarm, crash, big ring, freeze): 1812 OVERTURE's "five cannon shots", SNAKE DANCE's "chase two
    /// balls", BUZZ ROLL's four ticks; MOUNTAIN KING's unnamed run is many shots' own 8. Every other form keeps its own
    /// number whatever its words say. TAKE WING "soars over all cover", and the three specials whose hits shoot
    /// weaker weaken.
    #[test]
    fn descriptions_set_counts_and_flags() {
        assert_eq!(kit("TRUMPET").map(|k| k.attack.hits), Some(3));
        assert_eq!(kit("ACOUSTIC").map(|k| k.attack.hits), Some(6));
        assert_eq!(kit("SNARE DRUM").map(|k| k.attack.hits), Some(4));
        assert_eq!(kit("TIMPANI").map(|k| k.attack.hits), Some(2));
        let many: Vec<_> = KITS.iter().filter(|k| k.attack.hits > 1).map(|k| k.fighter).collect();
        assert_eq!(many.len(), 4, "{many:?}");
        assert_eq!(special("BASS DRUM", Level::Low).count, 5);
        assert_eq!(special("FLUTE", Level::Lv3).count, 2);
        assert_eq!(special("BASSOON", Level::Low).count, 8);
        assert_eq!(special("BASS GUITAR", Level::Low).count, 1);
        assert_eq!(special("TUBA", Level::Lv2).count, 2);
        assert_eq!(special("SNARE DRUM", Level::Low).count, 4);
        // Only the forms that use a count take one from the words: a fan stays 5, the rest 1.
        assert_eq!(special("MARIMBA", Level::Low).count, 5);
        assert_eq!(special("PIANO", Level::Low).count, 1);
        assert_eq!(special("ELECTRIC", Level::Lv2).count, 1);
        assert_eq!(special("BASS TRUMPET", Level::Low).count, 1);
        assert!(special("FLUGELHORN", Level::Low).ignore_cover);
        let weaker: Vec<_> = specials().filter(|s| s.weaken).map(|s| s.name).collect();
        assert_eq!(weaker, ["SAD TROMBONE", "ILL WIND", "YOUR OWN SIZE"]);
    }

    /// Cover stops none of the forms that always pass it (a beam, every ball, a crash) nor the tricks that slip
    /// through it or go dark, nor the two giants whose descriptions go over or through it; no other special ignores it.
    #[test]
    fn ignore_cover_by_form_and_words() {
        let passing = |s: &&Special| matches!(s.form, Form::Beam | Form::EveryBall | Form::Crash);
        assert!(specials().filter(passing).all(|s| s.ignore_cover));
        let others: Vec<_> = specials()
            .filter(|s| s.ignore_cover && !passing(s))
            .map(|s| s.name)
            .collect();
        assert_eq!(others, ["TAKE WING", "SHIELD CHARGE", "LIGHTS OUT", "33 CENTIMETRES"]);
    }

    /// The low special hits 1.25 times as hard as its form's numbers, LV2 and LV3 as they are; every kit has its
    /// three in the order LV2, LV3, low.
    #[test]
    fn low_specials_hit_harder() {
        for k in KITS.iter() {
            let powers = k.specials.map(|s| (s.level, s.power));
            assert_eq!(
                powers,
                [(Level::Lv2, 1.0), (Level::Lv3, 1.0), (Level::Low, 1.25)],
                "{}",
                k.fighter
            );
        }
    }

    /// `data/power.json` is one object of fighter to power, every key a fighter with a kit and every power finite and
    /// above 0, and each kit has its fighter's power.
    #[test]
    fn power_json_is_sound() {
        let powers: BTreeMap<String, f64> = serde_json::from_str(POWER_JSON).expect("power.json parses");
        for (name, power) in &powers {
            assert!(power.is_finite() && *power > 0.0, "{name}: {power}");
            assert_eq!(kit(name).map(|k| k.power), Some(*power), "{name}");
        }
    }

    /// Each kit takes its fighter's power from the JSON, 1.0 where it has none, and keeps the rest of the table.
    #[test]
    fn power_comes_from_the_json() {
        let kits = powered(r#"{"HORN": 0.8, "TUBA": 1.5}"#);
        for (k, t) in kits.iter().zip(&TABLE) {
            let want = match k.fighter {
                "HORN" => 0.8,
                "TUBA" => 1.5,
                _ => 1.0,
            };
            assert_eq!(*k, Kit { power: want, ..*t });
        }
    }
}
