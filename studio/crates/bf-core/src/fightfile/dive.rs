//! A Stage Dive's settings (the `[stage_dive]` table; `docs/studio/2026-12-17-stage-dive-design.md` sections 5.1 to
//! 5.3 and 8.2): the kind of match, who is on each side, the stage and the start squares. They are plain values: the
//! engine (`bf-stagedive`) reads them into its own set-up, and this file checks what can be checked without it.

use serde::{Deserialize, Serialize};

use super::{FightFileError, NameStatus, RETIRED, err};

/// The kinds of match, as a fight file writes them: one on one (best of three), squads of one instrument a side,
/// mixed pairs of two instruments a side, and a Free For All of 3 to 6 fighters.
pub const DIVE_KINDS: [&str; 4] = ["duel", "squads", "pairs", "free_for_all"];

/// The stage shapes (Square, the Shape menu's only one for now).
pub const DIVE_SHAPES: [&str; 1] = ["square"];

/// How the fighters start: the presets Line, Wall and Arrow (two sides) and Ring (a Free For All), the dice, and by
/// hand.
pub const DIVE_STARTS: [&str; 6] = ["line", "wall", "arrow", "ring", "dice", "hand"];

/// The stage sides that can be set by hand (5 by 5 to 8 by 8); 0 is Auto, the side for the head count.
pub const DIVE_STAGE: (u8, u8) = (5, 8);

/// How many fighters a squad side may have (both ends included).
pub const SQUAD: (usize, usize) = (2, 4);

/// How many fighters a Free For All may have (both ends included).
pub const FREE_FOR_ALL: (usize, usize) = (3, 6);

/// A Stage Dive's settings (the `[stage_dive]` table).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiveSettings {
    /// The kind of match, one of [`DIVE_KINDS`].
    pub kind: String,
    /// Each side's fighters by roster name, in line-up order (a Free For All: one a side). The fight file's
    /// `fighters` are the first two sides' first fighters.
    pub sides: Vec<Vec<String>>,
    /// The stage's side in squares: 0 for Auto (5 for 2 fighters, 6 for 3 or 4, 7 for more), else 5 to 8.
    pub stage: u8,
    /// The stage's shape, one of [`DIVE_SHAPES`].
    pub shape: String,
    /// How the fighters start, one of [`DIVE_STARTS`].
    pub start: String,
    /// The start squares as `[column, row]` (column 0 at the left, row 0 at the back by the LED wall), fighter by
    /// fighter, side by side: none for a preset's own squares, else one a fighter (squares moved on the desk, the
    /// dice's roll, or set by hand).
    pub squares: Vec<[u8; 2]>,
}

impl Default for DiveSettings {
    /// Squads (three a side once the desk fills the sides from the pair), the stage on Auto, square, from Line, with
    /// no squares of its own.
    fn default() -> DiveSettings {
        DiveSettings {
            kind: "squads".to_string(),
            sides: Vec::new(),
            stage: 0,
            shape: DIVE_SHAPES[0].to_string(),
            start: "line".to_string(),
            squares: Vec::new(),
        }
    }
}

impl DiveSettings {
    /// How many fighters there are, on every side.
    pub fn heads(&self) -> usize {
        self.sides.iter().map(Vec::len).sum()
    }

    /// The stage's side in squares: the one set, or on Auto the side for the head count (2 fighters on 5 by 5, 3 or
    /// 4 on 6 by 6, more on 7 by 7; design 5.2).
    pub fn stage_side(&self) -> u8 {
        match (self.stage, self.heads()) {
            (0, 0..=2) => 5,
            (0, 3..=4) => 6,
            (0, _) => 7,
            (n, _) => n,
        }
    }

    /// The fight file's pair for these sides: the first two sides' first fighters (`None` with fewer than two sides
    /// or an empty one of them).
    pub fn pair(&self) -> Option<[&str; 2]> {
        match self.sides.as_slice() {
            [a, b, ..] => Some([a.first()?.as_str(), b.first()?.as_str()]),
            _ => None,
        }
    }

    /// The checks of `parse` and `validate`, in a fixed order: the kind, the sides for the kind (and each fighter
    /// against the roster when `names` is given), the pair in `fighters`, the stage, the shape, the start for the
    /// kind, and the squares.
    pub(super) fn check(
        &self,
        fighters: &[String],
        names: Option<&dyn Fn(&str) -> NameStatus>,
    ) -> Result<(), FightFileError> {
        if !DIVE_KINDS.contains(&self.kind.as_str()) {
            return Err(err(
                "stage_dive.kind",
                format!("must be one of {}, found {:?}", DIVE_KINDS.join(", "), self.kind),
            ));
        }
        self.check_sides()?;
        for (i, side) in self.sides.iter().enumerate() {
            for (j, name) in side.iter().enumerate() {
                let field = format!("stage_dive.sides[{i}][{j}]");
                let status = names.map(|f| f(name));
                if RETIRED.contains(&name.as_str()) || status == Some(NameStatus::Retired) {
                    return Err(err(field, format!("{name:?} is retired")));
                }
                if status == Some(NameStatus::Unknown) {
                    return Err(err(field, format!("{name:?} is not in the roster")));
                }
            }
        }
        if let Some([a, b]) = self.pair()
            && fighters != [a, b]
        {
            return Err(err(
                "fighters",
                format!("must be the first two sides' first fighters in stage_dive.sides, {a:?} and {b:?}"),
            ));
        }
        let (lo, hi) = DIVE_STAGE;
        if self.stage != 0 && !(lo..=hi).contains(&self.stage) {
            return Err(err(
                "stage_dive.stage",
                format!("must be 0 (Auto) or {lo} to {hi} squares a side, found {}", self.stage),
            ));
        }
        if !DIVE_SHAPES.contains(&self.shape.as_str()) {
            return Err(err(
                "stage_dive.shape",
                format!("must be one of {}, found {:?}", DIVE_SHAPES.join(", "), self.shape),
            ));
        }
        self.check_start()?;
        self.check_squares()
    }

    /// The sides fit the kind: one on one 1 + 1; squads 2 + 2 of 2 to 4, one instrument a side, at most one apart;
    /// mixed pairs 2 + 2 of two different instruments a side; a Free For All 3 to 6 sides of one.
    fn check_sides(&self) -> Result<(), FightFileError> {
        let refuse = |words: &str| Err(err("stage_dive.sides", words));
        let sides = &self.sides;
        let one_instrument = |s: &[String]| s.iter().all(|n| *n == s[0]);
        let two = sides.len() == 2;
        let (s_lo, s_hi) = SQUAD;
        let (f_lo, f_hi) = FREE_FOR_ALL;
        match self.kind.as_str() {
            "duel" if !two || sides.iter().any(|s| s.len() != 1) => refuse("a one on one has one fighter a side"),
            "squads" if !two || sides.iter().any(|s| !(s_lo..=s_hi).contains(&s.len())) => {
                refuse(&format!("squads are two sides of {s_lo} to {s_hi} fighters"))
            }
            "squads" if sides[0].len().abs_diff(sides[1].len()) > 1 => {
                refuse("squad sides differ by one fighter at most")
            }
            "squads" if !sides.iter().all(|s| one_instrument(s)) => refuse("a squad side is one instrument"),
            "pairs" if !two || sides.iter().any(|s| s.len() != 2) => refuse("mixed pairs have 2 fighters a side"),
            "pairs" if sides.iter().any(|s| one_instrument(s)) => refuse("a mixed pair is two different instruments"),
            "free_for_all" if !(f_lo..=f_hi).contains(&sides.len()) || sides.iter().any(|s| s.len() != 1) => {
                refuse(&format!("a Free For All has {f_lo} to {f_hi} fighters, one a side"))
            }
            _ => Ok(()),
        }
    }

    /// The start is a word of [`DIVE_STARTS`] that fits the kind (ruling 9): Ring only for a Free For All, Line,
    /// Wall and Arrow only for two sides; the dice and by hand for any.
    fn check_start(&self) -> Result<(), FightFileError> {
        let field = "stage_dive.start";
        if !DIVE_STARTS.contains(&self.start.as_str()) {
            return Err(err(
                field,
                format!("must be one of {}, found {:?}", DIVE_STARTS.join(", "), self.start),
            ));
        }
        let free_for_all = self.kind == "free_for_all";
        match self.start.as_str() {
            "ring" if !free_for_all => Err(err(
                field,
                "ring is a Free For All's start (two sides start from line, wall, arrow, dice or hand)",
            )),
            "line" | "wall" | "arrow" if free_for_all => Err(err(
                field,
                format!(
                    "{} is a start for two sides (a Free For All starts from ring, dice or hand)",
                    self.start
                ),
            )),
            _ => Ok(()),
        }
    }

    /// The squares are none (a preset's own) or one a fighter, apart, on the stage; the dice and by hand need theirs.
    fn check_squares(&self) -> Result<(), FightFileError> {
        let field = "stage_dive.squares";
        let heads = self.heads();
        if self.squares.is_empty() {
            if matches!(self.start.as_str(), "dice" | "hand") {
                return Err(err(
                    field,
                    format!("a start from {} needs its squares, one a fighter ({heads})", self.start),
                ));
            }
            return Ok(());
        }
        if self.squares.len() != heads {
            return Err(err(
                field,
                format!("must be none or one a fighter ({heads}), found {}", self.squares.len()),
            ));
        }
        let n = self.stage_side();
        for (i, sq) in self.squares.iter().enumerate() {
            let field = format!("{field}[{i}]");
            if sq.iter().any(|&x| x >= n) {
                return Err(err(
                    field,
                    format!("[{}, {}] is off the {n} by {n} stage", sq[0], sq[1]),
                ));
            }
            if let Some(j) = self.squares[..i].iter().position(|s| s == sq) {
                return Err(err(
                    field,
                    format!("[{}, {}] is already stage_dive.squares[{j}]", sq[0], sq[1]),
                ));
            }
        }
        Ok(())
    }
}
