//! Each fighter's Stage Dive kit: size, power and specials (design sections 5.6 and 5.8, Appendix A and B).
//!
//! The 49 rows themselves are in [`crate::table`], generated from the design's tables by
//! `tools/stage_dive/make_table.py`. The balance pass tunes a fighter's power in `data/tuning.json`, read by [`tuned`].

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub use crate::table::KITS;

/// A reach that runs to the edge of the stage (the table's "line").
pub const LINE: u8 = 99;

/// How big the real instrument is; it changes how far a push sends this fighter (design 5.5).
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    /// Goes 1 square further.
    Light,
    /// Goes as far as it is sent.
    Medium,
    /// Goes 1 square less, but never under 1.
    Heavy,
}

impl Size {
    /// How many squares a push of `base` moves a fighter of this size: light +1, heavy -1 but never under 1. A push
    /// of 0 moves nobody.
    pub fn sent(self, base: u8) -> u8 {
        match (self, base) {
            (_, 0) => 0,
            (Size::Light, b) => b.saturating_add(1),
            (Size::Medium, b) => b,
            (Size::Heavy, b) => b.saturating_sub(1).max(1),
        }
    }
}

/// The way a fighter's own attack moves others (Appendix A, "The shapes").
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// The first fighter in a straight line goes straight away.
    Shove,
    /// Everyone round it goes outward, friends too.
    Stomp,
    /// Everyone in the line goes, up to its reach; walls stop it.
    Pierce,
    /// Lands over heads up to its reach away, and the eight round it go outward.
    Lob,
    /// Three lines at once: straight ahead and the two diagonals.
    Fan,
    /// Jumps along a touching row; the last one flies.
    Chain,
    /// Pulls the first fighter in a line toward it, on past it when the pull is longer (ruling 30).
    Hook,
    /// Picks up a neighbour and throws it over its own head.
    Throw,
    /// Trades places with a fighter in reach, then bumps it 1 square on.
    Swap,
    /// The eight squares round it turn a notch, then shove 1 outward (ruling 31).
    Spin,
    /// Cracks squares that fall in on the next turn's one.
    Crack,
    /// A wall for two turns that shoves its neighbours 1 as it goes up.
    Wall,
    /// Wets squares; a pushed fighter slides 1 further for each wet square it crosses.
    Slick,
    /// Sticks to a fighter and pops it at the start of the owner's side's next turn.
    Sticky,
}

/// A power's own rule from its row's "On the stage" text, beyond what its shape does.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum RowRule {
    /// Nothing beyond the shape.
    None,
    /// Mellophone: the echo can slap back off the LED wall and hit from behind.
    Echo,
    /// Flute: the cobra can turn one corner to reach someone.
    Cobra,
    /// Bass Guitar: flicks on the diagonals only.
    Diagonals,
    /// Bass Clarinet: nothing moves it until its side's next turn.
    Endpin,
    /// Bassoon: walks 3 squares before it shoves, not 2.
    Tiptoe,
    /// Viola: shoves `rested` when it did not push on its side's last turn.
    Rest,
    /// Contrabass: pushes everything in front along as it steps.
    WalkOn,
    /// Bass Drum: rolls into the first one it meets.
    RollIn,
    /// Timpani: cracks two squares at once.
    TwoCracks,
    /// Marimba: cracks one square far away.
    FarCrack,
    /// Sousaphone: drills the square under the first one in the line.
    UnderFirst,
}

/// A fighter's own attack on the stage.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Power {
    /// How it moves others.
    pub shape: Shape,
    /// Squares a push sends before size changes it (0 for a move that pushes nobody).
    pub sends: u8,
    /// Squares it reaches from where the fighter stands after walking ([`LINE`] to the edge).
    pub reach: u8,
    /// Quick pushes in one attack (Trumpet 3, Snare Drum 2, everyone else 1).
    pub taps: u8,
    /// Squares sent after a rest (the Viola's 3; `sends` for everyone else).
    pub rested: u8,
    /// Squares in a wall it puts up (0 when it puts none up).
    pub wall_len: u8,
    /// Squares it wets (0 when it wets none).
    pub wet: u8,
    /// Its row's own rule.
    pub rule: RowRule,
}

/// When a special can fire.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// From 0:12, back two of the side's own turns after firing.
    Lv2,
    /// From 0:24, back two of the side's own turns after firing.
    Lv3,
    /// The low special: once a match, when the side is behind.
    Low,
}

/// What a special does on the stage (Appendix B, "The forms").
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// Its own push twice.
    TwoPushes,
    /// Its own push three times.
    ThreePushes,
    /// Four pushes of 1.
    ManyPushes,
    /// Lands up to 4 squares away; everyone within 2 of it goes 1 outward.
    BigRing,
    /// Both ways along its row or column, edge to edge and through walls; everyone in it goes 1.
    Line,
    /// Everyone in front of it slides 1 toward the far edge.
    Wave,
    /// Every fighter on the other side goes 1, straight away from it.
    EveryEnemy,
    /// The three enemies nearest to it go 1, straight away from it.
    Swarm,
    /// Marks a square; on the one the fighter there goes 3 and the ones next to it 1.
    Drop,
    /// One push at one fighter, with its own strength plus 2.
    Giant,
    /// Five lines in a half circle, 1 each.
    BigFan,
    /// Jumps along a touching row; the last one flies 3.
    Chain,
    /// Sticks to a fighter and pops it 3 at the start of its side's next turn.
    Sticky,
    /// Braces: nothing moves it until its side moves again; it still pushes.
    Guard,
    /// The fighter it hits cannot walk on its next turn.
    Freeze,
    /// A wall of 3 squares for 2 turns.
    Wall,
    /// A rule of its own ([`Own`]).
    Trick,
}

/// A special's rule of its own, from the table's last column (18 of the 147).
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Own {
    /// No rule of its own.
    None,
    /// Cornet STOP-TIME: freezes every fighter on the other side.
    FreezeAllEnemies,
    /// Bass Trumpet SHIELD CHARGE: goes through walls.
    ThroughWalls,
    /// Trombone SAD TROMBONE: the fighters it hits push 1 less on their next turn.
    WeakenHit,
    /// Tuba BRASS WALL, Harp ANGEL WINGS, Organ CATHEDRAL: guards the whole side.
    GuardSide,
    /// Euphonium IDENTITY CRISIS: copies the other side's last special (its own push twice if none).
    CopyLast,
    /// Ophicleide SHED SKIN: a decoy takes the next push and the Ophicleide slips 1 square aside.
    DecoySkin,
    /// Bass Clarinet LIGHTS OUT: a push of 3 at the enemy worth most, anywhere on the stage.
    LightsOut,
    /// Contrabass Clarinet FOG BANK: a wall of fog across the stage in front of its side, for 2 turns.
    FogBank,
    /// Oboe ILL WIND: the fighters it moves push 1 less on their next turn.
    WeakenMoved,
    /// Tenor Sax STAGE DIVE: the Tenor Sax lands on the marked square itself.
    Leap,
    /// Bass Sax FLIPPERS: bounces the next push back at the pusher.
    Bounce,
    /// Soprillo Sax YOUR OWN SIZE: the fighter it hits counts as light for the rest of the fight.
    MakeLight,
    /// Soprillo Sax 33 CENTIMETRES: a push of 2 that goes through walls and guards.
    Unstoppable,
    /// Drums DOUBLE KICK: two drops, on the one and on two.
    TwoDrops,
    /// Bass Drum 1812 OVERTURE: three marked squares and three drops, on the one, two and three.
    ThreeDrops,
    /// Turntables REWIND: puts its side back where it stood before the other side's last turn.
    Rewind,
}

/// One of a fighter's three specials.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Special {
    /// Its slot.
    pub level: Level,
    /// Its name from today's fights.
    pub name: &'static str,
    /// What it does on the stage.
    pub form: Form,
    /// Its rule of its own, if any.
    pub own: Own,
}

/// The instrument families, as the tables group them.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    /// Brass.
    Brass,
    /// Low brass.
    LowBrass,
    /// Woodwinds.
    Woodwinds,
    /// Saxes.
    Saxes,
    /// Strings.
    Strings,
    /// Plucked.
    Plucked,
    /// Percussion.
    Percussion,
    /// Keys and electronic.
    KeysAndElectronic,
}

/// One fighter's Stage Dive kit, one row of each table.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Kit {
    /// The roster key (the table's name upper-cased; the French Horn is `HORN`).
    pub fighter: &'static str,
    /// The name as the table shows it.
    pub shown: &'static str,
    /// Its family.
    pub family: Family,
    /// Its size.
    pub size: Size,
    /// Its attack in today's fights.
    pub attack: &'static str,
    /// Its own attack on the stage, as the table gives it (see [`tuned`] for the balanced one).
    pub power: Power,
    /// LV2, LV3 and LOW, in that order.
    pub specials: [Special; 3],
}

/// The kit of the fighter with this roster key, or `None` for a fighter with no Stage Dive row (the TARGET DUMMY,
/// fighters added later): such a fighter is not offered in Stage Dive.
pub fn kit(name: &str) -> Option<&'static Kit> {
    KITS.iter().find(|k| k.fighter == name)
}

/// Why the fighter with this roster key, one with no [`kit`], is not in a match, by the name it is shown by.
pub fn no_moves(name: &str) -> String {
    format!("{} has no Stage Dive moves yet", bf_core::roster::shown_name(name))
}

/// The balance pass's changes to one fighter's power: each one left out keeps the table's number.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Tune {
    sends: Option<u8>,
    reach: Option<u8>,
    taps: Option<u8>,
}

impl Tune {
    /// `power` with this tune's numbers in place of the table's.
    fn apply(self, power: Power) -> Power {
        Power {
            sends: self.sends.unwrap_or(power.sends),
            reach: self.reach.unwrap_or(power.reach),
            taps: self.taps.unwrap_or(power.taps),
            ..power
        }
    }
}

/// The compiled-in tuning, by roster key.
const TUNING_JSON: &str = include_str!("../data/tuning.json");

/// The process's tuning, empty until first read or set.
fn static_tuning() -> &'static OnceLock<BTreeMap<String, Tune>> {
    static TUNING: OnceLock<BTreeMap<String, Tune>> = OnceLock::new();
    &TUNING
}

/// The tuning file read once.
///
/// # Panics
/// When the compiled-in tuning cannot be read (the tests read it on every build).
fn tuning() -> &'static BTreeMap<String, Tune> {
    static_tuning().get_or_init(|| {
        serde_json::from_str(TUNING_JSON).unwrap_or_else(|e| panic!("the compiled-in data/tuning.json: {e}"))
    })
}

/// Plays this process with `json` (the shape of `data/tuning.json`) in place of the compiled-in tuning: the tuner
/// (`examples/tune.rs`) sets `{}` and plays candidate numbers on kits of its own. Must come before any fighter is
/// made; refused once the tuning has been read, or when `json` does not read.
pub fn set_tuning(json: &str) -> Result<(), String> {
    let map: BTreeMap<String, Tune> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    static_tuning()
        .set(map)
        .map_err(|_| "the tuning was already read".to_string())
}

/// The power a fighter fights with: the table's, with `data/tuning.json`'s `sends`, `reach` and `taps` for that
/// fighter where it gives them.
pub fn tuned(k: &Kit) -> Power {
    tuning().get(k.fighter).map_or(k.power, |t| t.apply(k.power))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// The design's tables folder, three levels up from this crate.
    fn tables() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../docs/studio/stage-dive")
    }

    /// The rows of a CSV file (header skipped), with quoted fields.
    fn read_csv(name: &str) -> Vec<Vec<String>> {
        let text = std::fs::read_to_string(tables().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut rows = Vec::new();
        for line in text.lines().skip(1).filter(|l| !l.is_empty()) {
            let mut fields = vec![String::new()];
            let mut quoted = false;
            let mut chars = line.chars().peekable();
            while let Some(ch) = chars.next() {
                match ch {
                    '"' if quoted && chars.peek() == Some(&'"') => {
                        chars.next();
                        fields.last_mut().unwrap().push('"');
                    }
                    '"' => quoted = !quoted,
                    ',' if !quoted => fields.push(String::new()),
                    _ => fields.last_mut().unwrap().push(ch),
                }
            }
            rows.push(fields);
        }
        rows
    }

    fn family(word: &str) -> Family {
        match word {
            "Brass" => Family::Brass,
            "Low brass" => Family::LowBrass,
            "Woodwinds" => Family::Woodwinds,
            "Saxes" => Family::Saxes,
            "Strings" => Family::Strings,
            "Plucked" => Family::Plucked,
            "Percussion" => Family::Percussion,
            "Keys and electronic" => Family::KeysAndElectronic,
            _ => panic!("family {word}"),
        }
    }

    fn size(word: &str) -> Size {
        match word {
            "Light" => Size::Light,
            "Medium" => Size::Medium,
            "Heavy" => Size::Heavy,
            _ => panic!("size {word}"),
        }
    }

    fn form(word: &str) -> Form {
        match word {
            "2 pushes" => Form::TwoPushes,
            "3 pushes" => Form::ThreePushes,
            "Many pushes" => Form::ManyPushes,
            "Big ring" => Form::BigRing,
            "Line" => Form::Line,
            "Wave" => Form::Wave,
            "Every enemy" => Form::EveryEnemy,
            "Swarm" => Form::Swarm,
            "Drop" => Form::Drop,
            "Giant" => Form::Giant,
            "Big fan" => Form::BigFan,
            "Chain" => Form::Chain,
            "Sticky" => Form::Sticky,
            "Guard" => Form::Guard,
            "Freeze" => Form::Freeze,
            "Wall" => Form::Wall,
            "Trick" => Form::Trick,
            _ => panic!("form {word}"),
        }
    }

    /// (sends, taps) for a Sends cell.
    fn sends(word: &str) -> (u8, u8) {
        match word {
            "1 + 1 + 1" => (1, 3),
            "1 + 1" => (1, 2),
            "1, or 3 after a rest" | "1 each" => (1, 1),
            "\u{2013}" => (0, 1),
            n => (n.parse().unwrap_or_else(|_| panic!("sends {n}")), 1),
        }
    }

    fn reach(word: &str) -> u8 {
        match word {
            "next to it" | "round it" => 1,
            "2 squares" => 2,
            "line" => LINE,
            n => n.parse().unwrap_or_else(|_| panic!("reach {n}")),
        }
    }

    fn key(shown: &str) -> String {
        if shown == "French Horn" {
            "HORN".into()
        } else {
            shown.to_uppercase()
        }
    }

    #[test]
    fn a_fighter_without_moves_is_named_as_shown() {
        assert_eq!(no_moves("VOICE"), "MIC has no Stage Dive moves yet");
        assert_eq!(no_moves("TARGET DUMMY"), "TARGET DUMMY has no Stage Dive moves yet");
    }

    #[test]
    fn table_matches_csv() {
        let powers = read_csv("powers.csv");
        let specials = read_csv("specials.csv");
        assert_eq!(powers.len(), 49);
        assert_eq!(specials.len(), 147);
        for (k, row) in KITS.iter().zip(&powers) {
            assert_eq!(k.shown, row[1]);
            assert_eq!(k.fighter, key(&row[1]));
            assert_eq!(k.family, family(&row[0]), "{}", k.shown);
            assert_eq!(k.size, size(&row[2]), "{}", k.shown);
            assert_eq!(k.attack, row[3], "{}", k.shown);
            assert_eq!(format!("{:?}", k.power.shape), row[4], "{}", k.shown);
            assert_eq!((k.power.sends, k.power.taps), sends(&row[5]), "{}", k.shown);
            assert_eq!(k.power.reach, reach(&row[6]), "{}", k.shown);
            let rested = if k.shown == "Viola" { 3 } else { k.power.sends };
            assert_eq!(k.power.rested, rested, "{}", k.shown);
        }
        let mut own_rows = 0;
        for (i, row) in specials.iter().enumerate() {
            let k = &KITS[i / 3];
            let s = &k.specials[i % 3];
            assert_eq!(k.shown, row[1]);
            assert_eq!(k.family, family(&row[0]));
            let slot = match s.level {
                Level::Lv2 => "LV2",
                Level::Lv3 => "LV3",
                Level::Low => "LOW",
            };
            assert_eq!(slot, row[2], "{} {}", k.shown, s.name);
            assert_eq!(s.name, row[3], "{}", k.shown);
            assert_eq!(s.form, form(&row[4]), "{} {}", k.shown, s.name);
            let has_rule = !row[5].trim().is_empty();
            assert_eq!(s.own != Own::None, has_rule, "{} {}", k.shown, s.name);
            own_rows += usize::from(has_rule);
        }
        assert_eq!(own_rows, 18);
    }

    #[test]
    fn every_key_is_ported() {
        let ported =
            std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../bf-content/src/registry.rs"))
                .unwrap();
        for k in &KITS {
            assert!(
                ported.contains(&format!("    \"{}\",\n", k.fighter)),
                "{} is not in PORTED",
                k.fighter
            );
        }
    }

    fn counts<T: Ord>(items: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
        let mut out = BTreeMap::new();
        for it in items {
            *out.entry(it).or_insert(0) += 1;
        }
        out
    }

    #[test]
    fn shape_counts() {
        use Shape::*;
        let want = BTreeMap::from([
            (Shove, 14),
            (Fan, 4),
            (Pierce, 4),
            (Lob, 4),
            (Stomp, 3),
            (Crack, 3),
            (Hook, 3),
            (Chain, 3),
            (Wall, 3),
            (Sticky, 2),
            (Swap, 2),
            (Spin, 2),
            (Throw, 1),
            (Slick, 1),
        ]);
        assert_eq!(counts(KITS.iter().map(|k| k.power.shape)), want);
    }

    #[test]
    fn form_counts() {
        use Form::*;
        let want = BTreeMap::from([
            (TwoPushes, 23),
            (Wave, 15),
            (BigFan, 14),
            (ThreePushes, 12),
            (BigRing, 10),
            (Drop, 10),
            (Guard, 9),
            (Sticky, 9),
            (Giant, 8),
            (Line, 7),
            (Freeze, 6),
            (EveryEnemy, 6),
            (Swarm, 5),
            (Trick, 5),
            (ManyPushes, 4),
            (Chain, 3),
            (Wall, 1),
        ]);
        assert_eq!(
            counts(KITS.iter().flat_map(|k| k.specials.iter().map(|s| s.form))),
            want
        );
    }

    #[test]
    fn size_counts() {
        let want = BTreeMap::from([(Size::Light, 13), (Size::Medium, 19), (Size::Heavy, 17)]);
        assert_eq!(counts(KITS.iter().map(|k| k.size)), want);
    }

    #[test]
    fn trick_kinds() {
        let tricks: Vec<Own> = KITS
            .iter()
            .flat_map(|k| k.specials)
            .filter(|s| s.form == Form::Trick)
            .map(|s| s.own)
            .collect();
        assert_eq!(
            tricks,
            [
                Own::CopyLast,
                Own::LightsOut,
                Own::MakeLight,
                Own::Unstoppable,
                Own::Rewind
            ]
        );
    }

    #[test]
    fn row_rules_and_ground_numbers() {
        let rule = |name: &str| kit(name).unwrap().power.rule;
        assert_eq!(rule("MELLOPHONE"), RowRule::Echo);
        assert_eq!(rule("SOUSAPHONE"), RowRule::UnderFirst);
        assert_eq!(KITS.iter().filter(|k| k.power.rule != RowRule::None).count(), 11);
        let walls: Vec<_> = KITS
            .iter()
            .filter(|k| k.power.wall_len > 0)
            .map(|k| (k.fighter, k.power.wall_len))
            .collect();
        assert_eq!(walls, [("BASS SAX", 2), ("HARP", 3), ("PIANO", 3)]);
        let wet: Vec<_> = KITS
            .iter()
            .filter(|k| k.power.wet > 0)
            .map(|k| (k.fighter, k.power.wet))
            .collect();
        assert_eq!(wet, [("UKULELE", 4)]);
    }

    #[test]
    fn fighter_without_row_refused() {
        assert!(kit("TARGET DUMMY").is_none());
        assert!(kit("VOICE").is_none());
        assert_eq!(kit("HORN").unwrap().shown, "French Horn");
        assert_eq!(kit("SUB-CONTRABASS SAX").unwrap().shown, "Sub-contrabass Sax");
    }

    #[test]
    fn size_changes_sends() {
        assert_eq!(Size::Light.sent(2), 3);
        assert_eq!(Size::Heavy.sent(1), 1);
        assert_eq!(Size::Heavy.sent(3), 2);
        assert_eq!(Size::Medium.sent(2), 2);
        assert_eq!(Size::Light.sent(0), 0);
        assert_eq!(Size::Heavy.sent(0), 0);
    }

    #[test]
    fn set_tuning_refused_once_read() {
        let _ = tuned(&KITS[0]);
        assert_eq!(set_tuning("{}"), Err("the tuning was already read".to_string()));
        assert!(set_tuning("not json").is_err());
    }

    #[test]
    fn tuning_overrides_only_what_it_names() {
        let flute = kit("FLUTE").unwrap();
        for k in &KITS {
            let _ = tuned(k);
        }
        let tune: Tune = serde_json::from_str(r#"{ "reach": 6 }"#).unwrap();
        assert_eq!(
            tune.apply(flute.power),
            Power {
                reach: 6,
                ..flute.power
            }
        );
        let all: BTreeMap<String, Tune> =
            serde_json::from_str(r#"{ "FLUTE": { "sends": 3, "reach": 5, "taps": 2 } }"#).unwrap();
        let p = all["FLUTE"].apply(flute.power);
        assert_eq!((p.sends, p.reach, p.taps, p.rested), (3, 5, 2, flute.power.rested));
        assert!(
            tuning().keys().all(|name| kit(name).is_some()),
            "tuning names a fighter with no row"
        );
    }

    #[test]
    fn tuning_file_is_sound() {
        // Every key a roster fighter, only the three numbers a tune may change (never `size` or `rested`), each 1 or
        // more.
        let file: BTreeMap<String, BTreeMap<String, serde_json::Value>> = serde_json::from_str(TUNING_JSON).unwrap();
        assert!(!file.is_empty());
        for (name, entry) in &file {
            assert!(kit(name).is_some(), "{name} is not a roster fighter");
            assert!(!entry.is_empty(), "{name} changes nothing");
            for (key, value) in entry {
                assert!(["sends", "reach", "taps"].contains(&key.as_str()), "{name}: {key}");
                assert!(value.as_u64().is_some_and(|v| v >= 1), "{name}: {key} {value}");
            }
        }
    }
}
