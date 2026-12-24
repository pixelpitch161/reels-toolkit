//! What a Bar Fight's tempo does to its match, in the words the desk says it in. A turn is two bars, so the tempo sets
//! how many turns the video has and which of them can land the K.O.: those whose first hit falls in the game's own
//! window (`bf_barfight::time::KO_WINDOW`). The seconds are read from the match's own clock, never typed in here.

use bf_barfight::time::{KO_WINDOW, clock_at, ko_turns};

/// Seconds as the video's clock shows them, whole: 50.2 -> "0:50".
pub fn clock(t: f64) -> String {
    let s = t.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// `words` as a list of choices: "15", "13 or 14", "12, 13 or 14".
fn either(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} or {last}", first.join(", ")),
    }
}

/// The turns of a Bar Fight at `bpm` that can land its K.O.: "turn 15", "turn 13 or 14".
fn turns(bpm: f64) -> String {
    let turns: Vec<String> = ko_turns(&clock_at(bpm)).iter().map(u32::to_string).collect();
    format!("turn {}", either(&turns))
}

/// The K.O. filter's line, which stands where Boxing's two fields do: "At 134 bpm the K.O. lands on turn 15, at 0:52."
pub fn ko_line(bpm: f64) -> String {
    let at = clock_at(bpm);
    let times: Vec<String> = ko_turns(&at).iter().map(|&n| clock(at.t_one(n))).collect();
    format!(
        "At {bpm:.0} bpm the K.O. lands on {}, at {}.",
        turns(bpm),
        either(&times)
    )
}

/// The line under the tempo: "134 bpm: 17 turns, the K.O. on turn 15."
pub fn tempo_line(bpm: f64) -> String {
    format!(
        "{bpm:.0} bpm: {} turns, the K.O. on {}.",
        clock_at(bpm).max_turns(),
        turns(bpm)
    )
}

/// The turn a hit at `t` seconds of the video belongs to, at `bpm`: a turn is two bars, from its aim to the next one's.
pub fn turn_of(bpm: f64, t: f64) -> u32 {
    let at = clock_at(bpm);
    // (a turn's last hit may land on the next one's first beat: a hair's breadth keeps it in its own)
    let begun = ((t - at.t_aim(1)) / (2.0 * at.bar) - 1e-6).floor().max(0.0);
    begun as u32 + 1
}

/// The K.O. window in whole seconds, as a line says it: "0:49 and 0:53".
pub fn window_words() -> String {
    // (the whole seconds inside it: 48.5 to 53.5 holds 0:49 to 0:53)
    let (from, to) = KO_WINDOW;
    format!("{} and {}", clock(from.ceil()), clock(to.floor()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tempo of `bars` bars in the 61 s of the video.
    fn bpm(bars: f64) -> f64 {
        bars * 240.0 / 61.0
    }

    #[test]
    fn a_tempo_reads_as_what_it_does_to_the_match() {
        assert_eq!(ko_line(bpm(34.0)), "At 134 bpm the K.O. lands on turn 15, at 0:52.");
        assert_eq!(tempo_line(bpm(34.0)), "134 bpm: 17 turns, the K.O. on turn 15.");
        // 31 bars: two turns can land it, one of each side
        assert_eq!(
            ko_line(bpm(31.0)),
            "At 122 bpm the K.O. lands on turn 13 or 14, at 0:49 or 0:53."
        );
        assert_eq!(window_words(), "0:49 and 0:53");
        assert_eq!(
            (clock(50.2), clock(61.0), clock(-1.0)),
            ("0:50".into(), "1:01".into(), "0:00".into())
        );
    }

    #[test]
    fn a_ko_time_is_read_as_its_turn() {
        for bars in [24.0, 31.0, 34.0, 42.0] {
            let at = clock_at(bpm(bars));
            for n in 1..=at.max_turns() {
                assert_eq!(turn_of(bpm(bars), at.t_one(n)), n, "{bars} bars");
                // ... also where its last hit made it
                assert_eq!(turn_of(bpm(bars), at.t_one(n) + at.bar), n, "{bars} bars");
            }
        }
    }
}
