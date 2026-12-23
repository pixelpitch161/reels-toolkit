//! A Stage Dive's settings (the `[stage_dive]` table; `docs/studio/2026-12-23-stage-dive-full-health-design.md`): the
//! kind of fight, who is on each side, the stage, the start squares, and the two dials that keep this match-up on this
//! stage fair and on time. They are plain values: the engine (`bf-dive`) reads them into its own set-up and knows the
//! ready stages and the shapes, and this file checks what can be checked without it.

use serde::{Deserialize, Serialize};

use super::{FightFileError, NameStatus, RETIRED, err};

/// The kinds of fight, as a fight file writes them: one on one, two teams of 2 to 4, and a Free For All of 3 to 6.
pub const DIVE_KINDS: [&str; 3] = ["duel", "teams", "free_for_all"];

/// How the fighters start: Line, Wall and Arrow (two sides), as far apart as can be (a Free For All), by the dice, and
/// by hand.
pub const DIVE_STARTS: [&str; 6] = ["line", "wall", "arrow", "apart", "dice", "hand"];

/// The plain square, sized by the number of fighters: the stage when nobody chose one.
pub const PLAIN_STAGE: &str = "plain";

/// A stage of the user's own, whose shape is in the file.
pub const OWN_STAGE: &str = "own";

/// How many fighters a team may have (both ends included).
pub const TEAM: (usize, usize) = (2, 4);

/// How many fighters a Free For All may have (both ends included).
pub const FREE_FOR_ALL: (usize, usize) = (3, 6);

/// What a dial may be set to (both ends included).
pub const DIAL: (f64, f64) = (0.05, 20.0);

/// A Stage Dive's settings (the `[stage_dive]` table).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiveSettings {
    /// The kind of fight, one of [`DIVE_KINDS`].
    pub kind: String,
    /// Each side's fighters by roster name, in line-up order (a Free For All: one a side). The fight file's
    /// `fighters` are the first two sides' first fighters.
    pub sides: Vec<Vec<String>>,
    /// The stage: [`PLAIN_STAGE`], a ready stage's key, or [`OWN_STAGE`].
    pub stage: String,
    /// What the user calls their own stage (nothing for the others).
    pub name: String,
    /// The user's own stage as rows of `#` floor, `=` bridge and `.` gap, the first at the back by the LED wall
    /// (nothing for the others).
    pub map: Vec<String>,
    /// How the fighters start, one of [`DIVE_STARTS`].
    pub start: String,
    /// The start squares as `[column, row]` (column 0 at the left, row 0 at the back by the LED wall), fighter by
    /// fighter, side by side: none for a formation's own squares, else one a fighter (squares moved on the desk, the
    /// dice's roll, or set by hand).
    pub squares: Vec<[u8; 2]>,
    /// Pace: how hard everybody hits, so the fight ends when the video needs it. 0 until the app has set it: the
    /// engine then takes its first guess for the stage.
    pub pace: f64,
    /// Home: how hard each side hits, so the stage helps nobody too much. Nothing until the app has set it, else one a
    /// side.
    pub home: Vec<f64>,
}

impl Default for DiveSettings {
    /// Teams (three a side once the desk fills the sides from the pair) on the plain square, from Line, with no
    /// squares of its own and no dial set.
    fn default() -> DiveSettings {
        DiveSettings {
            kind: "teams".to_string(),
            sides: Vec::new(),
            stage: PLAIN_STAGE.to_string(),
            name: String::new(),
            map: Vec::new(),
            start: "line".to_string(),
            squares: Vec::new(),
            pace: 0.0,
            home: Vec::new(),
        }
    }
}

impl DiveSettings {
    /// How many fighters there are, on every side.
    pub fn heads(&self) -> usize {
        self.sides.iter().map(Vec::len).sum()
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
    /// against the roster when `names` is given), the pair in `fighters`, the stage, the start for the kind, the
    /// squares, and the dials.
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
        self.check_stage()?;
        self.check_start()?;
        self.check_squares()?;
        self.check_dials()
    }

    /// The sides fit the kind: one on one 1 v 1; teams 2 v 2 to 4 v 4, the same number on both sides; a Free For All 3
    /// to 6 sides of one.
    fn check_sides(&self) -> Result<(), FightFileError> {
        let refuse = |words: &str| Err(err("stage_dive.sides", words));
        let sides = &self.sides;
        let two = sides.len() == 2;
        let (t_lo, t_hi) = TEAM;
        let (f_lo, f_hi) = FREE_FOR_ALL;
        match self.kind.as_str() {
            "duel" if !two || sides.iter().any(|s| s.len() != 1) => refuse("a one on one has one fighter a side"),
            "teams" if !two || sides.iter().any(|s| !(t_lo..=t_hi).contains(&s.len())) => {
                refuse(&format!("teams are two sides of {t_lo} to {t_hi} fighters"))
            }
            "teams" if sides[0].len() != sides[1].len() => refuse("both teams have the same number of fighters"),
            "free_for_all" if !(f_lo..=f_hi).contains(&sides.len()) || sides.iter().any(|s| s.len() != 1) => {
                refuse(&format!("a Free For All has {f_lo} to {f_hi} fighters, one a side"))
            }
            _ => Ok(()),
        }
    }

    /// A stage is a word, and only the user's own brings a map, of rows as long as each other and of `#`, `=` and `.`.
    /// The engine knows the ready stages and what makes a shape playable.
    fn check_stage(&self) -> Result<(), FightFileError> {
        let own = self.stage == OWN_STAGE;
        if self.stage.is_empty() || self.stage.chars().any(|c| !c.is_ascii_lowercase() && c != '_') {
            return Err(err(
                "stage_dive.stage",
                format!(
                    "must be {PLAIN_STAGE}, {OWN_STAGE} or a ready stage, found {:?}",
                    self.stage
                ),
            ));
        }
        if own == self.map.is_empty() {
            let words = if own {
                "a stage of your own needs its rows"
            } else {
                "only a stage of your own has rows here"
            };
            return Err(err("stage_dive.map", words));
        }
        for (i, row) in self.map.iter().enumerate() {
            let field = format!("stage_dive.map[{i}]");
            if let Some(c) = row.chars().find(|c| !matches!(c, '#' | '=' | '.')) {
                return Err(err(field, format!("must be # floor, = bridge and . gap, found {c:?}")));
            }
            if row.is_empty() || row.len() != self.map[0].len() {
                return Err(err(field, "must be as long as the first row"));
            }
        }
        if !own && !self.name.is_empty() {
            return Err(err("stage_dive.name", "only a stage of your own has a name here"));
        }
        Ok(())
    }

    /// The start is a word of [`DIVE_STARTS`] that fits the kind: `apart` only for a Free For All, Line, Wall and
    /// Arrow only for two sides; the dice and by hand for any.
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
            "apart" if !free_for_all => Err(err(
                field,
                "apart is a Free For All's start (two sides start from line, wall, arrow, dice or hand)",
            )),
            "line" | "wall" | "arrow" if free_for_all => Err(err(
                field,
                format!(
                    "{} is a start for two sides (a Free For All starts from apart, dice or hand)",
                    self.start
                ),
            )),
            _ => Ok(()),
        }
    }

    /// The squares are none (a formation's own) or one a fighter, apart, and on the floor of the user's own stage; the
    /// dice and by hand need theirs.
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
        for (i, sq) in self.squares.iter().enumerate() {
            let field = format!("{field}[{i}]");
            let row = self.map.get(usize::from(sq[1])).map(String::as_bytes);
            let on = row.and_then(|r| r.get(usize::from(sq[0]))).is_some_and(|&c| c != b'.');
            if !self.map.is_empty() && !on {
                return Err(err(field, format!("[{}, {}] is off the stage", sq[0], sq[1])));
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

    /// Each dial is unset or in [`DIAL`], and Home has one a side.
    fn check_dials(&self) -> Result<(), FightFileError> {
        let (lo, hi) = DIAL;
        let within = |x: f64| (lo..=hi).contains(&x);
        if self.pace != 0.0 && !within(self.pace) {
            return Err(err(
                "stage_dive.pace",
                format!("must be 0 (not set) or {lo} to {hi}, found {}", self.pace),
            ));
        }
        if !self.home.is_empty() && self.home.len() != self.sides.len() {
            return Err(err(
                "stage_dive.home",
                format!(
                    "must be none or one a side ({}), found {}",
                    self.sides.len(),
                    self.home.len()
                ),
            ));
        }
        if let Some(i) = self.home.iter().position(|&x| !within(x)) {
            return Err(err(
                format!("stage_dive.home[{i}]"),
                format!("must be {lo} to {hi}, found {}", self.home[i]),
            ));
        }
        Ok(())
    }
}
