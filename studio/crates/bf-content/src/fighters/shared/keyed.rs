//! A fighter's own sounds in the fight's key.
//!
//! A fighter's title chord, count-in, stinger and the tunes of its special moves were written for its first
//! episode, in that episode's key. Under the Composed arrangement a fight is in whatever key its theme and its
//! fight file give it, and a sound left in the old key is in the wrong key (heard on the BAGPIPES' drones). These
//! move such a note to the fight's key. The Classic arrangement keeps every note where its episode had it.

use bf_sound::music::MusicCtx;

/// C harmonic minor's steps: the scale most episodes' own sounds were written in.
pub const HARMONIC_MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 11];
/// The major scale, for a sound written in a major key.
pub const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// The note `m`, written in the key of pitch class `home_pc` with the scale steps `home`, as a fight in the key of
/// `key_pc` with the steps `scale` has it: the same step of the fight's scale where both scales have as many steps,
/// else the fight's nearest note to the note moved (the one under it first). A note off its own scale is only
/// moved. The move is the shortest way to the key, or always upward with `up` (for a voice whose episode used its
/// lowest notes).
pub fn moved(key_pc: i32, scale: &[i32], home_pc: i32, home: &[i32], up: bool, m: i32) -> i32 {
    let by = (key_pc - home_pc).rem_euclid(12);
    let by = if up || by < 6 { by } else { by - 12 };
    let step = home.iter().position(|s| (home_pc + s - m).rem_euclid(12) == 0);
    match step {
        Some(i) if home.len() == scale.len() => m + by + scale[i] - home[i],
        Some(_) => {
            let m = m + by;
            let on = |m: i32| scale.iter().any(|s| (key_pc + s - m).rem_euclid(12) == 0);
            if on(m) {
                m
            } else if on(m - 1) {
                m - 1
            } else {
                m + 1
            }
        }
        // a note off its own scale is a passing colour: it keeps its place between the steps
        None => m + by,
    }
}

/// [`moved`] for the fight of `ctx`: the note as it is under the Classic arrangement, in the fight's key under
/// Composed.
pub fn keyed(ctx: &MusicCtx, home_pc: i32, home: &[i32], up: bool, m: i32) -> i32 {
    if ctx.composed_on() {
        let h = &ctx.harmony;
        moved(h.key_pc, &h.scale, home_pc, home, up, m)
    } else {
        m
    }
}

/// How far [`keyed`] moves the notes of the key of `home_pc` for the fight of `ctx`, in semitones: for a figure
/// that must keep its own steps (a slide down by semitones) and still end on the fight's key note.
pub fn shift(ctx: &MusicCtx, home_pc: i32, up: bool) -> i32 {
    if !ctx.composed_on() {
        return 0;
    }
    let by = (ctx.harmony.key_pc - home_pc).rem_euclid(12);
    if up || by < 6 { by } else { by - 12 }
}

/// The note `m` where the fight's scale has it under the Composed arrangement, else the scale's note next to it
/// (the one under it first): for a fighter's one famous note (the oboe's tuning A, the trumpet's high C), which
/// stays where it is in every key that has it.
pub fn on_scale(ctx: &MusicCtx, m: i32) -> i32 {
    if !ctx.composed_on() {
        return m;
    }
    let h = &ctx.harmony;
    let on = |m: i32| h.scale.iter().any(|s| (h.key_pc + s - m).rem_euclid(12) == 0);
    if on(m) {
        m
    } else if on(m - 1) {
        m - 1
    } else {
        m + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_keeps_its_step_of_the_scale_in_the_new_key() {
        let major = [0, 2, 4, 5, 7, 9, 11];
        let natural = [0, 2, 3, 5, 7, 8, 10];
        // the home key itself: nothing moves
        for m in 36..84 {
            assert_eq!(moved(0, &HARMONIC_MINOR, 0, &HARMONIC_MINOR, false, m), m);
        }
        // C minor's chord (C3 G3 Eb4) in D minor and in D major
        let chord = |key, scale: &[i32], up| [48, 55, 63].map(|m| moved(key, scale, 0, &HARMONIC_MINOR, up, m));
        assert_eq!(chord(2, &natural, false), [50, 57, 65]);
        assert_eq!(chord(2, &major, false), [50, 57, 66]);
        // the leading note follows the scale: B natural is C in D natural minor, C sharp in D major
        assert_eq!(moved(2, &natural, 0, &HARMONIC_MINOR, false, 59), 60);
        assert_eq!(moved(2, &major, 0, &HARMONIC_MINOR, false, 59), 61);
        // the shortest way goes down to A, and `up` keeps the voice over its lowest note
        assert_eq!(chord(9, &natural, false), [45, 52, 60]);
        assert_eq!(chord(9, &natural, true), [57, 64, 72]);
        // a five-note scale has no seventh step: the nearest of its notes, the one under first
        let penta = [0, 3, 5, 7, 10];
        assert_eq!(moved(0, &penta, 0, &HARMONIC_MINOR, false, 59), 58);
        assert_eq!(moved(0, &penta, 0, &HARMONIC_MINOR, false, 56), 55);
        // a note off its own scale (C sharp in C minor) is only moved
        assert_eq!(moved(2, &natural, 0, &HARMONIC_MINOR, false, 49), 51);
    }
}
