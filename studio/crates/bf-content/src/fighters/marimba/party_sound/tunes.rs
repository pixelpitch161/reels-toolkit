//! The party's tunes, in the fight's key and on its chord of the bar. All of them are old and belong to everybody; none is
//! copied from a recording.
//!
//! - The Mexican hat dance (the Jarabe Tapatío's running strain), whose four lines were checked against two written
//!   sources: three notes a beat for three beats, and the tenth is the WHACK. Its other strain, da-DUM three times and two
//!   claps.
//! - La Cucaracha: three short notes and a long one.
//! - Of La Llorona only the four chords (A minor, G, F, E).
//! - Of the song that is sung at every piñata only the rhythm of its words, on notes of the chord: its notes could not be
//!   checked anywhere.
//!
//! A line is not moved up or down as a whole: each beat of it is set on the chord of the bar that beat is in, so that it fits
//! minor keys and any loop of chords, and a line that begins in the middle of a bar.

use bf_core::harmony::{Harmony, HarmonyError};

/// How many lines the running strain has.
pub(super) const LINES: usize = 4;
/// How many beats a line runs before its last note.
pub(super) const RUN: usize = 3;
/// How many turns La Cucaracha has: one a WHACK.
pub(super) const TURNS: usize = 6;

/// The top note of a line's first beat lies here: an octave with A5 as its top, over which nothing is played but the
/// sweets.
const TOP: i32 = 70;
/// The last note of the second line, and of the fourth, lies round here.
const HIGH_END: i32 = 74;
const HOME: i32 = 61;

/// A line of the running strain: the notes that run, each at its time, and the last one.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub(super) run: Vec<(f64, i32)>,
    pub(super) last: i32,
}

/// A turn of La Cucaracha: what comes before its long note, the long note, and what may come after it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Turn {
    pub(super) before: Vec<(f64, i32)>,
    pub(super) long: i32,
    pub(super) after: Vec<(f64, i32)>,
}

/// The tunes of one fight.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tunes<'a> {
    pub(super) harmony: &'a Harmony,
    pub(super) beat: f64,
}

impl Tunes<'_> {
    /// The chord at `t` (a beat worked out here can be a hair before its bar).
    fn chord(&self, t: f64) -> &str {
        self.harmony.chord_at(t + 1e-4)
    }

    /// The pitch classes of the chord at `t`, its root first.
    fn pcs(&self, t: f64) -> Result<&[i32], HarmonyError> {
        self.harmony.chord_pcs(self.chord(t))
    }

    /// The root of the chord at `t`, from `low` up.
    pub(super) fn root(&self, t: f64, low: i32) -> Result<i32, HarmonyError> {
        self.harmony.root_above(self.chord(t), low)
    }

    /// Tone `j` of the chord at `t` (0 its root, 1 its third, 2 its fifth, 3 its seventh; the root again where the chord has
    /// no such tone), from `low` up.
    pub(super) fn tone(&self, t: f64, j: usize, low: i32) -> Result<i32, HarmonyError> {
        let pcs = self.pcs(t)?;
        let pc = pcs.get(j).or(pcs.first()).copied().unwrap_or(0);
        Ok(low + (pc - low).rem_euclid(12))
    }

    /// The root, third or fifth of the chord at `t` that is nearest to `want` (the lower of two as near).
    pub(super) fn near(&self, t: f64, want: i32) -> Result<i32, HarmonyError> {
        let pcs = self.pcs(t)?;
        Ok((want - 6..=want + 6)
            .filter(|m| pcs.iter().take(3).any(|p| (m - p).rem_euclid(12) == 0))
            .min_by_key(|m| (2 * (m - want).abs(), *m))
            .unwrap_or(want))
    }

    /// The next of the first `of` tones of the chord at `t` (three: without its seventh) that is at least two semitones
    /// under `m`.
    fn down(&self, t: f64, m: i32, of: usize) -> Result<i32, HarmonyError> {
        let pcs = self.pcs(t)?;
        Ok((m - 14..=m - 2)
            .rev()
            .find(|n| pcs.iter().take(of).any(|p| (n - p).rem_euclid(12) == 0))
            .unwrap_or(m - 12))
    }

    /// The next root, third or fifth of the chord at `t` under `m`.
    pub(super) fn under(&self, t: f64, m: i32) -> Result<i32, HarmonyError> {
        self.down(t, m, 3)
    }

    /// The next root, third or fifth of the chord at `t` over `m`.
    pub(super) fn over(&self, t: f64, m: i32) -> Result<i32, HarmonyError> {
        let pcs = self.pcs(t)?;
        Ok((m + 1..=m + 12)
            .find(|n| pcs.iter().take(3).any(|p| (n - p).rem_euclid(12) == 0))
            .unwrap_or(m + 12))
    }

    /// The key's scale as it goes over the chord at `t`, from the key's lowest note up through the whole instrument. It has
    /// as many notes an octave over every chord, so a step counted in one bar is the same step in the next.
    fn scale(&self, t: f64) -> Result<Vec<i32>, HarmonyError> {
        let low = self.harmony.key_pc + 24;
        self.harmony.scale_notes(low, low + 83, Some(self.chord(t)))
    }

    /// `by` steps of the scale over `m` at `t` (under it when negative).
    pub(super) fn step(&self, t: f64, m: i32, by: i32) -> Result<i32, HarmonyError> {
        let scale = self.scale(t)?;
        let i = scale.partition_point(|n| *n < m) as i32;
        let at = (i + by).clamp(0, (scale.len() as i32 - 1).max(0)) as usize;
        Ok(scale.get(at).copied().unwrap_or(m))
    }

    /// The notes of the scale at `t` from `low` to `high`, for a glissando up the bars.
    pub(super) fn bars(&self, t: f64, low: i32, high: i32) -> Result<Vec<i32>, HarmonyError> {
        self.harmony.scale_notes(low, high, Some(self.chord(t)))
    }

    /// Line `n` (0 to 3, and round again) of the running strain, its last note on `whack`.
    pub(super) fn line(&self, n: usize, whack: f64) -> Result<Line, HarmonyError> {
        let at = |i: usize| whack - (RUN as f64 - i as f64 / 3.0) * self.beat;
        // (the beat a note belongs to, on whose chord it is set)
        let on = |b: usize| at(3 * b);
        let mut run = Vec::with_capacity(9);
        let last = match n % LINES {
            // down the chord from its fifth (the first) or its seventh (the third), each tone with the note beside it
            line @ (0 | 2) => {
                let first = if line == 0 { 2 } else { 3 };
                let mut m = self.tone(on(0), first, TOP)?;
                for b in 0..RUN {
                    if b > 0 {
                        m = self.down(on(b), m, 4)?;
                    }
                    let beside = if line == 2 && b == 2 {
                        self.step(on(b), m, -1)?
                    } else {
                        m - 1
                    };
                    run.extend([(at(3 * b), m), (at(3 * b + 1), beside), (at(3 * b + 2), m)]);
                }
                self.under(whack, m)?
            }
            // up the scale, two steps too far, and back
            1 => {
                let last = self.near(whack, HIGH_END)?;
                for i in 0..9 {
                    run.push((at(i), self.step(on(i / 3), last, i as i32 - 6)?));
                }
                last
            }
            // home
            _ => {
                let last = self.root(whack, HOME)?;
                let fifth = self.near(on(0), self.step(on(0), last, 4)?)?;
                run.extend([(at(0), fifth), (at(1), fifth - 1), (at(2), fifth)]);
                for (i, by) in [(3, 5), (4, 4), (5, 3), (6, 2), (8, 1)] {
                    run.push((at(i), self.step(on(i / 3), last, by)?));
                }
                last
            }
        };
        Ok(Line { run, last })
    }

    /// The other strain, one da-DUM on `t`: the little hop and the big one. The second time (`again`) it goes up a fifth.
    pub(super) fn da_dum(&self, t: f64, again: bool) -> Result<(i32, i32), HarmonyError> {
        let root = self.root(t, HOME)?;
        Ok(if again {
            (root, self.tone(t, 2, root)?)
        } else {
            (self.tone(t, 2, root - 12)?, root)
        })
    }

    /// Turn `n` of La Cucaracha, its long note on `t`, in sixteenths.
    pub(super) fn cucaracha(&self, n: usize, t: f64) -> Result<Turn, HarmonyError> {
        let s = 0.25 * self.beat;
        let root = self.root(t, HOME)?;
        let three = |m: i32| (1..=3).rev().map(|i| (t - f64::from(i) * s, m)).collect::<Vec<_>>();
        // (a tail of the tune, step by step down to its note)
        let down = |to: i32, by: &[i32]| -> Result<Vec<(f64, i32)>, HarmonyError> {
            let n = by.len();
            by.iter()
                .enumerate()
                .map(|(i, by)| Ok((t - (n - i) as f64 * s, self.step(t, to, *by)?)))
                .collect()
        };
        Ok(match n % TURNS {
            // G G G C, E
            0 | 1 => Turn {
                before: three(self.tone(t, 2, root - 12)?),
                long: root,
                after: vec![(t + 3.0 * s, self.tone(t, 1, root)?)],
            },
            // C C B B A A G
            2 => {
                let fifth = self.tone(t, 2, root - 12)?;
                Turn {
                    before: down(fifth, &[3, 3, 2, 2, 1, 1])?,
                    long: fifth,
                    after: Vec::new(),
                }
            }
            // G G G B, D
            3 | 4 => {
                let low = self.root(t, HOME - 6)?;
                let third = self.tone(t, 1, low)?;
                Turn {
                    before: three(low),
                    long: third,
                    after: vec![(t + 3.0 * s, self.tone(t, 2, third)?)],
                }
            }
            // G A G F E D C
            _ => Turn {
                before: down(root, &[4, 5, 4, 3, 2, 1])?,
                long: root,
                after: Vec::new(),
            },
        })
    }

    /// Where the key's minor chord stands: on its own first note, or on that of its relative minor.
    fn minor(&self) -> i32 {
        let has = |s: i32| self.harmony.scale.contains(&s);
        let home = self.harmony.key_pc - if has(4) && !has(3) { 3 } else { 0 };
        41 + (home - 41).rem_euclid(12)
    }

    /// The four slow chords (A minor, G, F, E), low on the instrument. They belong to the key, not to the bar: the band is
    /// silent while they are played.
    pub(super) fn lament(&self) -> [[i32; 4]; 4] {
        let a = self.minor();
        [
            [a, a + 7, a + 12, a + 15],
            [a - 2, a + 5, a + 10, a + 14],
            [a - 4, a + 3, a + 8, a + 12],
            [a - 5, a + 2, a + 7, a + 11],
        ]
    }

    /// And what they have been waiting for: Grandma's four notes.
    pub(super) fn answer(&self) -> [i32; 4] {
        let a = self.minor();
        [a, a + 12, a + 19, a + 24]
    }

    /// The note of a sweet, or of anything as small: a tone of the key's own chord, over everything else.
    pub(super) fn tiny(&self, j: usize) -> i32 {
        let a = self.minor() + 36;
        a + [0, 3, 7, 12][j % 4]
    }

    /// The song of the piñata, only its rhythm: syllable `i` of "dale dale dale", a falling third over and over, and of the
    /// climb after it, whose last step never comes.
    pub(super) fn dale(&self, i: usize, t: f64) -> Result<i32, HarmonyError> {
        let root = self.root(t, HOME)?;
        let fifth = self.tone(t, 2, root - 12)?;
        match i {
            0..=5 if i.is_multiple_of(2) => Ok(fifth),
            0..=5 => self.under(t, fifth),
            _ => self.step(t, root, (i as i32 - 9).min(-1)),
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_core::grid::Grid;
    use bf_core::harmony::{chords_for, scale};

    use super::*;

    fn harmony(key: &str, mode: &str, loop_: &[&str]) -> (Harmony, Grid) {
        let g = Grid::new(140.0);
        let s: Vec<String> = loop_.iter().map(|c| (*c).to_string()).collect();
        let chords = chords_for(&s[..1], &s, &s[..1], g.n_bars);
        let h = Harmony::new(&g, key, scale(mode).unwrap(), chords, Some(s), 2).unwrap();
        (h, g)
    }

    fn all() -> Vec<(Harmony, Grid)> {
        vec![
            harmony("C", "major", &["C", "G7", "G7", "C"]),
            harmony(
                "D",
                "harmonic minor",
                &["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"],
            ),
            harmony("F#", "minor", &["F#m", "D", "A", "E"]),
            harmony("Bb", "major", &["Bb", "Gm", "Eb", "F7"]),
            harmony("E", "phrygian", &["Em", "F", "Em", "Dm"]),
        ]
    }

    fn notes(l: &Line) -> Vec<i32> {
        l.run.iter().map(|(_, m)| *m).chain([l.last]).collect()
    }

    /// In C, over the chords it was written on, every line is the tune note for note.
    #[test]
    fn in_c_it_is_the_tune_as_it_is_written() {
        let (h, g) = harmony("C", "major", &["C", "G7", "G7", "C"]);
        let tunes = Tunes {
            harmony: &h,
            beat: g.beat,
        };
        // (the first bar is the intro's, and the loop comes after it)
        let whack = |n: usize| (1.0 + n as f64) * g.bar + 3.0 * g.beat;
        let want: [&[i32]; 4] = [
            &[79, 78, 79, 76, 75, 76, 72, 71, 72, 67],
            &[64, 65, 67, 69, 71, 72, 74, 76, 77, 74],
            &[77, 76, 77, 74, 73, 74, 71, 69, 71, 67],
            &[79, 78, 79, 81, 79, 77, 76, 74, 72],
        ];
        for (n, want) in want.into_iter().enumerate() {
            let line = tunes.line(n, whack(n)).unwrap();
            assert_eq!(notes(&line), want, "line {n}");
            for (t, _) in &line.run {
                let i = (t - whack(n)) / g.beat * 3.0 + 9.0;
                assert!((i - i.round()).abs() < 1e-6 && (-1e-6..9.0).contains(&i));
            }
        }
        let c = tunes.cucaracha(0, whack(0)).unwrap();
        assert_eq!(c.before.iter().map(|(_, m)| *m).collect::<Vec<_>>(), [67, 67, 67]);
        assert_eq!((c.long, c.after[0].1), (72, 76));
        assert_eq!(tunes.da_dum(whack(0), false).unwrap(), (67, 72));
        assert_eq!(tunes.da_dum(whack(1), true).unwrap(), (67, 74));
    }

    /// In every key and over every chord the last note of a line is a tone of its chord, the line comes down or up to it, and
    /// nothing is over A5 or too low for a phone.
    #[test]
    fn the_last_note_is_always_a_tone_of_its_chord() {
        for (h, g) in all() {
            let tunes = Tunes {
                harmony: &h,
                beat: g.beat,
            };
            let on_chord = |t: f64, m: i32| h.chord_pcs(h.chord_at(t + 1e-4)).unwrap().contains(&m.rem_euclid(12));
            for half in 4..60 {
                let whack = (2.0 * f64::from(half) + 3.0) * g.beat;
                for n in 0..LINES {
                    let line = tunes.line(n, whack).unwrap();
                    assert!(on_chord(whack, line.last), "line {n}: {}", line.last);
                    let all = notes(&line);
                    assert!(all.iter().all(|m| (55..=83).contains(m)), "line {n}: {all:?}");
                    assert!((58..=78).contains(&line.last), "line {n} ends on {}", line.last);
                    assert!(all.windows(2).all(|w| (w[1] - w[0]).abs() <= 9), "line {n}: {all:?}");
                    // the first of every beat but the climbing line's fits its own bar
                    if n % 2 == 0 {
                        for b in 0..RUN {
                            let (t, m) = line.run[3 * b];
                            assert!(on_chord(t, m), "line {n}, beat {b}: {m}");
                        }
                    }
                }
                for n in 0..TURNS {
                    let c = tunes.cucaracha(n, whack).unwrap();
                    assert!(on_chord(whack, c.long), "turn {n}: {}", c.long);
                    assert!(c.before.len() == 3 || c.before.len() == 6);
                    assert!(
                        c.before.iter().all(|(t, m)| *t < whack && (52..=84).contains(m)),
                        "{c:?}"
                    );
                }
                for i in 0..9 {
                    let m = tunes.dale(i, whack).unwrap();
                    assert!((52..=76).contains(&m), "{m}");
                }
            }
        }
    }

    #[test]
    fn grandmas_chords_come_down_to_the_fifth_and_her_answer_is_the_first() {
        let names = |c: [i32; 4]| c.map(|m| m.rem_euclid(12));
        // in A minor, and in C major, which has the same notes
        for (key, mode, first) in [("A", "harmonic minor", "Am"), ("C", "major", "C")] {
            let (h, g) = harmony(key, mode, &[first]);
            let tunes = Tunes {
                harmony: &h,
                beat: g.beat,
            };
            let l = tunes.lament();
            assert_eq!(l.map(|c| c[0]), [45, 43, 41, 40]);
            assert_eq!(names(l[0]), [9, 4, 9, 0]);
            assert_eq!(names(l[1]), [7, 2, 7, 11]);
            assert_eq!(names(l[2]), [5, 0, 5, 9]);
            assert_eq!(names(l[3]), [4, 11, 4, 8]);
            assert_eq!(tunes.answer(), [45, 57, 64, 69]);
        }
        for (h, g) in all() {
            let tunes = Tunes {
                harmony: &h,
                beat: g.beat,
            };
            assert!(tunes.lament().iter().flatten().all(|m| (36..=72).contains(m)));
            assert!((0..8).all(|j| (77..=100).contains(&tunes.tiny(j))));
        }
    }
}
