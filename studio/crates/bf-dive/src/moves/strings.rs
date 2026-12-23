//! The moves of the strings.

use super::{ACROSS, Act, always};
use crate::list::Squares;
use crate::record::{How, Lay, Sign};
use crate::stage::{At, Dir, Sq};
use crate::state::{FAR, Fight, Line, ThingKind};

pub(super) fn acts(key: &str) -> Option<[Act; 4]> {
    Some(match key {
        "VIOLIN" => [
            Act::Way(|f, me, dir| !f.fan(me, dir, 1).is_empty(), bow_blade),
            Act::All(|f, me| f.any_near(me, 4), pizzicato),
            Act::Foe(|f, me| f.near(me, 1), tremolo),
            Act::All(always, screech),
        ],
        "VIOLA" => [
            Act::Foe(|f, me| f.near(me, 3), counting_rests),
            Act::Foe(|f, me| f.near(me, 3), double_stop),
            Act::All(|f, me| f.any_near(me, 4), melody_at_last),
            Act::Foe(|f, me| f.foes(me), viola_joke),
        ],
        "CELLO" => [
            Act::Foe(|f, me| f.near(me, 1), the_embrace),
            Act::Foe(|f, me| f.near(me, 3), vibrato),
            Act::All(|f, me| f.any_near(me, 3), prelude),
            Act::Foe(|f, me| f.foes(me), swan_song),
        ],
        "CONTRABASS" => [
            Act::Way(|f, me, dir| foe_ahead(f, me, dir).is_some(), walking_bass),
            Act::All(|f, me| f.any_near(me, 2), slap_bass),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(6)), double_time),
            Act::Way(
                |f, me, dir| !f.in_three_rows(me, dir, FAR, true).is_empty(),
                the_elephant,
            ),
        ],
        "OCTOBASS" => [
            Act::Foe(|f, me| f.near(me, 1), lever_punch),
            Act::Foe(|f, me| f.near(me, 4), foot_pedal),
            Act::All(|f, me| f.any_near(me, 2), seven_levers),
            Act::All(always, below_hearing),
        ],
        "HARP" => [
            Act::Foe(|f, me| f.near(me, 3), the_strings),
            Act::All(|f, me| strings_up(f, me).count() >= 3, pluck),
            Act::Guard(angel_wings),
            Act::All(always, forty_seven_strings),
        ],
        "UKULELE" => [
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(4)), surfs_up),
            Act::All(|f, me| f.any_near(me, 2), chunk),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(5)), speed_strum),
            Act::Foe(|f, me| f.near(me, 4), uke_nado),
        ],
        "ACOUSTIC" => [
            Act::Way(
                |f, me, dir| !f.in_three_rows(me, dir, 2, false).is_empty(),
                six_string_rake,
            ),
            Act::Foe(|f, me| f.near(me, 3), capo),
            Act::All(|f, me| f.any_near(me, 4), fingerpick),
            Act::All(always, big_strum),
        ],
        "ELECTRIC" => [
            Act::Foe(|f, me| f.near(me, 3), lightning_riff),
            Act::Foe(|f, me| f.near(me, 3), distortion),
            Act::All(|f, me| !f.field.slips || f.any_near(me, 4), tapping),
            Act::All(|f, me| f.any_near(me, 2), guitar_smash),
        ],
        "BASS GUITAR" => [
            Act::Way(|f, me, dir| dir.slant() && toss(f, me, dir).1.is_some(), pick_toss),
            Act::Way(
                |f, me, dir| !dir.slant() && f.any_in_row(me, dir, Line::runs(7)),
                fret_slide,
            ),
            Act::Way(
                |f, me, dir| f.near(me, 2).into_iter().any(|v| swings_at(f, me, dir, v)),
                headstock_swing,
            ),
            Act::Way(|f, me, dir| f.any_in_row(me, dir, Line::runs(FAR)), slingshot),
        ],
        _ => return None,
    })
}

// ---- Violin

fn bow_blade(fight: &mut Fight, me: usize, dir: Dir) {
    let foes = fight.fan(me, dir, 1);
    for foe in foes {
        fight.hit(me, foe, 0.9);
    }
    if foes.len() == 1 {
        fight.later(0.5, |fight| {
            for foe in foes {
                fight.hit(me, foe, 0.45);
            }
        });
    }
}

fn pizzicato(fight: &mut Fight, me: usize) {
    let nearest = fight.near(me, 4).at_most(5);
    fight.share_out(nearest, 5, 0.25, |fight, foe, i| {
        fight.hit(me, foe, 0.31);
        // (in the test game the last two don't flick it any further)
        if i < 3 || !fight.field.slips {
            fight.push_exactly(foe, fight.toward(me, foe), 1, How::Push);
        }
    });
}

fn tremolo(fight: &mut Fight, me: usize, foe: usize) {
    for i in 0..8 {
        fight.later(0.125 * f64::from(i), |fight| {
            fight.hit(me, foe, 0.13 + 0.025 * f64::from(i));
        });
    }
}

fn screech(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 1.05);
        fight.weaken_a_turn(foe, 0.5, me);
        fight.sign(foe, Sign::Mute, 1, me);
    }
}

// ---- Viola

/// Whether somebody has hit it since its last turn.
fn disturbed(fight: &Fight, me: usize) -> bool {
    fight.of(me).since > 0
}

fn counting_rests(fight: &mut Fight, me: usize, foe: usize) {
    let rested = if fight.field.slips { 1.5 } else { 1.6 };
    fight.hit(me, foe, if disturbed(fight, me) { 0.8 } else { rested });
}

fn double_stop(fight: &mut Fight, me: usize, foe: usize) {
    let other = fight.near(me, 4).only(|v| v != foe).first();
    let share = if disturbed(fight, me) { 0.9 } else { 1.5 };
    fight.hit(me, foe, share);
    match other {
        Some(v) => fight.hit(me, v, share),
        None => fight.hit(me, foe, 0.55),
    };
}

fn melody_at_last(fight: &mut Fight, me: usize) {
    for i in 0..4 {
        fight.later(f64::from(i) - 3.0, |fight| {
            let weakest = fight.near(me, 4).into_iter().min_by_key(|&v| fight.hp(v));
            if let Some(foe) = weakest {
                fight.hit(me, foe, 0.4);
            }
        });
    }
}

fn viola_joke(fight: &mut Fight, me: usize, foe: usize) {
    let q = fight.at(foe);
    fight.hit(me, foe, 1.35);
    for v in fight.near_to(me, q, 1) {
        fight.sign(v, Sign::Freeze, 1, me);
    }
}

// ---- Cello

fn the_embrace(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.0);
    if fight.alive(foe) {
        fight.hold(me, foe);
        fight.hug(me, foe);
    }
}

fn vibrato(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.0);
    fight.shiver(foe, 0.25, me);
}

fn prelude(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 3) {
        let share = match fight.apart(me, foe) {
            0 | 1 => 1.45,
            2 => 1.0,
            _ => 0.55,
        };
        fight.hit(me, foe, share);
    }
}

fn swan_song(fight: &mut Fight, me: usize, foe: usize) {
    let took = fight.hit(me, foe, 1.6);
    fight.heal(me, f64::from(took) / fight.field.average, me);
}

// ---- Contrabass

/// The foe right in front of it.
fn foe_ahead(fight: &Fight, me: usize, dir: Dir) -> Option<usize> {
    let there = fight.ahead(me, dir).and_then(|q| fight.who(q));
    there.filter(|&v| fight.against(me, v))
}

fn walking_bass(fight: &mut Fight, me: usize, dir: Dir) {
    let left = 3u8.saturating_sub(fight.now.steps);
    for to_go in (0..=left).rev() {
        fight.later(-f64::from(to_go), |fight| {
            let Some(foe) = foe_ahead(fight, me, dir) else { return };
            let next = fight.at(foe);
            fight.hit(me, foe, if to_go == 0 { 0.75 } else { 0.3 });
            if fight.alive(foe) && to_go > 0 && fight.shove(foe, dir) {
                fight.put(me, next, How::Ram);
            }
        });
    }
}

fn slap_bass(fight: &mut Fight, me: usize) {
    let foes = fight.near(me, 2);
    for beats in [0.0, 1.0] {
        fight.later(beats, |fight| {
            for foe in foes {
                fight.hit(me, foe, 0.65);
            }
        });
    }
}

fn double_time(fight: &mut Fight, me: usize, dir: Dir) {
    fight.ram(me, dir, 6, 0.5, 0.3);
}

fn the_elephant(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_three_rows(me, dir, FAR, true) {
        fight.hit(me, foe, 1.5);
        fight.sign(foe, Sign::Stuck, 1, me);
    }
}

// ---- Octobass

fn lever_punch(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.55);
}

fn foot_pedal(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.6);
    fight.sign(foe, Sign::Freeze, 1, me);
}

fn seven_levers(fight: &mut Fight, me: usize) {
    fight.share_out(fight.near(me, 2), 7, 0.125, |fight, foe, _| {
        fight.hit(me, foe, 0.29);
    });
}

fn below_hearing(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        let share = 1.75 - 0.15 * f64::from(fight.apart(me, foe));
        fight.hit(me, foe, share.max(0.9));
    }
}

// ---- Harp

fn the_strings(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 0.8);
    if !fight.alive(foe) {
        return;
    }
    // Between the two if there is room, else behind it: three strings side by side.
    let dir = fight.toward(me, foe);
    let front = fight.ahead(foe, dir.turned(4)).filter(|&q| fight.who(q).is_none());
    let Some(middle) = front.or_else(|| fight.ahead(foe, dir)) else {
        return;
    };
    let step = |k| fight.field.stage.step(middle, dir.turned(k));
    let fence = [Some(middle), step(2), step(6)].into_iter().flatten();
    let fence: Vec<At> = fence.filter(|&q| fight.who(q).is_none()).collect();
    fight.lay(me, Lay::String, fence, 2);
}

/// Its strings that are up.
fn strings_up(fight: &Fight, me: usize) -> Squares {
    let its = |q: &At| {
        let there = fight.lies(*q);
        there.is_some_and(|l| l.what == Lay::String && usize::from(l.by) == me)
    };
    (0..fight.field.stage.n()).filter(its).collect()
}

fn pluck(fight: &mut Fight, me: usize) {
    let (strings, foes) = (strings_up(fight, me), fight.foes(me));
    if fight.field.slips {
        // (in the test game up to eight arrows, one after the other and shared out)
        fight.share_out(foes, strings.count().min(8) as u8, 0.125, |fight, foe, _| {
            fight.hit(me, foe, 0.27);
        });
        return;
    }
    // Each string shoots at the foe nearest to it, all of them at once and together no harder than eight.
    let share = 0.27 * 8.0 / (strings.count() as f64).max(8.0);
    let target = |q: At| fight.near_to(me, q, FAR).first();
    let targets: Vec<usize> = strings.filter_map(target).collect();
    for foe in foes {
        let arrows = targets.iter().filter(|&&v| v == foe).count();
        fight.hit(me, foe, share * arrows as f64);
    }
}

fn angel_wings(fight: &mut Fight, me: usize) {
    let mates = fight.mates(me);
    for mate in mates {
        fight.heal(mate, if mates.len() > 1 { 0.6 } else { 0.9 }, me);
    }
}

fn forty_seven_strings(fight: &mut Fight, me: usize) {
    for foe in fight.foes(me) {
        fight.hit(me, foe, 1.1);
        if fight.alive(foe) {
            let round = fight.spots(fight.at(foe), 1);
            // (two rounds like everything on the floor; in the test game one)
            let rounds = if fight.field.slips { 1 } else { 2 };
            fight.lay(me, Lay::String, round, rounds);
        }
    }
}

// ---- Ukulele

fn surfs_up(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.down_the_row(me, dir, Line::runs(4)).reversed() {
        fight.hit(me, foe, 0.85);
        fight.push(foe, dir, 2);
    }
    let wave = fight.row(fight.at(me), dir, Line::runs(4));
    fight.lay(me, Lay::Wet, wave, 2);
}

fn chunk(fight: &mut Fight, me: usize) {
    let foes = fight.near(me, 2);
    let round = fight.spots(fight.at(me), 2);
    let splash: Vec<At> = round.chain(foes.into_iter().map(|v| fight.at(v))).collect();
    fight.lay(me, Lay::Wet, splash, 2);
    for foe in foes.reversed() {
        fight.hit(me, foe, 1.05);
        fight.push_away(me, foe, 1);
    }
}

fn speed_strum(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.in_row(me, dir, Line::runs(5)) {
        fight.hit(me, foe, 1.35);
    }
    let wave = fight.row(fight.at(me), dir, Line::runs(5));
    fight.lay(me, Lay::Wet, wave, 2);
    fight.dash(me, dir, 5, true);
}

fn uke_nado(fight: &mut Fight, me: usize, foe: usize) {
    let q = fight.at(foe);
    fight.hit(me, foe, 1.0);
    let (at, until) = (q as u8, fight.rounds(2));
    fight.plant(me, ThingKind::Spout { at, until }, 0.28);
}

// ---- Acoustic

fn six_string_rake(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.in_three_rows(me, dir, 2, false) {
        fight.hit(me, foe, 0.85);
    }
    for mate in fight.mates_near(me, 1) {
        fight.heal(mate, 0.2, me);
    }
}

fn capo(fight: &mut Fight, me: usize, foe: usize) {
    fight.hit(me, foe, 1.0);
    fight.sign(foe, Sign::Stuck, 2, me);
}

fn fingerpick(fight: &mut Fight, me: usize) {
    let (mut foes, mut mates) = (fight.near(me, 4).at_most(4), fight.mates_near(me, 4).at_most(4));
    if !fight.field.slips {
        // One finger each for the four nearest others. (In the test game four for each side, and it is one of its own.)
        let others = fight.living().only(|v| v != me && fight.apart(me, v) <= 4);
        let four = others.sorted_by(|v| (fight.apart(me, v), fight.hp(v))).at_most(4);
        (foes, mates) = (foes.only(|v| four.has(v)), mates.only(|v| four.has(v)));
    }
    for foe in foes {
        fight.hit(me, foe, if foes.len() == 1 { 1.05 } else { 0.85 });
    }
    for mate in mates {
        fight.heal(mate, 0.35, me);
    }
}

fn big_strum(fight: &mut Fight, me: usize) {
    for i in 0..6 {
        fight.later(0.125 * f64::from(i), |fight| {
            for foe in fight.foes(me) {
                fight.hit(me, foe, 0.18);
            }
        });
    }
    for mate in fight.mates(me) {
        fight.heal(mate, 0.35, me);
    }
}

// ---- Electric

fn lightning_riff(fight: &mut Fight, me: usize, foe: usize) {
    // (in a Free For All of six there is a fifth one, whom the test game forgets)
    let shares: &[f64] = if fight.field.slips {
        &[0.95, 0.7, 0.5, 0.35]
    } else {
        &[0.95, 0.7, 0.5, 0.35, 0.25]
    };
    fight.chain(me, foe, 2, shares, |_, _| {});
}

fn distortion(fight: &mut Fight, me: usize, foe: usize) {
    let others = fight.near_to(me, fight.at(foe), 2).only(|v| v != foe);
    let shares: &[f64] = match others.is_empty() {
        true => &[1.35],
        false if fight.field.slips => &[0.9, 1.15, 1.4, 1.6],
        false => &[0.9, 1.15, 1.4, 1.6, 1.75],
    };
    fight.chain(me, foe, 2, shares, |_, _| {});
}

fn tapping(fight: &mut Fight, me: usize) {
    for i in 0..4 {
        fight.later(f64::from(i) - 3.0, |fight| {
            let most = |v: &usize| std::cmp::Reverse(fight.hp(*v));
            // (in the test game only at those within four squares)
            let foes = if fight.field.slips {
                fight.near(me, 4)
            } else {
                fight.near(me, FAR)
            };
            if let Some(foe) = foes.into_iter().min_by_key(most) {
                fight.hit(me, foe, 0.4);
            }
        });
    }
}

fn guitar_smash(fight: &mut Fight, me: usize) {
    for foe in fight.near(me, 2) {
        fight.hit(me, foe, 2.3);
    }
    fight.sign(me, Sign::Freeze, 1, me);
}

// ---- Bass Guitar

/// The way of its pick, bouncing off the edges up to three times, and the foe it hits at the end.
fn toss(fight: &Fight, me: usize, dir: Dir) -> (Vec<At>, Option<usize>) {
    let stage = &fight.field.stage;
    let mut q = fight.at(me);
    let (mut dc, mut dr, mut bounces) = (dir.dc(), dir.dr(), 0);
    let mut way = Vec::new();
    for _ in 0..24 {
        let here = fight.field.sq(q);
        let to = |dc: i8, dr: i8| stage.find(Sq::new(here.c + dc, here.r + dr));
        // (in the test game a wall turns it round, but not right after a bounce)
        let mut next = to(dc, dr).filter(|&t| !fight.walled(t) || !fight.field.slips);
        if next.is_none() {
            bounces += 1;
            if bounces > 3 {
                break;
            }
            // Off the side it can't get past, or straight back out of a corner.
            let (side, end) = (to(dc, 0).is_none(), to(0, dr).is_none());
            if side || !end {
                dc = -dc;
            }
            if end || !side {
                dr = -dr;
            }
            next = to(dc, dr);
        }
        let Some(next) = next.filter(|&t| !fight.walled(t) || fight.field.slips) else {
            break;
        };
        q = next;
        way.push(q);
        if let Some(v) = fight.who(q).filter(|&v| v != me) {
            return (way, Some(v).filter(|&v| fight.against(me, v)));
        }
    }
    (way, None)
}

fn pick_toss(fight: &mut Fight, me: usize, dir: Dir) {
    let (way, foe) = toss(fight, me, dir);
    fight.show_row(me, dir, way, None);
    if let Some(foe) = foe {
        fight.hit(me, foe, 1.05);
    }
}

fn fret_slide(fight: &mut Fight, me: usize, dir: Dir) {
    let Some(foe) = fight.in_row(me, dir, Line::runs(7)).first() else {
        return;
    };
    let squares = fight.apart(me, foe) - 1;
    fight.dash(me, dir, squares, false);
    fight.hit(me, foe, 0.85 + 0.2 * f64::from(squares));
}

/// Whether `v` stands in the half circle towards `dir`.
fn swings_at(fight: &Fight, me: usize, dir: Dir, v: usize) -> bool {
    fight.toward(me, v).apart(dir) <= 2
}

fn headstock_swing(fight: &mut Fight, me: usize, dir: Dir) {
    for foe in fight.near(me, 2).only(|v| swings_at(fight, me, dir, v)) {
        fight.hit(me, foe, 1.2);
        fight.push_away(me, foe, 2);
    }
}

fn slingshot(fight: &mut Fight, me: usize, dir: Dir) {
    // Back to the edge a beat before the big one. (In the test game three squares at most, and all at once.)
    let (far, beats) = if fight.field.slips { (3, 0.0) } else { (ACROSS, -1.0) };
    fight.later(beats, |fight| fight.dash(me, dir.turned(4), far, false));
    for foe in fight.in_row(me, dir, Line::runs(FAR)) {
        fight.hit(me, foe, 1.75);
    }
    fight.dash(me, dir, 12, true);
}
