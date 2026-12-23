//! The tune of a Stage Dive: one long tune for the whole fight, handed from fighter to fighter.
//!
//! A bar of it is three quarter notes that walk to the note on the next one: just what a fighter's three steps and its
//! hit are. Eight bars (or as many as the theme's chord loop needs) make the tune, in the old song form: an idea, the
//! idea again over other chords, something else, and the idea home. An idea is a way to walk to the landing
//! ([`SHAPES`]) and a rhythm for the light notes between the steps, taken from the theme family's own patterns
//! ([`Guide::cells`]); the landings are chord notes along a line that rises and comes home. So the tune is known again
//! whoever plays it and however many of its notes a fighter's steps leave.
//!
//! It is written once, at one height. [`fit`] moves a bar by octaves to the middle of an instrument.

use bf_core::harmony::Harmony;
use bf_core::rng::Generator;

use super::super::guide::Guide;
use super::super::idiom::Idiom;
use super::super::writer::{nearest, scale_over};

/// How a bar walks to its landing: where its three notes are, in scale steps from the landing.
type Shape = [i32; 3];

/// The ways to walk to a landing that sound like a tune: along the scale, round the note, a leap that fills in, the
/// same note called again and again.
const SHAPES: [Shape; 16] = [
    [-3, -2, -1],
    [3, 2, 1],
    [2, 1, -1],
    [-2, -1, 1],
    [2, 2, 1],
    [-2, -2, -1],
    [4, 2, 1],
    [-4, -2, -1],
    [2, 0, 1],
    [-2, 0, -1],
    [0, 1, -1],
    [0, -1, 1],
    [2, 2, 2],
    [-3, -3, -3],
    [1, 2, 1],
    [-1, -2, -1],
];

/// The ways an idea may start the tune with (of [`SHAPES`]): the plainest to know again.
const OPENERS: [usize; 8] = [0, 1, 2, 4, 6, 7, 12, 13];

/// The ways home at the end of the tune.
const HOMES: [usize; 3] = [0, 1, 2];

/// The heights of the landings over eight bars, in scale steps over the tune's home note: they rise and come home.
const LINES: [[i32; 8]; 5] = [
    [0, 2, 1, 3, 4, 3, 2, 0],
    [2, 1, 2, 0, 4, 3, 1, 0],
    [0, 1, 2, 4, 3, 4, 2, 0],
    [2, 0, 3, 1, 4, 2, 1, 0],
    [0, 2, 0, 3, 4, 2, 1, 0],
];

/// The fewest bars the tune has before it comes round again.
const BARS: usize = 8;

/// A bar of the tune.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bar {
    /// The notes on the three beats before the landing.
    pub walk: [i32; 3],
    /// The note the walk leads to, on the one of the next bar.
    pub land: i32,
    /// Where the light notes between the steps are, in sixteenths from the landing (all under 0, none on a beat).
    pub between: Vec<i64>,
    /// The scale the walk is made of, over the whole keyboard.
    pub scale: Vec<i32>,
}

/// What a bar of the tune is made from.
#[derive(Clone, Copy, Debug)]
struct Idea {
    /// How high its landing is, in scale steps over the home note.
    height: i32,
    /// Its way to walk (of [`SHAPES`]).
    shape: usize,
    /// Its rhythm (of the guide's cells).
    cell: usize,
    /// Whether it ends the tune.
    home: bool,
}

/// The tune over a song's chords.
pub struct Tune<'a> {
    harmony: &'a Harmony,
    guide: &'static Guide,
    /// The bars of the tune before it comes round again.
    ideas: Vec<Idea>,
    /// The landing in each bar of the song.
    lands: Vec<i32>,
    /// The ways to walk to each bar's landing, the best first.
    ways: Vec<Vec<usize>>,
}

/// Where a note sits among the sorted notes `xs`: the index `n` steps along from `m`, which may be between two of them.
pub fn along(xs: &[i32], m: i32, n: i32) -> i32 {
    let at = xs.partition_point(|&x| x < m) as i32;
    let on = xs.get(at as usize) == Some(&m);
    let i = if n > 0 && !on { at + n - 1 } else { at + n };
    xs[i.clamp(0, xs.len() as i32 - 1) as usize]
}

/// The notes of a chord as pitch classes (none for a chord the harmony does not know).
fn pcs<'h>(harmony: &'h Harmony, chord: &str) -> &'h [i32] {
    harmony.chord_pcs(chord).unwrap_or(&[])
}

/// A number that tells the themes apart.
fn named(theme: &str) -> u64 {
    theme.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

impl<'a> Tune<'a> {
    /// The tune of `theme` over `harmony` with the music seed `seed`, at a height that suits the instruments
    /// `sheets`.
    pub fn new(theme: &str, seed: u64, harmony: &'a Harmony, guide: &'static Guide, sheets: &[&Idiom]) -> Tune<'a> {
        let mut rng = Generator::from_seq(&[seed, named(theme)]);
        let cells = guide.cells[1].len().max(1);
        let cycle = harmony.loop_.len().max(1);
        let bars = cycle * BARS.div_ceil(cycle);
        // three ideas: the tune's own two bars, a question and an answer that comes from the other side, and one for
        // the middle
        let below = |s: usize| SHAPES[s][2] < 0;
        let first = OPENERS[rng.choice_index(OPENERS.len())];
        let others: Vec<usize> = (0..SHAPES.len()).filter(|&s| below(s) != below(first)).collect();
        let second = others[rng.choice_index(others.len())];
        let rest: Vec<usize> = (0..SHAPES.len()).filter(|&s| s != first && s != second).collect();
        let middle = rest[rng.choice_index(rest.len())];
        let last = HOMES[rng.choice_index(HOMES.len())];
        let line = LINES[rng.choice_index(LINES.len())];
        let rhythm = [0; 3].map(|_: usize| rng.choice_index(cells));
        let ideas: Vec<Idea> = (0..bars)
            .map(|i| {
                let home = i + 1 == bars;
                let elsewhere = (i / 2) % 4 == 2 && !home;
                Idea {
                    height: if home { 0 } else { line[i % BARS] },
                    shape: match (home, elsewhere, i % 2) {
                        (true, ..) => last,
                        (_, true, _) => middle,
                        (_, _, 0) => first,
                        _ => second,
                    },
                    cell: if elsewhere { rhythm[2] } else { rhythm[i % 2] },
                    home,
                }
            })
            .collect();
        let jitter: Vec<Vec<f64>> = (0..bars)
            .map(|_| SHAPES.iter().map(|_| rng.uniform(0.0, 1.2)).collect())
            .collect();
        let mut tune = Tune {
            harmony,
            guide,
            ideas,
            lands: Vec::new(),
            ways: Vec::new(),
        };
        tune.write(home_note(harmony, sheets), &jitter);
        tune
    }

    /// The chord of song bar `bar`.
    fn chord(&self, bar: usize) -> &str {
        let chords = &self.harmony.chords;
        &chords[bar.min(chords.len() - 1)]
    }

    /// The scale over the chord of song bar `bar`, over the whole keyboard.
    pub fn scale(&self, bar: usize) -> Vec<i32> {
        scale_over(self.harmony, self.chord(bar), 0, 127)
    }

    /// Which bar of the tune lands in song bar `bar`.
    fn place(&self, bar: usize) -> usize {
        let n = self.ideas.len();
        (bar + n * 64 - self.harmony.loop_start % n) % n
    }

    /// Writes the landing of every bar of the song and ranks the ways to walk to it.
    fn write(&mut self, home: i32, jitter: &[Vec<f64>]) {
        let mut before = home;
        for bar in 0..self.harmony.chords.len() {
            let i = self.place(bar);
            let idea = self.ideas[i];
            let chord = pcs(self.harmony, self.chord(bar));
            let root = chord.first().copied();
            let want = along(&self.scale(bar), home, idea.height);
            let cost = |m: i32| {
                let mut c = f64::from((m - want).abs()) + 0.15 * f64::from((m - before).abs());
                // a landing moves on from the one before, and the tune ends on its root
                if m == before && !idea.home {
                    c += 2.0;
                }
                if idea.home && root != Some(m.rem_euclid(12)) {
                    c += 2.5;
                }
                c
            };
            let land = (home - 6..=home + 11)
                .filter(|m| chord.contains(&m.rem_euclid(12)))
                .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))
                .unwrap_or(want);
            let scale = self.scale(bar.saturating_sub(1));
            let under = pcs(self.harmony, self.chord(bar.saturating_sub(1)));
            let mut ways: Vec<(f64, usize)> = SHAPES
                .iter()
                .enumerate()
                .map(|(s, shape)| {
                    let own = if s == idea.shape { -2.6 } else { jitter[i][s] };
                    (own + walk_cost(shape, land, before, home, &scale, under), s)
                })
                .collect();
            ways.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            self.ways.push(ways.into_iter().map(|w| w.1).collect());
            self.lands.push(land);
            before = land;
        }
    }

    /// The bar of the tune that lands in song bar `bar`; `vary` counts its variations: 0 as written, then another
    /// rhythm between the steps, the next best way to walk, and so on. The landing is always the tune's.
    pub fn bar(&self, bar: usize, vary: usize) -> Bar {
        let bar = bar.min(self.lands.len() - 1);
        let (land, ways) = (self.lands[bar], &self.ways[bar]);
        let shape = SHAPES[ways[(vary / 2) % ways.len()]];
        let scale = self.scale(bar.saturating_sub(1));
        let cells = self.guide.cells[1];
        let cell = cells[(self.ideas[self.place(bar)].cell + (vary % 2) + vary / 4) % cells.len()];
        Bar {
            walk: shape.map(|n| if n == 0 { land } else { along(&scale, land, n) }),
            land,
            between: cell
                .iter()
                .map(|&s| i64::from(s))
                .filter(|s| *s > 4 && s % 4 != 0)
                .map(|s| s - 16)
                .collect(),
            scale,
        }
    }
}

/// How little the walk `shape` to `land` suits its place: after the landing `before`, over the chord `under`, round
/// the tune's `home` note.
fn walk_cost(shape: &Shape, land: i32, before: i32, home: i32, scale: &[i32], under: &[i32]) -> f64 {
    let walk = shape.map(|n| if n == 0 { land } else { along(scale, land, n) });
    let mut c = 0.0;
    for (i, &m) in walk.iter().enumerate() {
        let on = under.contains(&m.rem_euclid(12));
        // a semitone over a note of the chord rubs against it, worst on the bar's strong third beat
        let rubs = under.iter().any(|p| (m - p).rem_euclid(12) == 1);
        c += match (i == 1, on, rubs) {
            (_, true, _) => 0.0,
            (true, _, true) => 3.0,
            (true, ..) => 0.7,
            (_, _, true) => 0.9,
            _ => 0.2,
        };
        c += f64::from((home - 6 - m).max(m - home - 10).max(0));
    }
    // it starts near the landing before, not on it
    c += 0.5 * f64::from(((walk[0] - before).abs() - 7).max(0));
    if walk[0] == before {
        c += 0.8;
    }
    c + 0.6 * f64::from(((walk[2] - land).abs() - 5).max(0))
}

/// The note the tune starts from and comes home to: the root, fifth or third of the key, round the C over middle C,
/// that puts the tune nearest the middle of the instruments `sheets`.
fn home_note(harmony: &Harmony, sheets: &[&Idiom]) -> i32 {
    let third = if harmony.scale.contains(&3) { 3 } else { 4 };
    let far = |up: i32| -> i32 {
        let pc = (harmony.key_pc + up).rem_euclid(12);
        sheets
            .iter()
            .filter(|s| s.kit().is_none())
            .map(|s| {
                // the tune's middle is a third over its home
                let away = (pc + 4 - s.centre).rem_euclid(12);
                away.min(12 - away)
            })
            .sum()
    };
    let up = [0, 7, third].into_iter().min_by_key(|&u| far(u)).unwrap_or(0);
    67 + (harmony.key_pc + up - 67).rem_euclid(12)
}

/// `bar` moved by octaves to the middle of `sheet`'s tune range, every note inside it: a walk that leaves the range
/// comes to its landing from the other side.
pub fn fit(bar: &Bar, sheet: &Idiom) -> Bar {
    let (lo, hi) = sheet.tune;
    let inside = |m: i32| (lo..=hi).contains(&m);
    let cost = |up: i32| {
        let out = bar.walk.iter().filter(|&&m| !inside(m + up)).count() as i32;
        let land = bar.land + up;
        let off = if inside(land) { 0 } else { 100 };
        off + 4 * out + (land - sheet.centre).abs()
    };
    let up = (-7..=7).map(|o| 12 * o).min_by_key(|&u| (cost(u), u)).unwrap_or(0);
    let land = (bar.land + up).clamp(lo, hi);
    let range: Vec<i32> = bar.scale.iter().copied().filter(|&m| inside(m)).collect();
    let walk = bar.walk.map(|m| {
        let m = m + up;
        if inside(m) {
            return m;
        }
        let other = 2 * land - m;
        let near = if inside(other) { other } else { m };
        nearest(&range, near, &[land]).unwrap_or(land)
    });
    Bar {
        walk,
        land,
        ..bar.clone()
    }
}
