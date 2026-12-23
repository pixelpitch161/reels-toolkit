//! All fifty fighters' shows hold up (`bf_shows::check`): every one of their attacks draws something from its wind-up to
//! its hit, something happens on the ball on the very frame of every hit, the same frame is always the same, and nothing
//! panics, whatever a turn ends in, on both sides of the page, at every zoom and over its corners. A fighter without a
//! show passes: its attacks are drawn by their forms, which `bf-picture`'s own tests hold to.
//!
//! How a show looks is tested nowhere: that is for eyes, and the bench.

use bf_shows::SHOWS;
use bf_shows::check::check;

/// Fails with all that is wrong with the shows, drawing every `every`th frame of them; `cost` for how long the frames
/// take too.
fn hold_up(every: usize, cost: bool) {
    let mut bad = Vec::new();
    for (name, _) in SHOWS {
        let found = check(name, every, cost).unwrap_or_else(|e| panic!("{name}: {e}"));
        if found.turns > 0 {
            let (turns, frames) = (found.turns, found.frames);
            println!("{name}: {frames} frames of {turns} turns, cost {:?}", found.cost);
        }
        bad.extend(found.faults.iter().map(|fault| format!("{name}: {fault}")));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_shows_hold_up() {
    hold_up(6, false);
}

/// The same in every frame, and what the frames cost: the bench's `--check` of one fighter after the other.
#[test]
#[ignore = "minutes long, and it needs release: cargo test --release -p bf-shows --test shows -- --ignored --nocapture"]
fn the_shows_hold_up_in_every_frame() {
    hold_up(1, true);
}
