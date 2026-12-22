//! The colour designs (2026-12-09): a fighter's instrument repainted in its natural material and its fighter
//! colour, as the owner picked them one instrument at a time (the pick codes are his: T3, V30, ...).
//!
//! A fight file names the design each fighter wears in `picture.designs`, a number for each corner: 0 is the
//! instrument as it always was, 1 a fighter's first design. A fight made before the designs has no such key and is
//! drawn as it was; the app writes each fighter's newest design into the fights it makes ([`latest_design`]). A
//! design is never changed once it has shipped: a new look for a fighter is its next number.
//!
//! A design is the fighter's model with the paint on it, its faces cut into the small cells the paint needs: a
//! painted model (`data/designs/<NAME>.<n>.bfpm`, made by the paint kit in `studio/scripts/designs/` and packed by
//! its `pack.py`; `bf_picture::sprite::Mesh::from_painted` reads it). The picture is handed the painted model in
//! place of the fighter's own, and a look that draws its instrument itself is told with
//! [`bf_picture::look::Look::wear`].

use bf_core::fightfile::FightFile;
use bf_picture::look::Look;
use bf_picture::sprite::Mesh;

use crate::error::ContentError;

/// One colour design of a fighter.
#[derive(Clone, Copy, Debug)]
pub struct Design {
    /// The fighter's roster name.
    pub fighter: &'static str,
    /// The owner's pick code on the fighter's design page.
    pub code: &'static str,
    /// The design's name on that page.
    pub title: &'static str,
    /// The painted model, packed.
    painted: &'static [u8],
}

macro_rules! design {
    ($fighter:literal, $n:literal, $code:literal, $title:literal) => {
        Design {
            fighter: $fighter,
            code: $code,
            title: $title,
            painted: include_bytes!(concat!("../data/designs/", $fighter, ".", $n, ".bfpm")),
        }
    };
}

/// Every design, a fighter's in the order of their numbers (the first listed is its design 1).
static DESIGNS: [Design; 48] = [
    design!("TUBA", "1", "T3", "Indigo lacquer"),
    design!("VIOLIN", "1", "V30", "Baroque"),
    design!("CLARINET", "1", "C11", "Neon"),
    design!("PIANO", "1", "P21", "Racing belt"),
    design!("DRUMS", "1", "D31", "Record"),
    design!("ACCORDION", "1", "A14", "Keyboard fade"),
    design!("TRUMPET", "1", "TR15", "Ember"),
    design!("ORGAN", "1", "O33", "Equaliser"),
    design!("EUPHONIUM", "1", "E18", "Mortar"),
    design!("MARIMBA", "1", "M34", "Stage curtain"),
    design!("FLUTE", "1", "F6", "Three joints"),
    design!("SOUSAPHONE", "1", "S37", "Swirl"),
    design!("HORN", "1", "H18", "Ember"),
    design!("TIMPANI", "1", "TI11", "Tempered steel"),
    design!("PICCOLO", "1", "PC9", "Gold trim"),
    design!("TROMBONE", "1", "TB15", "Rose brass"),
    design!("HARP", "1", "HP17", "Dusk"),
    design!("CELLO", "1", "CE13", "Classic burst"),
    design!("ELECTRIC", "1", "EG12", "Racing stripes"),
    design!("BAGPIPES", "1", "BP2", "Brighter tartan"),
    design!("UKULELE", "1", "UK18", "Palm sunset"),
    design!("SYNTH", "1", "SY7", "Reverse keys"),
    design!("TURNTABLES", "1", "TT18", "Hypno spiral"),
    design!("CONTRABASS", "1", "CB11", "Royal gold"),
    design!("VIOLA", "1", "VA9", "Peacock and gold"),
    design!("BARI SAX", "1", "BR16", "Black to coral"),
    design!("ALTO SAX", "1", "AS10", "Silver and violet"),
    design!("TENOR SAX", "1", "TS13", "Lantern"),
    design!("BASSOON", "1", "BN1", "Green rings"),
    design!("BASS CLARINET", "1", "BC17", "Night sky"),
    design!("OBOE", "1", "OB7", "Rosewood and olive"),
    design!("BASS TRUMPET", "1", "BT16", "Valkyrie wing"),
    design!("CONTRABASSOON", "1", "CF5", "Red lacquer"),
    design!("ENGLISH HORN", "1", "EH5", "Black and mauve"),
    design!("BARITONE HORN", "1", "BH19", "Racing stripe"),
    design!("OPHICLEIDE", "1", "OP6", "Silver and olive"),
    design!("BASS GUITAR", "1", "BG11", "Pale burst"),
    design!("SNARE DRUM", "1", "SN6", "Blackout hardware"),
    design!("MELLOPHONE", "1", "ML7", "Gold trim"),
    design!("FLUGELHORN", "1", "FH17", "Camo"),
    design!("CORNET", "1", "CO9", "Wine and rose"),
    design!("SOPRANO SAX", "1", "SP8", "Black, green and gold"),
    design!("CONTRABASS CLARINET", "1", "CK8", "Deep sea"),
    design!("SOPRILLO SAX", "1", "SQ1", "Yellow body"),
    design!("OCTOBASS", "1", "OC8", "Amber burst"),
    design!("SUB-CONTRABASS SAX", "1", "SU2", "Brass bell"),
    design!("ACOUSTIC", "1", "AC9", "Cherry burst"),
    design!("BASS DRUM", "1", "BD1", "Slate ring"),
];

/// The designs of `fighter`, its design 1 first; empty for a fighter without one.
pub fn designs(fighter: &str) -> impl Iterator<Item = &'static Design> {
    let fighter = fighter.to_string();
    DESIGNS.iter().filter(move |d| d.fighter == fighter)
}

/// The number of the newest design of `fighter`: what a fight made today has it wear. 0 for a fighter without one.
pub fn latest_design(fighter: &str) -> u32 {
    designs(fighter).count() as u32
}

/// Design `n` of `fighter` (1 is its first), or `None`: `n` is 0, or the fighter has no such design.
pub fn design(fighter: &str, n: u32) -> Option<&'static Design> {
    designs(fighter).nth((n as usize).checked_sub(1)?)
}

impl Design {
    /// The fighter's model with this design painted on.
    pub fn mesh(&self) -> Mesh {
        // the bytes are compiled in and the tests read every one of them
        Mesh::from_painted(self.painted).expect("a design's painted model reads")
    }
}

/// The model fighter `name` is drawn from when it wears design `n`: the painted model, or `None` for no design
/// (0) and for a design this app does not have.
pub fn painted(name: &str, n: u32) -> Option<Mesh> {
    design(name, n).map(Design::mesh)
}

/// Tells `look` the design its fighter wears (nothing for 0).
pub(crate) fn dress(look: &mut dyn Look, name: &str, n: u32) {
    if n > 0 {
        look.wear(n, painted(name, n).as_ref());
    }
}

/// Whether every design `ff` names is one this app has: `picture.designs[k]` is 0 or one of that fighter's.
///
/// # Errors
/// `picture.designs[1]: TROMBONE has no colour design 1 (it has none)`.
pub(crate) fn check(ff: &FightFile) -> Result<(), ContentError> {
    for (k, (name, &n)) in ff.fighters.iter().zip(&ff.picture.designs).enumerate() {
        if n > 0 && design(name, n).is_none() {
            let has = match latest_design(name) {
                0 => "it has none".to_string(),
                1 => "it has 1".to_string(),
                m => format!("it has 1 to {m}"),
            };
            return Err(ContentError::field(
                format!("picture.designs[{k}]"),
                format!("{name} has no colour design {n} ({has})"),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{roster, starter};

    #[test]
    fn every_design_is_a_roster_fighters_and_its_painted_model_reads() {
        for d in &DESIGNS {
            assert!(
                roster().iter().any(|f| f.name == d.fighter),
                "{} is in the roster",
                d.fighter
            );
            let painted = d.mesh();
            let plain = crate::mesh(d.fighter).expect("its own model");
            assert!(!painted.faces.is_empty(), "{}", d.fighter);
            // the paint cuts faces up and never moves the instrument: the two models fill the same box
            let bounds = |m: &Mesh| {
                let mut b = [[f64::MAX, f64::MIN]; 3];
                for p in m.faces.iter().filter(|f| f.gid != 1).flat_map(|f| &f.p) {
                    for (b, &x) in b.iter_mut().zip(p) {
                        *b = [b[0].min(x), b[1].max(x)];
                    }
                }
                b
            };
            for (a, b) in bounds(&painted).iter().zip(bounds(&plain)) {
                assert!(
                    (a[0] - b[0]).abs() < 0.08 && (a[1] - b[1]).abs() < 0.08,
                    "{}: {a:?} against {b:?}",
                    d.fighter
                );
            }
        }
    }

    #[test]
    fn a_fighters_designs_are_numbered_from_one() {
        assert_eq!(latest_design("TUBA"), 1);
        assert_eq!(latest_design("BASS SAX"), 0);
        assert_eq!(design("TUBA", 1).map(|d| d.code), Some("T3"));
        assert_eq!(design("HORN", 1).map(|d| d.title), Some("Ember"));
        assert!(design("TUBA", 0).is_none() && design("TUBA", 2).is_none() && design("BASS SAX", 1).is_none());
    }

    #[test]
    fn a_fight_file_can_only_name_a_design_the_fighter_has() {
        let mut ff = starter("TUBA", "BASS SAX").expect("the starter");
        assert_eq!(ff.picture.designs, [0, 0]);
        check(&ff).expect("no designs");
        ff.picture.designs = [1, 0];
        check(&ff).expect("the Tuba's first");
        ff.picture.designs = [1, 1];
        let e = check(&ff).expect_err("the Bass Drum has none").to_string();
        assert!(
            e.contains("picture.designs[1]") && e.contains("BASS SAX has no colour design 1"),
            "{e}"
        );
        ff.picture.designs = [2, 0];
        let e = check(&ff).expect_err("the Tuba has one").to_string();
        assert!(e.contains("picture.designs[0]") && e.contains("it has 1"), "{e}");
    }
}
