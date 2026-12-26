//! All sixty fighters' shows hold up (`bf_shows::check`): every one of their attacks draws something from its wind-up to
//! its hit, something happens on the ball on the very frame of every hit, the same frame is always the same, and nothing
//! panics, whatever a turn ends in, on both sides of the page, at every zoom and over its corners. A fighter without a
//! show passes: its attacks are drawn by their forms, which `bf-picture`'s own tests hold to.
//!
//! How a show looks is tested nowhere: that is for eyes, and the bench.

use bf_picture::page::strike::{Act, Fx, Hit, MID, Show, Strike, WHITE, Worn, up};
use bf_shows::SHOWS;
use bf_shows::check::{check, check_show};

/// Fails with all that is wrong with the shows, drawing every `every`th frame of them; `cost` for how long the frames
/// take too.
fn hold_up(every: usize, cost: bool) {
    let mut bad = Vec::new();
    for (name, _) in SHOWS {
        let found = check(name, None, every, cost).unwrap_or_else(|e| panic!("{name}: {e}"));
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

/// The least of a show: a star on the shooter, on what flies, on what is given, on every hit; paint where it hit; a star
/// on what a ball wears.
static PLAIN: Show = Show {
    ordinary: Act::new(stars),
    lv2: Act::new(stars).marks(paint).hit(Hit::SOFT),
    lv3: Act::new(stars).marks(paint),
    low: Act::new(stars).marks(paint).hit(Hit::JOLT),
    wears: Some(worn),
};

fn stars(fx: &mut Fx, s: &Strike) {
    fx.star(up(s.me, MID), 1.0, WHITE, 0.05, s.seed);
    for at in s.shots.iter().map(|shot| shot.head).chain(s.given.iter().map(|g| g.at)) {
        fx.star(up(at, MID), 0.5, s.col, 0.05, s.seed);
    }
    for b in s.blows.iter().filter(|b| b.landed()) {
        fx.star(up(b.at, MID), 2.0, WHITE, 0.05 + b.age, s.seed);
    }
}

fn paint(fx: &mut Fx, s: &Strike) {
    for b in s.blows.iter().filter(|b| b.landed()) {
        fx.paper().disc(b.at, 1.5, s.dark, 0.6);
    }
}

fn worn(fx: &mut Fx, w: &Worn) {
    fx.star(up(w.at, MID), 1.5, w.col, 0.05, w.seed);
}

/// The engine tells a show of every attack there is and draws it, also of those nobody has drawn yet: [`PLAIN`] holds up
/// as the show of each of the sixty.
#[test]
#[ignore = "minutes long, and it needs release: cargo test --release -p bf-shows --test shows -- --ignored --nocapture"]
fn every_attack_there_is_can_be_drawn() {
    let mut bad = Vec::new();
    for (name, _) in SHOWS {
        let found = check_show(name, &PLAIN, None, 10, false).unwrap_or_else(|e| panic!("{name}: {e}"));
        println!("{name}: {} frames of {} turns", found.frames, found.turns);
        bad.extend(found.faults.iter().map(|fault| format!("{name}: {fault}")));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
