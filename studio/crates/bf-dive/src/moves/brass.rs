//! The moves of the brass.

use super::{ACROSS, Act, Aim, always, straight_on};
use crate::list::best_of;
use crate::record::{Guard, How, Lay, Sign};
use crate::stage::{At, Dir, Sq};
use crate::state::{FAR, Fight, Line, ThingKind};

pub(super) fn acts(key: &str) -> Option<[Act; 4]> {
    Some(match key {
        "TRUMPET" => [
            VALVE_COMBO,
            Act::All(always, fanfare),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(4)), double_tongue),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::PIERCES), high_c),
        ],
        "CORNET" => [
            Act::Foe(|f, me| f.near(me, 4), plunger_mute),
            Act::Guard(wa_wa),
            Act::Foe(|f, me| f.near(me, 4), derby_hat),
            Act::All(always, stop_time),
        ],
        "FLUGELHORN" => [
            Act::Way(|f, me, dir| !f.fan(me, dir, 2).is_empty(), wingbeat),
            Act::Foe(|f, me| f.near(me, 5), flanking_call),
            Act::All(always, feather_shower),
            Act::Square(take_wing_to, take_wing),
        ],
        "BASS TRUMPET" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(5)), hammer_throw),
            Act::All(always, valkyrie_ride),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(5)), shield_charge),
            Act::All(always, splitting_the_anvil),
        ],
        "MELLOPHONE" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(FAR)), slapback),
            Act::Foe(|f, me| f.near(me, 3), horns_up),
            Act::All(|f, me| f.any_near(me, 3), press_box),
            Act::All(always, stadium_echo),
        ],
        "HORN" => [
            FLAMETHROWER,
            Act::Guard(stopped_horn),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(3)), horn_rip),
            Act::All(always, flashover),
        ],
        "TROMBONE" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(4)), slide_lance),
            Act::All(|f, me| f.any_near(me, 3), sad_trombone),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(5)), power_slide),
            Act::Foe(|f, me| f.near(me, 5), pedal_tone),
        ],
        "TUBA" => [
            Act::All(|f, me| f.any_near(me, 1), the_bell),
            Act::All(|f, me| f.any_near(me, 3), oompah),
            Act::Guard(brass_wall),
            Act::All(always, subsonic),
        ],
        "EUPHONIUM" => [
            Act::Square(|f, me| f.throws(me, 2, 5, 1), bell_mortar),
            Act::Own(marches, marching_orders),
            Act::Copy,
            Act::All(always, not_a_tuba),
        ],
        "BARITONE HORN" => [
            Act::Way(|f, me, dir| !f.fan(me, dir, 3).is_empty(), triad),
            Act::Way(|f, me, dir| !f.fan(me, dir, 4).is_empty(), inversion),
            Act::Foe(|f, me| f.near(me, 4), suspension),
            Act::Foe(|f, me| f.near(me, 3), not_a_euphonium),
        ],
        "SOUSAPHONE" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(3)), drill_set),
            Act::All(|f, me| f.any_near(me, 2), horn_flash),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(4)), double_time),
            Act::Way(straight_on, company_front),
        ],
        "OPHICLEIDE" => [
            Act::Foe(|f, me| f.near(me, 4), keyed_serpent),
            Act::Guard(shed_skin),
            Act::Foe(|f, me| f.near(me, 4), constrict),
            Act::All(always, the_serpent),
        ],
        _ => return None,
    })
}

// ---- Trumpet

const VALVE_COMBO: Act = Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(4)), valve_combo);

fn valve_combo(fight: &mut Fight, me: usize, dir: Dir) {
    let Some(foe) = fight.in_row(me, dir, Line::flies(4)).first() else {
        return;
    };
    let taps = match fight.of(me).combo {
        Some((on, taps)) if usize::from(on) == foe => (taps + 1).min(6),
        _ => 3,
    };
    fight.of_mut(me).combo = Some((foe as u8, taps));
    fight.show_taps(me, taps);
    for i in 0..taps {
        fight.later(0.25 * f64::from(i), |fight| {
            fight.hit(me, foe, 0.27);
        });
    }
}

fn fanfare(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 0.75);
    }
    for mate in fight.mates(me).only(|v| v != me) {
        fight.strengthen(mate, 1.5, me);
    }
    fight.strengthen_next(me, 1.5);
}

fn double_tongue(fight: &mut Fight, me: usize, dir: Dir) {
    valve_combo(fight, me, dir);
    fight.again(me, &VALVE_COMBO, 1.5);
}

fn high_c(fight: &mut Fight, me: usize, dir: Dir) {
    let far = if fight.field.slips { 9 } else { ACROSS };
    for foe in fight.down_the_row(me, dir, Line::PIERCES).reversed() {
        fight.pierce(me, foe, 1.7);
        fight.push_exactly(foe, dir, far, How::Push);
    }
}

// ---- Cornet

fn plunger_mute(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.5);
    if fight.alive(foe) {
        fight.weaken(foe, 0.5, 1, me);
        fight.plant(me, ThingKind::Pop { on: foe as u8 }, 0.4);
    }
}

fn wa_wa(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Shield(Guard::Bank), 1, me);
}

fn derby_hat(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.7);
    fight.sign(foe, Sign::Hat, 1, me);
}

fn stop_time(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 0.5);
        fight.sign(foe, Sign::Freeze, 1, me);
    }
}

// ---- Flugelhorn

fn wingbeat(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.fan(me, dir, 2).reversed() {
        fight.hit(me, foe, 0.85);
        fight.push_away(me, foe, 2);
    }
}

fn flanking_call(fight: &mut Fight, me: usize, foe: usize) {
    let behind = fight.beside_towards(fight.at(foe), fight.toward(me, foe));
    fight.jump(me, behind, How::Fly);
    fight.hit(me, foe, 1.35);
    fight.push_away(me, foe, 3);
}

fn feather_shower(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 0.9);
    }
    for mate in fight.mates(me) {
        fight.heal(mate, 0.55, me);
    }
}

/// The square next to every foe that it gets to first.
fn take_wing_to(fight: &Fight, me: usize) -> Vec<At> {
    let landing = |foe| fight.beside(fight.at(foe), fight.at(me));
    fight.foes(me).into_iter().filter_map(landing).collect()
}

fn take_wing(fight: &mut Fight, me: usize, q: At) {
    fight.jump(me, Some(q), How::Fly);
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 1.4);
        fight.push_away(me, foe, 2);
    }
}

// ---- Bass Trumpet

fn hammer_throw(fight: &mut Fight, me: usize, dir: Dir) {
    let foes = fight.down_the_row(me, dir, Line::flies(5));
    for foe in foes {
        fight.hit(me, foe, 0.5);
    }
    fight.later(0.5, |fight| {
        for foe in foes {
            fight.hit(me, foe, 0.5);
            fight.pull(foe, fight.at(me), 1, How::Pull);
        }
    });
}

fn valkyrie_ride(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 0.65);
        fight.burn(me, foe);
    }
}

fn shield_charge(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.in_row(me, dir, Line::runs(5)).reversed() {
        fight.hit(me, foe, 1.3);
        fight.push_exactly(foe, dir, 4, How::Push);
    }
    fight.dash(me, dir, 5, false);
    fight.sign(me, Sign::Shield(Guard::Block), 1, me);
}

fn splitting_the_anvil(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me).sorted_by(|v| fight.apart(me, v)).at_most(3);
    let share = if foes.len() > 1 { 1.2 } else { 1.7 };
    for foe in foes {
        let crack = crack(fight, fight.at(me), fight.at(foe));
        fight.lay(me, Lay::Fire, crack, 2);
        fight.hit(me, foe, share);
    }
}

/// The floor that a straight crack from `a` to `b` runs over, without `a`.
fn crack(fight: &Fight, a: At, b: At) -> Vec<At> {
    let steps = fight.dist(a, b).max(1);
    let (from, to) = (fight.field.sq(a), fight.field.sq(b));
    let part = |x: i8, y: i8, i: u8| {
        let way = f64::from(y - x) * f64::from(i) / f64::from(steps);
        (f64::from(x) + way + 0.5).floor() as i8
    };
    let square = |i| Sq::new(part(from.c, to.c, i), part(from.r, to.r, i));
    let floor = (1..=steps).filter_map(|i| fight.field.stage.find(square(i)));
    floor.filter(|&q| q != a).collect()
}

// ---- Mellophone

fn slapback(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::flies(FAR)) {
        fight.hit(me, foe, 0.7);
    }
    let row = Some(fight.row(fight.at(me), dir, Line::flies(FAR)));
    let until = fight.now.sn + 1;
    fight.plant(me, ThingKind::Echo { row, until }, 0.5);
}

fn horns_up(fight: &mut Fight, me: usize, foe: usize) {
    for i in 0..3 {
        fight.later(0.5 * f64::from(i), |fight| {
            fight.hit(me, foe, 0.27);
        });
    }
    // (the last one knocks it out; in the test game the first one does)
    let last = if fight.field.slips { 0.0 } else { 1.0 };
    fight.later(last, |fight| fight.sign(foe, Sign::Freeze, 1, me));
}

fn press_box(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 3) {
        fight.hit(me, foe, 0.9);
        fight.weaken(foe, 0.5, 1, me);
    }
}

fn stadium_echo(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 0.9);
    }
    let until = fight.now.sn + 1;
    fight.plant(me, ThingKind::Echo { row: None, until }, 0.8);
}

// ---- Horn

const FLAMETHROWER: Act = Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(3)), flamethrower);

fn flamethrower(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::flies(3)) {
        fight.hit(me, foe, 0.55);
        fight.burn(me, foe);
    }
}

fn stopped_horn(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Shield(Guard::Fire), 1, me);
}

fn horn_rip(fight: &mut Fight, me: usize, dir: Dir) {
    flamethrower(fight, me, dir);
    fight.again(me, &FLAMETHROWER, 1.0);
}

fn flashover(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        let burning = fight.of(foe).burn > 0;
        fight.hit(me, foe, if burning { 1.7 } else { 0.85 });
        fight.burn(me, foe);
    }
}

// ---- Trombone

fn slide_lance(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::flies(4)) {
        let share = match fight.apart(me, foe) {
            0 | 1 => 0.55,
            2 => 0.8,
            3 => 1.1,
            _ => 1.45,
        };
        fight.hit(me, foe, share);
    }
}

fn sad_trombone(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 3) {
        fight.hit(me, foe, 0.85);
        fight.weaken(foe, 0.5, 1, me);
    }
}

fn power_slide(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.in_row(me, dir, Line::runs(5)) {
        fight.hit(me, foe, 1.35);
    }
    fight.dash(me, dir, 5, true);
}

fn pedal_tone(fight: &mut Fight, me: usize, foe: usize) {
    let low = 1.0 - (f64::from(fight.hp(me)) / 300.0).min(1.0);
    let share = 1.4 + low;
    for v in fight.near_to(me, fight.at(foe), 1) {
        fight.hit(me, v, if v == foe { share } else { share * 0.4 });
    }
}

// ---- Tuba

fn the_bell(fight: &mut Fight, me: usize) {
    let foes = fight.near(me, 1);
    let others = foes.len().saturating_sub(1) as f64;
    for foe in foes {
        fight.hit(me, foe, 1.0 + 0.33 * others);
        fight.push_away(me, foe, 1);
    }
}

fn oompah(fight: &mut Fight, me: usize) {
    let foes = fight.near(me, 3);
    for foe in foes {
        fight.hit(me, foe, 0.6);
        fight.pull(foe, fight.at(me), 2, How::Pull);
    }
    fight.later(1.0, |fight| {
        for foe in foes {
            fight.hit(me, foe, 0.8);
            fight.push_away(me, foe, 2);
        }
    });
}

fn brass_wall(fight: &mut Fight, me: usize) {
    for mate in fight.mates(me) {
        let guard = if mate == me { Guard::Block } else { Guard::Half };
        fight.sign(mate, Sign::Shield(guard), 1, me);
    }
}

fn subsonic(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 1.1);
        fight.sign(foe, Sign::Stuck, 1, me);
    }
}

// ---- Euphonium

fn bell_mortar(fight: &mut Fight, me: usize, q: At) {
    fight.show_landing(me, q, 1);
    for foe in fight.near_to(me, q, 1) {
        fight.hit(me, foe, if fight.at(foe) == q { 0.95 } else { 0.45 });
    }
}

/// The three squares its cannonballs march over, the first of them `first` squares away.
fn march(fight: &Fight, me: usize, dir: Dir, first: u8) -> Vec<At> {
    let row = fight.field.stage.ray(fight.at(me), dir).iter();
    let hit = row.filter(|(_, far)| (first..first + 3).contains(far));
    hit.map(|&(q, _)| q).collect()
}

fn marches(fight: &Fight, me: usize) -> Vec<Aim> {
    let reaches = |q: At| !fight.near_to(me, q, 1).is_empty();
    let all = Dir::ALL
        .into_iter()
        .flat_map(|dir| (2..=4).map(move |first| (dir, first)));
    let some = all.filter(|&(dir, first)| march(fight, me, dir, first).into_iter().any(reaches));
    some.map(|(dir, first)| Aim::Far(dir, first)).collect()
}

fn marching_orders(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Far(dir, first) = aim else { return };
    for (beat, q) in (0u8..).zip(march(fight, me, dir, first)) {
        fight.later(f64::from(beat), |fight| {
            fight.show_landing(me, q, 1);
            for foe in fight.near_to(me, q, 1) {
                fight.hit(me, foe, if fight.at(foe) == q { 0.8 } else { 0.36 });
            }
        });
    }
}

fn not_a_tuba(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        let shells = f64::from(fight.apart(me, foe).min(6));
        fight.hit(me, foe, 0.35 + 0.28 * shells);
    }
}

// ---- Baritone Horn

fn triad(fight: &mut Fight, me: usize, dir: Dir) {
    let notes = fight.of(me).built % 3 + 1;
    fight.of_mut(me).built = notes;
    fight.show_taps(me, notes);
    let front = fight.fan(me, dir, 3);
    let straight_ahead = front.only(|v| fight.toward(me, v) == dir).at_most(1);
    let foes = match notes {
        1 if straight_ahead.is_empty() => front.at_most(1),
        1 => straight_ahead,
        2 => front.at_most(2),
        _ => front,
    };
    let share = [0.6, 0.95, 1.55][usize::from(notes) - 1];
    for foe in foes {
        fight.hit(me, foe, share);
    }
}

fn inversion(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.fan(me, dir, 4) {
        fight.hit(me, foe, 1.1);
        fight.pull(foe, fight.at(me), 2, How::Pull);
    }
}

fn suspension(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.45);
    if fight.alive(foe) {
        fight.hold(me, foe);
        fight.plant(me, ThingKind::Chord { on: foe as u8 }, 1.1);
    }
}

fn not_a_euphonium(fight: &mut Fight, me: usize, foe: usize) {
    // One tap for every hit it has taken, but all of them together no harder than ten (the test game stops there). There
    // are ten places for them on the way to the big beat, so more than ten come in twos.
    let taken = fight.of(me).taken;
    let taps = if fight.field.slips { taken.min(10) } else { taken };
    let part = f64::from(taps.min(10)) / f64::from(taps.max(1));
    for i in 0..taps {
        fight.later(0.125 * (part * f64::from(i) + 1e-9).floor() - 1.25, |fight| {
            fight.hit(me, foe, 0.1 * part);
        });
    }
    fight.hit(me, foe, 1.35);
}

// ---- Sousaphone

fn drill_set(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::runs(3)).at_most(1) {
        let q = fight.at(foe);
        fight.hit(me, foe, 0.95);
        // (in the test game the floor holds when that knocks it out)
        if fight.alive(foe) || !fight.field.slips {
            fight.hole(me, q, dir, 2);
        }
    }
}

fn horn_flash(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 1.15);
        fight.push_away(me, foe, 2);
    }
}

fn double_time(fight: &mut Fight, me: usize, dir: Dir) {
    for q in fight.row(fight.at(me), dir, Line::runs(4)) {
        let there = fight.who(q);
        if there.is_some_and(|v| !fight.against(me, v)) {
            continue;
        }
        if let Some(foe) = there {
            fight.hit(me, foe, 1.35);
        }
        fight.hole(me, q, dir.turned(2), 2);
    }
}

fn company_front(fight: &mut Fight, me: usize, dir: Dir) {
    let far = if fight.field.slips { 5 } else { ACROSS };
    for foe in fight.furthest_first(fight.foes(me), dir) {
        fight.hit(me, foe, 1.2);
        fight.push_exactly(foe, dir, far, How::March);
    }
}

// ---- Ophicleide

fn keyed_serpent(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.8);
    fight.pull(foe, fight.at(me), 3, How::Pull);
    fight.hold(me, foe);
}

fn shed_skin(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Shield(Guard::Skin), 1, me);
    if fight.field.slips {
        return;
    }
    // Two squares away, as far from everybody as its snake still catches one of them.
    let (from, foes) = (fight.at(me), fight.foes(me));
    let safe = |q: At| {
        let near = foes.into_iter().map(|v| fight.dist(q, fight.at(v))).min().unwrap_or(0);
        if near <= 4 { f64::from(near) } else { -f64::from(near) }
    };
    let there = fight.spots(from, 2).filter(|&q| fight.dist(from, q) == 2);
    fight.jump(me, best_of(there, safe), How::Jump);
}

fn constrict(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.35);
    if fight.alive(foe) {
        let on = foe as u8;
        fight.plant(me, ThingKind::Coil { on, squeezed: 0 }, 0.32);
    }
}

fn the_serpent(fight: &mut Fight, me: usize) {
    let foes = fight.near(me, FAR).at_most(3);
    if foes.len() == 1 {
        for foe in foes {
            fight.hit(me, foe, 1.9);
        }
        return;
    }
    for (i, foe) in (0u8..).zip(foes) {
        fight.later(0.5 * f64::from(i), |fight| {
            fight.hit(me, foe, 0.9 + 0.35 * f64::from(i));
        });
    }
}
