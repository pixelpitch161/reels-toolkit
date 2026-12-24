//! The 50 kits (design sections 5.4 and 5.6, Appendices A and B): each fighter's normal attack, how it flies and what
//! it does where it lands, and its three specials, LV2, LV3 and the low special, each in one of 17 forms.
//!
//! The table is `table.rs`, which `studio/tools/bar_fight/make_table.py` writes from the design's tables
//! (`docs/studio/bar-fight/attacks.csv` and `specials.csv`); [`KITS`] adds each fighter's tuned powers from
//! `data/power.json`: its attack's and its three specials'. Damage numbers are shown HP at the reference, a K.O. on turn
//! 13 with 3 balls a side; the match scales them for its tempo, team size, handicap and loudness, and by the powers.
//!
//! What an attack strikes is a list of [`Beat`]s: which eighths of the hit bar, and how hard on each.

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
        /// The ring's radius: 100, or 80 for a small blast.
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
    /// Straight across the whole page, through balls and cover, as wide as a ball.
    Beam,
    /// Sweeps across the enemy side; cover in the way softens it.
    Wave,
    /// Hits every enemy ball where it floats; cover does not help.
    EveryBall,
    /// A marked spot through the aim bar, then a heavy hit there on the one.
    Crash,
    /// One huge shot that bites a big hole.
    Giant,
    /// Sweeps over a sector: every enemy ball in it once, one after the other.
    Fan,
    /// Several small pieces that home in on different balls.
    Swarm,
    /// Jumps from ball to ball.
    Chain,
    /// Lands now and goes off at the start of the enemy's next turn.
    Trap,
    /// Ices the ball it hits: its side loses its next turn.
    Freeze,
    /// A dome over each ball of the side for the enemy's next turn, which throws half of what it takes back.
    Shield,
    /// Writes new cover onto the page, which only the other side's shots meet.
    Cover,
    /// Bends a rule: which one is the special's [`Trick`].
    Trick,
}

/// The rule a [`Form::Trick`] special bends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trick {
    /// Fires the enemy's last special back.
    Copy,
    /// Undoes the damage its side took in the enemy's last turn, a pop too, and half of it hits the ball that shot.
    Rewind,
    /// Shrinks the ball it hits: that ball's next shot is weaker.
    Shrink,
    /// A shot that slips through all cover.
    SlipThrough,
    /// The page goes dark and a homing blow lands through cover.
    LightsOut,
}

/// What a special does differently from the other specials of its form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Manner {
    /// Its second shot flies the first one's way mirrored.
    Mirrored,
    /// Its second shot splashes over the balls round the one it hits; a crash's own splash reaches as far as what falls is
    /// wide.
    Splashes,
    /// It tears the cover out of its whole lane.
    Ploughs,
    /// Past its last ball it swings on to the nearest other enemy.
    SwingsOn,
    /// A wave that rolls back from the enemy's edge of the page.
    FarEdge,
    /// A wave that comes down from the page's upper edge.
    Top,
    /// A line through the ball aimed at, from the page's upper edge to its lower one, instead of a sector.
    Across,
    /// Every enemy ball, wherever it stands.
    OverAll,
    /// Its beats go round the balls it reaches, one each in turn.
    DealtOut,
    /// Each blow falls on the nearest other enemy that still stands, and the last one does not pop the last ball but one.
    Walks,
}

/// Which of a fighter's three specials (design 5.6): LV2 unlocks at 0:08 and LV3 at 0:24, for both sides, each fired at
/// most twice a match by a side; the low special once its side's total falls under 250, fired once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Level {
    /// The LV2 special.
    Lv2,
    /// The LV3 special.
    Lv3,
    /// The low special, fired once a match.
    Low,
}

/// One blow of an attack: the eighth of the hit bar it strikes on, 0 (the one) to 7, and how hard: for a normal attack a
/// share of what its landing does ([`base_damage`]), for a special a share of a plain hit.
pub type Beat = (u8, f64);

/// A fighter's normal attack (Appendix A).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attack {
    /// Its name, as Appendix A writes it.
    pub name: &'static str,
    /// How it flies.
    pub flight: Flight,
    /// What it does where it lands.
    pub landing: Landing,
    /// What it strikes, in order: one blow on the one, or for an attack of `n` hits `n` on consecutive eighths, each
    /// `1.15 / n` of the landing's.
    pub beats: &'static [Beat],
    /// Whether it is thrown over notes and balls and touches only the ball it is aimed at.
    pub lobs: bool,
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
    /// What it strikes, in order. Shots of several land one on each beat; a wave, a swarm, a beam or a sweep that hits
    /// one ball after the other goes on an eighth later for each; none for a trick that strikes no beats of its own.
    pub beats: &'static [Beat],
    /// How hard it hits next to its beats: 1.25 for the low special, 1.0 for LV2 and LV3, times its own number in
    /// `data/power.json`, which makes a firing worth its level.
    pub power: f64,
    /// Whether it goes over or through cover and leaves it whole: its form always does (a beam, which cuts its own line,
    /// every ball, a crash, the slip-through and lights-out tricks) or its description says so ("soars over all cover").
    /// Every other special goes through cover too, but tears a hole where it enters.
    pub ignore_cover: bool,
    /// Whether the balls it hits shoot weaker in their next turn ("its next shot is weaker").
    pub weaken: bool,
    /// The rule a [`Form::Trick`] special bends; `None` for every other form.
    pub trick: Option<Trick>,
    /// The flight its shots fly, where it is not its fighter's.
    pub flight: Option<Flight>,
    /// What it does differently from its form, where it does.
    pub how: Option<Manner>,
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

/// The table's kits, each with its fighter's powers from `json` ([`kits_with`]), 1.0 where it has none.
fn powered(json: &str) -> [Kit; 50] {
    let powers: BTreeMap<String, [f64; 4]> = serde_json::from_str(json)
        .unwrap_or_else(|e| panic!("data/power.json is not an object of four numbers a fighter: {e}"));
    kits_with(|fighter| powers.get(fighter).copied().unwrap_or([1.0; 4]))
}

/// The table's kits, each with the four numbers `powers` has for its roster key, as `data/power.json` holds them: its
/// [`Kit::power`], then what its LV2's, its LV3's and its low special's [`Special::power`] in the table are multiplied by.
/// `examples/tune.rs` tries numbers with it.
pub fn kits_with(powers: impl Fn(&str) -> [f64; 4]) -> [Kit; 50] {
    TABLE.map(|k| {
        let [power, own @ ..] = powers(k.fighter);
        let mut specials = k.specials;
        for (sp, own) in specials.iter_mut().zip(own) {
            sp.power *= own;
        }
        Kit { power, specials, ..k }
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
            "Area" => Landing::Area { r: 100.0 },
            "Area (small)" => Landing::Area { r: 80.0 },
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

    /// A `beats` cell read as beats: "0:0.6 2:1.2".
    fn beats_in(cell: &str) -> Vec<Beat> {
        (cell.split_whitespace())
            .map(|b| {
                let (slot, share) = b.split_once(':').expect("eighth:share");
                (slot.parse().expect("an eighth"), share.parse().expect("a share"))
            })
            .collect()
    }

    /// What a special's `how` cell says it does differently: its manner, and a flight that is not its fighter's.
    fn how_of(cell: &str) -> (Option<Manner>, Option<Flight>) {
        let manner = match cell {
            "" => return (None, None),
            "flies straight" => return (None, Some(Flight::Straight)),
            "mirrored" => Manner::Mirrored,
            "splashes" => Manner::Splashes,
            "ploughs" => Manner::Ploughs,
            "swings on" => Manner::SwingsOn,
            "from the far edge" => Manner::FarEdge,
            "from the top" => Manner::Top,
            "a line across" => Manner::Across,
            "over every ball" => Manner::OverAll,
            "dealt out" => Manner::DealtOut,
            "walks" => Manner::Walks,
            _ => panic!("no way {cell:?}"),
        };
        (Some(manner), None)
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

    /// The table is the design's: every fighter by its roster key, once, with its attack's name, flight, landing and beats,
    /// then each special's name, level, form, beats and way, all in the tables' order. This crate cannot see the roster:
    /// that each is a fighter of it is bf-content's `bar_kits` to test.
    #[test]
    fn table_matches_csv() {
        let attacks = rows(ATTACKS_CSV);
        assert_eq!(attacks.len(), KITS.len());
        for (k, row) in KITS.iter().zip(&attacks) {
            let [_family, fighter, attack, path, landing, _note, beats, how] = &row[..] else {
                panic!("{row:?}")
            };
            assert_eq!(k.fighter, key(fighter));
            let a = &k.attack;
            assert_eq!(
                (a.name, a.flight, a.landing),
                (attack.as_str(), flight_of(path), landing_of(landing)),
                "{fighter}"
            );
            assert_eq!((a.beats, a.lobs), (&beats_in(beats)[..], how == "lobbed"), "{fighter}");
        }
        let mut names: Vec<_> = KITS.iter().map(|k| k.fighter).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), KITS.len());

        let specials_csv = rows(SPECIALS_CSV);
        assert_eq!(specials_csv.len(), 3 * KITS.len());
        let table = KITS.iter().flat_map(|k| k.specials.iter().map(move |s| (k.fighter, s)));
        for (row, (fighter_key, s)) in specials_csv.iter().zip(table) {
            let [_family, fighter, level, name, form, _what, beats, how] = &row[..] else {
                panic!("{row:?}")
            };
            assert_eq!(fighter_key, key(fighter));
            assert_eq!(
                (s.level, s.name, s.form),
                (level_of(level), name.as_str(), form_of(form)),
                "{fighter}"
            );
            assert_eq!(
                (s.beats, (s.how, s.flight)),
                (&beats_in(beats)[..], how_of(how)),
                "{fighter} {name}"
            );
        }
    }

    /// The 150 specials by form, as Appendix B counts them.
    #[test]
    fn form_counts() {
        let want = [
            (Form::TwoShots, 24),
            (Form::Wave, 15),
            (Form::Fan, 10),
            (Form::ThreeShots, 15),
            (Form::Crash, 11),
            (Form::BigRing, 10),
            (Form::Trap, 10),
            (Form::Shield, 9),
            (Form::Giant, 9),
            (Form::Beam, 5),
            (Form::Freeze, 7),
            (Form::EveryBall, 8),
            (Form::Swarm, 5),
            (Form::Trick, 5),
            (Form::ManyShots, 3),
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
            (Landing::Area { r: 100.0 }, 110.0),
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

    /// Every list of beats starts on the one and goes on in order within the hit bar, each a share above 0. An attack's add
    /// up to one blow, or 1.15 where it strikes several times; a special's to what its form does (a sweep's and a big ring's
    /// a little more or less where they are many), whatever its rhythm is; and only the two tricks that strike nothing of
    /// their own have none.
    #[test]
    fn beats_keep_the_totals() {
        let total = |beats: &[Beat]| beats.iter().map(|b| b.1).sum::<f64>();
        let sound = |beats: &[Beat]| {
            beats[0].0 == 0 && beats.windows(2).all(|w| w[0].0 < w[1].0) && beats.iter().all(|b| b.0 < 8 && b.1 > 0.0)
        };
        for k in KITS.iter() {
            let a = &k.attack;
            let want = if a.beats.len() > 1 { 1.15 } else { 1.0 };
            assert!(sound(a.beats) && (total(a.beats) - want).abs() < 1e-3, "{}", k.fighter);
        }
        for s in specials() {
            let want = match s.form {
                Form::TwoShots => 1.8,
                Form::ThreeShots | Form::Giant => 2.1,
                Form::BigRing => 1.7,
                Form::Beam => 1.3,
                Form::Crash => 2.0,
                Form::EveryBall | Form::Freeze => 0.9,
                Form::Trap => 0.5,
                Form::Swarm => 0.85 * s.beats.len() as f64,
                Form::Wave | Form::Chain | Form::Shield | Form::Cover => 1.0,
                // a run, a sweep and a trick have numbers of their own
                Form::ManyShots | Form::Fan | Form::Trick => total(s.beats),
            };
            let strikes = !matches!(s.trick, Some(Trick::Copy | Trick::Rewind));
            assert_eq!(!s.beats.is_empty(), strikes, "{}", s.name);
            assert!(!strikes || sound(s.beats), "{}", s.name);
            assert!(
                (total(s.beats) / want.max(0.1) - 1.0).abs() < 0.16 || !strikes,
                "{}",
                s.name
            );
        }
    }

    /// Few specials do otherwise than their form, each one once but the runs over the strings, and four weaken what they
    /// hit; only Euphonium's mortar and Timpani's saucer go over everything.
    #[test]
    fn the_few_that_do_otherwise() {
        assert_eq!(special("TRUMPET", Level::Low).how, Some(Manner::SwingsOn));
        assert_eq!(special("BASS DRUM", Level::Low).how, Some(Manner::Walks));
        let weaker: Vec<_> = specials().filter(|s| s.weaken).map(|s| s.name).collect();
        assert_eq!(weaker, ["SAD TROMBONE", "QUICK CHANGE", "ILL WIND", "YOUR OWN SIZE"]);
        let lobs: Vec<_> = KITS.iter().filter(|k| k.attack.lobs).map(|k| k.fighter).collect();
        assert_eq!(lobs, ["EUPHONIUM", "TIMPANI"]);
    }

    /// Cover stops none of the forms that always pass it (a beam, every ball, a crash) nor the tricks that slip
    /// through it or go dark, nor the three giants whose descriptions go over or through it, nor what Timpani's saucer flies
    /// over, nor a toy hammer; no other special ignores it.
    #[test]
    fn ignore_cover_by_form_and_words() {
        let passing = |s: &&Special| matches!(s.form, Form::Beam | Form::EveryBall | Form::Crash);
        assert!(specials().filter(passing).all(|s| s.ignore_cover));
        let others: Vec<_> = specials()
            .filter(|s| s.ignore_cover && !passing(s))
            .map(|s| s.name)
            .collect();
        assert_eq!(
            others,
            [
                "TAKE WING",
                "SHIELD CHARGE",
                "SHAPE NOTES",
                "QUICK CHANGE",
                "LIGHTS OUT",
                "33 CENTIMETRES",
                "HOLY COW",
                "CROP CIRCLE"
            ]
        );
    }

    /// `data/power.json` is one object of fighter to four numbers, every key a fighter with a kit; each kit has its fighter's
    /// four, the specials' times the table's: 1 for LV2 and LV3 and 1.25 for the low special, in that order. A fighter's
    /// power stays between 0.8 and 1.25, a special's number between 0.6 and 1.8: what is uneven after that is character.
    #[test]
    fn power_json_is_sound() {
        let powers: BTreeMap<String, [f64; 4]> = serde_json::from_str(POWER_JSON).expect("power.json parses");
        for (name, [power, two, three, low]) in &powers {
            assert!((0.8..=1.25).contains(power), "{name}: {power}");
            assert!([two, three, low].iter().all(|p| (0.6..=1.8).contains(*p)), "{name}");
            let kit = kit(name).unwrap_or_else(|| panic!("no kit {name}"));
            assert_eq!(kit.power, *power, "{name}");
            let want = [
                (Level::Lv2, 1.0 * two),
                (Level::Lv3, 1.0 * three),
                (Level::Low, 1.25 * low),
            ];
            assert_eq!(kit.specials.map(|s| (s.level, s.power)), want, "{name}");
        }
    }

    /// Each kit takes its fighter's numbers from the JSON, 1.0 where it has none, and keeps the rest of the table.
    #[test]
    fn power_comes_from_the_json() {
        let kits = powered(r#"{"HORN": [0.8, 1.0, 1.0, 1.0], "TUBA": [1.5, 2.0, 1.0, 1.0]}"#);
        for (k, t) in kits.iter().zip(&TABLE) {
            let mut want = *t;
            match k.fighter {
                "HORN" => want.power = 0.8,
                "TUBA" => (want.power, want.specials[0].power) = (1.5, 2.0),
                _ => {}
            }
            assert_eq!(*k, want);
        }
    }
}
