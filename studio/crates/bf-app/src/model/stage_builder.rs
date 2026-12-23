//! The stage builder's rules: painting floor, bridges and gaps with a mirror, the plus and minus of [`Dials`], the
//! stages Surprise me rolls ([`surprise`]) and joining islands nobody can reach ([`link_up`]).
//!
//! The canvas is a little larger than the largest stage ([`COLS`] by [`ROWS`] squares), and the stage lies in its
//! middle again after every stroke. What a stage may be, and the words when it is not, are the engine's
//! (`bf_dive::stage`).

use bf_core::rng::Generator;
use bf_dive::lineup::{Start, formation};
use bf_dive::stage::{LARGEST, Mirror, Sq, Stage, StageMap};

/// The canvas: the largest stages are 10 wide and 12 deep, with a square of room on every side.
pub const COLS: usize = 12;
pub const ROWS: usize = 14;

const GAP: u8 = b'.';
const FLOOR: u8 = b'#';
const BRIDGE: u8 = b'=';

/// What a stroke paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Brush {
    #[default]
    Floor,
    Bridge,
    Gap,
}

impl Brush {
    /// All three, as the builder shows them.
    pub const ALL: [Brush; 3] = [Brush::Floor, Brush::Bridge, Brush::Gap];

    /// Its button.
    pub fn name(self) -> &'static str {
        match self {
            Brush::Floor => "Floor",
            Brush::Bridge => "Bridge",
            Brush::Gap => "Gap",
        }
    }

    fn cell(self) -> u8 {
        match self {
            Brush::Floor => FLOOR,
            Brush::Bridge => BRIDGE,
            Brush::Gap => GAP,
        }
    }
}

/// The mirrors to paint with, and none, with the words of their buttons.
pub const MIRRORS: [(Option<Mirror>, &str); 4] = [
    (Some(Mirror::Across), "Left and right"),
    (Some(Mirror::Deep), "Front and back"),
    (Some(Mirror::Turned), "Half turn"),
    (None, "Off"),
];

// ---- plus and minus

/// What the plus and minus buttons set: islands of one size, the gaps between them and how many bridges cross each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dials {
    /// 1 to 4; four lie two by two.
    pub islands: u8,
    /// How wide and deep an island is, 2 to 8 squares.
    pub width: u8,
    pub depth: u8,
    /// How wide the gaps are, 1 to 3 squares.
    pub gap: u8,
    /// How many bridges cross a gap, 0 to 3.
    pub bridges: u8,
    /// Whether two or three islands lie front to back rather than side by side.
    pub deep: bool,
}

/// One of the [`Dials`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dial {
    Islands,
    Width,
    Depth,
    Gap,
    Bridges,
}

impl Dial {
    /// All five, as the builder shows them.
    pub const ALL: [Dial; 5] = [Dial::Islands, Dial::Width, Dial::Depth, Dial::Gap, Dial::Bridges];

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Dial::Islands => "Islands",
            Dial::Width => "Width",
            Dial::Depth => "Depth",
            Dial::Gap => "Gap",
            Dial::Bridges => "Bridges",
        }
    }

    /// Its least and its most.
    fn range(self) -> (u8, u8) {
        match self {
            Dial::Islands => (1, 4),
            Dial::Width | Dial::Depth => (2, 8),
            Dial::Gap => (1, 3),
            Dial::Bridges => (0, 3),
        }
    }
}

impl Default for Dials {
    /// Two islands front to back with two bridges, as the builder opens.
    fn default() -> Dials {
        Dials {
            islands: 2,
            width: 4,
            depth: 4,
            gap: 2,
            bridges: 2,
            deep: true,
        }
    }
}

impl Dials {
    /// What `dial` stands at.
    pub fn get(self, dial: Dial) -> u8 {
        match dial {
            Dial::Islands => self.islands,
            Dial::Width => self.width,
            Dial::Depth => self.depth,
            Dial::Gap => self.gap,
            Dial::Bridges => self.bridges,
        }
    }

    fn with(mut self, dial: Dial, to: u8) -> Dials {
        let of = match dial {
            Dial::Islands => &mut self.islands,
            Dial::Width => &mut self.width,
            Dial::Depth => &mut self.depth,
            Dial::Gap => &mut self.gap,
            Dial::Bridges => &mut self.bridges,
        };
        *of = to;
        self
    }

    fn size(self) -> (u8, u8) {
        let row = |one: u8, n: u8| one * n + self.gap * (n - 1);
        match (self.islands, self.deep) {
            (1, _) => (self.width, self.depth),
            (4, _) => (row(self.width, 2), row(self.depth, 2)),
            (n, true) => (self.width, row(self.depth, n)),
            (n, false) => (row(self.width, n), self.depth),
        }
    }

    /// Whether they make a stage that is not too big, with room for the bridges on every side they cross to.
    fn fit(self) -> bool {
        let room = match self.bridges {
            3 => 5,
            2 => 3,
            _ => 1,
        };
        let (w, h) = self.size();
        within(usize::from(w), usize::from(h))
            && match (self.islands, self.deep) {
                (1, _) => true,
                (4, _) => self.width >= room && self.depth >= room,
                (_, true) => self.width >= room,
                (_, false) => self.depth >= room,
            }
    }

    /// The nearest dials that fit and keep `dial` (`None`: how the islands lie) where it is, or none.
    fn near(self, dial: Option<Dial>) -> Option<Dials> {
        if self.fit() {
            return Some(self);
        }
        let mut best: Option<(u32, Dials)> = None;
        let off = |a: u8, b: u8| u32::from(a.abs_diff(b));
        for islands in 1..=4 {
            for (width, depth) in (2..=8).flat_map(|w| (2..=8).map(move |d| (w, d))) {
                for (gap, bridges) in (1..=3).flat_map(|g| (0..=3).map(move |b| (g, b))) {
                    let to = Dials {
                        islands,
                        width,
                        depth,
                        gap,
                        bridges,
                        deep: self.deep,
                    };
                    // how the islands lie only shows with two or three of them
                    let kept = match dial {
                        Some(dial) => to.get(dial) == self.get(dial),
                        None => matches!(islands, 2 | 3),
                    };
                    if !kept || !to.fit() {
                        continue;
                    }
                    let far = 60 * off(islands, self.islands)
                        + 10 * (off(width, self.width) + off(depth, self.depth))
                        + 13 * off(gap, self.gap)
                        + 16 * off(bridges, self.bridges);
                    if best.is_none_or(|(least, _)| far < least) {
                        best = Some((far, to));
                    }
                }
            }
        }
        best.map(|(_, to)| to)
    }

    /// One more or one less of `dial`; the others bend as little as they can so that it still fits. `None` at its end.
    pub fn step(self, dial: Dial, more: bool) -> Option<Dials> {
        let (least, most) = dial.range();
        let to = if more {
            self.get(dial).checked_add(1)?
        } else {
            self.get(dial).checked_sub(1)?
        };
        let one_island = self.islands == 1 && matches!(dial, Dial::Gap | Dial::Bridges);
        ((least..=most).contains(&to) && !one_island)
            .then(|| self.with(dial, to).near(Some(dial)))
            .flatten()
    }

    /// The islands front to back (`deep`) or side by side.
    pub fn lie(self, deep: bool) -> Option<Dials> {
        let to = Dials { deep, ..self };
        if matches!(self.islands, 2 | 3) {
            to.near(None)
        } else {
            Dials { islands: 2, ..to }.near(None)
        }
    }

    /// The stage they make.
    pub fn map(self) -> StageMap {
        let (w, h) = self.size();
        let mut g = Grid::new(usize::from(w), usize::from(h));
        let (nx, ny) = match (self.islands, self.deep) {
            (4, _) => (2, 2),
            (n, true) => (1, n),
            (n, false) => (n, 1),
        };
        let (width, depth, gap) = (usize::from(self.width), usize::from(self.depth), usize::from(self.gap));
        for (i, j) in (0..usize::from(nx)).flat_map(|i| (0..usize::from(ny)).map(move |j| (i, j))) {
            let (x, y) = (i * (width + gap), j * (depth + gap));
            g.fill(x, y, width, depth, FLOOR);
            if i + 1 < usize::from(nx) {
                for s in crossings(depth, self.bridges) {
                    g.fill(x + width, y + s, gap, 1, BRIDGE);
                }
            }
            if j + 1 < usize::from(ny) {
                for s in crossings(width, self.bridges) {
                    g.fill(x + s, y + depth, 1, gap, BRIDGE);
                }
            }
        }
        g.map().expect("islands are floor")
    }

    /// The mirror that goes with them.
    fn mirror(self) -> Option<Mirror> {
        match (self.islands, self.deep) {
            (1, _) => self.map().mirror(),
            (_, true) => Some(Mirror::Deep),
            (_, false) => Some(Mirror::Across),
        }
    }
}

/// Where `bridges` bridges leave a side `n` squares long: its middle, its two ends, or both.
fn crossings(n: usize, bridges: u8) -> Vec<usize> {
    let middle = if n % 2 == 1 {
        vec![n / 2]
    } else {
        vec![n / 2 - 1, n / 2]
    };
    match bridges {
        0 => Vec::new(),
        1 => middle,
        2 => vec![0, n - 1],
        _ => [vec![0], middle, vec![n - 1]].concat(),
    }
}

// ---- squares

/// Whether a stage of this size is not too big.
fn within(w: usize, h: usize) -> bool {
    LARGEST
        .iter()
        .any(|&(lw, lh)| w <= usize::from(lw) && h <= usize::from(lh))
}

/// A sheet of squares to draw a stage on.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Grid {
    w: usize,
    h: usize,
    cells: Vec<u8>,
}

/// The rectangle everything on a [`Grid`] lies in: its first column and row, its width and its depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bounds {
    c: usize,
    r: usize,
    w: usize,
    h: usize,
}

impl Bounds {
    /// The square opposite `(c, r)` in `mirror`, if the sheet `w` by `h` has it.
    fn twin(self, (c, r): (usize, usize), mirror: Mirror, (w, h): (usize, usize)) -> Option<(usize, usize)> {
        let from = Sq::new(c as i8 - self.c as i8, r as i8 - self.r as i8);
        let to = mirror.of(from, self.w as u8, self.h as u8);
        let c = usize::try_from(to.c + self.c as i8).ok().filter(|&c| c < w)?;
        let r = usize::try_from(to.r + self.r as i8).ok().filter(|&r| r < h)?;
        Some((c, r))
    }
}

impl Grid {
    fn new(w: usize, h: usize) -> Grid {
        Grid {
            w,
            h,
            cells: vec![GAP; w * h],
        }
    }

    /// A sheet of this size with `map` in its middle.
    fn around(map: &StageMap, w: usize, h: usize) -> Grid {
        let mut g = Grid::new(w, h);
        let (x, y) = (
            w.saturating_sub(map.w().into()) / 2,
            h.saturating_sub(map.h().into()) / 2,
        );
        for (r, row) in map.rows().iter().enumerate() {
            for (c, cell) in row.bytes().enumerate() {
                g.set(x + c, y + r, cell);
            }
        }
        g
    }

    fn get(&self, c: usize, r: usize) -> u8 {
        if c < self.w && r < self.h {
            self.cells[r * self.w + c]
        } else {
            GAP
        }
    }

    fn set(&mut self, c: usize, r: usize, cell: u8) {
        if c < self.w && r < self.h {
            self.cells[r * self.w + c] = cell;
        }
    }

    fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, cell: u8) {
        for (c, r) in (x..x + w).flat_map(|c| (y..y + h).map(move |r| (c, r))) {
            self.set(c, r, cell);
        }
    }

    /// The squares that can be stood on.
    fn on(&self) -> Vec<(usize, usize)> {
        let all = (0..self.h).flat_map(|r| (0..self.w).map(move |c| (c, r)));
        all.filter(|&(c, r)| self.get(c, r) != GAP).collect()
    }

    fn bounds(&self) -> Option<Bounds> {
        let on = self.on();
        let (c, r) = (on.iter().map(|s| s.0).min()?, on.iter().map(|s| s.1).min()?);
        let (c1, r1) = (on.iter().map(|s| s.0).max()?, on.iter().map(|s| s.1).max()?);
        Some(Bounds {
            c,
            r,
            w: c1 - c + 1,
            h: r1 - r + 1,
        })
    }

    /// The stage on the sheet, without the empty squares around it; `None` when there is none.
    fn map(&self) -> Option<StageMap> {
        let b = self.bounds()?;
        let row = |r: usize| (b.c..b.c + b.w).map(|c| char::from(self.get(c, r))).collect::<String>();
        let rows: Vec<String> = (b.r..b.r + b.h).map(row).collect();
        StageMap::parse(&rows).ok()
    }

    /// The groups of squares `counts` takes that touch side by side, row by row from the back; a gap is in none.
    fn groups(&self, counts: impl Fn(u8) -> bool) -> Vec<Vec<(usize, usize)>> {
        let takes = |c: usize, r: usize| Some(self.get(c, r)).is_some_and(|cell| cell != GAP && counts(cell));
        let mut seen = vec![false; self.cells.len()];
        let mut all = Vec::new();
        for (c, r) in self.on() {
            if seen[r * self.w + c] || !takes(c, r) {
                continue;
            }
            seen[r * self.w + c] = true;
            let (mut group, mut i) = (vec![(c, r)], 0);
            while i < group.len() {
                for (c, r) in self.beside(group[i]) {
                    if !seen[r * self.w + c] && takes(c, r) {
                        seen[r * self.w + c] = true;
                        group.push((c, r));
                    }
                }
                i += 1;
            }
            all.push(group);
        }
        all
    }

    /// The squares beside one.
    fn beside(&self, (c, r): (usize, usize)) -> Vec<(usize, usize)> {
        let around = [
            (Some(c), r.checked_add(1)),
            (c.checked_add(1), Some(r)),
            (Some(c), r.checked_sub(1)),
            (c.checked_sub(1), Some(r)),
        ];
        let on_sheet =
            |(c, r): (Option<usize>, Option<usize>)| Some((c?, r?)).filter(|&(c, r)| c < self.w && r < self.h);
        around.into_iter().filter_map(on_sheet).collect()
    }

    /// The gaps on the shortest way from the first group to any other.
    fn way_over(&self, from: &[(usize, usize)]) -> Option<Vec<(usize, usize)>> {
        let at = |(c, r): (usize, usize)| r * self.w + c;
        let mut came: Vec<Option<(usize, usize)>> = vec![None; self.cells.len()];
        let mut seen = vec![false; self.cells.len()];
        let mut line = from.to_vec();
        for &s in from {
            seen[at(s)] = true;
        }
        let mut i = 0;
        while i < line.len() {
            for next in self.beside(line[i]) {
                if seen[at(next)] {
                    continue;
                }
                seen[at(next)] = true;
                came[at(next)] = Some(line[i]);
                if self.get(next.0, next.1) != GAP {
                    let mut way = Vec::new();
                    let mut back = came[at(next)];
                    while let Some(s) = back.filter(|&(c, r)| self.get(c, r) == GAP) {
                        way.push(s);
                        back = came[at(s)];
                    }
                    return Some(way);
                }
                line.push(next);
            }
            i += 1;
        }
        None
    }

    /// Joins the islands nobody can walk to with bridges, on both halves of `mirror` alike.
    fn link_up(&mut self, mirror: Option<Mirror>) {
        let Some(b) = self.bounds() else { return };
        // (every round joins two of them at least)
        for _ in 0..self.cells.len() {
            let groups = self.groups(|_| true);
            if groups.len() < 2 {
                return;
            }
            let Some(way) = self.way_over(&groups[0]) else { return };
            for s in way {
                let twin = mirror.and_then(|m| b.twin(s, m, (self.w, self.h)));
                for (c, r) in std::iter::once(s).chain(twin) {
                    if self.get(c, r) == GAP {
                        self.set(c, r, BRIDGE);
                    }
                }
            }
        }
    }
}

/// `map` with bridges to the islands nobody can walk to, on both halves alike when they are the same.
pub fn link_up(map: &StageMap) -> StageMap {
    let mut g = Grid::around(map, map.w().into(), map.h().into());
    g.link_up(map.mirror());
    g.map().unwrap_or_else(|| map.clone())
}

// ---- Surprise me

/// The numbers of one roll.
struct Dice(Generator);

impl Dice {
    /// A whole number from `least` to `most`.
    fn from(&mut self, least: usize, most: usize) -> usize {
        least + self.0.choice_index(most.max(least) - least + 1)
    }

    fn one_of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.0.choice_index(all.len())]
    }

    /// Whether something with this chance happens.
    fn happens(&mut self, chance: f64) -> bool {
        self.0.random() < chance
    }
}

/// A new stage, the same for both sides, that any kind of fight fits on; never `last`. The same seed rolls the same
/// one.
pub fn surprise(seed: u64, last: Option<&StageMap>) -> StageMap {
    let mut dice = Dice(Generator::new(seed));
    // (about every second try makes one; the plain square is only there so that this ends whatever happens)
    (0..400)
        .find_map(|_| one_surprise(&mut dice).filter(|map| Some(map) != last && good_surprise(map)))
        .unwrap_or_else(|| StageMap::square(6))
}

/// Whether a rolled stage is worth fighting on: not a plain block, with room to start for every kind of fight.
fn good_surprise(map: &StageMap) -> bool {
    let (w, h, n) = (usize::from(map.w()), usize::from(map.h()), map.squares().len());
    let stage = Stage::new(map.clone());
    let starts = |start: Start| formation(&stage, &[4, 4], start).is_some();
    within(w, h)
        && w >= 4
        && h >= 3
        && (24..=60).contains(&n)
        && n * 100 <= w * h * 92
        && map.mirror().is_some()
        && Grid::around(map, w, h).groups(|_| true).len() == 1
        && [Start::Line, Start::Wall, Start::Arrow].into_iter().all(starts)
}

fn one_surprise(dice: &mut Dice) -> Option<StageMap> {
    let sheet = match dice.from(0, 5) {
        0 => rolled_islands(dice)?,
        1 => between_two(dice),
        2 => ring(dice),
        3 => runway(dice),
        _ => boxes(dice),
    };
    sheet.map()
}

/// Islands from the plus and minus, some with their corners cut.
fn rolled_islands(dice: &mut Dice) -> Option<Grid> {
    let some = |dice: &mut Dice, least, most| dice.from(least, most) as u8;
    let dials = Dials {
        islands: some(dice, 2, 4),
        width: some(dice, 2, 6),
        depth: some(dice, 2, 5),
        gap: some(dice, 1, 3),
        bridges: some(dice, 1, 3),
        deep: dice.happens(0.5),
    };
    if !dials.fit() {
        return None;
    }
    let map = dials.map();
    let (w, h) = (usize::from(map.w()), usize::from(map.h()));
    let mut g = Grid::around(&map, w, h);
    if dials.width > 3 && dials.depth > 2 && dice.happens(0.5) {
        for (c, r) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
            g.set(c, r, GAP);
        }
    }
    Some(g)
}

/// Two big islands and a small one between them.
fn between_two(dice: &mut Dice) -> Grid {
    let (w, big) = (dice.from(4, 7), dice.from(3, 4));
    let (gap, small) = (dice.from(1, 2), dice.from(1, 2));
    let inner = dice.one_of(if w % 2 == 1 { &[1, 3] } else { &[2, 4] });
    let h = 2 * big + 2 * gap + small;
    let x = (w - inner) / 2;
    let mut g = Grid::new(w, h);
    g.fill(0, 0, w, big, FLOOR);
    g.fill(0, h - big, w, big, FLOOR);
    g.fill(x, big, inner, h - 2 * big, BRIDGE);
    g.fill(x, big + gap, inner, small, FLOOR);
    if inner > 2 {
        g.fill(x + 1, big, inner - 2, gap, GAP);
        g.fill(x + 1, h - big - gap, inner - 2, gap, GAP);
    }
    if w > inner + 1 && dice.happens(0.5) {
        g.fill(0, big + gap, w, small, FLOOR);
    }
    if w <= 5 && h <= 10 && dice.happens(0.4) {
        // side by side instead
        let mut turned = Grid::new(h, w);
        for (c, r) in g.on() {
            turned.set(r, c, g.get(c, r));
        }
        return turned;
    }
    g
}

/// A ring round one hole or two.
fn ring(dice: &mut Dice) -> Grid {
    let (w, h) = (dice.from(6, 8), dice.from(6, 10));
    let mut g = Grid::new(w, h);
    g.fill(0, 0, w, h, FLOOR);
    let hole = if w % 2 == 1 { dice.one_of(&[1, 3]) } else { 2 };
    let x = (w - hole) / 2;
    if h < 7 || dice.happens(0.5) {
        g.fill(x, 2, hole, h - 4, GAP);
    } else {
        let deep = (h - 4) / 2;
        g.fill(x, 1, hole, deep, GAP);
        g.fill(x, h - 1 - deep, hole, deep, GAP);
    }
    if dice.happens(0.5) {
        // a notch on either side
        let (r, deep) = if h % 2 == 1 { (h / 2, 1) } else { (h / 2 - 1, 2) };
        g.fill(0, r, 1, deep, GAP);
        g.fill(w - 1, r, 1, deep, GAP);
    }
    g
}

/// A runway into the crowd.
fn runway(dice: &mut Dice) -> Grid {
    let w = dice.from(6, 8);
    let (back, run, end) = (dice.from(2, 3), dice.from(2, 4), dice.from(2, 3));
    let (narrow, wide) = if w.is_multiple_of(2) {
        (2, dice.one_of(&[4, 6]))
    } else {
        (dice.one_of(&[1, 3]), dice.one_of(&[3, 5]))
    };
    let mut g = Grid::new(w, back + run + end);
    g.fill(0, 0, w, back, FLOOR);
    let way = if dice.happens(0.4) { BRIDGE } else { FLOOR };
    g.fill((w - narrow) / 2, back, narrow, run, way);
    g.fill((w - wide) / 2, back + run, wide, end, FLOOR);
    if dice.happens(0.4) {
        g.fill(0, back, 1, 2, FLOOR);
        g.fill(w - 1, back, 1, 2, FLOOR);
    }
    g
}

/// Boxes thrown down on one half and copied to the other, joined where they lie apart.
fn boxes(dice: &mut Dice) -> Grid {
    let mirror = dice.one_of(&[Mirror::Across, Mirror::Deep, Mirror::Turned]);
    let (w, h) = (dice.from(5, 8), dice.from(6, 11));
    let mut g = Grid::new(w, h);
    let half = if mirror == Mirror::Across { h } else { h.div_ceil(2) };
    let all = Bounds { c: 0, r: 0, w, h };
    for _ in 0..dice.from(2, 4) {
        let (bw, bh) = (dice.from(2, 4), dice.from(2, 4));
        let (x, y) = (dice.from(0, w - bw), dice.from(0, half.saturating_sub(bh)));
        for s in (x..x + bw).flat_map(|c| (y..y + bh).map(move |r| (c, r))) {
            for (c, r) in std::iter::once(s).chain(all.twin(s, mirror, (w, h))) {
                g.set(c, r, FLOOR);
            }
        }
    }
    g.link_up(Some(mirror));
    g
}

// ---- the builder

/// What a square of the canvas is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Floor,
    Bridge,
    Gap,
}

/// The stage somebody is building.
#[derive(Clone, Debug, PartialEq)]
pub struct Builder {
    sheet: Grid,
    /// What a stroke paints, and which half it is copied to.
    pub brush: Brush,
    pub mirror: Option<Mirror>,
    /// What plus and minus stand at, and whether the stage still is what they make.
    pub dials: Dials,
    pub dialled: bool,
    /// Its name as typed, and what the stage was called when it is one of the user's that is being changed.
    pub name: String,
    pub was: Option<String>,
    /// What the last change could not do, or did besides, in words.
    pub note: Option<String>,
    undo: Vec<Kept>,
    stroke: Option<Stroke>,
}

/// The stage before a change, for Undo.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    sheet: Grid,
    mirror: Option<Mirror>,
    dials: Dials,
    dialled: bool,
}

/// A stroke that is being painted.
#[derive(Clone, Debug, PartialEq)]
struct Stroke {
    /// Where the stage lay when it began: the middle its mirror goes by.
    bounds: Bounds,
    before: Kept,
    /// The last square it came over.
    last: (usize, usize),
    /// Whether it has changed anything.
    painted: bool,
}

/// How many changes Undo goes back.
const UNDO: usize = 60;

impl Builder {
    /// A new stage called `name`, to start with what [`Dials::default`] makes.
    pub fn new(name: String) -> Builder {
        let dials = Dials::default();
        Builder {
            sheet: Grid::around(&dials.map(), COLS, ROWS),
            brush: Brush::Floor,
            mirror: dials.mirror(),
            dials,
            dialled: true,
            name,
            was: None,
            note: None,
            undo: Vec::new(),
            stroke: None,
        }
    }

    /// The user's stage `map`, called `name`, to change.
    pub fn of(name: &str, map: &StageMap) -> Builder {
        Builder {
            sheet: Grid::around(map, COLS, ROWS),
            mirror: map.mirror(),
            dialled: false,
            was: Some(name.to_string()),
            ..Builder::new(name.to_string())
        }
    }

    /// The stage as it stands, without the empty squares around it.
    pub fn map(&self) -> StageMap {
        self.sheet.map().expect("the last square can't be cut out")
    }

    /// What the canvas has at column `c` and row `r`.
    pub fn cell(&self, c: usize, r: usize) -> Cell {
        match self.sheet.get(c, r) {
            FLOOR => Cell::Floor,
            BRIDGE => Cell::Bridge,
            _ => Cell::Gap,
        }
    }

    /// The squares a stroke at `at` paints: that one, and the one opposite in the mirror.
    pub fn painted_at(&self, at: (usize, usize)) -> Vec<(usize, usize)> {
        let bounds = self.stroke.as_ref().map(|s| s.bounds).or_else(|| self.sheet.bounds());
        let twin = bounds.zip(self.mirror).and_then(|(b, m)| b.twin(at, m, (COLS, ROWS)));
        std::iter::once(at).chain(twin.filter(|&t| t != at)).collect()
    }

    fn kept(&self) -> Kept {
        Kept {
            sheet: self.sheet.clone(),
            mirror: self.mirror,
            dials: self.dials,
            dialled: self.dialled,
        }
    }

    fn remember(&mut self, before: Kept) {
        if self.undo.last().is_some_and(|last| last.sheet == before.sheet) {
            return;
        }
        if self.undo.len() == UNDO {
            self.undo.remove(0);
        }
        self.undo.push(before);
    }

    /// Whether there is a change to take back.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Takes the last change back.
    pub fn undo(&mut self) {
        self.stroke = None;
        if let Some(before) = self.undo.pop() {
            self.sheet = before.sheet;
            self.mirror = before.mirror;
            self.dials = before.dials;
            self.dialled = before.dialled;
            self.note = None;
        }
    }

    /// The stage becomes `map`.
    fn load(&mut self, map: &StageMap, mirror: Option<Mirror>, dialled: bool) {
        let before = self.kept();
        self.remember(before);
        self.sheet = Grid::around(map, COLS, ROWS);
        self.mirror = mirror;
        self.dialled = dialled;
        self.stroke = None;
        self.note = None;
    }

    /// Paints on the way from where the stroke was to `to` (its first square when it only begins).
    pub fn paint(&mut self, to: (usize, usize)) {
        let Some(bounds) = self.sheet.bounds() else { return };
        self.note = None;
        let before = self.kept();
        let from = match &mut self.stroke {
            Some(stroke) => std::mem::replace(&mut stroke.last, to),
            None => {
                self.stroke = Some(Stroke {
                    bounds,
                    before,
                    last: to,
                    painted: false,
                });
                to
            }
        };
        for s in line(from, to) {
            self.dab(s);
        }
    }

    /// One square of a stroke.
    fn dab(&mut self, at: (usize, usize)) {
        if at.0 >= COLS || at.1 >= ROWS {
            return;
        }
        let mut after = self.sheet.clone();
        for (c, r) in self.painted_at(at) {
            after.set(c, r, self.brush.cell());
        }
        if after == self.sheet {
            return;
        }
        match after.bounds() {
            None => {
                self.note = Some("Leave at least one square.".to_string());
                return;
            }
            Some(b) if !within(b.w, b.h) => {
                self.note = Some(TOO_BIG.to_string());
                return;
            }
            Some(_) => {}
        }
        self.sheet = after;
        self.dialled = false;
        if let Some(stroke) = &mut self.stroke
            && !std::mem::replace(&mut stroke.painted, true)
        {
            let before = stroke.before.clone();
            self.remember(before);
        }
    }

    /// The stroke is over: the stage goes back to the middle of the canvas.
    pub fn lift(&mut self) {
        if self.stroke.take().is_some() {
            self.sheet = Grid::around(&self.map(), COLS, ROWS);
        }
    }

    /// One more or one less of `dial`.
    pub fn step(&mut self, dial: Dial, more: bool) {
        if let Some(to) = self.dials.step(dial, more) {
            self.dial_to(to, Some(dial));
        }
    }

    /// The islands front to back (`deep`) or side by side.
    pub fn lie(&mut self, deep: bool) {
        if let Some(to) = self.dials.lie(deep) {
            self.dial_to(to, None);
        }
    }

    fn dial_to(&mut self, to: Dials, asked: Option<Dial>) {
        let from = self.dials;
        self.load(&to.map(), to.mirror(), true);
        self.dials = to;
        let one = to.islands == 1;
        let moved: Vec<String> = (Dial::ALL.into_iter())
            .filter(|&d| Some(d) != asked && to.get(d) != from.get(d))
            .filter(|d| !(one && matches!(d, Dial::Gap | Dial::Bridges)))
            .map(|d| d.name().to_lowercase())
            .collect();
        if !moved.is_empty() {
            let words = crate::wording::list(&moved.iter().map(String::as_str).collect::<Vec<_>>());
            self.note = Some(format!("The {words} changed too, so that it still fits."));
        }
    }

    /// A rolled stage.
    pub fn surprise(&mut self, seed: u64) {
        let map = surprise(seed, Some(&self.map()));
        self.load(&map, map.mirror(), false);
    }

    /// Paints with `mirror` from now on. What is there already is made the same on both halves, the back or the left
    /// one as it is.
    pub fn mirror_by(&mut self, mirror: Option<Mirror>) {
        let map = self.map();
        if let Some(m) = mirror
            && !map.is_mirrored(m)
            && let Some(b) = self.sheet.bounds()
        {
            let before = self.kept();
            self.remember(before);
            for s in (b.c..b.c + b.w).flat_map(|c| (b.r..b.r + b.h).map(move |r| (c, r))) {
                let Some(twin) = b.twin(s, m, (COLS, ROWS)) else {
                    continue;
                };
                let first = if m == Mirror::Across {
                    s.0 < twin.0
                } else {
                    (s.1, s.0) < (twin.1, twin.0)
                };
                if first {
                    let cell = self.sheet.get(s.0, s.1);
                    self.sheet.set(twin.0, twin.1, cell);
                }
            }
            match self.sheet.map() {
                Some(map) => self.sheet = Grid::around(&map, COLS, ROWS),
                // the half that counts was empty
                None => self.undo(),
            }
            self.dialled = false;
        }
        self.mirror = mirror;
        self.note = None;
    }

    /// Joins the islands nobody can reach with bridges.
    pub fn link_up(&mut self) {
        let before = self.kept();
        self.remember(before);
        self.sheet.link_up(self.mirror);
        self.dialled = false;
        self.note = None;
    }

    /// Whether some of it can't be reached on foot.
    pub fn in_pieces(&self) -> bool {
        self.sheet.groups(|_| true).len() > 1
    }

    /// What is wrong with it for a fight of `heads`, in words; for any fight at all with two.
    pub fn problem(&self, heads: usize) -> Option<String> {
        let map = self.map();
        if self.in_pieces() {
            return Some("Not everyone could reach everyone.".to_string());
        }
        map.check(heads).err().map(|e| crate::wording::sentence(&e.0))
    }

    /// What it is, in words: "36 squares, 2 islands, 2 bridges".
    pub fn words(&self) -> String {
        let of = |n: usize, one: &str, many: &str| crate::wording::plural(n as u64, one, many);
        let n = self.sheet.on().len();
        let (islands, bridges) = (
            self.sheet.groups(|cell| cell == FLOOR).len(),
            self.sheet.groups(|cell| cell == BRIDGE).len(),
        );
        let mut words = vec![of(n, "square", "squares")];
        if islands > 1 {
            words.push(of(islands, "island", "islands"));
        }
        if bridges > 0 {
            words.push(of(bridges, "bridge", "bridges"));
        }
        words.join(", ")
    }

    /// Whether its two halves are the same.
    pub fn equal(&self) -> bool {
        self.map().mirror().is_some()
    }
}

/// What the builder says when a square would make the stage too big.
pub const TOO_BIG: &str = "That is as big as a stage gets: 8 wide and 12 deep, or 10 wide and 5 deep.";

/// The squares on a straight way from one to another, both of them too.
fn line(from: (usize, usize), to: (usize, usize)) -> Vec<(usize, usize)> {
    let steps = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1));
    let along = |a: usize, b: usize, i: usize| {
        let far = a.abs_diff(b) * i;
        let part = (2 * far + steps) / (2 * steps.max(1));
        if b >= a { a + part } else { a - part }
    };
    (0..=steps)
        .map(|i| (along(from.0, to.0, i), along(from.1, to.1, i)))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn map(rows: &[&str]) -> StageMap {
        StageMap::parse(rows).expect("a stage")
    }

    /// 500 rolls: every one fits every kind of fight, is the same for both sides, in one piece, and another one than
    /// the last; and the same seed rolls the same one again.
    #[test]
    fn five_hundred_surprises() {
        let mut last: Option<StageMap> = None;
        let mut all = BTreeSet::new();
        for seed in 0..500 {
            let s = surprise(seed, last.as_ref());
            assert_eq!(s.check(8), Ok(()), "seed {seed}: {s:?}");
            assert!(s.mirror().is_some(), "seed {seed}: {s:?}");
            assert!(Stage::new(s.clone()).whole(), "seed {seed}: {s:?}");
            assert_eq!(s.trimmed().as_ref(), Some(&s), "seed {seed}: nothing empty around it");
            assert_ne!(Some(&s), last.as_ref(), "seed {seed}");
            assert_eq!(surprise(seed, last.as_ref()), s, "seed {seed}");
            all.insert(s.clone());
            last = Some(s);
        }
        assert!(all.len() > 350, "{} different ones", all.len());
    }

    #[test]
    fn plus_and_minus_always_make_a_stage_that_fits() {
        // a long walk over all of them
        let mut dice = Dice(Generator::new(3));
        let mut dials = Dials::default();
        assert_eq!(
            dials.map(),
            map(&[
                "####", "####", "####", "####", "=..=", "=..=", "####", "####", "####", "####"
            ])
        );
        for _ in 0..400 {
            let to = if dice.happens(0.1) {
                dials.lie(dice.happens(0.5))
            } else {
                dials.step(dice.one_of(&Dial::ALL), dice.happens(0.5))
            };
            let Some(to) = to else { continue };
            assert!(to.fit(), "{to:?}");
            let map = to.map();
            assert!(within(map.w().into(), map.h().into()), "{to:?}");
            assert!(to.mirror().is_some_and(|m| map.is_mirrored(m)), "{to:?}");
            assert_eq!(to.bridges == 0 && to.islands > 1, !Stage::new(map).whole(), "{to:?}");
            dials = to;
        }
        // at its end a dial goes no further, and a single island has no gap
        let one = Dials {
            islands: 1,
            ..Dials::default()
        };
        assert_eq!(one.step(Dial::Islands, false), None);
        assert_eq!(one.step(Dial::Gap, true), None);
        assert_eq!(one.step(Dial::Width, true).map(|d| d.width), Some(5));
    }

    #[test]
    fn a_stroke_lands_on_both_halves() {
        let mut b = Builder::of("Block", &map(&["####", "####", "####"]));
        assert_eq!(b.mirror, Some(Mirror::Across));
        // the block lies at columns 4 to 7, rows 5 to 7 of the canvas; a stroke beside it to the left
        b.paint((3, 5));
        b.paint((3, 7));
        b.lift();
        assert_eq!(b.map(), map(&["######", "######", "######"]));
        b.brush = Brush::Gap;
        b.paint((5, 6));
        b.lift();
        assert_eq!(b.map(), map(&["######", "##..##", "######"]));
        b.undo();
        assert_eq!(b.map(), map(&["######", "######", "######"]), "a stroke at a time");
        b.undo();
        assert_eq!(b.map(), map(&["####", "####", "####"]));
        assert!(!b.can_undo());

        // without a mirror only where it is painted
        b.mirror_by(None);
        b.brush = Brush::Bridge;
        b.paint((3, 5));
        b.lift();
        assert_eq!(b.map(), map(&["=####", ".####", ".####"]));
        assert!(!b.equal());
        // the left half counts when the mirror comes back
        b.mirror_by(Some(Mirror::Across));
        assert_eq!(b.map(), map(&["=###=", ".###.", ".###."]));
    }

    #[test]
    fn a_stage_can_not_grow_too_big_or_go_away() {
        let mut b = Builder::of("Long", &map(&["##########"; 5]));
        b.paint((1, 3));
        b.lift();
        assert_eq!(b.map().h(), 5);
        assert_eq!(b.note.as_deref(), Some(TOO_BIG));
        assert_eq!(b.map().check(8), Ok(()));

        let mut b = Builder::of("Two", &map(&["##"]));
        b.brush = Brush::Gap;
        b.paint((5, 6));
        b.lift();
        assert_eq!(b.map(), map(&["##"]), "the last squares stay");
        assert_eq!(b.note.as_deref(), Some("Leave at least one square."));
    }

    #[test]
    fn islands_nobody_reaches_are_joined() {
        let mut b = Builder::of("Apart", &map(&["###", "###", "...", "...", "###", "###"]));
        assert!(b.in_pieces());
        assert_eq!(b.problem(2).as_deref(), Some("Not everyone could reach everyone."));
        b.link_up();
        assert_eq!(b.problem(4), None);
        assert!(b.equal());
        assert_eq!(b.words(), "14 squares, 2 islands, 1 bridge");
        // many crumbs, all of them joined
        let crumbs = map(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"]);
        let joined = link_up(&crumbs);
        assert!(Stage::new(joined.clone()).whole(), "{joined:?}");
        assert!(joined.mirror().is_some());
        // too small for a big fight is said with the numbers
        let small = Builder::of("Small", &map(&["###", "###", "###"]));
        assert_eq!(small.problem(2), None);
        assert_eq!(
            small.problem(8).as_deref(),
            Some("9 squares are too few for 8 fighters.")
        );
    }

    #[test]
    fn a_line_has_no_holes() {
        assert_eq!(line((2, 2), (2, 2)), [(2, 2)]);
        assert_eq!(line((1, 1), (4, 2)), [(1, 1), (2, 1), (3, 2), (4, 2)]);
        assert_eq!(line((4, 3), (1, 3)), [(4, 3), (3, 3), (2, 3), (1, 3)]);
    }
}
