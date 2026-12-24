//! The moves of the keys, the Synth and the Turntables.

use std::rc::Rc;

use super::{Act, Aim, always};
use crate::list::best_of;
use crate::record::{How, Sign};
use crate::stage::{At, Dir, Sq};
use crate::state::{FAR, Fight, Heads, Line, ThingKind};

pub(super) fn acts(key: &str) -> Option<[Act; 4]> {
    Some(match key {
        "PIANO" => [
            Act::Own(rolls, piano_roll),
            Act::Guard(sustain),
            Act::Way(|f, me, dir| !f.in_three_rows(me, dir, 4, false).is_empty(), glissando),
            Act::All(always, eighty_eight_keys),
        ],
        "ORGAN" => [
            Act::All(|f, me| f.any_near(me, 4), the_pipes),
            Act::Guard(cathedral),
            Act::Way(|f, me, dir| !in_three_ways(f, me, dir).is_empty(), pull_all_stops),
            Act::Square(|f, me| f.throws(me, 1, 6, 1), toccata),
        ],
        "ACCORDION" => [
            Act::Way(|f, me, dir| !f.fan(me, dir, 4).is_empty(), bellows_bite),
            Act::Own(partners, polka),
            Act::All(always, squeezebox),
            Act::All(always, full_bellows),
        ],
        "SYNTH" => [
            Act::Foe(|f, me| f.near(me, 4), patch_cables),
            Act::All(always, lfo),
            Act::All(|f, me| f.any_near(me, 2), sawtooth),
            Act::All(always, white_noise),
        ],
        "TURNTABLES" => [
            Act::Way(a_quarter_round, the_floor_is_the_record),
            Act::All(|f, me| last_hit(f, me) > 0.0, scratch),
            Act::All(worth_going_back, rewind),
            Act::Square(|f, me| f.throws(me, 1, 5, 1), bass_drop),
        ],
        _ => return None,
    })
}

// ---- Piano

/// The three keys side by side that shoot up `far` squares away.
fn keys(fight: &Fight, me: usize, dir: Dir, far: u8) -> Vec<At> {
    let stage = &fight.field.stage;
    let middle = stage.ray(fight.at(me), dir).iter().find(|(_, i)| *i == far);
    let Some(&(middle, _)) = middle else {
        return Vec::new();
    };
    let beside = |k| stage.find(fight.field.sq(middle) + dir.turned(k));
    let three = [Some(middle), beside(2), beside(6)].into_iter().flatten();
    three.filter(|&q| !fight.shut(q)).collect()
}

fn rolls(fight: &Fight, me: usize) -> Vec<Aim> {
    let foe_on = |q: At| fight.who(q).is_some_and(|v| fight.against(me, v));
    let all = Dir::ALL.into_iter().flat_map(|dir| [(dir, 1), (dir, 2)]);
    let some = all.filter(|&(dir, far)| keys(fight, me, dir, far).into_iter().any(foe_on));
    some.map(|(dir, far)| Aim::Far(dir, far)).collect()
}

fn piano_roll(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Far(dir, far) = aim else { return };
    let keys = keys(fight, me, dir, far);
    for &q in &keys {
        if let Some(foe) = fight.who(q).filter(|&v| fight.against(me, v)) {
            fight.hit(me, foe, 1.0);
            fight.push(foe, dir, 1);
        }
    }
    fight.wall(me, keys);
}

fn sustain(fight: &mut Fight, me: usize) {
    fight.sign(me, Sign::Sustain, 0, me);
}

fn glissando(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_three_rows(me, dir, 4, false) {
        fight.hit(me, foe, 1.2);
        fight.push(foe, dir, 1);
    }
}

fn eighty_eight_keys(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        // First the white squares, then the black ones.
        let Sq { c, r } = fight.field.sq(fight.at(foe));
        let beat = if (c + r) & 1 == 1 { 0.5 } else { 0.0 };
        fight.later(beat, |fight| {
            fight.hit(me, foe, 1.35);
            fight.push_as(foe, fight.toward(me, foe), 1, How::Bounce);
        });
    }
}

// ---- Organ

fn the_pipes(fight: &mut Fight, me: usize) {
    let pipes = (1 + fight.of(me).built).min(4);
    fight.of_mut(me).built += 1;
    fight.show_taps(me, pipes);
    let foes = fight.near(me, 4).at_most(pipes.into());
    // (the pipes that find nobody make the first one harder)
    let more = f64::from(pipes) - foes.len() as f64;
    for (i, foe) in (0u8..).zip(foes) {
        let share = if i == 0 { 0.72 + 0.3 * more } else { 0.72 };
        fight.later(0.25 * f64::from(i), |fight| {
            fight.hit(me, foe, share);
        });
    }
}

fn cathedral(fight: &mut Fight, me: usize) {
    for mate in fight.mates(me) {
        fight.sign(mate, Sign::Arch, 0, me);
    }
}

/// The foes in the row towards `dir` and the two an eighth of a circle beside it, five squares far.
fn in_three_ways(fight: &Fight, me: usize, dir: Dir) -> Heads {
    let ways = [-1, 0, 1].into_iter();
    ways.flat_map(|k| fight.in_row(me, dir.turned(k), Line::flies(5)))
        .collect()
}

fn pull_all_stops(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in in_three_ways(fight, me, dir) {
        fight.hit(me, foe, 1.3);
    }
}

fn toccata(fight: &mut Fight, me: usize, q: At) {
    fight.show_landing(me, q, 1);
    for i in 0..3 {
        fight.later(f64::from(i) - 2.0, |fight| {
            for foe in fight.near_to(me, q, 1) {
                let share = if fight.at(foe) == q { 0.45 } else { 0.3 };
                fight.hit(me, foe, share + 0.12 * f64::from(i));
            }
        });
    }
}

// ---- Accordion

fn bellows_bite(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.fan(me, dir, 4) {
        fight.hit(me, foe, 0.4);
        fight.pull(foe, fight.at(me), 2, How::Pull);
    }
    let weakest = fight.near(me, 1).into_iter().min_by_key(|&v| fight.hp(v));
    if let Some(foe) = weakest {
        fight.later(0.5, |fight| {
            fight.hit(me, foe, 0.7);
        });
    }
}

fn partners(fight: &Fight, me: usize) -> Vec<Aim> {
    let ways = |foe| [0, 2, 4, 6].map(|d| Aim::Dance(foe, Dir(d)));
    fight.near(me, 1).into_iter().flat_map(ways).collect()
}

fn polka(fight: &mut Fight, me: usize, aim: Aim) {
    let Aim::Dance(foe, dir) = aim else { return };
    for i in 0..3 {
        fight.later(f64::from(i) - 2.0, |fight| {
            fight.hit(me, foe, 0.48);
            if fight.alive(foe) && !fight.of(foe).dug {
                dance_step(fight, me, foe, dir);
            }
        });
    }
}

/// The two go one square towards `dir` hand in hand, if both can.
fn dance_step(fight: &mut Fight, me: usize, foe: usize, dir: Dir) {
    let (from, its) = (fight.at(me), fight.at(foe));
    let (Some(a), Some(b)) = (fight.ahead(me, dir), fight.ahead(foe, dir)) else {
        return;
    };
    let free = |q: At, other: At| !fight.shut(q) && (q == other || fight.who(q).is_none());
    if !free(a, its) || !free(b, from) {
        return;
    }
    fight.stand(from, None);
    fight.stand(its, None);
    for (v, to) in [(me, a), (foe, b)] {
        fight.move_to(v, to, How::Dance);
    }
}

fn squeezebox(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 1) {
        fight.hit(me, foe, 0.55);
    }
    fight.sign(me, Sign::Shut, 0, me);
    fight.plant(me, ThingKind::Spring, 0.75);
}

fn full_bellows(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me);
    let (mut x, mut y) = (0.0, 0.0);
    for foe in foes {
        let sq = fight.field.sq(fight.at(foe));
        x += f64::from(sq.c);
        y += f64::from(sq.r);
    }
    let (mut x, mut y) = (x / foes.len() as f64, y / foes.len() as f64);
    let slips = fight.field.slips;
    if !slips {
        // Towards the middle of the stage. (In the test game towards the middle of them, and one alone stays.)
        let halfway = |of: fn(&Sq) -> i8| {
            let all = || fight.field.stage.sq.iter().map(of);
            f64::from(all().min().unwrap_or(0) + all().max().unwrap_or(0)) / 2.0
        };
        (x, y) = (halfway(|s| s.c), halfway(|s| s.r));
    }
    // The square nearest to that.
    let off = |q: At| {
        let (dx, dy) = (f64::from(fight.field.sq(q).c) - x, f64::from(fight.field.sq(q).r) - y);
        (dx * dx + dy * dy).sqrt()
    };
    let middle = best_of(0..fight.field.stage.n(), |q| -off(q)).unwrap_or(0);
    for foe in foes {
        fight.hit(me, foe, 1.3);
        if foes.len() > 1 || !slips {
            fight.pull(foe, middle, 3, How::Squeeze);
        }
    }
}

// ---- Synth

fn patch_cables(fight: &mut Fight, me: usize, foe: usize) {
    let others = fight.foes(me).only(|v| v != foe);
    let nearest = others.into_iter().min_by_key(|&v| fight.apart(foe, v));
    fight.hit(me, foe, 0.8);
    let Some(other) = nearest else {
        // (nobody else to plug it into: the other end stays in the Synth)
        if fight.alive(foe) {
            fight.plug_in(me, me, foe, false);
        }
        return;
    };
    fight.hit(me, other, 0.4);
    if fight.alive(foe) && fight.alive(other) {
        fight.plug_in(me, foe, other, true);
    }
}

fn lfo(fight: &mut Fight, me: usize) {
    let mut foes = fight.foes(me).only(|v| fight.of(v).cable.is_some());
    if foes.len() < 2 {
        foes = fight.near(me, FAR).at_most(1);
    }
    let share = if foes.len() > 1 { 0.6 } else { 0.8 };
    for beat in [0.0, 1.0] {
        fight.later(beat, |fight| {
            // (the jolts go through the cables, so these hand nothing on)
            fight.busy = true;
            for foe in foes {
                fight.hit(me, foe, share);
            }
            fight.busy = false;
        });
    }
}

fn sawtooth(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 1.2);
        fight.pull(foe, fight.at(me), 1, How::Pull);
    }
}

fn white_noise(fight: &mut Fight, me: usize) {
    let foes = fight.foes(me);
    for foe in foes {
        fight.hit(me, foe, 1.3);
    }
    let left = foes.only(|v| fight.alive(v));
    // (where the picture jumps to is luck: a brain leaves them where they are)
    if left.is_empty() || !fight.is_real() {
        return;
    }
    if left.len() == 1 {
        let foe = left.first().unwrap_or_default();
        let around: Vec<At> = fight.spots(fight.at(foe), 3).collect();
        if !around.is_empty() {
            let r = fight.luck().unwrap_or_default();
            let q = around[(r * around.len() as f64) as usize];
            fight.put(foe, q, How::Glitch);
        }
        return;
    }
    let squares: Vec<At> = left.into_iter().map(|v| fight.at(v)).collect();
    for foe in left {
        fight.lift(foe);
    }
    for (i, foe) in left.into_iter().enumerate() {
        fight.move_to(foe, squares[(i + 1) % squares.len()], How::Glitch);
    }
}

// ---- Turntables

/// Round to the right or to the left.
fn a_quarter_round(fight: &Fight, me: usize, dir: Dir) -> bool {
    [2, 6].contains(&dir.0) && fight.any_near(me, 2)
}

fn the_floor_is_the_record(fight: &mut Fight, me: usize, quarter: Dir) {
    let foes = fight.near(me, 2);
    for foe in foes {
        fight.hit(me, foe, 0.85);
    }
    let middle = fight.at(me);
    let field = Rc::clone(&fight.field);
    let turned = |q: At| {
        let (middle, sq) = (field.sq(middle), field.sq(q));
        let (x, y) = (sq.c - middle.c, sq.r - middle.r);
        let (x, y) = if quarter == Dir(2) { (-y, x) } else { (y, -x) };
        field.stage.find(Sq::new(middle.c + x, middle.r + y))
    };
    let on = foes.only(|v| fight.alive(v) && !fight.of(v).dug);
    if fight.field.slips {
        // (in the test game one after the other, so one can be in another's way)
        for foe in on {
            if let Some(q) = turned(fight.at(foe)).filter(|&q| fight.free(q)) {
                fight.put(foe, q, How::Spin);
            }
        }
        return;
    }
    let at = fight.snapshot().at.map(usize::from);
    fight.move_all(on, |v| turned(at[v]).unwrap_or(at[v]), How::Spin);
}

/// How hard its side hit last.
fn last_hit(fight: &Fight, me: usize) -> f64 {
    fight.now.last_hit[usize::from(fight.field.side[me])]
}

fn scratch(fight: &mut Fight, me: usize) {
    let share = (last_hit(fight, me) * 0.75).clamp(0.75, 1.1);
    if let Some(foe) = fight.near(me, FAR).first() {
        for beat in [0.0, 0.5] {
            fight.later(beat, |fight| {
                fight.hit(me, foe, share);
            });
        }
    }
}

/// Whether one of its side has lost more than half an average hit since a round ago.
fn worth_going_back(fight: &Fight, me: usize) -> bool {
    let lost = |v: usize| f64::from(fight.now.before.hp[v]) - f64::from(fight.hp(v));
    fight.mates(me).into_iter().any(|v| lost(v) > 0.5 * fight.field.average)
}

fn rewind(fight: &mut Fight, me: usize) {
    let before = fight.now.before;
    for mate in fight.mates(me) {
        let lost = f64::from(before.hp[mate]) - f64::from(fight.hp(mate));
        if lost > 0.0 {
            fight.heal(mate, lost / fight.field.average, me);
        }
    }
    fight.move_all(fight.mates(me), |v| At::from(before.at[v]), How::Rewind);
}

fn bass_drop(fight: &mut Fight, me: usize, q: At) {
    fight.show_landing(me, q, 1);
    for foe in fight.foes(me) {
        let share = match fight.dist(q, fight.at(foe)) {
            0 => 1.75,
            1 => 1.2,
            _ => 0.4,
        };
        fight.hit(me, foe, share);
    }
}
