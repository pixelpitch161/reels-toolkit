//! The stage: any shape of floor, bridges and gaps.
//!
//! A [`StageMap`] is rows of text, the first at the back by the LED wall: `#` floor, `=` bridge, `.` gap. A [`Stage`] is
//! that map with what the fight asks of it all the time, worked out once. Squares are `Sq { c, r }`: column 0 at the
//! left, row 0 at the back. Feet go to any of the eight squares around, but not corner to corner between two gaps.

use std::fmt;
use std::ops::Add;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// One square of the stage, or a place past it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sq {
    /// Column: 0 at the left.
    pub c: i8,
    /// Row: 0 at the back by the LED wall.
    pub r: i8,
}

impl Sq {
    /// The square in column `c`, row `r`.
    pub const fn new(c: i8, r: i8) -> Sq {
        Sq { c, r }
    }
}

/// One of the eight directions, clockwise from the right as the screen shows them: `Dir(0)` right, `Dir(2)` towards the
/// crowd, `Dir(4)` left, `Dir(6)` towards the wall; the odd ones are the diagonals between.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(transparent)]
pub struct Dir(pub u8);

impl Dir {
    /// All eight, in order.
    pub const ALL: [Dir; 8] = [Dir(0), Dir(1), Dir(2), Dir(3), Dir(4), Dir(5), Dir(6), Dir(7)];

    /// Columns moved: +1 is to the right.
    pub const fn dc(self) -> i8 {
        [1, 1, 0, -1, -1, -1, 0, 1][self.0 as usize]
    }

    /// Rows moved: +1 is towards the crowd.
    pub const fn dr(self) -> i8 {
        [0, 1, 1, 1, 0, -1, -1, -1][self.0 as usize]
    }

    /// Turned `k` eighths of a circle clockwise (negative: the other way).
    pub const fn turned(self, k: i8) -> Dir {
        Dir((self.0 as i8 + k).rem_euclid(8) as u8)
    }

    /// Whether it is a diagonal.
    pub const fn slant(self) -> bool {
        self.0 & 1 == 1
    }

    /// How many eighths of a circle lie between two directions: 0 to 4.
    pub const fn apart(self, other: Dir) -> u8 {
        let d = self.0.abs_diff(other.0);
        if d > 4 { 8 - d } else { d }
    }
}

impl Add<Dir> for Sq {
    type Output = Sq;

    fn add(self, d: Dir) -> Sq {
        Sq::new(self.c + d.dc(), self.r + d.dr())
    }
}

/// Which two halves of a stage are each other's picture, and so which ends the sides start on.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Mirror {
    /// Left and right: the sides start left and right.
    Across,
    /// Back and front: the sides start at the wall and at the crowd.
    Deep,
    /// Turned half round: the sides start at the two ends of its longer way.
    Turned,
}

impl Mirror {
    /// The square opposite `s` on a stage `w` by `h`.
    pub const fn of(self, s: Sq, w: u8, h: u8) -> Sq {
        let (c, r) = (w as i8 - 1 - s.c, h as i8 - 1 - s.r);
        match self {
            Mirror::Across => Sq::new(c, s.r),
            Mirror::Deep => Sq::new(s.c, r),
            Mirror::Turned => Sq::new(c, r),
        }
    }
}

/// Why a stage was refused, in plain words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageError(pub String);

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StageError {}

/// A stage's shape: rows of `#` floor, `=` bridge and `.` gap, the first at the back by the LED wall, all as long.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(transparent)]
pub struct StageMap {
    rows: Vec<String>,
}

/// The largest stages of your own: 8 wide and 12 deep, or 10 wide and 5 deep.
pub const LARGEST: [(u8, u8); 2] = [(8, 12), (10, 5)];

impl StageMap {
    /// The map of `rows`, refused when it is empty, ragged, or holds anything but `#`, `=` and `.`.
    pub fn parse<S: AsRef<str>>(rows: &[S]) -> Result<StageMap, StageError> {
        let refuse = |words: String| Err(StageError(words));
        let rows: Vec<String> = rows.iter().map(|r| r.as_ref().to_string()).collect();
        let w = rows.first().map_or(0, String::len);
        if w == 0 {
            return refuse("a stage needs at least one square".to_string());
        }
        for (i, row) in rows.iter().enumerate() {
            if let Some(ch) = row.chars().find(|ch| !matches!(ch, '#' | '=' | '.')) {
                return refuse(format!(
                    "row {} has {ch:?}: a stage is # floor, = bridge and . gap",
                    i + 1
                ));
            }
            if row.len() != w {
                return refuse(format!("row {} is {} wide, the first is {w}", i + 1, row.len()));
            }
        }
        if w > 64 || rows.len() > 64 {
            return refuse("a stage is 8 wide and 12 deep at most".to_string());
        }
        Ok(StageMap { rows })
    }

    /// A plain square, `n` by `n`.
    pub fn square(n: u8) -> StageMap {
        StageMap {
            rows: vec!["#".repeat(usize::from(n)); usize::from(n)],
        }
    }

    /// Its rows, the first at the back.
    pub fn rows(&self) -> &[String] {
        &self.rows
    }

    /// How many squares wide.
    pub fn w(&self) -> u8 {
        self.rows[0].len() as u8
    }

    /// How many squares deep.
    pub fn h(&self) -> u8 {
        self.rows.len() as u8
    }

    fn cell(&self, s: Sq) -> u8 {
        let (Ok(c), Ok(r)) = (usize::try_from(s.c), usize::try_from(s.r)) else {
            return b'.';
        };
        self.rows
            .get(r)
            .and_then(|row| row.as_bytes().get(c))
            .copied()
            .unwrap_or(b'.')
    }

    /// Whether `s` can be stood on: floor or bridge.
    pub fn on(&self, s: Sq) -> bool {
        self.cell(s) != b'.'
    }

    /// Whether `s` is a bridge.
    pub fn bridge(&self, s: Sq) -> bool {
        self.cell(s) == b'='
    }

    /// Every square that can be stood on, row by row from the back, each from the left.
    pub fn squares(&self) -> Vec<Sq> {
        let (w, h) = (self.w() as i8, self.h() as i8);
        let all = (0..h).flat_map(|r| (0..w).map(move |c| Sq::new(c, r)));
        all.filter(|&s| self.on(s)).collect()
    }

    /// Whether the two halves of `m` are the same.
    pub fn is_mirrored(&self, m: Mirror) -> bool {
        let (w, h) = (self.w(), self.h());
        let all = (0..h as i8).flat_map(|r| (0..w as i8).map(move |c| Sq::new(c, r)));
        all.into_iter().all(|s| self.cell(s) == self.cell(m.of(s, w, h)))
    }

    /// How its halves mirror, the longer way first; `None` when no two halves are the same.
    pub fn mirror(&self) -> Option<Mirror> {
        let ways = if self.h() > self.w() {
            [Mirror::Deep, Mirror::Across, Mirror::Turned]
        } else {
            [Mirror::Across, Mirror::Deep, Mirror::Turned]
        };
        ways.into_iter().find(|&m| self.is_mirrored(m))
    }

    /// Without the empty rows and columns around it.
    pub fn trimmed(&self) -> Option<StageMap> {
        let s = self.squares();
        let (c0, c1) = (s.iter().map(|s| s.c).min()?, s.iter().map(|s| s.c).max()?);
        let (r0, r1) = (s.iter().map(|s| s.r).min()?, s.iter().map(|s| s.r).max()?);
        let rows = &self.rows[r0 as usize..=r1 as usize];
        Some(StageMap {
            rows: rows.iter().map(|r| r[c0 as usize..=c1 as usize].to_string()).collect(),
        })
    }

    /// Whether it may be fought on by `heads` fighters: no larger than [`LARGEST`], in one piece, and with at least
    /// five squares for every two fighters.
    ///
    /// # Errors
    /// The first of these it fails, in plain words.
    pub fn check(&self, heads: usize) -> Result<(), StageError> {
        let refuse = |words: String| Err(StageError(words));
        let (w, h) = (self.w(), self.h());
        if !LARGEST.iter().any(|&(lw, lh)| w <= lw && h <= lh) {
            return refuse(format!(
                "{w} by {h} is too big: 8 wide and 12 deep, or 10 wide and 5 deep, is the most"
            ));
        }
        let stage = Stage::new(self.clone());
        if !stage.whole() {
            return refuse("not everyone could reach everyone: join the islands with a bridge".to_string());
        }
        if stage.n() * 2 < heads * 5 {
            return refuse(format!("{} squares are too few for {heads} fighters", stage.n()));
        }
        Ok(())
    }
}

/// A square's place in a [`Stage`]'s lists.
pub type At = usize;

/// A map with its squares numbered and its ways worked out.
#[derive(Clone, Debug)]
pub struct Stage {
    /// The shape.
    pub map: StageMap,
    /// Its squares, row by row from the back.
    pub sq: Vec<Sq>,
    at: Vec<i16>,
    /// Squares between any two, counted as a king walks over a board without gaps.
    far: Vec<u8>,
    /// The direction from any square towards any other.
    dir: Vec<u8>,
    /// Where a foot lands one step on in each direction, or -1.
    step: Vec<i16>,
    /// The squares in line in each direction from each square, gaps left out: (square, how many squares away).
    ray: Vec<Vec<(At, u8)>>,
}

impl Stage {
    /// The stage of `map`.
    pub fn new(map: StageMap) -> Stage {
        let sq = map.squares();
        let (w, h, n) = (map.w() as i8, map.h() as i8, sq.len());
        let mut at = vec![-1i16; usize::from(map.w()) * usize::from(map.h())];
        for (i, s) in sq.iter().enumerate() {
            at[s.r as usize * w as usize + s.c as usize] = i as i16;
        }
        let find = |s: Sq| {
            let on = s.c >= 0 && s.r >= 0 && s.c < w && s.r < h;
            if on {
                at[s.r as usize * w as usize + s.c as usize]
            } else {
                -1
            }
        };
        let (mut far, mut dir) = (vec![0u8; n * n], vec![0u8; n * n]);
        let (mut step, mut ray) = (vec![-1i16; n * 8], Vec::with_capacity(n * 8));
        for (i, &s) in sq.iter().enumerate() {
            for (j, &t) in sq.iter().enumerate() {
                let (x, y) = (t.c - s.c, t.r - s.r);
                far[i * n + j] = x.abs().max(y.abs()) as u8;
                dir[i * n + j] = towards(x, y);
            }
            for d in Dir::ALL {
                let t = find(s + d);
                let corner = d.slant() && find(Sq::new(s.c + d.dc(), s.r)) < 0 && find(Sq::new(s.c, s.r + d.dr())) < 0;
                if t >= 0 && !corner {
                    step[i * 8 + usize::from(d.0)] = t;
                }
                let line = (1..w + h).filter_map(|k| {
                    let q = find(Sq::new(s.c + k * d.dc(), s.r + k * d.dr()));
                    (q >= 0).then_some((q as At, k as u8))
                });
                ray.push(line.collect());
            }
        }
        Stage {
            map,
            sq,
            at,
            far,
            dir,
            step,
            ray,
        }
    }

    /// How many squares it has.
    pub fn n(&self) -> usize {
        self.sq.len()
    }

    /// The place of `s`, when it is on the stage.
    pub fn find(&self, s: Sq) -> Option<At> {
        let (w, h) = (self.map.w() as i8, self.map.h() as i8);
        let on = s.c >= 0 && s.r >= 0 && s.c < w && s.r < h;
        let i = if on {
            self.at[s.r as usize * w as usize + s.c as usize]
        } else {
            -1
        };
        usize::try_from(i).ok()
    }

    /// Squares between two places, over gaps too.
    pub fn dist(&self, a: At, b: At) -> u8 {
        self.far[a * self.n() + b]
    }

    /// The direction from `a` towards `b` (to the right for the same place).
    pub fn dir_to(&self, a: At, b: At) -> Dir {
        Dir(self.dir[a * self.n() + b])
    }

    /// Where a foot lands one step on from `a`.
    pub fn step(&self, a: At, d: Dir) -> Option<At> {
        usize::try_from(self.step[a * 8 + usize::from(d.0)]).ok()
    }

    /// The squares in line from `a`, the nearest first, each with how far away it is; gaps leave jumps in the counts.
    pub fn ray(&self, a: At, d: Dir) -> &[(At, u8)] {
        &self.ray[a * 8 + usize::from(d.0)]
    }

    /// Steps on foot from `a` to every place (`None` where no way leads), going round what `shut` says.
    pub fn walk_from(&self, a: At, shut: impl Fn(At) -> bool) -> Vec<Option<u8>> {
        let mut steps = vec![None; self.n()];
        steps[a] = Some(0u8);
        let mut line = vec![a];
        let mut i = 0;
        while i < line.len() {
            let s = line[i];
            i += 1;
            for t in Dir::ALL.into_iter().filter_map(|d| self.step(s, d)) {
                if steps[t].is_none() && !shut(t) {
                    steps[t] = steps[s].map(|k| k + 1);
                    line.push(t);
                }
            }
        }
        steps
    }

    /// Whether everyone can reach everyone on foot.
    pub fn whole(&self) -> bool {
        self.walk_from(0, |_| false).iter().all(Option::is_some)
    }
}

/// The nearest of the eight directions to `x` columns and `y` rows, as rounding the angle gives it.
fn towards(x: i8, y: i8) -> u8 {
    // tan(22.5 degrees) is irrational, so no whole step lies between two directions.
    const TAN: f64 = 0.414_213_562_373_095_03;
    let (ax, ay) = (f64::from(x.abs()), f64::from(y.abs()));
    if x == 0 && y == 0 || ay < TAN * ax {
        return if x < 0 { 4 } else { 0 };
    }
    if ax < TAN * ay {
        return if y > 0 { 2 } else { 6 };
    }
    match (x > 0, y > 0) {
        (true, true) => 1,
        (false, true) => 3,
        (false, false) => 5,
        (true, false) => 7,
    }
}

/// One of the ready stages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ready {
    /// Its word in a fight file.
    pub key: &'static str,
    /// Its name on the desk.
    pub name: &'static str,
    /// Its shape.
    pub rows: &'static [&'static str],
    /// How its halves mirror.
    pub mirror: Mirror,
    /// Where the first side's fighters stand in its Line, up to four; the other side's are the mirror's.
    pub line: [(i8, i8); 4],
}

impl Ready {
    /// Its map.
    pub fn map(&self) -> StageMap {
        StageMap {
            rows: self.rows.iter().map(|r| (*r).to_string()).collect(),
        }
    }
}

/// The plain square's key: its size goes by the number of fighters ([`plain`]).
pub const PLAIN: &str = "plain";

/// The twelve ready stages, in the desk's order (the plain square comes before them).
pub const READY: [Ready; 12] = [
    Ready {
        key: "twin",
        name: "Twin islands",
        rows: &[
            "####", "####", "####", "####", "=..=", "=..=", "####", "####", "####", "####",
        ],
        mirror: Mirror::Deep,
        line: [(0, 1), (2, 1), (3, 2), (1, 2)],
    },
    Ready {
        key: "wide",
        name: "Twin islands, side by side",
        rows: &["####==####", "####..####", "####..####", "####==####"],
        mirror: Mirror::Across,
        line: [(1, 0), (1, 2), (2, 3), (2, 1)],
    },
    Ready {
        key: "club",
        name: "The club",
        rows: &["####", "####", "####", "####"],
        mirror: Mirror::Across,
        line: [(0, 1), (0, 0), (0, 3), (0, 2)],
    },
    Ready {
        key: "catwalk",
        name: "The catwalk",
        rows: &[
            "######", "######", "######", "..##..", "..##..", "..##..", ".####.", ".####.",
        ],
        mirror: Mirror::Across,
        line: [(0, 1), (1, 2), (1, 6), (1, 0)],
    },
    Ready {
        key: "pit",
        name: "The pit",
        rows: &["######", "######", "##..##", "##..##", "######", "######"],
        mirror: Mirror::Across,
        line: [(0, 1), (1, 3), (0, 4), (1, 0)],
    },
    Ready {
        key: "corners",
        name: "Four corners",
        rows: &[
            "###.###", "###=###", "###.###", ".=...=.", "###.###", "###=###", "###.###",
        ],
        mirror: Mirror::Across,
        line: [(1, 1), (0, 2), (1, 5), (0, 4)],
    },
    Ready {
        key: "bridge",
        name: "One bridge",
        rows: &["#####", "#####", "#####", "..=..", "..=..", "#####", "#####", "#####"],
        mirror: Mirror::Deep,
        line: [(2, 1), (0, 1), (4, 1), (2, 0)],
    },
    Ready {
        key: "lookouts",
        name: "Four lookouts",
        rows: &[
            "##....##", "##=..=##", "..####..", "..####..", "..####..", "..####..", "##=..=##", "##....##",
        ],
        mirror: Mirror::Across,
        line: [(0, 0), (0, 7), (2, 3), (2, 5)],
    },
    Ready {
        key: "sbend",
        name: "The S-bend",
        rows: &[
            "######", "######", "....==", "######", "######", "==....", "######", "######",
        ],
        mirror: Mirror::Turned,
        line: [(1, 0), (3, 1), (0, 1), (4, 0)],
    },
    Ready {
        key: "stones",
        name: "Stepping stones",
        rows: &[
            "##=##=##", "##.##.##", "=..=...=", "##=##.##", "##.##=##", "=...=..=", "##.##.##", "##=##=##",
        ],
        mirror: Mirror::Turned,
        line: [(0, 1), (0, 3), (1, 7), (1, 4)],
    },
    Ready {
        key: "field",
        name: "The big field",
        rows: &[
            "#######", "#######", "#######", "#######", "#######", "#######", "#######", "#######", "#######",
            "#######",
        ],
        mirror: Mirror::Deep,
        line: [(1, 1), (3, 0), (5, 1), (3, 2)],
    },
    Ready {
        key: "alley",
        name: "The alley",
        rows: &["###", "###", "###", "###", "###", "###", "###", "###", "###", "###"],
        mirror: Mirror::Deep,
        line: [(1, 1), (0, 2), (2, 0), (2, 2)],
    },
];

/// The ready stage a key names (not the plain square).
pub fn ready(key: &str) -> Option<&'static Ready> {
    READY.iter().find(|r| r.key == key)
}

/// The plain square's side for a number of fighters: 5 for two, 6 for up to four, 7 for more.
pub fn plain(heads: usize) -> u8 {
    match heads {
        0..=2 => 5,
        3..=4 => 6,
        _ => 7,
    }
}

/// The ready stages `heads` fighters fit on, in the desk's order.
pub fn that_fit(heads: usize) -> Vec<&'static Ready> {
    static SQUARES: OnceLock<Vec<usize>> = OnceLock::new();
    let squares = SQUARES.get_or_init(|| READY.iter().map(|r| r.map().squares().len()).collect());
    let fits = |&(_, &n): &(&Ready, &usize)| n * 2 >= heads * 5;
    READY.iter().zip(squares).filter(fits).map(|(r, _)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(rows: &[&str]) -> Stage {
        Stage::new(StageMap::parse(rows).expect("a map"))
    }

    #[test]
    fn the_ready_stages_are_whole_mirrored_and_fair_to_start_on() {
        for r in &READY {
            let map = r.map();
            assert_eq!(map.check(6), Ok(()), "{}", r.key);
            assert!(map.is_mirrored(r.mirror), "{} mirrors {:?}", r.key, r.mirror);
            let line: Vec<Sq> = r.line.iter().map(|&(c, r)| Sq::new(c, r)).collect();
            for (i, &s) in line.iter().enumerate() {
                assert!(map.on(s) && !map.bridge(s), "{} starts {s:?} on floor", r.key);
                assert!(!line[..i].contains(&s), "{} starts {s:?} once", r.key);
                assert!(
                    !line.contains(&r.mirror.of(s, map.w(), map.h())),
                    "{} {s:?} is one side's only",
                    r.key
                );
            }
        }
        assert_eq!(
            READY
                .map(|r| r.key)
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            READY.len()
        );
    }

    #[test]
    fn only_the_club_is_too_small_for_four_a_side() {
        let fit: Vec<&str> = that_fit(8).iter().map(|r| r.key).collect();
        assert_eq!(fit.len(), READY.len() - 1);
        assert!(!fit.contains(&"club"));
        assert_eq!(that_fit(6).len(), READY.len());
    }

    #[test]
    fn feet_take_no_corner_between_two_gaps() {
        let s = of(&["##.", ".##"]);
        let (a, b) = (s.find(Sq::new(0, 0)).unwrap(), s.find(Sq::new(1, 1)).unwrap());
        assert_eq!(s.step(a, Dir(1)), Some(b), "past one gap's corner is fine");
        let s = of(&["#.", ".#"]);
        assert_eq!(s.step(0, Dir(1)), None);
        assert!(!s.whole());
    }

    #[test]
    fn a_ray_counts_the_gap_it_flies_over() {
        let s = of(&["#..##"]);
        assert_eq!(s.ray(0, Dir(0)), &[(1, 3), (2, 4)]);
        assert_eq!(s.dist(0, 2), 4);
        assert_eq!(s.dir_to(2, 0), Dir(4));
    }

    #[test]
    fn the_eight_ways() {
        for d in Dir::ALL {
            for k in 1..5 {
                assert_eq!(towards(d.dc() * k, d.dr() * k), d.0);
            }
        }
        // (one across two down is still "down and across", one across three down is "down")
        assert_eq!((towards(1, 2), towards(1, 3), towards(-5, 2)), (1, 2, 4));
        assert_eq!(Dir(7).turned(2), Dir(1));
        assert_eq!(Dir(0).turned(-1), Dir(7));
    }

    #[test]
    fn a_map_is_refused_in_words() {
        let words = |rows: &[&str]| StageMap::parse(rows).unwrap_err().0;
        assert_eq!(words(&[]), "a stage needs at least one square");
        assert_eq!(words(&["##", "#"]), "row 2 is 1 wide, the first is 2");
        assert_eq!(words(&["#x"]), "row 1 has 'x': a stage is # floor, = bridge and . gap");
        let check = |rows: &[&str], heads| StageMap::parse(rows).unwrap().check(heads).unwrap_err().0;
        assert_eq!(
            check(&["##.##", "##.##"], 2),
            "not everyone could reach everyone: join the islands with a bridge"
        );
        assert_eq!(check(&["####"], 2), "4 squares are too few for 2 fighters");
        assert!(check(&["###########"], 2).starts_with("11 by 1 is too big"));
        assert_eq!(StageMap::parse(&["##########"; 5]).unwrap().check(6), Ok(()));
    }

    #[test]
    fn mirrors_and_trims() {
        let m = |rows: &[&str]| StageMap::parse(rows).unwrap();
        assert_eq!(StageMap::square(6).mirror(), Some(Mirror::Across));
        assert_eq!(ready("sbend").unwrap().map().mirror(), Some(Mirror::Turned));
        assert_eq!(m(&["#.", "##", "##"]).mirror(), None);
        assert_eq!(m(&["....", ".##.", "...."]).trimmed(), Some(m(&["##"])));
        assert_eq!(m(&["..", ".."]).trimmed(), None);
    }

    #[test]
    fn walking_goes_round() {
        let s = of(&["###", "#.#", "###"]);
        let steps = s.walk_from(0, |_| false);
        assert_eq!(steps[s.find(Sq::new(2, 2)).unwrap()], Some(3));
        let shut = s.find(Sq::new(1, 0)).unwrap();
        let steps = s.walk_from(0, |q| q == shut);
        assert_eq!(steps[s.find(Sq::new(2, 0)).unwrap()], Some(4));
    }
}
