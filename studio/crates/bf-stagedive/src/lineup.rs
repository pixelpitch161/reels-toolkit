//! The line-up: sides, fighters and their start squares (design sections 5.1 and 5.3).
//!
//! Squares come fighter by fighter, side by side in line-up order: side 0's fighters, then side 1's (or a Free For
//! All's sides in order, one fighter each). Side 0 starts in the left half and side 1 in the right, in the same shape
//! mirrored.

use crate::stage::{Sq, Stage};
use bf_core::rng::Generator;
use serde::Serialize;

/// The kind of match.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// One on one, best of three rounds.
    Duel,
    /// One instrument a side, 2 to 4 of it.
    Squads,
    /// Two different instruments a side.
    Pairs,
    /// 3 to 6 fighters, each for itself.
    FreeForAll,
}

impl Kind {
    /// The kind's word in a fight file.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Duel => "duel",
            Kind::Squads => "squads",
            Kind::Pairs => "pairs",
            Kind::FreeForAll => "free_for_all",
        }
    }

    /// The kind a fight-file word names, if any.
    pub fn from_word(word: &str) -> Option<Kind> {
        [Kind::Duel, Kind::Squads, Kind::Pairs, Kind::FreeForAll]
            .into_iter()
            .find(|k| k.word() == word)
    }
}

/// A preset shape for the start squares.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Formation {
    /// Each side in a line down its own half, one square in from its own edge.
    Line,
    /// Both sides up at the middle, face to face across the empty middle column (two on an even stage).
    Wall,
    /// One out front in the middle of its half, the rest behind it on the wings.
    Arrow,
    /// A Free For All spaced evenly round the stage, one square in from the side edges and two from the front.
    Ring,
}

/// Whether the counts are a Free For All's (more than two sides) rather than two sides'.
fn is_free_for_all(counts: &[u8]) -> bool {
    counts.len() != 2
}

/// The last row a formation uses: two rows in from the front edge (row `n-1`), so no fighter starts where a push of
/// 2 sends it into the crowd at the front (ruling 27). The back row by the LED wall is not an edge.
fn last_row(n: u8) -> i8 {
    n as i8 - 3
}

/// The rows of a line of `k` fighters down a stage of side `n`, kept off the two front rows: one fighter on the
/// middle row (at most [`last_row`]); more spread evenly from the back row to [`last_row`], row
/// `floor(i * last / (k-1) + 0.5)`. A line too long for those rows spreads over the whole column,
/// `floor((i + 0.5) * (n-1) / k + 0.5)`.
fn line_rows(n: u8, k: u8) -> Vec<i8> {
    let last = last_row(n);
    if k == 1 {
        return vec![((n as i8 - 1) / 2).min(last)];
    }
    if i16::from(k) > i16::from(last) + 1 {
        return (0..k)
            .map(|i| ((f64::from(i) + 0.5) * f64::from(n - 1) / f64::from(k) + 0.5).floor() as i8)
            .collect();
    }
    (0..k)
        .map(|i| (f64::from(i) * f64::from(last) / f64::from(k - 1) + 0.5).floor() as i8)
        .collect()
}

/// One side's shape of `k` fighters in the left half.
fn left_shape(n: u8, k: u8, f: Formation) -> Vec<Sq> {
    let in_column = |c: i8| line_rows(n, k).into_iter().map(move |r| Sq::new(c, r));
    match f {
        Formation::Wall => {
            let c = if n % 2 == 1 {
                (n as i8 - 1) / 2 - 1
            } else {
                n as i8 / 2 - 2
            };
            in_column(c).collect()
        }
        // The tip in column 2 must be in the left half, and the shape holds four.
        Formation::Arrow if Stage { n }.half_of(Sq::new(2, 0)) == Some(0) && k <= 4 => {
            let tip = (n as i8 - 1) / 2;
            [
                Sq::new(2, tip),
                Sq::new(1, tip - 1),
                Sq::new(1, tip + 1),
                Sq::new(1, tip - 2),
            ]
            .into_iter()
            .take(k as usize)
            .collect()
        }
        _ => in_column(1).collect(),
    }
}

/// The `L = 4(n-3)` squares of the ring one in from the side edges, from the back row to [`last_row`] (two in from
/// the front edge), clockwise from `(1, (n-1)/2 - 1)`.
fn ring(n: u8) -> Vec<Sq> {
    let (lo, hi) = (1i8, n as i8 - 2);
    let (top, bottom) = (0i8, last_row(n));
    let mut squares: Vec<Sq> = Vec::new();
    squares.extend((lo..=hi).map(|c| Sq::new(c, top)));
    squares.extend((top + 1..=bottom).map(|r| Sq::new(hi, r)));
    squares.extend((lo..hi).rev().map(|c| Sq::new(c, bottom)));
    squares.extend((top + 1..bottom).rev().map(|r| Sq::new(lo, r)));
    let start = squares
        .iter()
        .position(|&s| s == Sq::new(1, (n as i8 - 1) / 2 - 1))
        .unwrap_or(0);
    squares.rotate_left(start);
    squares
}

/// The start squares of a preset formation on a stage of side `n`. Line, Wall and Arrow are for two sides: side 0
/// takes the shape for its count in the left half and side 1 the mirror of the shape for its count. Arrow on a stage
/// too narrow for its tip, or with more than four, is Line. Ring puts fighter `i` of `k` at index `round(i * L / k)` of
/// the ring; a Free For All (more than two sides) is always Ring.
pub fn formation(n: u8, counts: &[u8], f: Formation) -> Vec<Sq> {
    if f == Formation::Ring || is_free_for_all(counts) {
        let squares = ring(n);
        let len = squares.len();
        let k: usize = counts.iter().map(|&c| c as usize).sum();
        // round(i * L / k), in whole numbers: floor((2iL + k) / 2k).
        return (0..k).map(|i| squares[((2 * i * len + k) / (2 * k)) % len]).collect();
    }
    let stage = Stage { n };
    let mut squares = left_shape(n, counts[0], f);
    squares.extend(left_shape(n, counts[1], f).into_iter().map(|s| stage.mirror(s)));
    squares
}

/// Every square of the stage, sorted.
fn all_squares(n: u8) -> Vec<Sq> {
    (0..n as i8)
        .flat_map(|c| (0..n as i8).map(move |r| Sq::new(c, r)))
        .collect()
}

/// Whether two squares touch, straight or diagonally.
fn next_to(a: Sq, b: Sq) -> bool {
    (a.c - b.c).abs() <= 1 && (a.r - b.r).abs() <= 1
}

/// The first non-empty list of candidates, or every free square if all are empty.
fn first_non_empty(lists: Vec<Vec<Sq>>, n: u8, taken: &[Sq]) -> Vec<Sq> {
    lists
        .into_iter()
        .find(|l| !l.is_empty())
        .unwrap_or_else(|| all_squares(n).into_iter().filter(|s| !taken.contains(s)).collect())
}

/// A random free square of `half` that is not an edge (falling back to any free square of the half, then any free
/// square), drawn with `rng.choice_index` over the sorted list.
fn draw_in_half(n: u8, half: u8, taken: &[Sq], rng: &mut Generator) -> Sq {
    let stage = Stage { n };
    let free: Vec<Sq> = all_squares(n)
        .into_iter()
        .filter(|s| !taken.contains(s) && stage.half_of(*s) == Some(half))
        .collect();
    let inside: Vec<Sq> = free.iter().copied().filter(|&s| !stage.is_edge(s)).collect();
    let list = first_non_empty(vec![inside, free], n, taken);
    list[rng.choice_index(list.len())]
}

/// How many times the dice redraw a whole Free For All that ran out of squares apart before letting fighters touch.
const FREE_FOR_ALL_TRIES: usize = 32;

/// One draw of a Free For All: each fighter on a random free non-edge square not next to one already placed. When no
/// such square is left, `None`, or with `touch_allowed` the first non-empty of any free non-edge square, then any
/// free square.
fn draw_free_for_all(n: u8, heads: usize, touch_allowed: bool, rng: &mut Generator) -> Option<Vec<Sq>> {
    let stage = Stage { n };
    let mut squares: Vec<Sq> = Vec::new();
    for _ in 0..heads {
        let inside: Vec<Sq> = all_squares(n)
            .into_iter()
            .filter(|&s| !squares.contains(&s) && !stage.is_edge(s))
            .collect();
        let apart: Vec<Sq> = inside
            .iter()
            .copied()
            .filter(|&s| squares.iter().all(|&t| !next_to(s, t)))
            .collect();
        if apart.is_empty() && !touch_allowed {
            return None;
        }
        let list = first_non_empty(vec![apart, inside], n, &squares);
        squares.push(list[rng.choice_index(list.len())]);
    }
    Some(squares)
}

/// Start squares by the dice. Two sides: side 0's fighters each on a random free non-edge square of the left half,
/// side 1's the mirror, and an uneven extra on side 1 drawn the same way in the right half. A Free For All: each
/// fighter on a random free non-edge square not next to one already placed; a draw that runs out of such squares is
/// thrown away and the whole Free For All redrawn from the same generator, up to 32 tries, and only then may
/// fighters stand next to each other (when nothing else is left).
pub fn dice(n: u8, counts: &[u8], rng: &mut Generator) -> Vec<Sq> {
    let stage = Stage { n };
    let mut squares: Vec<Sq> = Vec::new();
    if is_free_for_all(counts) {
        let heads: usize = counts.iter().map(|&c| c as usize).sum();
        for _ in 0..FREE_FOR_ALL_TRIES {
            if let Some(apart) = draw_free_for_all(n, heads, false, rng) {
                return apart;
            }
        }
        return draw_free_for_all(n, heads, true, rng).unwrap_or_default();
    }
    for _ in 0..counts[0] {
        let s = draw_in_half(n, 0, &squares, rng);
        squares.push(s);
    }
    let mirrored = counts[0].min(counts[1]) as usize;
    for i in 0..mirrored {
        squares.push(stage.mirror(squares[i]));
    }
    for _ in mirrored..counts[1] as usize {
        let s = draw_in_half(n, 1, &squares, rng);
        squares.push(s);
    }
    squares
}

/// The start squares after Balance gives `side` one more fighter, who comes after that side's last. With a preset,
/// the preset for the new counts on the stage `n` the caller sets for the new head count. By hand, every square is
/// kept and the extra goes on the first free non-edge square of its half, scanning the rows of each column from its
/// own edge inwards (a Free For All's side scans from the left over the whole stage).
pub fn place_extra(n: u8, squares: &[Sq], counts: &[u8], side: u8, preset: Option<Formation>) -> Vec<Sq> {
    let mut new_counts = counts.to_vec();
    new_counts[side as usize] += 1;
    if let Some(f) = preset {
        return formation(n, &new_counts, f);
    }
    let stage = Stage { n };
    let half = (!is_free_for_all(counts)).then_some(side);
    let columns: Vec<i8> = if half == Some(1) {
        (0..n as i8).rev().collect()
    } else {
        (0..n as i8).collect()
    };
    let scan: Vec<Sq> = columns
        .into_iter()
        .flat_map(|c| (0..n as i8).map(move |r| Sq::new(c, r)))
        .filter(|s| !squares.contains(s) && half.is_none_or(|h| stage.half_of(*s) == Some(h)))
        .collect();
    let inside: Vec<Sq> = scan.iter().copied().filter(|&s| !stage.is_edge(s)).collect();
    let extra = first_non_empty(vec![inside, scan], n, squares)[0];
    let at: usize = counts[..=side as usize].iter().map(|&c| c as usize).sum();
    let mut out = squares.to_vec();
    out.insert(at, extra);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const PRESETS: [Formation; 3] = [Formation::Line, Formation::Wall, Formation::Arrow];

    fn distinct(squares: &[Sq]) -> bool {
        squares.iter().collect::<BTreeSet<_>>().len() == squares.len()
    }

    #[test]
    fn kind_words_round_trip() {
        for kind in [Kind::Duel, Kind::Squads, Kind::Pairs, Kind::FreeForAll] {
            assert_eq!(Kind::from_word(kind.word()), Some(kind));
            assert_eq!(serde_json::to_string(&kind).unwrap(), format!("\"{}\"", kind.word()));
        }
        assert_eq!(Kind::from_word("boxing"), None);
    }

    #[test]
    fn formations_in_own_half() {
        for n in 5u8..=8 {
            let stage = Stage { n };
            // A line of k fits without touching the front edge while k < n - 1.
            for k in (1u8..=4).filter(|&k| k + 1 < n) {
                for f in PRESETS {
                    let squares = formation(n, &[k, k], f);
                    assert_eq!(squares.len(), 2 * k as usize, "{f:?} n {n} k {k}");
                    assert!(distinct(&squares), "{f:?} n {n} k {k}: {squares:?}");
                    let (a, b) = squares.split_at(k as usize);
                    for (sa, sb) in a.iter().zip(b) {
                        assert_eq!(stage.half_of(*sa), Some(0), "{f:?} n {n} k {k}");
                        assert_eq!(*sb, stage.mirror(*sa), "{f:?} n {n} k {k}");
                    }
                    for s in &squares {
                        assert!(stage.on(*s) && !stage.is_edge(*s), "{f:?} n {n} k {k}: {s:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn line_rows_as_written() {
        // Kept two rows from the front edge (ruling 27): rows 0, 2 and 4 of 7.
        assert_eq!(
            formation(7, &[3, 3], Formation::Line)[..3],
            [Sq::new(1, 0), Sq::new(1, 2), Sq::new(1, 4)]
        );
        assert_eq!(
            formation(6, &[2, 2], Formation::Line)[..2],
            [Sq::new(1, 0), Sq::new(1, 3)]
        );
        assert_eq!(formation(5, &[1, 1], Formation::Line), [Sq::new(1, 2), Sq::new(3, 2)]);
        // Arrow on 7: tip in column 2 on row 3, then rows 2, 4, 1 in column 1.
        assert_eq!(
            formation(7, &[4, 4], Formation::Arrow)[..4],
            [Sq::new(2, 3), Sq::new(1, 2), Sq::new(1, 4), Sq::new(1, 1)]
        );
        // On 5 by 5 column 2 is the middle, so Arrow is Line.
        assert_eq!(
            formation(5, &[2, 2], Formation::Arrow),
            formation(5, &[2, 2], Formation::Line)
        );
    }

    #[test]
    fn wall_leaves_the_middle_empty() {
        for (n, empty) in [(7u8, vec![3i8]), (6, vec![2, 3]), (8, vec![3, 4])] {
            for k in 1..=4 {
                let squares = formation(n, &[k, k], Formation::Wall);
                assert!(squares.iter().all(|s| !empty.contains(&s.c)), "n {n} k {k}");
                let columns: BTreeSet<i8> = squares.iter().map(|s| s.c).collect();
                // Right up at the middle: the columns next to the empty ones.
                let (lo, hi) = (empty[0] - 1, empty[empty.len() - 1] + 1);
                assert_eq!(columns, BTreeSet::from([lo, hi]), "n {n} k {k}");
            }
        }
    }

    #[test]
    fn ring_for_free_for_all() {
        for k in 3u8..=6 {
            let n = crate::stage::size_for(k as usize);
            let stage = Stage { n };
            let counts = vec![1u8; k as usize];
            for f in [Formation::Ring, Formation::Line] {
                let squares = formation(n, &counts, f);
                assert_eq!(squares.len(), k as usize);
                assert!(distinct(&squares), "k {k}: {squares:?}");
                let (last, front) = (n as i8 - 2, n as i8 - 3);
                for s in &squares {
                    let inside = (1..=last).contains(&s.c) && (0..=front).contains(&s.r);
                    let on_ring = s.c == 1 || s.c == last || s.r == 0 || s.r == front;
                    assert!(inside && on_ring && !stage.is_edge(*s), "k {k}: {s:?}");
                }
                for (j, s) in squares.iter().enumerate() {
                    assert!(squares[..j].iter().all(|t| !next_to(*s, *t)), "k {k}: {squares:?}");
                }
            }
            assert_eq!(
                formation(n, &counts, Formation::Ring)[0],
                Sq::new(1, (n as i8 - 1) / 2 - 1)
            );
        }
        assert_eq!(ring(6).len(), 12);
        assert_eq!(ring(7).len(), 16);
        assert_eq!(ring(8).len(), 20);
        // Clockwise from the left side: up the left side first.
        assert_eq!(ring(7)[0], Sq::new(1, 2));
        assert_eq!(ring(7)[1], Sq::new(1, 1));
    }

    #[test]
    fn presets_two_rows_from_the_front() {
        // Ruling 27: where the stage has the rows, nobody starts within one push of the front edge.
        for n in 5u8..=8 {
            for k in (1u8..=4).filter(|&k| k + 2 <= n) {
                for f in [Formation::Line, Formation::Wall, Formation::Arrow] {
                    for s in formation(n, &[k, k], f) {
                        assert!(s.r <= n as i8 - 3, "{f:?} n {n} k {k}: {s:?}");
                    }
                }
            }
        }
        for k in 3u8..=6 {
            let n = crate::stage::size_for(k as usize);
            for s in formation(n, &vec![1u8; k as usize], Formation::Ring) {
                assert!(s.r <= n as i8 - 3, "ring k {k}: {s:?}");
            }
        }
    }

    fn cases() -> Vec<(u8, Vec<u8>)> {
        let mut out = vec![
            (5, vec![1, 1]),
            (6, vec![2, 2]),
            (7, vec![3, 3]),
            (7, vec![4, 3]),
            (7, vec![3, 4]),
            (7, vec![4, 4]),
            (5, vec![4, 4]),
        ];
        for k in 3..=6 {
            out.push((crate::stage::size_for(k), vec![1; k]));
        }
        out
    }

    #[test]
    fn dice_same_seed_same_squares() {
        for (n, counts) in cases() {
            for seed in [0u64, 7, 12345] {
                let a = dice(n, &counts, &mut Generator::new(seed));
                let b = dice(n, &counts, &mut Generator::new(seed));
                assert_eq!(a, b);
            }
        }
        let a = dice(7, &[3, 3], &mut Generator::new(1));
        let b = dice(7, &[3, 3], &mut Generator::new(2));
        assert_ne!(a, b);
    }

    #[test]
    fn dice_never_on_an_edge() {
        for (n, counts) in cases() {
            let stage = Stage { n };
            let ffa = counts.len() != 2;
            for seed in 0..300u64 {
                let squares = dice(n, &counts, &mut Generator::new(seed));
                let heads: usize = counts.iter().map(|&c| c as usize).sum();
                assert_eq!(squares.len(), heads);
                assert!(distinct(&squares), "n {n} {counts:?} seed {seed}");
                for s in &squares {
                    assert!(stage.on(*s) && !stage.is_edge(*s), "n {n} {counts:?} seed {seed}");
                }
                if ffa {
                    for (j, s) in squares.iter().enumerate() {
                        for t in &squares[..j] {
                            assert!(!next_to(*s, *t), "n {n} {counts:?} seed {seed}: {squares:?}");
                        }
                    }
                } else {
                    let (a, b) = squares.split_at(counts[0] as usize);
                    assert!(a.iter().all(|s| stage.half_of(*s) == Some(0)));
                    assert!(b.iter().all(|s| stage.half_of(*s) == Some(1)));
                    for (sa, sb) in a.iter().zip(b) {
                        assert_eq!(*sb, stage.mirror(*sa));
                    }
                }
            }
        }
    }

    #[test]
    fn extra_fighter_takes_a_square_of_its_half() {
        let n = crate::stage::size_for(7);
        let stage = Stage { n };
        let counts = [3u8, 3];
        for f in PRESETS {
            let before = formation(n, &counts, f);
            let after = place_extra(n, &before, &counts, 0, Some(f));
            assert_eq!(after, formation(n, &[4, 3], f));
            assert!(distinct(&after));
            assert!(after[..4].iter().all(|s| stage.half_of(*s) == Some(0)));
            assert!(after[4..].iter().all(|s| stage.half_of(*s) == Some(1)));
        }
        for seed in 0..50u64 {
            let before = dice(n, &counts, &mut Generator::new(seed));
            for side in 0..2u8 {
                let after = place_extra(n, &before, &counts, side, None);
                assert_eq!(after.len(), 7);
                assert!(distinct(&after));
                let at = if side == 0 { 3 } else { 6 };
                let mut kept = after.clone();
                let extra = kept.remove(at);
                assert_eq!(kept, before, "every square kept");
                assert_eq!(stage.half_of(extra), Some(side));
                assert!(!stage.is_edge(extra));
            }
        }
        // By hand on the Line (rows 0, 2, 4): the first free square of column 1, scanning rows from the back.
        let before = formation(n, &counts, Formation::Line);
        assert_eq!(place_extra(n, &before, &counts, 0, None)[3], Sq::new(1, 1));
        assert_eq!(place_extra(n, &before, &counts, 1, None)[6], Sq::new(5, 1));
    }
}
