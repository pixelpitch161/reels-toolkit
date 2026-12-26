//! Sarrusophone, the skeleton: 66 million years old, huge, scary, and hopelessly badly built.

use bf_core::dmath;

use super::prelude::*;

pub(crate) const KIT: Kit = Kit {
    key: "SARRUSOPHONE",
    size: Size::Heavy,
    reach: 2,
    walk: 3,
    ghost: false,
    moves: [
        Move::new(
            "Short arms",
            "Swings its tiny arms at an enemy up to 2 squares away and can't reach. Tries again. Turns away, ashamed, and the long tail comes round: it sweeps every enemy in half a circle, 2 squares far, off its feet.",
        ),
        Move::new(
            "NO GUTS",
            "Runs up to 5 squares straight on, jaws open, and swallows every enemy in its way. But it is a skeleton: they rattle down over its ribs and fall out behind it.",
        ),
        Move::new(
            "BONE TO PICK",
            "Drops one tiny bone, bends down for it, and falls to pieces: its bones roll away behind every enemy within 4 squares. Then the skull clacks its teeth, and all bones come flying home, right through the enemies.",
        ),
        Move::new(
            "NOT THIS TIME",
            "The meteor comes back, straight at the dinosaur. This time it is ready: its tail bats it away along any of the eight lines, through every enemy there, and it blows up under the last one, 3 by 3 squares.",
        ),
    ],
};

pub(crate) const MOVES: Moves = Moves::new([
    Act::Foe(|fight, me| fight.near(me, 2), short_arms),
    Act::Way(|fight, me, dir| !eats(fight, me, dir).1.is_empty(), no_guts),
    Act::All(|fight, me| !fight.near(me, 4).is_empty(), bone_to_pick),
    Act::Square(where_to_bat, not_this_time),
])
.walk(Slot::Lv2, Walk::far(1))
.walk(Slot::Lv3, Walk::far(1))
.walk(Slot::Low, Walk::far(2))
// (the arms wave twice before the tail comes; the jaws open and the tiny bone drops with the first step; the tail is up on
// beat 3)
.lead(|slot, steps| match slot {
    Slot::Ability if steps > 2 => 1.5,
    Slot::Ability => 2.0,
    Slot::Lv2 | Slot::Lv3 => 2.5,
    Slot::Low => 1.0,
});

/// Its moves leave nothing on the stage.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Own {}

impl Lasts for Own {}

/// What each of `n` enemies gets of a hit worth `all`, for the four and more it is as little as for four.
fn shared(all: f64, n: usize) -> f64 {
    all * [1.0, 0.65, 0.5, 0.4][n.clamp(1, 4) - 1]
}

/// From square `a` to square `b`, in columns and rows.
fn way(fight: &Fight, a: At, b: At) -> (f64, f64) {
    let (a, b) = (fight.field.sq(a), fight.field.sq(b));
    (f64::from(b.c - a.c), f64::from(b.r - a.r))
}

// ---- Short arms

/// How long the tail takes for an eighth of a circle, in beats.
const EIGHTH: f64 = 0.125;

/// Who of `some` is in the half circle round `foe`, up to two squares from `me`, and how many eighths of a circle after
/// `foe` the tail gets there (below 0: before it), the first one first.
fn in_the_half(fight: &Fight, me: usize, foe: usize, some: Heads) -> Vec<(i8, usize)> {
    let from = fight.at(me);
    let to = way(fight, from, fight.at(foe));
    let mut all: Vec<(i8, usize)> = some
        .into_iter()
        .filter_map(|v| {
            let near = fight.body(v).filter(|&q| fight.dist(from, q) <= 2);
            let turns = near.filter_map(|q| {
                let it = way(fight, from, q);
                let (ahead, aside) = (to.0 * it.0 + to.1 * it.1, to.0 * it.1 - to.1 * it.0);
                (ahead >= 0.0).then(|| (dmath::atan2(aside, ahead) / (0.25 * dmath::PI)).round() as i8)
            });
            turns.min_by_key(|n| n.abs()).map(|n| (n, v))
        })
        .collect();
    all.sort_by_key(|&(n, _)| n);
    all
}

/// Tells of its `arms` (from where, towards which square, at whom), of its `tail` (the same squares; n: how many eighths of
/// a circle before that way it is on the big beat, an eighth of a beat for each), which friend `hops` over it, and of
/// everybody it `sweeps` off its feet as it gets there.
fn short_arms(fight: &mut Fight, me: usize, foe: usize) {
    let (from, on) = (fight.at(me), fight.at(foe));
    let swept = in_the_half(fight, me, foe, fight.near(me, 2));
    let first = swept.first().map_or(0, |s| s.0);
    let after = |n: i8| EIGHTH * f64::from(n - first);
    fight.tell(me, say("arms").at(from).at(on).on(foe));
    fight.tell(me, say("tail").at(from).at(on).n(first.into()));
    let mates = fight.mates(me).only(|v| v != me && fight.apart(me, v) <= 2);
    for (n, v) in in_the_half(fight, me, foe, mates) {
        fight.later(after(n), |fight| fight.tell(me, say("hops").on(v)));
    }
    let share = shared(1.0, swept.len());
    for (n, v) in swept {
        fight.later(after(n), |fight| {
            fight.tell(me, say("sweeps").on(v).at(fight.at(v)));
            fight.hit(me, v, share);
        });
    }
}

// ---- NO GUTS

/// How many squares it runs.
const RUNS: u8 = 5;
/// When it stops, in beats from the big one.
const STOPS: f64 = -1.25;

/// The squares it runs over towards `dir`, over gaps and past its friends, and whom it swallows there, the first one first: one
/// square past the last of them, or up to that one's square if there is no room.
fn eats(fight: &Fight, me: usize, dir: Dir) -> (Row, Heads) {
    let row = fight.row(fight.at(me), dir, Line::flies(RUNS));
    let (mut way, mut eaten, mut ends) = (Row::new(), Heads::new(), 0);
    for q in row {
        if fight.shut_to(q, me) {
            break;
        }
        match fight.who(q) {
            Some(v) if fight.against(me, v) => {
                way.push(q);
                if !eaten.has(v) {
                    eaten.push(v);
                }
                ends = way.len();
            }
            // (it is past a friend before it stops)
            Some(v) if v != me => {}
            _ => {
                way.push(q);
                if ends + 1 == way.len() && !eaten.is_empty() {
                    ends += 1;
                    break;
                }
            }
        }
    }
    (way.at_most(ends), eaten)
}

/// Tells of the `run` (from where, over which squares; n: how many beats it takes), of every `gulp` (whom, where; n: how many
/// are down there already), of where it `stops`, and of everybody that falls out at its back: `plop` (whom, onto which
/// square; n: how many fell out before).
fn no_guts(fight: &mut Fight, me: usize, dir: Dir) {
    let start = fight.at(me);
    let (row, _) = eats(fight, me, dir);
    let each = if row.len() <= 2 { 0.5 } else { 0.25 };
    let takes = each * row.len() as f64;
    fight.later(STOPS - takes, |fight| {
        fight.tell(me, say("run").at(start).all(row).n(takes));
    });
    let (mut over, mut eaten) = (vec![start], Heads::new());
    for (i, q) in row.into_iter().enumerate() {
        fight.later(STOPS - takes + each * (i + 1) as f64, |fight| {
            // (something on its way may have stopped it, or taken it elsewhere)
            let stands = fight.at(me) == over[over.len() - 1];
            let food = fight.who(q).filter(|&v| v != me);
            if !fight.alive(me) || !stands || fight.shut_to(q, me) || food.is_some_and(|v| !fight.against(me, v)) {
                return;
            }
            if let Some(v) = food {
                fight.tell(me, say("gulp").on(v).at(q).n(eaten.len() as f64));
                fight.leave(v);
                eaten.push(v);
            }
            fight.send(me, q, Way::slides(each).landing());
            over.push(q);
        });
    }
    let (end, there) = (fight.at(me), fight.alive(me));
    if there {
        fight.later(STOPS, |fight| fight.tell(me, say("stops").at(end)));
    }
    // out at the back, the first one it ate first: that one flies farthest
    let behind: Vec<At> = over.into_iter().rev().filter(|&q| q != end).collect();
    let n = eaten.len();
    let share = shared(1.4, n);
    let apart = (0.5 / n.max(1) as f64).min(0.25);
    for (i, v) in eaten.into_iter().enumerate() {
        let to = behind.get(n - 1 - i).copied().unwrap_or(start);
        fight.later(apart * i as f64, |fight| {
            // (whoever is in there gets out even if something on the way has put the skeleton out)
            fight.back(v, to, Way::flies(0.5, 0.45));
            if there {
                fight.tell(me, say("plop").on(v).at(fight.at(v)).n(i as f64));
                fight.hit(me, v, share);
            }
        });
    }
}

// ---- BONE TO PICK

/// How many bones it has to lose.
const BONES: usize = 4;

/// Where the bones come to lie, each with the enemy it flies through on its way home: one straight behind everybody, and the
/// others round behind them.
fn bones(fight: &Fight, me: usize, foes: Heads) -> Vec<(At, usize)> {
    let mut lie: Vec<(At, usize)> = Vec::new();
    // (an ally's leftovers may have taken the last one away while it bent down)
    if foes.is_empty() {
        return lie;
    }
    for i in 0..BONES.max(foes.len()) {
        let Some(v) = foes.get(i % foes.len()) else { break };
        let on = fight.at(v);
        let from = way(fight, fight.at(me), on);
        let behind = |q: At| {
            let it = way(fight, on, q);
            let long = |w: (f64, f64)| dmath::hypot(w.0, w.1).max(1e-6);
            (from.0 * it.0 + from.1 * it.1) / (long(from) * long(it)) - 0.35 * long(it)
        };
        let taken = |q: At| lie.iter().any(|b| b.0 == q);
        let free = fight.spots(on, 2).filter(|&q| !taken(q) && q != fight.at(me));
        lie.push((best_of(free, behind).unwrap_or(on), v));
    }
    lie
}

/// Tells of the `tick` of the tiny bone, and of every `bone`: from where to where it rolls, and through whom it flies home on the
/// big beat (n: which one).
fn bone_to_pick(fight: &mut Fight, me: usize) {
    let (at, foes) = (fight.at(me), fight.near(me, 4));
    fight.later(-3.0, |fight| fight.tell(me, say("tick").at(at)));
    let lie = bones(fight, me, foes);
    fight.later(-2.0, |fight| {
        for (i, (q, v)) in lie.into_iter().enumerate() {
            fight.tell(me, say("bone").at(at).at(q).on(v).n(i as f64));
        }
    });
    let share = shared(1.9, foes.len());
    for v in foes {
        fight.hit(me, v, share);
    }
}

// ---- NOT THIS TIME

/// How far it bats the meteor.
const BATS: u8 = 9;

/// For each of the eight ways the square where the meteor comes down: that of the last enemy there, and if there is none the
/// one with the most enemies round it.
fn where_to_bat(fight: &Fight, me: usize) -> Vec<At> {
    let foes = fight.foes(me);
    let near = |q: At| foes.into_iter().filter(|&v| fight.far(q, v) <= 1).count();
    let ends = |dir: Dir| {
        let row = fight.row(fight.at(me), dir, Line::flies(BATS));
        let last = row
            .into_iter()
            .filter(|&q| fight.who(q).is_some_and(|v| fight.against(me, v)));
        let beside = row.into_iter().filter(|&q| near(q) > 0);
        last.last().or_else(|| best_of(beside, |q| near(q) as f64))
    };
    Dir::ALL.into_iter().filter_map(ends).collect()
}

/// Tells of the `meteor` (from where to where it is batted; n: how far), of everybody it `goes_through`, and of where it goes
/// off: `boom`, and whom that hits.
fn not_this_time(fight: &mut Fight, me: usize, end: At) {
    let from = fight.at(me);
    let far = f64::from(fight.dist(from, end).max(1));
    let dir = fight.field.stage.dir_to(from, end);
    let line = fight.in_row(me, dir, Line::flies(far as u8));
    let blast = fight.near_to(me, end, 1);
    let (there, round) = (shared(1.2, line.len()), shared(1.4, blast.len()));
    fight.later(-0.5, |fight| {
        fight.tell(me, say("meteor").at(from).at(end).n(far));
    });
    for v in line {
        // (from the tail to the end of its way in half a beat)
        let on = f64::from(fight.far(from, v)) / far;
        fight.later((-4.0 * (1.0 - on)).round() / 8.0, |fight| {
            fight.tell(me, say("goes_through").on(v).at(fight.at(v)));
            if !blast.has(v) {
                fight.hit(me, v, there);
            }
        });
    }
    fight.tell(me, say("boom").at(end).whom(blast));
    for v in blast {
        fight.hit(me, v, if line.has(v) { there + round } else { round });
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn the_tail_sweeps_half_a_circle() {
        let who = [
            ("SARRUSOPHONE", (3, 3)),
            ("HARP", (3, 2)),
            ("OBOE", (4, 2)),
            ("CELLO", (2, 3)),
            ("TUBA", (5, 3)),
            ("FLUTE", (3, 5)),
            ("VIOLA", (6, 3)),
            ("PIANO", (0, 0)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Ability, Aim::Foe(4));
        let hurt: Vec<usize> = (0..8).filter(|&v| !losses(&fight, v).is_empty()).collect();
        assert_eq!(hurt, [4, 5], "not its friends, nobody behind it, nobody farther than 2");
        assert_eq!((sq(&fight, 4), sq(&fight, 5)), ((5, 3), (3, 5)));
        // The first one is swept on the big beat, the other one a quarter of a circle later.
        let at = |v: usize| {
            let hit = log(&fight)
                .iter()
                .find(|e| matches!(e.what, What::Hurt { who, .. } if who == v));
            hit.unwrap().beat
        };
        assert_eq!(at(5) - at(4), 0.25);
    }

    #[test]
    fn it_eats_them_and_they_fall_out_behind_it() {
        let who = [
            ("SARRUSOPHONE", (0, 3)),
            ("HARP", (2, 3)),
            ("TUBA", (3, 3)),
            ("FLUTE", (4, 3)),
        ];
        let mut fight = on_stage(&who);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Way(Dir(0)));
        assert_eq!(
            sq(&fight, 0),
            (5, 3),
            "one square past the last one, right past its friend"
        );
        assert_eq!((sq(&fight, 2), sq(&fight, 3)), ((3, 3), (4, 3)));
        assert_eq!((losses(&fight, 1).len(), losses(&fight, 2).len()), (0, 1));
        // With its back to the edge the last one falls out one square before.
        let mut fight = on_stage(&[("SARRUSOPHONE", (4, 3)), ("TUBA", (6, 3))]);
        play_at(&mut fight, 0, Slot::Lv2, Aim::Way(Dir(0)));
        assert_eq!((sq(&fight, 0), sq(&fight, 1)), ((6, 3), (5, 3)));
        assert!(!fight.of(1).away);
    }

    #[test]
    fn its_bones_come_home_through_everybody_near() {
        let who = [
            ("SARRUSOPHONE", (2, 3)),
            ("HARP", (0, 0)),
            ("TUBA", (4, 3)),
            ("FLUTE", (6, 3)),
        ];
        let mut fight = on_stage(&who);
        let lie = bones(&fight, 0, fight.near(0, 4));
        assert_eq!(lie.len(), 4);
        assert_eq!(lie[0], (q(&fight, 5, 3), 2), "right behind it");
        assert_eq!(lie[1].1, 3, "it stands at the edge, and its bone lies beside it");
        play(&mut fight, 0, Slot::Lv3);
        assert_eq!((losses(&fight, 2).len(), losses(&fight, 3).len()), (1, 1));
        // Alone it has all four of them round it.
        let fight = on_stage(&[("SARRUSOPHONE", (2, 3)), ("TUBA", (4, 3))]);
        let lie: Vec<At> = bones(&fight, 0, fight.near(0, 4)).iter().map(|b| b.0).collect();
        assert_eq!((lie.len(), lie[0]), (4, q(&fight, 5, 3)));
        assert_eq!(
            lie.iter().copied().collect::<Squares>().many(),
            4,
            "no two on one square"
        );
        // Nobody near any more: it falls to pieces for nothing.
        let fight = on_stage(&[("SARRUSOPHONE", (0, 0)), ("TUBA", (6, 6))]);
        assert!(bones(&fight, 0, fight.near(0, 4)).is_empty());
    }

    #[test]
    fn it_bats_the_meteor_through_a_line() {
        let who = [
            ("SARRUSOPHONE", (0, 3)),
            ("HARP", (3, 3)),
            ("OBOE", (0, 0)),
            ("TUBA", (2, 3)),
            ("FLUTE", (5, 3)),
            ("VIOLA", (6, 4)),
        ];
        let mut fight = on_stage(&who);
        let end = q(&fight, 5, 3);
        play_at(&mut fight, 0, Slot::Low, Aim::Square(end));
        let lost = |v: usize| losses(&fight, v).iter().map(|l| l.1).sum::<u16>();
        assert_eq!((lost(1), lost(2)), (0, 0));
        assert!(lost(3) > 0 && lost(5) > 0 && lost(4) > lost(3).max(lost(5)));
        // Nobody on a line: it comes down beside somebody.
        let mut fight = on_stage(&[("SARRUSOPHONE", (0, 3)), ("TUBA", (4, 2))]);
        play(&mut fight, 0, Slot::Low);
        assert_eq!(losses(&fight, 1).len(), 1);
    }
}
