//! The line-up: the kinds of fight, and where everybody starts on a stage of any shape.
//!
//! Squares come fighter by fighter, side by side in line-up order. Each of two sides starts on its own end: side 0 on
//! the left or at the back, side 1 on the squares opposite when the stage's halves mirror each other. A formation is
//! laid on its half and everybody takes the nearest floor.

use bf_core::dmath;
use bf_core::rng::Generator;
use serde::{Deserialize, Serialize};

pub use bf_core::fightfile::{FREE_FOR_ALL, TEAM};

use crate::stage::{At, Mirror, READY, Sq, Stage};

/// The kind of fight.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// One on one.
    Duel,
    /// Two sides of 2 to 4, the same number on both, any mix of fighters.
    Teams,
    /// 3 to 6 fighters, everyone for themselves.
    FreeForAll,
}

impl Kind {
    /// All three.
    pub const ALL: [Kind; 3] = [Kind::Duel, Kind::Teams, Kind::FreeForAll];

    /// The kind's word in a fight file.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Duel => "duel",
            Kind::Teams => "teams",
            Kind::FreeForAll => "free_for_all",
        }
    }

    /// The kind a fight-file word names, if any.
    pub fn from_word(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word() == word)
    }

    /// Whether these numbers of fighters, side by side, make this kind of fight.
    pub fn fits(self, counts: &[usize]) -> bool {
        match self {
            Kind::Duel => counts == [1, 1],
            Kind::Teams => counts.len() == 2 && counts[0] == counts[1] && (TEAM.0..=TEAM.1).contains(&counts[0]),
            Kind::FreeForAll => {
                (FREE_FOR_ALL.0..=FREE_FOR_ALL.1).contains(&counts.len()) && counts.iter().all(|&c| c == 1)
            }
        }
    }
}

/// How the fighters start.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    /// Each side in a line on its own end.
    Line,
    /// Both sides up at the middle, face to face.
    Wall,
    /// One out in front, the others behind it on the wings.
    Arrow,
    /// A Free For All: everyone as far apart as the stage allows.
    Apart,
    /// By the dice.
    Dice,
    /// By hand.
    Hand,
}

impl Start {
    /// All six.
    pub const ALL: [Start; 6] = [
        Start::Line,
        Start::Wall,
        Start::Arrow,
        Start::Apart,
        Start::Dice,
        Start::Hand,
    ];

    /// Its word in a fight file.
    pub fn word(self) -> &'static str {
        match self {
            Start::Line => "line",
            Start::Wall => "wall",
            Start::Arrow => "arrow",
            Start::Apart => "apart",
            Start::Dice => "dice",
            Start::Hand => "hand",
        }
    }

    /// The start a fight-file word names, if any.
    pub fn from_word(word: &str) -> Option<Start> {
        Start::ALL.into_iter().find(|s| s.word() == word)
    }

    /// Whether this kind of fight can start this way.
    pub fn fits(self, kind: Kind) -> bool {
        match self {
            Start::Line | Start::Wall | Start::Arrow => kind != Kind::FreeForAll,
            Start::Apart => kind == Kind::FreeForAll,
            Start::Dice | Start::Hand => true,
        }
    }

    /// The start a kind of fight has when nobody chose one.
    pub fn usual(kind: Kind) -> Start {
        if kind == Kind::FreeForAll {
            Start::Apart
        } else {
            Start::Line
        }
    }
}

/// A side's end of the stage: where its squares lie along the way to the other side and across it.
struct End<'a> {
    stage: &'a Stage,
    /// Whether that way runs from the wall to the crowd rather than from left to right.
    deep: bool,
    /// Whether it is side 1's end.
    far: bool,
}

impl End<'_> {
    /// How far `q` is from this end, and how far across.
    fn along(&self, q: At) -> (f64, f64) {
        let s = self.stage.sq[q];
        let (a, x, len) = if self.deep {
            (s.r, s.c, self.stage.map.h())
        } else {
            (s.c, s.r, self.stage.map.w())
        };
        let a = if self.far { len as i8 - 1 - a } else { a };
        (f64::from(a), f64::from(x))
    }

    /// Squares from end to end, and from side to side.
    fn size(&self) -> (f64, f64) {
        let (w, h) = (f64::from(self.stage.map.w()), f64::from(self.stage.map.h()));
        if self.deep { (h, w) } else { (w, h) }
    }

    /// The squares of its half, floor before bridges.
    fn half(&self) -> Vec<At> {
        let middle = (self.size().0 - 1.0) / 2.0;
        let mut mine: Vec<At> = (0..self.stage.n()).filter(|&q| self.along(q).0 < middle).collect();
        mine.sort_by_key(|&q| self.stage.map.bridge(self.stage.sq[q]));
        mine
    }
}

/// How a stage's sides face each other: its own mirror, else from end to end of its longer way.
fn facing(stage: &Stage) -> (Option<Mirror>, bool) {
    let mirror = stage.map.mirror();
    let tall = stage.map.h() > stage.map.w();
    let deep = match mirror {
        Some(Mirror::Across) => false,
        Some(Mirror::Deep) => true,
        Some(Mirror::Turned) | None => tall,
    };
    (mirror, deep)
}

/// Where `k` fighters of a formation would stand on an endless floor: how far from their end, and how far across.
fn shape(k: usize, start: Start, (long, wide): (f64, f64)) -> Vec<(f64, f64)> {
    let mid = (wide - 1.0) / 2.0;
    let half = (long / 2.0).floor();
    // (evenly from edge to edge, one in the middle)
    let spread = |i: usize| {
        if k == 1 {
            mid.floor()
        } else {
            (i as f64 * (wide - 1.0) / (k as f64 - 1.0)).round()
        }
    };
    let line: f64 = if half >= 3.0 { 1.0 } else { 0.0 };
    match start {
        Start::Wall => (0..k)
            .map(|i| (half - if long % 2.0 == 0.0 { 2.0 } else { 1.0 }, spread(i)))
            .collect(),
        Start::Arrow => {
            let tip = (line + 1.0).min(half - 1.0);
            let wing = [0.0, -1.0, 1.0, -2.0];
            (0..k)
                .map(|i| (if i == 0 { tip } else { tip - 1.0 }, mid.floor() + wing[i % 4]))
                .collect()
        }
        _ => (0..k).map(|i| (line, spread(i))).collect(),
    }
}

/// `k` squares of one end: each wanted place's nearest free one.
fn settle(end: &End<'_>, k: usize, start: Start) -> Vec<At> {
    let half = end.half();
    let mut got: Vec<At> = Vec::with_capacity(k);
    for want in shape(k, start, end.size()) {
        let off = |q: At| {
            let (a, x) = end.along(q);
            let bridge = f64::from(u8::from(end.stage.map.bridge(end.stage.sq[q])));
            (a - want.0) * (a - want.0) + (x - want.1) * (x - want.1) + 100.0 * bridge
        };
        let near = half
            .iter()
            .copied()
            .filter(|q| !got.contains(q))
            .min_by(|&a, &b| off(a).total_cmp(&off(b)));
        got.extend(near);
    }
    got
}

/// The start squares of `counts` fighters (side by side) on `stage` in a formation: Line, Wall or Arrow for two sides,
/// everyone as far apart as the stage allows for more. A ready stage has a Line of its own. `None` when the stage has
/// too little floor on a side.
pub fn formation(stage: &Stage, counts: &[usize], start: Start) -> Option<Vec<Sq>> {
    let sq = |at: Vec<At>| at.into_iter().map(|q| stage.sq[q]).collect::<Vec<Sq>>();
    if counts.len() != 2 {
        return apart(stage, counts.iter().sum()).map(sq);
    }
    let ready = READY
        .iter()
        .find(|r| start == Start::Line && r.rows.len() == stage.map.rows().len() && r.map() == stage.map);
    let (mirror, deep) = facing(stage);
    let (w, h) = (stage.map.w(), stage.map.h());
    if let Some(r) = ready.filter(|r| counts.iter().all(|&c| c <= r.line.len())) {
        let line = |k: usize| r.line[..k].iter().map(|&(c, r)| Sq::new(c, r));
        return Some(
            line(counts[0])
                .chain(line(counts[1]).map(|s| r.mirror.of(s, w, h)))
                .collect(),
        );
    }
    let ours = sq(settle(
        &End {
            stage,
            deep,
            far: false,
        },
        counts[0],
        start,
    ));
    let theirs = match mirror {
        Some(m) if counts[1] <= counts[0] => ours[..counts[1].min(ours.len())]
            .iter()
            .map(|&s| m.of(s, w, h))
            .collect(),
        _ => sq(settle(&End { stage, deep, far: true }, counts[1], start)),
    };
    let all: Vec<Sq> = ours.into_iter().chain(theirs).collect();
    (all.len() == counts.iter().sum::<usize>()).then_some(all)
}

/// `heads` squares as far apart as the stage allows: the two closest as far as can be, on foot and straight across.
fn apart(stage: &Stage, heads: usize) -> Option<Vec<At>> {
    if stage.n() < heads {
        return None;
    }
    let far = distances(stage);
    let n = stage.n();
    let gap = |got: &[At], q: At| got.iter().map(|&g| far[g * n + q]).fold(f64::INFINITY, f64::min);
    let worth = |got: &[At]| {
        let pairs = (0..got.len())
            .flat_map(|i| (0..i).map(move |j| (i, j)))
            .map(|(i, j)| far[got[i] * n + got[j]]);
        pairs.fold((f64::INFINITY, 0.0), |(least, sum), d| (d.min(least), sum + d))
    };
    let better = |a: (f64, f64), b: (f64, f64)| a.0 > b.0 + 1e-9 || (a.0 > b.0 - 1e-9 && a.1 > b.1 + 1e-9);
    let floor = |q: At| !stage.map.bridge(stage.sq[q]);
    let some = (0..n).filter(|&q| floor(q)).count() >= heads;
    let open: Vec<At> = (0..n).filter(|&q| !some || floor(q)).collect();
    let mut best: Option<(Vec<At>, (f64, f64))> = None;
    for &first in &open {
        let mut got = vec![first];
        while got.len() < heads {
            let next = open.iter().copied().filter(|q| !got.contains(q));
            let pick = next
                .map(|q| (gap(&got, q), q))
                .fold((-1.0, 0), |b, x| if x.0 > b.0 + 1e-9 { x } else { b });
            got.push(pick.1);
        }
        let v = worth(&got);
        if best.as_ref().is_none_or(|b| better(v, b.1)) {
            best = Some((got, v));
        }
    }
    let (mut got, _) = best?;
    // round the stage from its back left corner, so neighbours in the line-up are neighbours on the stage
    let (mx, my) = (
        (f64::from(stage.map.w()) - 1.0) / 2.0,
        (f64::from(stage.map.h()) - 1.0) / 2.0,
    );
    let round = |q: At| {
        let (x, y) = (f64::from(stage.sq[q].c) - mx, f64::from(stage.sq[q].r) - my);
        (dmath::atan2(y, x) + 0.76 * dmath::PI).rem_euclid(2.0 * dmath::PI)
    };
    got.sort_by(|&a, &b| round(a).total_cmp(&round(b)));
    Some(got)
}

/// How far every square is from every other: on foot, and a little for how far straight across.
fn distances(stage: &Stage) -> Vec<f64> {
    let n = stage.n();
    let mut far = Vec::with_capacity(n * n);
    for a in 0..n {
        let steps = stage.walk_from(a, |_| false);
        for (b, step) in steps.iter().enumerate() {
            let (x, y) = (
                f64::from(stage.sq[a].c - stage.sq[b].c),
                f64::from(stage.sq[a].r - stage.sq[b].r),
            );
            far.push(
                f64::from(step.unwrap_or(99)).min(f64::from(stage.dist(a, b)) + 2.0) + 0.1 * (x * x + y * y).sqrt(),
            );
        }
    }
    far
}

/// Start squares by the dice: each side anywhere on its own half, the other side opposite where the halves mirror
/// each other; in a Free For All anywhere, nobody next to anybody while there is room.
pub fn dice(stage: &Stage, counts: &[usize], rng: &mut Generator) -> Option<Vec<Sq>> {
    let heads: usize = counts.iter().sum();
    let draw = |list: &[At], k: usize, touch: bool, rng: &mut Generator| {
        let mut got: Vec<At> = Vec::with_capacity(k);
        while got.len() < k {
            let free = |q: &At| !got.contains(q) && (touch || got.iter().all(|&g| stage.dist(g, *q) > 1));
            let open: Vec<At> = list.iter().copied().filter(free).collect();
            if open.is_empty() {
                return None;
            }
            got.push(open[rng.choice_index(open.len())]);
        }
        Some(got)
    };
    let sq = |at: Vec<At>| at.into_iter().map(|q| stage.sq[q]).collect::<Vec<Sq>>();
    if counts.len() != 2 {
        let all: Vec<At> = (0..stage.n()).collect();
        let apart = (0..32).find_map(|_| draw(&all, heads, false, rng));
        return apart.or_else(|| draw(&all, heads, true, rng)).map(sq);
    }
    let (mirror, deep) = facing(stage);
    let ours = sq(draw(
        &End {
            stage,
            deep,
            far: false,
        }
        .half(),
        counts[0],
        true,
        rng,
    )?);
    let theirs = match mirror {
        Some(m) if counts[1] == counts[0] => ours.iter().map(|&s| m.of(s, stage.map.w(), stage.map.h())).collect(),
        _ => sq(draw(&End { stage, deep, far: true }.half(), counts[1], true, rng)?),
    };
    Some(ours.into_iter().chain(theirs).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::StageMap;
    use std::collections::BTreeSet;

    fn stages() -> Vec<Stage> {
        let plain = (5..=7).map(StageMap::square);
        plain
            .chain(READY.iter().map(super::super::stage::Ready::map))
            .map(Stage::new)
            .collect()
    }

    fn distinct(s: &[Sq]) -> bool {
        s.iter().collect::<BTreeSet<_>>().len() == s.len()
    }

    #[test]
    fn words_round_trip() {
        for k in Kind::ALL {
            assert_eq!(Kind::from_word(k.word()), Some(k));
            assert!(Start::usual(k).fits(k));
        }
        for s in Start::ALL {
            assert_eq!(Start::from_word(s.word()), Some(s));
        }
        assert_eq!(Kind::from_word("squads"), None);
    }

    #[test]
    fn the_numbers_of_each_kind() {
        assert!(Kind::Duel.fits(&[1, 1]) && !Kind::Duel.fits(&[2, 2]));
        assert!(Kind::Teams.fits(&[4, 4]) && !Kind::Teams.fits(&[3, 2]) && !Kind::Teams.fits(&[5, 5]));
        assert!(
            Kind::FreeForAll.fits(&[1; 6]) && !Kind::FreeForAll.fits(&[1, 1]) && !Kind::FreeForAll.fits(&[1, 2, 1])
        );
    }

    #[test]
    fn every_formation_fits_every_stage() {
        for stage in stages() {
            for k in 1..=4 {
                if stage.map.check(2 * k).is_err() {
                    continue;
                }
                for start in [Start::Line, Start::Wall, Start::Arrow] {
                    let s = formation(&stage, &[k, k], start).expect("squares");
                    let words = format!("{:?} {start:?} {k}: {s:?}", stage.map.rows());
                    assert!(s.len() == 2 * k && distinct(&s), "{words}");
                    assert!(s.iter().all(|&q| stage.map.on(q)), "{words}");
                    let m = stage.map.mirror().expect("a mirror");
                    if start != Start::Line {
                        let (w, h) = (stage.map.w(), stage.map.h());
                        assert!((0..k).all(|i| s[k + i] == m.of(s[i], w, h)), "{words}");
                    }
                }
            }
        }
    }

    #[test]
    fn formations_on_the_plain_square() {
        let seven = Stage::new(StageMap::square(7));
        let ours = |start, k| {
            formation(&seven, &[k, k], start).unwrap()[..k]
                .iter()
                .map(|s| (s.c, s.r))
                .collect::<Vec<_>>()
        };
        assert_eq!(ours(Start::Line, 3), [(1, 0), (1, 3), (1, 6)]);
        assert_eq!(ours(Start::Wall, 3), [(2, 0), (2, 3), (2, 6)]);
        assert_eq!(ours(Start::Arrow, 4), [(2, 3), (1, 2), (1, 4), (1, 1)]);
        let five = Stage::new(StageMap::square(5));
        assert_eq!(
            formation(&five, &[1, 1], Start::Line),
            Some(vec![Sq::new(0, 2), Sq::new(4, 2)])
        );
    }

    #[test]
    fn a_stage_without_a_mirror_still_has_two_ends() {
        let map = StageMap::parse(&["###...", "######", "..####", "....##"]).unwrap();
        let stage = Stage::new(map);
        assert_eq!(stage.map.mirror(), None);
        for start in [Start::Line, Start::Wall, Start::Arrow] {
            let s = formation(&stage, &[3, 3], start).expect("squares");
            assert!(distinct(&s) && s.iter().all(|&q| stage.map.on(q)), "{s:?}");
            assert!(
                s[..3].iter().all(|q| q.c < 3) && s[3..].iter().all(|q| q.c >= 3),
                "{s:?}"
            );
        }
    }

    #[test]
    fn a_free_for_all_starts_far_apart() {
        for stage in stages() {
            for heads in 3..=6 {
                if stage.map.check(heads).is_err() {
                    continue;
                }
                let s = formation(&stage, &vec![1; heads], Start::Apart).expect("squares");
                assert!(s.len() == heads && distinct(&s));
                let near = (0..heads).flat_map(|i| (0..i).map(move |j| (i, j)));
                let near = near
                    .map(|(i, j)| (s[i].c - s[j].c).abs().max((s[i].r - s[j].r).abs()))
                    .min();
                assert!(
                    near >= Some(if stage.n() < 20 { 1 } else { 2 }),
                    "{:?} {heads}: {s:?}",
                    stage.map.rows()
                );
            }
        }
        let corners = Stage::new(crate::stage::ready("corners").unwrap().map());
        let s = formation(&corners, &[1; 4], Start::Apart).unwrap();
        assert_eq!(s, [Sq::new(0, 0), Sq::new(6, 0), Sq::new(6, 6), Sq::new(0, 6)]);
    }

    #[test]
    fn the_dice_stay_on_each_sides_half() {
        for (i, stage) in stages().iter().enumerate() {
            for seed in 0..20 {
                let mut rng = Generator::new(seed + 100 * i as u64);
                let s = dice(stage, &[3, 3], &mut rng).expect("squares");
                assert!(s.len() == 6 && distinct(&s) && s.iter().all(|&q| stage.map.on(q)));
                let again = dice(stage, &[3, 3], &mut Generator::new(seed + 100 * i as u64));
                assert_eq!(again.as_ref(), Some(&s));
                let free = dice(stage, &[1; 5], &mut rng).expect("squares");
                assert!(free.len() == 5 && distinct(&free));
            }
        }
    }
}
