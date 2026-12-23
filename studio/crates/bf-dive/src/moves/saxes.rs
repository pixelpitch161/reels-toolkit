//! The moves of the saxes.

use super::{Act, always, straight_on};
use crate::list::best_of;
use crate::record::{Guard, How, Lay, Sign, What};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight, Line, ThingKind};

pub(super) fn acts(key: &str) -> Option<[Act; 4]> {
    Some(match key {
        "SOPRANO SAX" => [
            Act::All(|f, me| f.any_near(me, 5), hornet_swarm),
            Act::Square(best_place_for_a_hive, kick_the_hive),
            Act::Guard(buzz_off),
            Act::Foe(|f, me| f.foes(me), queen),
        ],
        "ALTO SAX" => [
            Act::Foe(|f, me| f.near(me, 5), spotlight_solo),
            Act::All(always, constellation),
            Act::Foe(|f, me| f.foes(me), satellite),
            Act::All(always, last_dance),
        ],
        "TENOR SAX" => [
            Act::Foe(|f, me| f.near(me, 4), crowd_pleaser),
            Act::Way(
                |f, me, dir| !f.in_three_rows(me, dir, 5, false).is_empty(),
                walk_the_bar,
            ),
            Act::Foe(|f, me| f.near(me, 5), subtone),
            Act::Foe(|f, me| f.near(me, 6), stage_dive),
        ],
        "BARI SAX" => [
            Act::Foe(|f, me| f.near(me, 1), wrecking_ball),
            Act::All(|f, me| f.any_near(me, 2), growl),
            Act::Guard(skank),
            Act::Foe(|f, me| f.near(me, 5), cable_snap),
        ],
        "BASS SAX" => [
            Act::Foe(|f, me| f.near(me, 3), pad_bumpers),
            Act::Guard(flippers),
            Act::All(always, multiball),
            Act::Way(straight_on, tilt),
        ],
        "SOPRILLO SAX" => [
            Act::All(|f, me| f.any_near(me, 1), run_rings),
            Act::Foe(|f, me| f.near(me, 3), your_own_size),
            Act::All(always, small_world),
            Act::Foe(|f, me| f.foes(me), thirty_three_centimetres),
        ],
        "SUB-CONTRABASS SAX" => [
            Act::All(|f, me| f.any_near(me, f.reach(me)), twenty_six_hertz),
            Act::Way(either_way, thirteen_metres),
            Act::All(always, world_record),
            Act::Way(
                |f, me, dir| dir.0 < 4 && !f.in_three_rows(me, dir, FAR, true).is_empty(),
                hundred_sixty_four_years,
            ),
        ],
        _ => return None,
    })
}

// ---- Soprano Sax

fn hornet_swarm(fight: &mut Fight, me: usize) {
    let hornets = (2 + fight.of(me).built).min(6);
    fight.of_mut(me).built += 1;
    fight.show_taps(me, hornets);
    let nearest = fight.near(me, 5).at_most(3);
    fight.share_out(nearest, hornets, 0.125, |fight, foe, _| {
        fight.hit(me, foe, 0.3);
    });
}

/// The square within its reach with the most foes in and around it.
fn best_place_for_a_hive(fight: &Fight, me: usize) -> Vec<At> {
    let foes = fight.foes(me);
    let worth = |q: At| {
        let one = |v| match fight.dist(q, fight.at(v)) {
            0 | 1 => 1.2,
            2 => 1.0,
            _ => 0.0,
        };
        foes.into_iter().fold(0.0, |sum, v| sum + one(v))
    };
    best_of(fight.spots(fight.at(me), 4), worth).into_iter().collect()
}

fn kick_the_hive(fight: &mut Fight, me: usize, q: At) {
    for foe in fight.near_to(me, q, 2) {
        fight.hit(me, foe, 0.75);
    }
    let (at, until) = (q as u8, fight.rounds(2));
    fight.plant(me, ThingKind::Hive { at, until }, 0.3);
}

fn buzz_off(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Shield(Guard::Sting), 1, me);
}

fn queen(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.9);
    fight.queen(me, foe);
}

// ---- Alto Sax

fn spotlight_solo(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.8);
    fight.sign(foe, Sign::Mark, 0, me);
}

fn constellation(fight: &mut Fight, me: usize) {
    let stars = fight.foes(me);
    for foe in stars {
        let share = if stars.len() == 1 {
            if fight.apart(foe, me) <= 2 { 1.5 } else { 1.15 }
        } else {
            let close = stars.only(|v| v != foe && fight.apart(foe, v) <= 3).len();
            0.85 + 0.15 * close as f64
        };
        fight.hit(me, foe, share);
    }
}

fn satellite(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.5);
    fight.satellite(me, foe);
}

fn last_dance(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 1.05);
        fight.sign(foe, Sign::Mark, 0, me);
    }
}

// ---- Tenor Sax

fn crowd_pleaser(fight: &mut Fight, me: usize, foe: usize) {
    let bounced = fight.chain(me, foe, 3, &[0.9, 0.6, 0.45], |_, _| {});
    // Each one is bumped the way the ball came.
    let mut from = fight.at(me);
    for v in bounced {
        let q = fight.at(v);
        fight.push(v, fight.field.stage.dir_to(from, q), 1);
        from = q;
    }
}

fn walk_the_bar(fight: &mut Fight, me: usize, dir: Dir) {
    for i in 0..5 {
        fight.later(0.5 * f64::from(i) - 2.0, |fight| {
            for foe in fight.near(me, 1) {
                fight.hit(me, foe, 0.33);
            }
            let Some(next) = fight.ahead(me, dir).filter(|&q| !fight.shut(q)) else {
                return;
            };
            if let Some(v) = fight.who(next) {
                let aside = |fight: &mut Fight, k| fight.shove(v, dir.turned(k));
                if !fight.against(me, v) || !aside(fight, 2) && !aside(fight, 6) {
                    return;
                }
            }
            fight.put(me, next, How::Strut);
        });
    }
}

fn subtone(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.4);
    fight.strengthen_next_hit(me, 2.2);
}

fn stage_dive(fight: &mut Fight, me: usize, foe: usize) {
    let q = fight.at(foe);
    let beside = fight.beside(q, fight.at(me));
    for v in fight.near_to(me, q, 1) {
        fight.hit(me, v, if v == foe { 1.8 } else { 0.7 });
    }
    let landing = if fight.alive(foe) { beside } else { Some(q) };
    fight.jump(me, landing, How::Dive);
}

// ---- Bari Sax

fn wrecking_ball(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.05);
    if let Some(into) = fight.push_away(me, foe, 3).crash() {
        let half = if fight.field.slips { 0.45 } else { 1.05 / 2.0 };
        fight.hit(me, foe, half);
        fight.note(|_| What::Crash { who: foe });
        if let Some(v) = into.filter(|&v| fight.against(me, v)) {
            fight.hit(me, v, half);
        }
    }
}

fn growl(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 1.05);
        fight.sign(foe, Sign::Stuck, 1, me);
    }
}

fn skank(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Skank, 0, me);
}

fn cable_snap(fight: &mut Fight, me: usize, foe: usize) {
    let q = fight.at(foe);
    for v in fight.near_to(me, q, 1) {
        fight.hit(me, v, if v == foe { 1.8 } else { 0.55 });
    }
    // (for good; in the test game for nine rounds)
    let away = fight.field.stage.dir_to(fight.at(me), q);
    fight.hole(me, q, away, if fight.field.slips { 9 } else { 99 });
}

// ---- Bass Sax

fn pad_bumpers(fight: &mut Fight, me: usize, foe: usize) {
    let (q, dir) = (fight.at(foe), fight.toward(me, foe));
    let bumper = fight.beside_towards(q, dir.turned(4));
    fight.hit(me, foe, 0.9);
    fight.push(foe, dir, 2);
    let Some(bumper) = bumper.filter(|&b| fight.who(b).is_none()) else {
        return;
    };
    // Four of its bumpers at most: the first one goes for a fifth.
    let its = |q: At| {
        let there = fight
            .lies(q)
            .filter(|l| l.what == Lay::Bumper && usize::from(l.by) == me);
        there.map(|l| (if fight.field.slips { 0 } else { l.until }, q))
    };
    let mine: Vec<(u16, At)> = (0..fight.field.stage.n()).filter_map(its).collect();
    if let (Some(&(_, first)), true) = (mine.iter().min(), mine.len() >= 4) {
        fight.clear(first);
    }
    fight.lay(me, Lay::Bumper, [bumper], 2);
}

fn flippers(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Shield(Guard::Back), 1, me);
}

fn multiball(fight: &mut Fight, me: usize) {
    fight.share_out(fight.foes(me), 5, 0.25, |fight, foe, _| {
        fight.hit(me, foe, 0.38);
    });
}

fn tilt(fight: &mut Fight, me: usize, dir: Dir) {
    fight.note(|_| What::Tilt { who: me, dir });
    let everyone = fight.living().only(|v| v != me);
    for v in fight.furthest_first(everyone, dir) {
        let slid = fight.push_exactly(v, dir, 12, How::Slide).squares;
        if fight.against(me, v) {
            fight.hit(me, v, 0.8 + 0.16 * f64::from(slid));
        }
    }
}

// ---- Soprillo Sax

/// (It may run on afterwards: [`super::runs_on`].)
fn run_rings(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 1) {
        fight.hit(me, foe, 0.95);
    }
}

fn your_own_size(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.75);
    fight.sign(foe, Sign::Small, 2, me);
}

fn small_world(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 0.95);
    }
    let from = fight.at(me);
    let ring = fight.spots(from, 2).filter(|&q| fight.dist(from, q) == 2);
    let ring: Vec<At> = ring.collect();
    fight.lay(me, Lay::Wire, ring, 2);
}

fn thirty_three_centimetres(fight: &mut Fight, me: usize, foe: usize) {
    for i in 0..10 {
        fight.later(0.125 * f64::from(i), |fight| {
            fight.pierce(me, foe, 0.19);
        });
    }
}

// ---- Sub-contrabass Sax

fn twenty_six_hertz(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, fight.reach(me)) {
        fight.hit(me, foe, 0.8);
        fight.sign(foe, Sign::Slow, 1, me);
    }
}

/// In front of it or behind it.
fn either_way(fight: &Fight, me: usize, dir: Dir) -> bool {
    let line = Line::flies(FAR);
    dir.0 < 4 && (fight.any_in_row(me, dir, line) || fight.any_in_row(me, dir.turned(4), line))
}

fn thirteen_metres(fight: &mut Fight, me: usize, dir: Dir) {
    let (from, back, line) = (fight.at(me), dir.turned(4), Line::flies(FAR));
    let tube = fight
        .row(from, dir, line)
        .into_iter()
        .chain(fight.row(from, back, line));
    fight.show_row(me, dir, tube, None);
    let foes = fight
        .in_row(me, dir, line)
        .into_iter()
        .chain(fight.in_row(me, back, line));
    for foe in foes {
        fight.hit(me, foe, 1.45);
    }
}

fn world_record(fight: &mut Fight, me: usize) {
    if fight.field.slips {
        // (in the test game its hum doesn't grow, and this first one isn't its hum)
        for foe in fight.near(me, 3) {
            fight.hit(me, foe, 1.0);
        }
        fight.sign(me, Sign::Record, 3, me);
        return;
    }
    fight.sign(me, Sign::Record, 3, me);
    twenty_six_hertz(fight, me);
}

fn hundred_sixty_four_years(fight: &mut Fight, me: usize, dir: Dir) {
    let squares = fight.three_rows(me, dir, FAR, true);
    fight.plant(me, ThingKind::Years { squares }, 2.7);
}
