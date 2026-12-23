//! The moves of the woodwinds.

use super::{ACROSS, Act, Aim, Round, always, straight_on};
use crate::list::{Squares, best_of};
use crate::record::{Cause, How, Lay, Sign, What};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight, Heads, Line, ThingKind};

pub(super) fn acts(key: &str) -> Option<[Act; 4]> {
    Some(match key {
        "FLUTE" => [
            Act::Foe(crawls_to, crystal_cobra),
            Act::Foe(crawls_to, flutter_tongue),
            Act::All(any_poisoned, snake_dance),
            Act::All(always, piccolo),
        ],
        "PICCOLO" => [
            Act::Own(bounces, piercing_note),
            Act::Own(needles, trill),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::PIERCES), over_the_band),
            Act::All(always, glass_shatter),
        ],
        "CLARINET" => [
            TWELFTH_JUMP,
            Act::Foe(|f, me| f.near(me, 3), squeak),
            Act::Foe(|f, me| f.near(me, 4), clarion),
            Act::Foe(|f, me| f.near(me, 4), rhapsody),
        ],
        "BASS CLARINET" => [
            Act::Foe(|f, me| f.near(me, 2), endpin_anchor),
            Act::Foe(|f, me| f.near(me, 2), slap_tongue),
            Act::Foe(|f, me| f.near(me, 2), multiphonics),
            Act::All(always, lights_out),
        ],
        "CONTRABASS CLARINET" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(FAR)), foghorn),
            Act::Guard(fog_bank),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(3)), motorboat),
            Act::Way(
                |f, me, dir| !f.in_three_rows(me, dir, FAR, false).is_empty(),
                ships_horn,
            ),
        ],
        "OBOE" => [
            Act::Foe(|f, me| f.near(me, 3), tuning_a),
            Act::Foe(|f, me| f.near(me, 3), double_reed),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::flies(FAR)), endless_note),
            Act::All(always, ill_wind),
        ],
        "ENGLISH HORN" => [
            Act::Foe(|f, me| f.near(me, 4), the_swan),
            Act::Way(straight_on, river_of_tuonela),
            Act::Square(|f, me| f.throws(me, 1, 5, 1), still_water),
            Act::All(always, neither_english_nor_a_horn),
        ],
        "BASSOON" => [
            Act::Foe(|f, me| f.near(me, 1), tiptoe),
            Act::All(|f, me| f.any_near(me, 1), staccato),
            Act::Foe(|f, me| f.near(me, 2), bocal_hook),
            Act::All(|f, me| f.any_near(me, 5), mountain_king),
        ],
        "CONTRABASSOON" => [
            Act::Foe(|f, me| f.near(me, 3), u_bend),
            Act::All(|f, me| f.any_near(me, 2), water_key),
            Act::Guard(hot_pipes),
            Act::Way(
                |f, me, dir| f.any_in_row(me, dir, Line::flies(FAR)),
                five_and_a_half_metres,
            ),
        ],
        "BAGPIPES" => [
            Act::All(|f, me| f.any_near(me, 1), bag_inflate),
            Act::All(|f, me| f.any_near(me, 3), war_cry),
            Act::Foe(|f, me| f.near(me, 1), highland_fling),
            Act::All(always, bag_burst),
        ],
        _ => return None,
    })
}

// ---- Flute

/// The foes a cobra gets to in five squares along the floor, round every corner and past nobody.
fn crawls_to(fight: &Fight, me: usize) -> Heads {
    let stage = &fight.field.stage;
    let mut found = Heads::new();
    let mut seen = Squares::default();
    seen.add(fight.at(me));
    let mut line = vec![(fight.at(me), 0)];
    let mut i = 0;
    while let Some(&(s, steps)) = line.get(i) {
        i += 1;
        if steps >= 5 {
            continue;
        }
        for t in Dir::ALL.into_iter().filter_map(|dir| stage.step(s, dir)) {
            if seen.has(t) || fight.walled(t) || fight.broken(t) {
                continue;
            }
            seen.add(t);
            match fight.who(t) {
                None => line.push((t, steps + 1)),
                Some(v) if fight.against(me, v) => found.push(v),
                Some(_) => {}
            }
        }
    }
    found
}

fn crystal_cobra(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.62);
    fight.poison(me, foe);
}

fn flutter_tongue(fight: &mut Fight, me: usize, foe: usize) {
    crystal_cobra(fight, me, foe);
    // (in the test game the second one flies)
    let there = if fight.field.slips {
        fight.near(me, 5)
    } else {
        crawls_to(fight, me)
    };
    let other = there.only(|v| v != foe).first();
    fight.later(0.5, |fight| crystal_cobra(fight, me, other.unwrap_or(foe)));
}

fn any_poisoned(fight: &Fight, me: usize) -> bool {
    fight.foes(me).into_iter().any(|v| fight.of(v).poison > 0.0)
}

fn snake_dance(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        if fight.of(foe).poison > 0.0 {
            fight.hit(me, foe, 0.4);
            fight.sign(foe, Sign::Freeze, 1, me);
        }
    }
}

fn piccolo(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 0.9);
        let poison = fight.of(foe).poison;
        fight.hurt(foe, 3.0 * poison, Some(me), Cause::Poison);
    }
}

// ---- Piccolo

/// Where a note towards `dir` leaves the stage: the last square of its row.
fn edge(fight: &Fight, me: usize, dir: Dir) -> Option<At> {
    fight.row(fight.at(me), dir, Line::flies(FAR)).last()
}

/// The ways of a needle that hit somebody before or after it bounces off the edge.
fn bounces(fight: &Fight, me: usize) -> Vec<Aim> {
    let line = Line::flies(FAR);
    let mut all = Vec::new();
    for dir in Dir::ALL {
        let Some(edge) = edge(fight, me, dir) else { continue };
        let before = fight.any_in_row(me, dir, line);
        for back in [dir.turned(3), dir.turned(5)] {
            if before || !fight.in_row_from(me, edge, back, line).is_empty() {
                all.push(Aim::Bounce(dir, back));
            }
        }
    }
    all
}

fn piercing_note(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Bounce(dir, back) = aim else { return };
    let line = Line::flies(FAR);
    let there = fight.row(fight.at(me), dir, line);
    let Some(edge) = there.last() else { return };
    let way = there.into_iter().chain(fight.row(edge, back, line));
    fight.show_row(me, dir, way, Some(there.len()));
    let first = fight.in_row(me, dir, line);
    for foe in first {
        fight.pierce(me, foe, 0.85);
    }
    fight.later(0.25, |fight| {
        for foe in fight.in_row_from(me, edge, back, line).only(|v| !first.has(v)) {
            fight.pierce(me, foe, 0.85);
        }
    });
}

/// All the directions in which somebody stands, at once.
fn needles(fight: &Fight, me: usize) -> Vec<Aim> {
    let ways = Dir::ALL.map(|dir| fight.any_in_row(me, dir, Line::flies(FAR)));
    if ways.contains(&true) {
        vec![Aim::Ways(ways)]
    } else {
        Vec::new()
    }
}

fn trill(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Ways(ways) = aim else { return };
    let ways = Dir::ALL.into_iter().filter(|dir| ways[usize::from(dir.0)]);
    let mut rows: Vec<Heads> = ways.map(|dir| fight.in_row(me, dir, Line::flies(FAR))).collect();
    // (the three rows with the most foes)
    rows.sort_by_key(|row| std::cmp::Reverse(row.len()));
    rows.truncate(3);
    if !fight.field.slips {
        // All of them at once; in the only row there is somebody gets a bit of the other two needles too.
        let share = if rows.len() == 1 { 1.4 } else { 1.05 };
        for foe in rows.into_iter().flatten() {
            fight.pierce(me, foe, share);
        }
        return;
    }
    for (i, &row) in (0u8..).zip(&rows) {
        fight.later(0.25 * f64::from(i), |fight| {
            for foe in row {
                fight.pierce(me, foe, 1.05);
            }
        });
    }
    // Alone in the one row there is, somebody gets a bit of the other two needles too.
    if let [row] = rows[..] {
        fight.later(0.5, |fight| {
            for foe in row {
                fight.pierce(me, foe, 0.35);
            }
        });
    }
}

fn over_the_band(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::PIERCES) {
        fight.pierce(me, foe, 1.3);
        if fight.alive(foe) {
            // (the test game takes its strength away, too)
            if fight.field.slips {
                fight.strip(foe);
            }
            fight.unshield(foe);
            fight.sign(foe, Sign::Mute, 1, me);
        }
    }
}

fn glass_shatter(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 3) {
        fight.hit(me, foe, 1.35);
    }
    let round = fight.spots(fight.at(me), 3);
    fight.lay(me, Lay::Glass, round, 2);
}

// ---- Clarinet

const TWELFTH_JUMP: Act = Act::Foe(|f, me| f.near(me, 4), twelfth_jump);

fn twelfth_jump(fight: &mut Fight, me: usize, foe: usize) {
    let there = fight.at(foe);
    fight.hit(me, foe, 0.95);
    if fight.alive(foe) {
        fight.swap(me, foe);
    } else if !fight.field.slips {
        fight.jump(me, Some(there), How::Jump);
    }
}

fn squeak(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.75);
    fight.sign(foe, Sign::Freeze, 1, me);
}

fn clarion(fight: &mut Fight, me: usize, foe: usize) {
    twelfth_jump(fight, me, foe);
    if fight.field.slips {
        fight.again(me, &TWELFTH_JUMP, 1.0);
        return;
    }
    fight.later(1.0, |fight| {
        // Then with another, if one is in reach.
        let near = fight.near(me, 4);
        let others = near.only(|v| v != foe);
        let next = if others.is_empty() { near } else { others };
        if let Some(next) = next.into_iter().min_by_key(|&v| fight.hp(v)) {
            twelfth_jump(fight, me, next);
        }
    });
}

fn rhapsody(fight: &mut Fight, me: usize, foe: usize) {
    let slips = fight.field.slips;
    let mut next = foe;
    for i in 0..5u8 {
        let foe = next;
        // Right through everyone it cuts, all of it before the next one walks. (In the test game it stays where it is
        // until the end.)
        let beats = if slips { 0.5 } else { 0.25 };
        fight.later(beats * f64::from(i), |fight| {
            if !slips {
                let behind = fight.beside_towards(fight.at(foe), fight.toward(me, foe));
                fight.jump(me, behind, How::Jump);
            }
            fight.hit(me, foe, 0.42);
        });
        let round = fight.near_to(me, fight.at(foe), 4);
        let others = round.only(|v| v != foe);
        // (back to the same one only when there is nobody else)
        let from = if others.is_empty() { round } else { others };
        let Some(there) = from.get(usize::from(i) % from.len().max(1)) else {
            break;
        };
        next = there;
    }
    if slips {
        let end = fight.beside(fight.at(next), fight.at(me));
        fight.jump(me, end, How::Jump);
    }
}

// ---- Bass Clarinet

fn endpin_anchor(fight: &mut Fight, me: usize, foe: usize) {
    let steps = fight.now.steps;
    let share = match steps {
        0 => 1.4,
        1 => 1.15,
        2 => 0.95,
        _ => 0.75,
    };
    fight.hit(me, foe, share);
    if steps == 0 {
        fight.sign(me, Sign::Dug, 0, me);
    }
}

fn slap_tongue(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.2);
    if let Some(into) = fight.push_away(me, foe, 5).crash() {
        fight.hit(me, foe, 0.35);
        if let Some(v) = into.filter(|&v| fight.against(me, v)) {
            fight.hit(me, v, 0.7);
        }
    }
}

fn multiphonics(fight: &mut Fight, me: usize, foe: usize) {
    let others = fight.foes(me).only(|v| v != foe);
    let other = others.into_iter().min_by_key(|&v| fight.hp(v));
    fight.hit(me, foe, 1.05);
    let (at, share) = other.map_or((foe, 0.6), |v| (v, 0.95));
    fight.note(|_| What::Ghost { who: me, at });
    fight.hit(me, at, share);
}

fn lights_out(fight: &mut Fight, me: usize) {
    if let Some(foe) = fight.weakest(me) {
        let there = fight.beside(fight.at(foe), fight.at(me));
        fight.jump(me, there, How::Dark);
        fight.hit(me, foe, 2.0);
    }
}

// ---- Contrabass Clarinet

fn foghorn(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::flies(FAR)).reversed() {
        fight.hit(me, foe, 0.8);
        fight.push(foe, dir, 2);
    }
}

fn fog_bank(fight: &mut Fight, me: usize) {
    for mate in fight.mates(me) {
        fight.sign(mate, Sign::Fog, 0, me);
    }
}

fn motorboat(fight: &mut Fight, me: usize, dir: Dir) {
    fight.ram(me, dir, 3, 1.0, 0.5);
}

fn ships_horn(fight: &mut Fight, me: usize, dir: Dir) {
    let far = if fight.field.slips { 6 } else { ACROSS };
    for foe in fight.down_three_rows(me, dir, FAR, false) {
        fight.hit(me, foe, 1.4);
        fight.push_exactly(foe, dir, far, How::Push);
    }
}

// ---- Oboe

fn tuning_a(fight: &mut Fight, me: usize, foe: usize) {
    fight.chain(me, foe, 2, &[0.85, 0.7, 0.55], |fight, v| fight.weaken(v, 0.67, 1, me));
}

fn double_reed(fight: &mut Fight, me: usize, foe: usize) {
    fight.unshield(foe);
    let out_of_tune = fight.of(foe).weak < 1.0;
    fight.pierce(me, foe, if out_of_tune { 1.7 } else { 1.25 });
}

fn endless_note(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::flies(FAR)) {
        fight.hit(me, foe, 0.9);
    }
    let row = fight.row(fight.at(me), dir, Line::flies(FAR));
    fight.plant(me, ThingKind::Beam { row }, 0.4);
}

fn ill_wind(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 1.0);
        fight.weaken(foe, 0.5, 2, me);
    }
}

// ---- English Horn

fn the_swan(fight: &mut Fight, me: usize, foe: usize) {
    let lost = 1.0 - f64::from(fight.hp(foe)) / 1000.0;
    fight.hit(me, foe, 0.6 + 1.05 * lost);
}

fn river_of_tuonela(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.furthest_first(fight.foes(me), dir) {
        fight.hit(me, foe, 0.75);
        fight.push_exactly(foe, dir, 2, How::River);
    }
}

fn still_water(fight: &mut Fight, me: usize, q: At) {
    for foe in fight.near_to(me, q, 1) {
        fight.hit(me, foe, 0.45);
    }
    fight.plant(me, ThingKind::Pool { at: q as u8 }, 1.5);
}

fn neither_english_nor_a_horn(fight: &mut Fight, me: usize) {
    for beat in [-2.0, -1.0] {
        fight.later(beat, |fight| {
            for foe in fight.foes(me) {
                fight.hit(me, foe, 0.35);
            }
        });
    }
    if let Some(foe) = fight.weakest(me) {
        fight.hit(me, foe, 1.3);
    }
}

// ---- Bassoon

fn tiptoe(fight: &mut Fight, me: usize, foe: usize) {
    let steps = f64::from(fight.now.steps);
    fight.hit(me, foe, 0.7 + 0.13 * steps);
}

/// Whether it walks in the first of the beats that lead up to the big one, and only has the others for its move.
fn walks_first(fight: &Fight) -> bool {
    fight.now.steps > 0 && !fight.field.slips
}

fn staccato(fight: &mut Fight, me: usize) {
    let first = if walks_first(fight) { -2.0 } else { -3.0 };
    let mut round = Round::default();
    for i in 0..4u8 {
        fight.later(first + f64::from(i), |fight| {
            // (in the test game it stays where it is)
            let slips = fight.field.slips;
            if i > 0 && !slips {
                hop(fight, me);
            }
            let foes = fight.near(me, 1);
            let foe = match slips {
                true => foes.get(usize::from(i) % foes.len().max(1)),
                false => round.next(foes),
            };
            if let Some(foe) = foe {
                fight.hit(me, foe, 0.4);
            }
        });
    }
}

/// One step to where it can kick the most of them, if there is another such square.
fn hop(fight: &mut Fight, me: usize) {
    let steps = Dir::ALL.into_iter().filter_map(|dir| fight.ahead(me, dir));
    let good = steps.filter(|&q| fight.free(q) && fight.trap(me, q).is_none());
    let next = best_of(good, |q| fight.near_to(me, q, 1).len() as f64);
    fight.jump(me, next.filter(|&q| !fight.near_to(me, q, 1).is_empty()), How::Step);
}

fn bocal_hook(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.8);
    fight.sign(foe, Sign::Freeze, 1, me);
}

fn mountain_king(fight: &mut Fight, me: usize) {
    // Faster and faster up to the big beat.
    let slips = fight.field.slips;
    let kicks = match walks_first(fight) {
        true => [-2.0, -1.25, -0.75, -0.5, -0.25, -0.125, 0.0],
        // (the test game's fall between the notes)
        false if slips => [-3.0, -2.0, -1.25, -0.75, -0.4, -0.15, 0.0],
        false => [-3.0, -2.0, -1.25, -0.75, -0.375, -0.125, 0.0],
    };
    let foes = fight.near(me, 5);
    let (mut round, mut last) = (Round::default(), None);
    for (i, beats) in (0u8..).zip(kicks) {
        let standing = foes.only(|v| fight.alive(v));
        let foe = match slips {
            true => standing.get(usize::from(i) % standing.len().max(1)),
            false => round.next(fight.near(me, 5)),
        };
        let Some(foe) = foe else { break };
        last = Some(foe);
        fight.later(beats, |fight| {
            if !slips && fight.apart(me, foe) > 1 {
                fight.jump(me, fight.beside(fight.at(foe), fight.at(me)), How::Run);
            }
            fight.hit(me, foe, 0.16 + 0.045 * f64::from(i));
        });
    }
    // (in the test game it only runs to the last one)
    if let Some(foe) = last.filter(|_| slips) {
        let there = fight.beside(fight.at(foe), fight.at(me));
        fight.jump(me, there, How::Run);
    }
}

// ---- Contrabassoon

fn u_bend(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.95);
    if !fight.alive(foe) || fight.of(foe).dug {
        return;
    }
    // Out on the other side, next to it if there is room.
    let (from, out) = (fight.at(me), fight.toward(me, foe).turned(4));
    let end = best_of(fight.spots(from, 2), |t| {
        let off = f64::from(fight.field.stage.dir_to(from, t).apart(out));
        -off * 2.0 - 0.3 * f64::from(fight.dist(from, t).abs_diff(1))
    });
    if let Some(end) = end {
        fight.put(foe, end, How::Pipe);
    }
}

fn water_key(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 0.95);
        fight.push_away(me, foe, 2);
        fight.sign(foe, Sign::Slow, 1, me);
    }
}

fn hot_pipes(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Hot, 2, me);
}

fn five_and_a_half_metres(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::flies(FAR)) {
        fight.hit(me, foe, 1.6);
    }
    let pipe = fight.row(fight.at(me), dir, Line::flies(FAR));
    fight.wall(me, pipe);
}

// ---- Bagpipes

fn bag_inflate(fight: &mut Fight, me: usize) {
    // (the test game only counts four of them)
    let hits = fight.of(me).since;
    let blown_up = f64::from(if fight.field.slips { hits.min(4) } else { hits });
    for foe in fight.near(me, 1) {
        fight.hit(me, foe, 0.8 * (1.0 + 0.33 * blown_up));
        fight.push_away(me, foe, 1);
    }
}

fn war_cry(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 3) {
        fight.hit(me, foe, 0.65);
        fight.sign(foe, Sign::Scared, 1, me);
    }
}

fn highland_fling(fight: &mut Fight, me: usize, foe: usize) {
    let near_enough = |v: usize| v != foe && fight.apart(me, v) <= 5 && fight.apart(foe, v) > 1;
    let onto = fight.foes(me).only(near_enough).first();
    let from = fight.at(me);
    let end = match onto {
        Some(v) => fight.beside(fight.at(v), from),
        None => best_of(fight.spots(from, 4), |t| f64::from(fight.dist(from, t))),
    };
    fight.hit(me, foe, 1.2);
    if let Some(end) = end.filter(|_| fight.alive(foe) && !fight.of(foe).dug) {
        fight.put(foe, end, How::Throw);
    }
    if let Some(v) = onto {
        fight.later(1.0, |fight| {
            fight.hit(me, v, 0.8);
        });
    }
}

fn bag_burst(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        let lost = 1.0 - f64::from(fight.hp(me)) / 1000.0;
        fight.hit(me, foe, 0.5 + 0.9 * lost);
    }
}
