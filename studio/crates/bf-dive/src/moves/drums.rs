//! The moves of the drums, and of the instruments that are played with sticks and mallets.

use super::{Act, Round, always};
use crate::list::best_of;
use crate::record::{Guard, How, Lay, Sign};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight, Line, ThingKind};

pub(super) fn acts(key: &str) -> Option<[Act; 4]> {
    Some(match key {
        "DRUMS" => [
            Act::Square(|f, me| f.throws(me, 1, 4, 2), drumhead_rings),
            Act::All(|f, me| f.any_near(me, 5), drum_roll),
            Act::Guard(crash_cymbal),
            Act::All(always, double_kick),
        ],
        "SNARE DRUM" => [
            Act::Foe(|f, me| f.near(me, 3), paradiddle),
            Act::Guard(flam),
            Act::Foe(|f, me| f.near(me, 3), rimshot),
            Act::All(|f, me| f.any_near(me, 2), buzz_roll),
        ],
        "BASS DRUM" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(4)), steamroller),
            Act::All(always, heartbeat),
            Act::Way(
                |f, me, dir| !f.in_three_rows(me, dir, FAR, true).is_empty(),
                rolls_there_and_back,
            ),
            Act::All(always, overture_1812),
        ],
        "TIMPANI" => [
            Act::All(|f, me| f.any_near(me, 4), two_kettles),
            Act::All(always, pedal_slide),
            Act::All(|f, me| f.any_near(me, 5), cross_sticking),
            Act::All(always, full_set),
        ],
        "MARIMBA" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(4)), mallet_run),
            Act::All(|f, me| f.foes(me).into_iter().any(|v| by_a_bar(f, me, v)), tremolo),
            Act::Foe(|f, me| f.near(me, 4), dead_stroke),
            Act::All(always, five_octaves),
        ],
        _ => return None,
    })
}

// ---- Drums

fn drumhead_rings(fight: &mut Fight, me: usize, q: At) {
    fight.show_landing(me, q, 2);
    let foes = fight.near_to(me, q, 2);
    let rings: Vec<(usize, u8)> = foes.into_iter().map(|v| (v, fight.dist(q, fight.at(v)))).collect();
    for (foe, ring) in rings {
        fight.later(0.5 * f64::from(ring), |fight| {
            fight.hit(me, foe, [0.95, 0.55, 0.32][usize::from(ring)]);
        });
    }
}

fn drum_roll(fight: &mut Fight, me: usize) {
    let mut round = Round::default();
    for i in 0..3u8 {
        fight.later(f64::from(i) - 2.0, |fight| {
            let foes = fight.near(me, 5);
            // (the test game loses count when somebody goes out)
            let foe = match fight.field.slips {
                true => foes.get(usize::from(i) % foes.len().max(1)),
                false => round.next(foes),
            };
            if let Some(foe) = foe {
                drop_on(fight, me, foe, 0.5, 0.25);
            }
        });
    }
}

/// Something lands on `foe` and hits it with `share`, and everyone next to it with `beside`.
fn drop_on(fight: &mut Fight, me: usize, foe: usize, share: f64, beside: f64) {
    let q = fight.at(foe);
    fight.show_landing(me, q, 1);
    for v in fight.near_to(me, q, 1) {
        fight.hit(me, v, if v == foe { share } else { beside });
    }
}

fn crash_cymbal(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Shield(Guard::Crash), 1, me);
}

fn double_kick(fight: &mut Fight, me: usize) {
    for beat in [0.0, 1.0] {
        fight.later(beat, |fight| {
            for foe in fight.foes(me) {
                fight.hit(me, foe, 0.68);
                if fight.alive(foe)
                    && let Some(dir) = any_way(fight, foe)
                {
                    fight.push_exactly(foe, dir, 1, How::Bounce);
                }
            }
        });
    }
}

/// A way on which `v` gets off its square: luck, but a brain counts on the first. (In the test game any way at all.)
fn any_way(fight: &mut Fight, v: usize) -> Option<Dir> {
    let slips = fight.field.slips;
    let open = |&dir: &Dir| slips || fight.ahead(v, dir).is_some_and(|q| fight.free(q));
    let ways: Vec<Dir> = Dir::ALL.into_iter().filter(open).collect();
    let r = fight.luck().unwrap_or(0.0);
    ways.get((r * ways.len() as f64) as usize).copied()
}

// ---- Snare Drum

fn paradiddle(fight: &mut Fight, me: usize, foe: usize) {
    for i in 0..4 {
        fight.later(0.25 * f64::from(i), |fight| {
            fight.hit(me, foe, 0.21);
        });
    }
    let next = fight.next_mate(me);
    if next == me {
        fight.strengthen_next(me, 1.33);
    } else {
        fight.strengthen(next, fight.of(next).strong.max(1.33), me);
    }
}

fn flam(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Flam, 0, me);
}

fn rimshot(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.85);
    fight.sign(foe, Sign::Freeze, 1, me);
}

fn buzz_roll(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 1.2);
    }
    fight.plant(me, ThingKind::Buzz, 0.45);
}

// ---- Bass Drum

fn steamroller(fight: &mut Fight, me: usize, dir: Dir) {
    let Some(foe) = fight.in_row(me, dir, Line::runs(4)).first() else {
        return;
    };
    fight.hit(me, foe, 1.0);
    fight.sign(foe, Sign::Stuck, 1, me);
    let past = fight.apart(me, foe) + 1;
    fight.dash(me, dir, past.min(4), true);
}

fn heartbeat(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 1) {
        fight.hit(me, foe, 0.65);
    }
    fight.later(0.5, |fight| {
        for foe in fight.near(me, 2) {
            fight.hit(me, foe, 0.6);
        }
    });
    fight.heal(me, 0.75, me);
}

/// (Its DRUM ROLL.)
fn rolls_there_and_back(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_three_rows(me, dir, FAR, true) {
        fight.hit(me, foe, 1.25);
    }
}

fn overture_1812(fight: &mut Fight, me: usize) {
    for i in 0..5u8 {
        fight.later(f64::from(i) - 3.0, |fight| {
            let foes = fight.foes(me);
            if let Some(foe) = foes.get(usize::from(i) % foes.len().max(1)) {
                drop_on(fight, me, foe, 0.5, 0.2);
            }
        });
    }
}

// ---- Timpani

/// The two squares within three of its own from where a kettle reaches the most foes.
fn kettle_spots(fight: &Fight, me: usize) -> [Option<At>; 2] {
    let (from, foes) = (fight.at(me), fight.foes(me));
    let worth = |q: At| {
        let reached = foes.only(|v| fight.dist(q, fight.at(v)) <= 1).len();
        reached as f64 - 0.01 * f64::from(fight.dist(q, from))
    };
    let first = best_of(fight.spots(from, 3), worth);
    let rest = fight.spots(from, 3).filter(|&q| Some(q) != first);
    [first, best_of(rest, worth)]
}

/// The free square next to `foe` that is nearest to `me`.
fn beside_foe(fight: &Fight, me: usize, foe: usize) -> Option<At> {
    let from = fight.at(me);
    best_of(fight.spots(fight.at(foe), 1), |q| -f64::from(fight.dist(q, from)))
}

fn two_kettles(fight: &mut Fight, me: usize) {
    let kettles = kettle_spots(fight, me).into_iter().flatten();
    for (i, q) in (0u8..).zip(kettles) {
        fight.later(0.5 * f64::from(i), |fight| {
            fight.show_landing(me, q, 1);
            for foe in fight.near_to(me, q, 1) {
                fight.hit(me, foe, 0.5);
            }
            let (at, slid) = (q as u8, false);
            fight.plant(me, ThingKind::Kettle { at, slid }, 0.38);
        });
    }
}

fn pedal_slide(fight: &mut Fight, me: usize) {
    fight.clear_things(|t| matches!(t.kind, ThingKind::Kettle { .. }) && usize::from(t.by) == me);
    let foes = fight.near(me, FAR).at_most(2);
    let share = if foes.len() == 1 { 1.15 } else { 0.85 };
    for foe in foes {
        let end = beside_foe(fight, me, foe);
        for v in fight.near_to(me, fight.at(foe), 1) {
            fight.hit(me, v, if v == foe { share } else { 0.3 });
        }
        if let Some(q) = end {
            let (at, slid) = (q as u8, true);
            fight.plant(me, ThingKind::Kettle { at, slid }, 0.45);
        }
    }
}

fn cross_sticking(fight: &mut Fight, me: usize) {
    for q in kettle_spots(fight, me).into_iter().flatten() {
        fight.show_landing(me, q, 2);
        for foe in fight.near_to(me, q, 2) {
            fight.hit(me, foe, 0.62);
        }
    }
}

fn full_set(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        let end = beside_foe(fight, me, foe);
        fight.hit(me, foe, 1.1);
        if let Some(q) = end {
            let (at, slid) = (q as u8, false);
            fight.plant(me, ThingKind::Kettle { at, slid }, 0.6);
        }
    }
}

// ---- Marimba

fn mallet_run(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::flies(4)) {
        let share = match fight.apart(me, foe) {
            0 | 1 => 0.7,
            2 => 0.85,
            3 => 1.0,
            _ => 1.15,
        };
        fight.hit(me, foe, share);
    }
    let bars = fight.row(fight.at(me), dir, Line::flies(4));
    fight.lay(me, Lay::Bar, bars, 2);
}

/// Whether `v` stands on one of its bars or next to one.
fn by_a_bar(fight: &Fight, me: usize, v: usize) -> bool {
    let q = fight.at(v);
    let mut around = (0..fight.field.stage.n()).filter(|&t| fight.dist(q, t) <= 1);
    around.any(|t| {
        let there = fight.lies(t);
        there.is_some_and(|l| l.what == Lay::Bar && usize::from(l.by) == me)
    })
}

fn tremolo(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me).only(|v| by_a_bar(fight, me, v));
    for beat in [0.0, 0.5] {
        fight.later(beat, |fight| {
            for foe in foes {
                fight.hit(me, foe, 0.65);
            }
        });
    }
}

fn dead_stroke(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.75);
    fight.sign(foe, Sign::Freeze, 1, me);
}

fn five_octaves(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 1.15);
    }
    fight.lay(me, Lay::Bar, 0..fight.field.stage.n(), 1);
}
