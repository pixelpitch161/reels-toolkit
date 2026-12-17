//! The team brain: which fighter moves and what it does each turn (design 5.7).
//!
//! One brain plays a whole side. Each turn it weighs every move the side can make (which fighter, where it walks,
//! which push or special) on a copy of the stage, values the stage it leaves, and takes the move worth most. It looks
//! one move ahead; the seed breaks ties through a small draw per move.

use crate::kit::{Level, Own, Special};
use crate::power::{Aim, act, aims};
use crate::special::{SpecialCtx, act_special, special_aims};
use crate::stage::Sq;
use crate::walk::walks;
use crate::world::World;
use bf_core::rng::Generator;

/// What the mover does once it has walked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Play {
    /// Its own power at this aim.
    Move(Aim),
    /// A special of this level at this aim.
    Special {
        /// LV2, LV3 or LOW.
        level: Level,
        /// Where it is fired.
        aim: Aim,
    },
    /// A push at nobody.
    Nobody,
}

/// The move a side takes this turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    /// The fighter that moves.
    pub mover: usize,
    /// The squares it steps onto before it pushes (empty: it stays put).
    pub walk: Vec<Sq>,
    /// What it does then.
    pub play: Play,
    /// What the brain thought it worth.
    pub value: f64,
}

/// What the brain needs to know beyond the stage.
#[derive(Clone, Debug)]
pub struct BrainCtx<'a> {
    /// The turn being played. The brain reads the stage's own `turn` (which cracks give way now and next turn);
    /// this one is for the match's records.
    pub turn: u32,
    /// The specials the side may fire this turn: the fighter holding the set and the level. A squad's one set is
    /// held by its first fighter and any of the squad may fire it; otherwise only the holder fires its own.
    pub available: Vec<(usize, Level)>,
    /// What the specials need to know.
    pub special: SpecialCtx<'a>,
    /// How much the side minds its own danger: 1 is the plain weight.
    pub caution: f64,
    /// A Free For All: each fighter for itself, and it goes for the leader.
    pub ffa: bool,
}

/// The levels in the order the brain weighs them.
const LEVELS: [Level; 3] = [Level::Lv2, Level::Lv3, Level::Low];

/// Picks `side`'s move this turn: the option worth most, ties to the earlier one.
///
/// The options, in order: every fighter of the side still in, by index (in a Free For All the side is one fighter);
/// every walk of it ([`walks`]); then, from where the walk ends, every aim of its power that reaches someone, every
/// aim of each special it may fire (LV2, LV3, LOW; REWIND only without walking) and a push at nobody. Each is played
/// on its own copy of the stage, any crack due this turn gives way, and the stage it leaves is valued (see `value`),
/// plus one `rng.uniform(-6, 6)` draw per option in that order. An option that moves or puts out a teammate is
/// dropped unless friendly fire pays (FR2, see `friendly_fire_pays`). The push at nobody never moves anyone, so the
/// brain always has a move.
///
/// # Panics
/// When `side` has nobody still in: the match never asks such a side to move.
pub fn decide(world: &World, side: u8, ctx: &BrainCtx, rng: &mut Generator) -> Choice {
    let mut best: Option<Choice> = None;
    for f in 0..world.fighters.len() {
        let fighter = &world.fighters[f];
        if fighter.side != side || fighter.out {
            continue;
        }
        let power = fighter.power;
        let start = fighter.sq;
        let held = held(world, f, ctx);
        // One stage with the mover walked, reused for every walk: walking moves nobody else.
        let mut walked = world.clone();
        for walk in walks(world, f) {
            walked.fighters[f].sq = walk.last().copied().unwrap_or(start);
            let mut consider = |play: Play, w: World| {
                let pays = friendly_fire_pays(world, &w, side, f);
                let mut w = w;
                give_way(&mut w);
                let v = value(world, &w, side, ctx, matches!(play, Play::Special { .. })) + rng.uniform(-6.0, 6.0);
                if pays && best.as_ref().is_none_or(|b| v > b.value) {
                    best = Some(Choice {
                        mover: f,
                        walk: walk.clone(),
                        play,
                        value: v,
                    });
                }
            };
            for aim in aims(&walked, f, &power) {
                if aim.is_nobody() {
                    continue;
                }
                let mut w = walked.clone();
                act(&mut w, f, &power, &aim, 0);
                consider(Play::Move(aim), w);
            }
            for &(level, sp) in &held {
                if !walk.is_empty() && rewinds(sp, ctx) {
                    continue;
                }
                for aim in special_aims(&walked, f, sp, &ctx.special) {
                    let mut w = walked.clone();
                    act_special(&mut w, f, sp, &aim, &ctx.special);
                    consider(Play::Special { level, aim }, w);
                }
            }
            let mut w = walked.clone();
            act(&mut w, f, &power, &Aim::nobody(), 0);
            consider(Play::Nobody, w);
        }
    }
    best.expect("a side with nobody left still in has no move")
}

/// The specials fighter `f` may fire this turn, by level: a set it holds itself, or else one held by a teammate of
/// the same instrument (a squad's shared set). The special is the holder's kit's.
fn held(world: &World, f: usize, ctx: &BrainCtx) -> Vec<(Level, &'static Special)> {
    LEVELS
        .into_iter()
        .filter_map(|level| {
            let holder = holder_of(world, f, level, &ctx.available, ctx.ffa)?;
            let sp = world.fighters[holder].kit.specials.iter().find(|s| s.level == level)?;
            Some((level, sp))
        })
        .collect()
}

/// The holder whose set `mover` fires at `level`, from the sets `available` to its side: its own, else (not in a
/// Free For All) a same-side, same-instrument holder's. `None`: no set the mover may fire at that level. The brain
/// picks specials by this rule and the match charges the holder it names.
pub(crate) fn holder_of(
    world: &World,
    mover: usize,
    level: Level,
    available: &[(usize, Level)],
    ffa: bool,
) -> Option<usize> {
    let me = &world.fighters[mover];
    let at_level = || available.iter().filter(move |&&(_, l)| l == level).map(|&(h, _)| h);
    at_level().find(|&h| h == mover).or_else(|| {
        at_level().find(|&h| {
            let other = &world.fighters[h];
            !ffa && other.side == me.side && other.kit.fighter == me.kit.fighter
        })
    })
}

/// Whether the special is a REWIND, or an IDENTITY CRISIS that would copy one: fired only without walking (ruling 20).
fn rewinds(sp: &Special, ctx: &BrainCtx) -> bool {
    sp.own == Own::Rewind
        || (sp.own == Own::CopyLast && ctx.special.enemy_last.is_some_and(|(last, _)| last.own == Own::Rewind))
}

/// How near an open edge a fighter stands: `max(0, 2 - edge_dist)`, 2 on an edge square.
fn danger(world: &World, i: usize) -> f64 {
    2.0 - f64::from(world.stage.edge_dist(world.fighters[i].sq).min(2))
}

/// FR2, friendly fire only when it pays: an option that moves or puts out a teammate of the mover `f` (`after` the
/// act, before any crack gives way, against `before`) is kept only when it puts out more enemies than teammates, or
/// puts out nobody and raises the enemies' summed danger by more than the moved teammates'.
fn friendly_fire_pays(before: &World, after: &World, side: u8, f: usize) -> bool {
    let mut mates_moved = false;
    let (mut enemies_out, mut mates_out, mut others_out) = (0, 0, 0);
    let (mut enemy_raise, mut mate_raise) = (0.0, 0.0);
    for (i, (was, now)) in before.fighters.iter().zip(&after.fighters).enumerate() {
        if was.out {
            continue;
        }
        let gone = now.out;
        if gone {
            others_out += 1;
        }
        if was.side != side {
            if gone {
                enemies_out += 1;
            } else {
                enemy_raise += danger(after, i) - danger(before, i);
            }
        } else if i != f && (gone || now.sq != was.sq) {
            mates_moved = true;
            if gone {
                mates_out += 1;
            } else {
                mate_raise += danger(after, i) - danger(before, i);
            }
        }
    }
    !mates_moved || enemies_out > mates_out || (others_out == 0 && enemy_raise > mate_raise)
}

/// What the stage `after` an option is worth to `side`, against the stage `before` it (design 5.7, the plan's
/// scoring): a win, outs, teetering, nearness to the edge, cracks about to give way, enemies teetering near an own
/// fighter, a special's bonus and in a Free For All the leader's worth.
fn value(before: &World, after: &World, side: u8, ctx: &BrainCtx, special: bool) -> f64 {
    let next = after.turn + 1;
    let on_falling = |i: usize| {
        let s = after.fighters[i].sq;
        after.cracks.iter().any(|c| c.falls_turn == next && c.sq == s)
    };
    let mut v = if special { 25.0 } else { 0.0 };
    let mut enemies_left = 0;
    for (i, (was, now)) in before.fighters.iter().zip(&after.fighters).enumerate() {
        let enemy = now.side != side;
        // Net outs: a fighter brought back counts the other way.
        let went = f64::from(u8::from(now.out)) - f64::from(u8::from(was.out));
        if enemy {
            v += 150.0 * went;
        } else {
            v -= 220.0 * went;
        }
        if now.out {
            if enemy && ctx.ffa && !was.out {
                v += 3.0 * f64::from(was.outs);
            }
            continue;
        }
        let teeter = after.teetering(i);
        if enemy {
            enemies_left += 1;
            v += 12.0 * danger(after, i);
            if teeter {
                v += 45.0;
                let near = after
                    .fighters
                    .iter()
                    .any(|g| g.side == side && !g.out && (g.sq.c - now.sq.c).abs().max((g.sq.r - now.sq.r).abs()) <= 3);
                if near {
                    v += 20.0;
                }
                if ctx.ffa {
                    v += 3.0 * f64::from(was.outs);
                }
            }
            if on_falling(i) {
                v += 35.0;
            }
        } else {
            v -= ctx.caution * 14.0 * danger(after, i);
            if teeter {
                v -= ctx.caution * 55.0;
            }
            if on_falling(i) {
                v -= ctx.caution * 60.0;
            }
        }
    }
    if enemies_left == 0 {
        v += 1000.0;
    }
    v
}

/// Every crack due to give way on the stage's turn gives way: its square becomes a hole and whoever stands there is
/// out.
pub(crate) fn give_way(world: &mut World) {
    let turn = world.turn;
    if !world.cracks.iter().any(|c| c.falls_turn == turn) {
        return;
    }
    let falling: Vec<Sq> = world
        .cracks
        .iter()
        .filter(|c| c.falls_turn == turn)
        .map(|c| c.sq)
        .collect();
    world.cracks.retain(|c| c.falls_turn != turn);
    for s in falling {
        if let Some(f) = world.at(s) {
            world.fighters[f].out = true;
        }
        world.holes.insert(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::kit;
    use crate::stage::Stage;
    use crate::world::{Crack, FighterState, WallRun};

    /// An `n` by `n` stage with these fighters: roster key, side and square.
    fn world(n: u8, list: &[(&str, u8, (i8, i8))]) -> World {
        let fighters = list
            .iter()
            .map(|&(name, side, (c, r))| FighterState::new(side, kit(name).unwrap(), Sq::new(c, r)))
            .collect();
        World::new(Stage { n }, fighters)
    }

    fn sq(c: i8, r: i8) -> Sq {
        Sq::new(c, r)
    }

    fn ctx(available: Vec<(usize, Level)>) -> BrainCtx<'static> {
        BrainCtx {
            turn: 0,
            available,
            special: SpecialCtx::default(),
            caution: 1.0,
            ffa: false,
        }
    }

    /// The mover's special of this level (tests fire a set the mover's kit holds).
    fn special_of(w: &World, f: usize, level: Level) -> &'static Special {
        w.fighters[f].kit.specials.iter().find(|s| s.level == level).unwrap()
    }

    /// The stage after the choice is played out, with this turn's cracks given way.
    fn play_out(w: &World, ctx: &BrainCtx, c: &Choice) -> World {
        let mut w = w.clone();
        if let Some(&s) = c.walk.last() {
            w.fighters[c.mover].sq = s;
        }
        let p = w.fighters[c.mover].power;
        match c.play {
            Play::Move(aim) => {
                act(&mut w, c.mover, &p, &aim, 0);
            }
            Play::Special { level, aim } => {
                let sp = special_of(&w, c.mover, level);
                act_special(&mut w, c.mover, sp, &aim, &ctx.special);
            }
            Play::Nobody => {
                act(&mut w, c.mover, &p, &Aim::nobody(), 0);
            }
        }
        give_way(&mut w);
        w
    }

    fn decide_with(w: &World, side: u8, ctx: &BrainCtx, seed: u64) -> Choice {
        decide(w, side, ctx, &mut Generator::new(seed))
    }

    #[test]
    fn takes_the_push_off() {
        let w = world(5, &[("BASS TRUMPET", 0, (1, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        let ctx = ctx(Vec::new());
        for seed in 0..8 {
            let c = decide_with(&w, 0, &ctx, seed);
            assert!(play_out(&w, &ctx, &c).fighters[1].out, "{c:?}");
            assert!(c.value > 900.0, "{c:?}");
        }
    }

    #[test]
    fn saves_a_teammate_on_an_edge() {
        // Walks it in: the teetering teammate steps off the edge (no out is on).
        let w = world(
            7,
            &[
                ("BASS TRUMPET", 0, (2, 1)),
                ("BASS TRUMPET", 0, (0, 3)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 1, (3, 3)),
            ],
        );
        let ctx = ctx(Vec::new());
        for seed in 0..8 {
            let c = decide_with(&w, 0, &ctx, seed);
            let after = play_out(&w, &ctx, &c);
            assert!(!after.fighters[1].out && !after.teetering(1), "{c:?}");
            assert!(after.fighters.iter().all(|f| !f.out), "{c:?}");
        }
        // Hooks it back: the teammate is rooted, so the Ophicleide pulls it in.
        let mut w = world(
            7,
            &[
                ("OPHICLEIDE", 0, (3, 3)),
                ("OPHICLEIDE", 0, (0, 3)),
                ("OPHICLEIDE", 1, (3, 1)),
                ("OPHICLEIDE", 1, (4, 2)),
            ],
        );
        w.fighters[1].rooted = true;
        for seed in 0..8 {
            let c = decide_with(&w, 0, &ctx, seed);
            assert_eq!(c.mover, 0, "{c:?}");
            assert!(matches!(c.play, Play::Move(_)), "{c:?}");
            let after = play_out(&w, &ctx, &c);
            assert!(!after.fighters[1].out && !after.teetering(1), "{c:?}");
        }
    }

    #[test]
    fn walks_off_a_crack() {
        let mut w = world(5, &[("BASS TRUMPET", 0, (2, 2)), ("BASS TRUMPET", 1, (2, 0))]);
        w.turn = 4;
        w.cracks.push(Crack {
            sq: sq(2, 2),
            falls_turn: 4,
        });
        let ctx = ctx(Vec::new());
        for seed in 0..8 {
            let c = decide_with(&w, 0, &ctx, seed);
            assert!(!c.walk.is_empty(), "{c:?}");
            let after = play_out(&w, &ctx, &c);
            assert!(!after.fighters[0].out, "{c:?}");
            assert!(after.holes.contains(&sq(2, 2)));
        }
    }

    /// A Trombone over a rooted light teammate (a Soprillo, whose spin reaches nobody) and an enemy, all down column 3: its pierce moves both.
    fn column(enemy: &str) -> World {
        let mut w = world(
            7,
            &[("TROMBONE", 0, (3, 1)), ("SOPRILLO SAX", 0, (3, 3)), (enemy, 1, (3, 5))],
        );
        w.fighters[1].rooted = true;
        w
    }

    #[test]
    fn avoids_pushing_a_friend_off_for_nothing() {
        // Piercing down column 3 leaves the enemy teetering but drives the light teammate as far towards the edge:
        // even with no caution at all, the brain does not push through its friend for that.
        let w = column("BASS TRUMPET");
        let mut ctx = ctx(Vec::new());
        ctx.caution = 0.0;
        for seed in 0..8 {
            let c = decide_with(&w, 0, &ctx, seed);
            let after = play_out(&w, &ctx, &c);
            assert_eq!(after.fighters[1].sq, sq(3, 3), "{c:?}");
            assert!(!after.fighters[1].out);
        }
    }

    #[test]
    fn takes_friendly_fire_when_enemy_loses_more() {
        // The same pierce puts a light enemy out: worth moving the teammate for.
        let w = column("TRUMPET");
        let ctx = ctx(Vec::new());
        for seed in 0..8 {
            let c = decide_with(&w, 0, &ctx, seed);
            let after = play_out(&w, &ctx, &c);
            assert!(after.fighters[2].out, "{c:?}");
            assert_ne!(after.fighters[1].sq, sq(3, 3), "{c:?}");
            assert!(!after.fighters[1].out);
            assert!(c.value > 900.0);
        }
    }

    #[test]
    fn uses_special_when_worth_more() {
        // The Bass Clarinet's own shove sends 1, its SLAP TONGUE 3: only the special puts the enemy out.
        let w = world(7, &[("BASS CLARINET", 0, (3, 3)), ("BASS TRUMPET", 1, (4, 3))]);
        let with = ctx(vec![(0, Level::Lv2)]);
        for seed in 0..8 {
            let c = decide_with(&w, 0, &with, seed);
            assert!(matches!(c.play, Play::Special { level: Level::Lv2, .. }), "{c:?}");
            assert!(play_out(&w, &with, &c).fighters[1].out, "{c:?}");
        }
        let without = ctx(Vec::new());
        let c = decide_with(&w, 0, &without, 0);
        assert!(matches!(c.play, Play::Move(_)), "{c:?}");
        assert!(!play_out(&w, &without, &c).fighters[1].out);
    }

    #[test]
    fn squad_shares_the_holders_specials() {
        // The set is held by the squad's first fighter; the one next to the enemy fires it.
        let w = world(
            7,
            &[
                ("BASS CLARINET", 0, (0, 0)),
                ("BASS CLARINET", 0, (3, 3)),
                ("BASS TRUMPET", 1, (4, 3)),
            ],
        );
        let ctx = ctx(vec![(0, Level::Lv2)]);
        let c = decide_with(&w, 0, &ctx, 3);
        assert_eq!(c.mover, 1, "{c:?}");
        assert!(matches!(c.play, Play::Special { level: Level::Lv2, .. }), "{c:?}");
        assert!(play_out(&w, &ctx, &c).fighters[2].out);
        // A mixed pair's partner of another instrument does not fire it: only the holder does, and the enemy stays in.
        let w = world(
            7,
            &[
                ("BASS TRUMPET", 0, (0, 0)),
                ("BASS CLARINET", 0, (3, 3)),
                ("BASS TRUMPET", 1, (4, 3)),
            ],
        );
        for seed in 0..8 {
            let c = decide_with(&w, 0, &ctx, seed);
            assert!(c.mover == 0 || !matches!(c.play, Play::Special { .. }), "{c:?}");
            assert!(!play_out(&w, &ctx, &c).fighters[2].out, "{c:?}");
        }
    }

    #[test]
    fn free_for_all_goes_for_the_leader() {
        // Two equal pushes off, one at each side: it takes the one at the fighter that has put out the most.
        let mut w = world(
            7,
            &[
                ("BASS TRUMPET", 0, (3, 3)),
                ("BASS TRUMPET", 1, (5, 3)),
                ("BASS TRUMPET", 2, (1, 3)),
            ],
        );
        w.fighters[2].outs = 5;
        let mut ctx = ctx(Vec::new());
        ctx.ffa = true;
        for seed in 0..16 {
            let c = decide_with(&w, 0, &ctx, seed);
            let after = play_out(&w, &ctx, &c);
            assert!(after.fighters[2].out && !after.fighters[1].out, "{c:?}");
        }
        // With no leader, the seed picks between them.
        w.fighters[2].outs = 0;
        let picks: std::collections::BTreeSet<bool> = (0..16)
            .map(|seed| {
                let c = decide_with(&w, 0, &ctx, seed);
                play_out(&w, &ctx, &c).fighters[2].out
            })
            .collect();
        assert_eq!(picks.len(), 2);
    }

    #[test]
    fn boxed_in_mover_pushes_at_nobody() {
        // Holes and a wall all round and nobody in reach: it stays and pushes at nobody.
        let mut w = world(7, &[("BASS CLARINET", 0, (3, 3)), ("BASS TRUMPET", 1, (6, 0))]);
        for (c, r) in [(2, 2), (3, 2), (4, 2), (2, 3), (4, 3), (2, 4), (3, 4)] {
            w.holes.insert(sq(c, r));
        }
        w.walls.push(WallRun {
            sqs: vec![sq(4, 4)],
            until: 9.0,
        });
        let c = decide_with(&w, 0, &ctx(vec![(0, Level::Lv2)]), 1);
        assert_eq!((c.mover, c.walk.clone(), c.play), (0, Vec::new(), Play::Nobody));
    }

    #[test]
    fn rewind_only_without_walking() {
        // The Turntables' teammate was pushed off on the other side's turn: REWIND brings it back, from where the
        // mover stands (ruling 20).
        let now = {
            let mut w = world(
                7,
                &[
                    ("TURNTABLES", 0, (3, 3)),
                    ("TURNTABLES", 0, (0, 2)),
                    ("BASS TRUMPET", 1, (5, 1)),
                ],
            );
            w.fighters[1].out = true;
            w
        };
        let mut before = now.clone();
        before.fighters[1].out = false;
        before.fighters[1].sq = sq(2, 2);
        let mut ctx = ctx(vec![(0, Level::Lv3)]);
        ctx.special.before_enemy_turn = Some(&before);
        for seed in 0..16 {
            let c = decide(&now, 0, &ctx, &mut Generator::new(seed));
            assert!(matches!(c.play, Play::Special { level: Level::Lv3, .. }), "{c:?}");
            assert!(c.walk.is_empty(), "{c:?}");
            assert!(!play_out(&now, &ctx, &c).fighters[1].out);
        }
    }

    #[test]
    fn cracks_give_way_on_their_turn() {
        let mut w = world(5, &[("BASS TRUMPET", 0, (2, 2)), ("BASS TRUMPET", 1, (1, 1))]);
        w.turn = 4;
        w.cracks.push(Crack {
            sq: sq(2, 2),
            falls_turn: 4,
        });
        w.cracks.push(Crack {
            sq: sq(1, 1),
            falls_turn: 5,
        });
        give_way(&mut w);
        assert!(w.fighters[0].out && !w.fighters[1].out);
        assert_eq!(w.holes.iter().copied().collect::<Vec<_>>(), vec![sq(2, 2)]);
        assert_eq!(w.cracks.len(), 1);
    }

    #[test]
    fn same_rng_same_choice() {
        let w = world(
            7,
            &[
                ("TROMBONE", 0, (1, 1)),
                ("TROMBONE", 0, (2, 4)),
                ("TROMBONE", 1, (4, 2)),
                ("TROMBONE", 1, (5, 5)),
            ],
        );
        let ctx = ctx(vec![(0, Level::Lv2), (0, Level::Lv3)]);
        let (mut a, mut b) = (Generator::new(42), Generator::new(42));
        assert_eq!(decide(&w, 0, &ctx, &mut a), decide(&w, 0, &ctx, &mut b));
        let (x, y) = (a.random(), b.random());
        assert_eq!(x, y);
        // The seed is drawn from: the generator is not left where it started.
        assert_ne!(x, Generator::new(42).random());
    }
}
