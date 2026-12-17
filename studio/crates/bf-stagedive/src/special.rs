//! Specials: LV2, LV3 and LOW, and their further pushes (design 5.8, Appendix B).
//!
//! A special is a form (its shape on the stage) and, for 18 of the 147, a rule of its own. "Its own move" is the
//! fighter's power through [`aims`] and [`act`]. LOW adds 1 to every square count a form sends; an own rule's own
//! numbers (LIGHTS OUT's 3, 33 CENTIMETRES' 2) are final. Size counts on every push, as for powers. A form's further
//! pushes land on later eighths of the turn's second bar (`slot` 2 and 4, or 0 to 3 for many pushes); a Drop's
//! `Marked` event carries slot 0 and the match times it at the turn's start.

use crate::kit::{Form, Level, Own, Power, RowRule, Shape, Size, Special};
use crate::power::{
    Aim, Event, What, act, aims, at_fighter, chain_row, crack_on, dist, fan, first_in, nobody, push, raise_wall, round,
    slide_events, wall_can_stand,
};
use crate::stage::{Dir, Sq};
use crate::world::{Guard, MoveEnd, Moved, Push, World, slide};
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// What a special needs to know beyond the stage.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpecialCtx<'a> {
    /// The last special the other side fired, with the power of the fighter that fired it (for IDENTITY CRISIS).
    pub enemy_last: Option<(&'static Special, Power)>,
    /// The stage as it stood before the other side's last turn (for REWIND).
    pub before_enemy_turn: Option<&'a World>,
    /// A Free For All: every other fighter is an enemy and the whole side is the fighter itself.
    pub ffa: bool,
}

/// The special to fire and the power for "its own move": IDENTITY CRISIS becomes the other side's last special
/// (its form and own rule, with that fighter's power), or its own push twice when there is none (or it was a copy).
fn resolve(world: &World, f: usize, sp: &Special, ctx: &SpecialCtx) -> (Special, Power) {
    let own = world.fighters[f].power;
    if sp.own != Own::CopyLast {
        return (*sp, own);
    }
    match ctx.enemy_last {
        Some((last, p)) if last.own != Own::CopyLast => (
            Special {
                form: last.form,
                own: last.own,
                ..*sp
            },
            p,
        ),
        _ => (
            Special {
                form: Form::TwoPushes,
                own: Own::None,
                ..*sp
            },
            own,
        ),
    }
}

/// The fighters still in that are `f`'s enemies: the other sides', or every other fighter in a Free For All.
fn enemies(world: &World, f: usize, ffa: bool) -> Vec<usize> {
    let side = world.fighters[f].side;
    (0..world.fighters.len())
        .filter(|&i| i != f && !world.fighters[i].out && (ffa || world.fighters[i].side != side))
        .collect()
}

/// `f`'s whole side still in, `f` included: just `f` in a Free For All.
fn own_side(world: &World, f: usize, ffa: bool) -> Vec<usize> {
    if ffa {
        return vec![f];
    }
    let side = world.fighters[f].side;
    (0..world.fighters.len())
        .filter(|&i| world.fighters[i].side == side && !world.fighters[i].out)
        .collect()
}

/// The aims that reach someone (the push at nobody left out).
fn hits(aims: Vec<Aim>) -> Vec<Aim> {
    aims.into_iter().filter(|a| !a.is_nobody()).collect()
}

/// Many pushes: the power's own move as a single push of 1 (no rest, no taps).
fn many(p: &Power) -> Power {
    Power {
        sends: 1,
        rested: 1,
        taps: 1,
        ..*p
    }
}

/// The Chain form: the power's reach as a Chain whose last one flies 3.
fn chain(p: &Power) -> Power {
    Power {
        shape: Shape::Chain,
        sends: 3,
        taps: 1,
        rule: RowRule::None,
        ..*p
    }
}

/// The Sticky form: the power's reach as a Sticky that pops 3.
fn sticky(p: &Power) -> Power {
    Power {
        shape: Shape::Sticky,
        sends: 3,
        taps: 1,
        rule: RowRule::None,
        ..*p
    }
}

/// The squares of the stage from 1 to `reach` (Chebyshev) from `me`, row by row from the back.
fn squares_within(world: &World, me: Sq, reach: i8) -> Vec<Sq> {
    let mut out = Vec::new();
    for r in me.r - reach..=me.r + reach {
        for c in me.c - reach..=me.c + reach {
            let s = Sq::new(c, r);
            if s != me && world.stage.on(s) {
                out.push(s);
            }
        }
    }
    out
}

/// Whether a Drop can mark the square: on the stage within 4, not a wall square, and for the Tenor Sax's leap not a
/// hole either.
fn can_mark(world: &World, me: Sq, s: Sq, leap: bool) -> bool {
    world.stage.on(s) && (1..=4).contains(&dist(me, s)) && !world.wall_at(s) && !(leap && world.holes.contains(&s))
}

/// The fighters `f`'s own power could reach from where it stands, by index.
fn reached(world: &World, f: usize, p: &Power) -> BTreeSet<usize> {
    let me = world.fighters[f].sq;
    let mut out = BTreeSet::new();
    for aim in hits(aims(world, f, p)) {
        out.extend(aim.target);
        match p.shape {
            Shape::Stomp => out.extend(round(world, f, me, p.reach)),
            Shape::Spin => out.extend(round(world, f, me, 1)),
            Shape::Lob => out.extend(aim.sq.map(|s| round(world, f, s, 1)).unwrap_or_default()),
            Shape::Fan => {
                for l in fan(aim.dir.unwrap_or(Dir::N)) {
                    out.extend(first_in(world, me, l, p.reach));
                }
            }
            Shape::Pierce => {
                let line = crate::power::line(world, me, aim.dir.unwrap_or(Dir::N), p.reach);
                out.extend(line.into_iter().filter_map(|s| world.at(s)));
            }
            Shape::Chain => out.extend(chain_row(world, me, aim.dir.unwrap_or(Dir::N), p.reach)),
            _ => {}
        }
    }
    out.remove(&f);
    out
}

/// The stage with its walls taken down, for a reach that ignores them.
fn without_walls(world: &World) -> World {
    let mut open = world.clone();
    open.walls.clear();
    open
}

/// The first fighter within `reach` along `dir`, walls ignored.
fn first_through_walls(world: &World, me: Sq, dir: Dir, reach: u8) -> Option<usize> {
    let mut s = me;
    for _ in 0..reach {
        s = s + dir;
        if !world.stage.on(s) {
            return None;
        }
        if let Some(t) = world.at(s) {
            return Some(t);
        }
    }
    None
}

/// The FOG BANK's column: the middle one of an odd stage; on an even one the middle column on its side's half (in a
/// Free For All, the half it stands in).
fn fog_column(world: &World, f: usize, ffa: bool) -> i8 {
    let n = world.stage.n as i8;
    if n % 2 == 1 {
        return (n - 1) / 2;
    }
    let me = &world.fighters[f];
    let left = if ffa { me.sq.c < n / 2 } else { me.side == 0 };
    if left { n / 2 - 1 } else { n / 2 }
}

/// The squares of the FOG BANK's column a wall can stand on.
fn fog_squares(world: &World, f: usize, ffa: bool) -> Vec<Sq> {
    let c = fog_column(world, f, ffa);
    (0..world.stage.n as i8)
        .map(|r| Sq::new(c, r))
        .filter(|&s| wall_can_stand(world, s))
        .collect()
}

/// The fighters of `f`'s side REWIND would put back: those in before the other side's last turn that now stand
/// elsewhere or are out.
fn rewind_who(world: &World, f: usize, ctx: &SpecialCtx) -> Vec<usize> {
    let Some(before) = ctx.before_enemy_turn else {
        return Vec::new();
    };
    let side: Vec<usize> = if ctx.ffa {
        vec![f]
    } else {
        let s = world.fighters[f].side;
        (0..world.fighters.len())
            .filter(|&i| world.fighters[i].side == s)
            .collect()
    };
    side.into_iter()
        .filter(|&i| {
            let (was, now) = (&before.fighters[i], &world.fighters[i]);
            !was.out && (now.out || now.sq != was.sq)
        })
        .collect()
}

/// The free square nearest to `s` (Chebyshev, ties by square order), `s` itself when free.
fn nearest_free(world: &World, s: Sq) -> Option<Sq> {
    let n = world.stage.n as i8;
    (0..n).find_map(|d| {
        let mut ring: Vec<Sq> = (s.r - d..=s.r + d)
            .flat_map(|r| (s.c - d..=s.c + d).map(move |c| Sq::new(c, r)))
            .filter(|&q| dist(q, s) == d && world.free(q))
            .collect();
        ring.sort();
        ring.first().copied()
    })
}

/// Every aim fighter `f`'s special `sp` offers from where it stands; empty when it is not offered. Forms that push
/// are offered only at someone they reach; a Guard always (it braces); a Freeze that roots every enemy while one is
/// in; a FOG BANK while its column has a square to stand on; tricks only with something to work on.
pub fn special_aims(world: &World, f: usize, sp: &Special, ctx: &SpecialCtx) -> Vec<Aim> {
    let (sp, p) = resolve(world, f, sp, ctx);
    let me = world.fighters[f].sq;
    let anyone = |s: Sq, r: u8| !round(world, f, s, r).is_empty();
    match sp.form {
        Form::TwoPushes | Form::ThreePushes => hits(aims(world, f, &p)),
        Form::ManyPushes => hits(aims(world, f, &many(&p))),
        Form::BigRing => squares_within(world, me, 4)
            .into_iter()
            .filter(|&s| anyone(s, 2))
            .map(Aim::at)
            .collect(),
        Form::Line => [Dir::E, Dir::S]
            .into_iter()
            .filter(|d| {
                (0..world.fighters.len()).any(|i| {
                    let s = world.fighters[i].sq;
                    i != f && !world.fighters[i].out && if d.dc != 0 { s.r == me.r } else { s.c == me.c }
                })
            })
            .map(along)
            .collect(),
        Form::Wave => Dir::STRAIGHT
            .into_iter()
            .filter(|&d| !in_front(world, f, d).is_empty())
            .map(along)
            .collect(),
        Form::EveryEnemy | Form::Swarm => {
            if enemies(world, f, ctx.ffa).is_empty() {
                Vec::new()
            } else {
                vec![Aim::at(me)]
            }
        }
        Form::Drop => {
            let leap = sp.own == Own::Leap;
            squares_within(world, me, 4)
                .into_iter()
                .filter(|&s| can_mark(world, me, s, leap) && (world.at(s).is_some() || anyone(s, 1)))
                .map(Aim::at)
                .collect()
        }
        Form::Giant => {
            let open;
            let w = if sp.own == Own::ThroughWalls {
                open = without_walls(world);
                &open
            } else {
                world
            };
            reached(w, f, &p).into_iter().map(|t| at_fighter(world, t)).collect()
        }
        Form::BigFan => Dir::STRAIGHT
            .into_iter()
            .filter(|&d| !fan_targets(world, f, &p, d).is_empty())
            .map(along)
            .collect(),
        Form::Chain => hits(aims(world, f, &chain(&p))),
        Form::Sticky => hits(aims(world, f, &sticky(&p))),
        Form::Guard => aims(world, f, &p),
        Form::Freeze => {
            if sp.own == Own::FreezeAllEnemies && !enemies(world, f, ctx.ffa).is_empty() {
                aims(world, f, &p)
            } else {
                hits(aims(world, f, &p))
            }
        }
        Form::Wall => {
            if fog_squares(world, f, ctx.ffa).is_empty() {
                Vec::new()
            } else {
                vec![Aim {
                    dir: Some(Dir::S),
                    ..Aim::at(Sq::new(fog_column(world, f, ctx.ffa), 0))
                }]
            }
        }
        Form::Trick => trick_aims(world, f, &sp, &p, ctx),
    }
}

/// A trick's aims (IDENTITY CRISIS is resolved before this).
fn trick_aims(world: &World, f: usize, sp: &Special, p: &Power, ctx: &SpecialCtx) -> Vec<Aim> {
    let me = world.fighters[f].sq;
    match sp.own {
        Own::LightsOut => enemies(world, f, ctx.ffa)
            .into_iter()
            .flat_map(|t| {
                Dir::STRAIGHT.into_iter().map(move |d| Aim {
                    dir: Some(d),
                    ..at_fighter(world, t)
                })
            })
            .collect(),
        Own::Unstoppable => Dir::STRAIGHT
            .into_iter()
            .filter_map(|d| first_through_walls(world, me, d, p.reach).map(|t| Aim::line(d, t)))
            .collect(),
        Own::Rewind => {
            if rewind_who(world, f, ctx).is_empty() {
                Vec::new()
            } else {
                vec![Aim::at(me)]
            }
        }
        _ => hits(aims(world, f, p)),
    }
}

/// An aim along a direction only.
fn along(d: Dir) -> Aim {
    Aim {
        dir: Some(d),
        ..Aim::nobody()
    }
}

/// The fighters still in strictly in front of `f` along `d` (friends too), farthest first, ties by index.
fn in_front(world: &World, f: usize, d: Dir) -> Vec<usize> {
    let me = world.fighters[f].sq;
    let ahead = |i: usize| {
        let s = world.fighters[i].sq;
        (s.c - me.c) * d.dc + (s.r - me.r) * d.dr
    };
    let mut out: Vec<usize> = (0..world.fighters.len())
        .filter(|&i| i != f && !world.fighters[i].out && ahead(i) > 0)
        .collect();
    out.sort_by_key(|&i| (Reverse(ahead(i)), i));
    out
}

/// The Big fan's five lines facing `d` (perpendicular, diagonal, ahead, diagonal, perpendicular), and the first
/// fighter in each within `max(reach, 3)`.
fn fan_targets(world: &World, f: usize, p: &Power, d: Dir) -> Vec<(usize, Dir)> {
    let me = world.fighters[f].sq;
    let reach = p.reach.max(3);
    [d.ccw().ccw(), d.ccw(), d, d.cw(), d.cw().cw()]
        .into_iter()
        .filter_map(|l| first_in(world, me, l, reach).map(|t| (t, l)))
        .collect()
}

/// Slides the pushes one at a time in the order given (a sweep's farthest first), stopping once the mover `f` is
/// out; a push at nobody when there are none.
fn slide_each(world: &mut World, f: usize, pushes: &[Push]) -> Vec<Event> {
    if pushes.is_empty() {
        return nobody();
    }
    let mut events = Vec::new();
    for p in pushes {
        if world.fighters[f].out {
            break;
        }
        events.extend(slide(world, &[*p]).into_iter().map(|m| Event {
            slot: 0,
            tap: 0,
            what: What::Moved(m),
        }));
    }
    events
}

/// Puts every event on `slot`.
fn at_slot(mut events: Vec<Event>, slot: u8) -> Vec<Event> {
    for e in &mut events {
        e.slot = slot;
    }
    events
}

/// The fighters other than `f` that the events moved (a decoy's slip and a stay do not count), by index.
fn moved_by(events: &[Event], f: usize) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for e in events {
        match &e.what {
            What::Moved(m) | What::Thrown(m) => {
                let went = m.path.len() > 1 || matches!(m.end, MoveEnd::Out { .. });
                if m.who != f && went && m.end != MoveEnd::Decoyed {
                    out.insert(m.who);
                }
            }
            What::Swapped { b, .. } if *b != f => {
                out.insert(*b);
            }
            _ => {}
        }
    }
    out
}

/// Fighter `f` fires its special `sp` at `aim` and returns what happened, in order. Whoever the aim reaches is found
/// again as the world stands now; an aim that reaches nobody now gives a push at nobody. Every real push goes through
/// [`slide`]; the outs and push counts are the match's to keep. Once the mover is out, its act ends.
pub fn act_special(world: &mut World, f: usize, sp: &Special, aim: &Aim, ctx: &SpecialCtx) -> Vec<Event> {
    let (sp, p) = resolve(world, f, sp, ctx);
    let extra = u8::from(sp.level == Level::Low);
    let me = world.fighters[f].sq;
    let mut events = match sp.form {
        Form::TwoPushes => repeat(world, f, &p, aim, extra, 2, 2),
        Form::ThreePushes => repeat(world, f, &p, aim, extra, 3, 2),
        Form::ManyPushes => repeat(world, f, &many(&p), aim, extra, 4, 1),
        Form::BigRing => match aim.sq.filter(|&s| world.stage.on(s) && (1..=4).contains(&dist(me, s))) {
            Some(centre) => {
                let mut ring = round(world, f, centre, 2);
                ring.sort_by_key(|&t| (Reverse(dist(centre, world.fighters[t].sq)), t));
                let pushes: Vec<Push> = ring
                    .into_iter()
                    .filter_map(|t| Some(push(world, t, f, Dir::of(centre, world.fighters[t].sq)?, 1 + extra)))
                    .collect();
                slide_each(world, f, &pushes)
            }
            None => nobody(),
        },
        Form::Line => match aim.dir {
            Some(d) => {
                let row = d.dc != 0;
                let mut on: Vec<usize> = (0..world.fighters.len())
                    .filter(|&i| {
                        let s = world.fighters[i].sq;
                        i != f && !world.fighters[i].out && if row { s.r == me.r } else { s.c == me.c }
                    })
                    .collect();
                on.sort_by_key(|&i| (Reverse(dist(me, world.fighters[i].sq)), i));
                let pushes: Vec<Push> = on
                    .into_iter()
                    .filter_map(|t| {
                        let away = Dir::of(me, world.fighters[t].sq)?;
                        Some(Push {
                            through_walls: true,
                            ..push(world, t, f, away, 1 + extra)
                        })
                    })
                    .collect();
                slide_each(world, f, &pushes)
            }
            None => nobody(),
        },
        Form::Wave => match aim.dir {
            Some(d) => {
                let pushes: Vec<Push> = in_front(world, f, d)
                    .into_iter()
                    .map(|t| push(world, t, f, d, 1 + extra))
                    .collect();
                slide_each(world, f, &pushes)
            }
            None => nobody(),
        },
        Form::EveryEnemy | Form::Swarm => {
            let mut hit = enemies(world, f, ctx.ffa);
            if sp.form == Form::Swarm {
                hit.sort_by_key(|&t| (dist(me, world.fighters[t].sq), t));
                hit.truncate(3);
            }
            let pushes: Vec<Push> = hit
                .into_iter()
                .filter_map(|t| Some(push(world, t, f, Dir::of(me, world.fighters[t].sq)?, 1 + extra)))
                .collect();
            slide_events(world, &pushes, 0)
        }
        Form::Drop => act_drop(world, f, &sp, aim, extra, ctx),
        Form::Giant => {
            let through = sp.own == Own::ThroughWalls;
            let reach = if through {
                reached(&without_walls(world), f, &p)
            } else {
                reached(world, f, &p)
            };
            let mut events = match aim.target.filter(|t| reach.contains(t)) {
                Some(t) => match Dir::of(me, world.fighters[t].sq) {
                    Some(away) => {
                        let shove = Push {
                            through_walls: through,
                            ..push(world, t, f, away, p.sends + 2 + extra)
                        };
                        slide_events(world, &[shove], 0)
                    }
                    None => nobody(),
                },
                None => nobody(),
            };
            // Ruling 21: a Giant is its own push made bigger, so the Bass Clarinet's endpin braces it after, as
            // after its own move, unless it is out or walked this turn (ruling 29).
            if p.rule == RowRule::Endpin && !world.fighters[f].out && !world.fighters[f].walked {
                world.fighters[f].guard = Guard::Brace;
                events.push(Event {
                    slot: 0,
                    tap: 0,
                    what: What::Guarded(vec![f]),
                });
            }
            events
        }
        Form::BigFan => match aim.dir {
            Some(d) => {
                let pushes: Vec<Push> = fan_targets(world, f, &p, d)
                    .into_iter()
                    .map(|(t, l)| push(world, t, f, l, 1 + extra))
                    .collect();
                slide_events(world, &pushes, 0)
            }
            None => nobody(),
        },
        Form::Chain => act(world, f, &chain(&p), aim, extra),
        Form::Sticky => act(world, f, &sticky(&p), aim, extra),
        Form::Guard => {
            let (who, guard) = match sp.own {
                Own::GuardSide => (own_side(world, f, ctx.ffa), Guard::Brace),
                Own::DecoySkin => (vec![f], Guard::Decoy),
                Own::Bounce => (vec![f], Guard::Bounce),
                _ => (vec![f], Guard::Brace),
            };
            for &i in &who {
                world.fighters[i].guard = guard;
            }
            let mut events = vec![Event {
                slot: 0,
                tap: 0,
                what: What::Guarded(who),
            }];
            events.extend(act(world, f, &p, aim, extra));
            events
        }
        Form::Freeze => {
            let mut events = act(world, f, &p, aim, extra);
            let mut hit = moved_by(&events, f);
            for e in &events {
                if let What::Cracked(cracked) = &e.what {
                    hit.extend(cracked.iter().filter_map(|&s| world.at(s)).filter(|&t| t != f));
                }
            }
            if sp.own == Own::FreezeAllEnemies {
                hit.extend(enemies(world, f, ctx.ffa));
            }
            let rooted: Vec<usize> = hit.into_iter().filter(|&t| !world.fighters[t].out).collect();
            for &t in &rooted {
                world.fighters[t].rooted = true;
            }
            if !rooted.is_empty() {
                events.push(Event {
                    slot: 0,
                    tap: 0,
                    what: What::Rooted(rooted),
                });
            }
            events
        }
        Form::Wall => {
            let sqs = fog_squares(world, f, ctx.ffa);
            if aim.is_nobody() || sqs.is_empty() {
                nobody()
            } else {
                let column = sqs[0].c;
                let mut spared: Vec<usize> = (0..world.fighters.len())
                    .filter(|&i| world.fighters[i].sq.c == column)
                    .collect();
                spared.push(f);
                raise_wall(world, f, sqs, 1 + extra, &spared)
            }
        }
        Form::Trick => act_trick(world, f, &sp, &p, aim, extra, ctx),
    };
    if matches!(sp.own, Own::WeakenHit | Own::WeakenMoved) {
        let weak: Vec<usize> = moved_by(&events, f)
            .into_iter()
            .filter(|&t| !world.fighters[t].out)
            .collect();
        for &t in &weak {
            world.fighters[t].weakened = true;
        }
        if !weak.is_empty() {
            let slot = events.last().map_or(0, |e| e.slot);
            events.push(Event {
                slot,
                tap: 0,
                what: What::Weakened(weak),
            });
        }
    }
    events
}

/// Its own move `times` times at the same aim, on slots `0, step, 2 * step, ...`, each found again as the world
/// stands. A Crack's repeat runs on along its line past the last square the special cracked (Ruling 19). For a
/// Swap, Wall, Crack or Spin a repeat that does nothing (its aim no longer legal, or no square left) is skipped.
fn repeat(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8, times: u8, step: u8) -> Vec<Event> {
    let board = matches!(p.shape, Shape::Swap | Shape::Wall | Shape::Crack | Shape::Spin);
    let mut events = Vec::new();
    let mut last_cracked = None;
    for k in 0..times {
        if world.fighters[f].out {
            break;
        }
        let done = match last_cracked {
            Some(last) if p.shape == Shape::Crack => crack_on(world, f, p, aim, last),
            _ => act(world, f, p, aim, extra),
        };
        if let Some(s) = done.iter().rev().find_map(|e| match &e.what {
            What::Cracked(sqs) => sqs.last().copied(),
            _ => None,
        }) {
            last_cracked = Some(s);
        }
        if k > 0 && board && done.iter().all(|e| e.what == What::Nobody) {
            continue;
        }
        events.extend(at_slot(done, k * step));
    }
    events
}

/// A Drop: the marked squares (the aimed one, then for DOUBLE KICK and 1812 OVERTURE the squares of the enemies
/// nearest an open edge not yet marked, ties by index) in one `Marked` event; then a drop on each, on slots 0, 2
/// and 4: the eight round it go `1` outward, then the fighter on it `3` away from the dropper. The Tenor Sax then
/// lands on its mark when it is free.
fn act_drop(world: &mut World, f: usize, sp: &Special, aim: &Aim, extra: u8, ctx: &SpecialCtx) -> Vec<Event> {
    let me = world.fighters[f].sq;
    let leap = sp.own == Own::Leap;
    let Some(mark) = aim.sq.filter(|&s| can_mark(world, me, s, leap)) else {
        return nobody();
    };
    let more = match sp.own {
        Own::TwoDrops => 1,
        Own::ThreeDrops => 2,
        _ => 0,
    };
    let mut marks = vec![mark];
    let mut by_edge = enemies(world, f, ctx.ffa);
    by_edge.sort_by_key(|&t| (world.stage.edge_dist(world.fighters[t].sq), t));
    for t in by_edge {
        let s = world.fighters[t].sq;
        if marks.len() > more {
            break;
        }
        if !marks.contains(&s) {
            marks.push(s);
        }
    }
    let mut events = vec![Event {
        slot: 0,
        tap: 0,
        what: What::Marked(marks.clone()),
    }];
    for (k, &m) in marks.iter().enumerate() {
        if world.fighters[f].out {
            break;
        }
        let from = world.fighters[f].sq;
        let ring: Vec<Push> = round(world, f, m, 1)
            .into_iter()
            .filter_map(|t| Some(push(world, t, f, Dir::of(m, world.fighters[t].sq)?, 1 + extra)))
            .collect();
        let mut drop = if ring.is_empty() {
            Vec::new()
        } else {
            slide_events(world, &ring, 0)
        };
        if !world.fighters[f].out
            && let (Some(t), Some(away)) = (world.at(m).filter(|&t| t != f), Dir::of(from, m))
        {
            let hit = push(world, t, f, away, 3 + extra);
            drop.extend(slide_events(world, &[hit], 0));
        }
        if drop.is_empty() {
            drop = nobody();
        }
        events.extend(at_slot(drop, 2 * k as u8));
    }
    if leap && !world.fighters[f].out && world.free(mark) {
        let from = world.fighters[f].sq;
        world.fighters[f].sq = mark;
        events.push(Event {
            slot: 0,
            tap: 0,
            what: What::Leapt(Moved {
                who: f,
                path: vec![from, mark],
                end: MoveEnd::Stopped,
            }),
        });
    }
    events
}

/// A trick's act (IDENTITY CRISIS is resolved before this).
fn act_trick(
    world: &mut World,
    f: usize,
    sp: &Special,
    p: &Power,
    aim: &Aim,
    extra: u8,
    ctx: &SpecialCtx,
) -> Vec<Event> {
    let me = world.fighters[f].sq;
    match sp.own {
        Own::LightsOut => {
            let foes = enemies(world, f, ctx.ffa);
            match (aim.target.filter(|t| foes.contains(t)), aim.dir) {
                (Some(t), Some(d)) => {
                    let shove = push(world, t, f, d, 3);
                    slide_events(world, &[shove], 0)
                }
                _ => nobody(),
            }
        }
        Own::Unstoppable => match aim
            .dir
            .and_then(|d| Some((d, first_through_walls(world, me, d, p.reach)?)))
        {
            Some((d, t)) => {
                let shove = Push {
                    unstoppable: true,
                    ..push(world, t, f, d, 2)
                };
                slide_events(world, &[shove], 0)
            }
            None => nobody(),
        },
        Own::MakeLight => {
            let mut events = act(world, f, p, aim, extra);
            let light: Vec<usize> = moved_by(&events, f).into_iter().collect();
            for &t in &light {
                world.fighters[t].size = Size::Light;
            }
            if !light.is_empty() {
                events.push(Event {
                    slot: 0,
                    tap: 0,
                    what: What::MadeLight(light),
                });
            }
            events
        }
        Own::Rewind => act_rewind(world, f, ctx),
        _ => repeat(world, f, p, aim, extra, 2, 2),
    }
}

/// REWIND: the side's fighters that the other side's last turn moved or put out go back to where they stood before
/// it, a fallen one climbing back on; one whose square is taken goes to the nearest free square. All are lifted
/// first, then put down by index.
fn act_rewind(world: &mut World, f: usize, ctx: &SpecialCtx) -> Vec<Event> {
    let (who, Some(before)) = (rewind_who(world, f, ctx), ctx.before_enemy_turn) else {
        return nobody();
    };
    if who.is_empty() {
        return nobody();
    }
    let was: Vec<(Sq, bool)> = who
        .iter()
        .map(|&i| (world.fighters[i].sq, world.fighters[i].out))
        .collect();
    for &i in &who {
        world.fighters[i].out = true;
    }
    let mut back = Vec::new();
    for (&i, &(from, out)) in who.iter().zip(&was) {
        match nearest_free(world, before.fighters[i].sq) {
            Some(to) => {
                world.fighters[i].sq = to;
                world.fighters[i].out = false;
                back.push(Moved {
                    who: i,
                    path: vec![from, to],
                    end: MoveEnd::Stopped,
                });
            }
            None => world.fighters[i].out = out,
        }
    }
    vec![Event {
        slot: 0,
        tap: 0,
        what: What::Rewound(back),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::kit;
    use crate::stage::Stage;
    use crate::world::{Crack, FighterState, StickyOn, WallRun};

    /// An `n` by `n` stage with these fighters: roster key, side and square.
    fn world(n: u8, list: &[(&str, u8, (i8, i8))]) -> World {
        let fighters = list
            .iter()
            .map(|&(name, side, (c, r))| FighterState::at_table(side, kit(name).unwrap(), Sq::new(c, r)))
            .collect();
        World::new(Stage { n }, fighters)
    }

    fn sq(c: i8, r: i8) -> Sq {
        Sq::new(c, r)
    }

    fn sqs(list: &[(i8, i8)]) -> Vec<Sq> {
        list.iter().map(|&(c, r)| Sq::new(c, r)).collect()
    }

    fn at(w: &World) -> Vec<Sq> {
        w.fighters.iter().map(|f| f.sq).collect()
    }

    /// A special of this form and rule at LV2 (no LOW square).
    fn lv2(form: Form, own: Own) -> Special {
        Special {
            level: Level::Lv2,
            name: "TEST",
            form,
            own,
        }
    }

    /// The fighter's special of this name.
    fn named(fighter: &str, name: &str) -> &'static Special {
        kit(fighter).unwrap().specials.iter().find(|s| s.name == name).unwrap()
    }

    fn ctx() -> SpecialCtx<'static> {
        SpecialCtx::default()
    }

    fn fire(w: &mut World, f: usize, sp: &Special, aim: &Aim) -> Vec<Event> {
        act_special(w, f, sp, aim, &ctx())
    }

    fn dir(d: Dir) -> Aim {
        Aim {
            dir: Some(d),
            ..Aim::nobody()
        }
    }

    fn moved(e: &Event) -> &Moved {
        match &e.what {
            What::Moved(m) | What::Thrown(m) => m,
            other => panic!("not a move: {other:?}"),
        }
    }

    fn slots(events: &[Event]) -> Vec<u8> {
        events.iter().map(|e| e.slot).collect()
    }

    #[test]
    fn two_pushes_on_one_and_two() {
        let sp = lv2(Form::TwoPushes, Own::None);
        let mut w = world(7, &[("BASS TRUMPET", 0, (0, 2)), ("BASS TRUMPET", 1, (1, 2))]);
        assert_eq!(special_aims(&w, 0, &sp, &ctx()), vec![Aim::line(Dir::E, 1)]);
        let events = fire(&mut w, 0, &sp, &Aim::line(Dir::E, 1));
        assert_eq!(slots(&events), vec![0, 2]);
        assert_eq!(moved(&events[0]).path, sqs(&[(1, 2), (2, 2), (3, 2)]));
        assert_eq!(moved(&events[1]).path, sqs(&[(3, 2), (4, 2), (5, 2)]));
        // Nobody in reach: not offered.
        let w = world(7, &[("BASS TRUMPET", 0, (0, 0)), ("BASS TRUMPET", 1, (6, 6))]);
        assert!(special_aims(&w, 0, &lv2(Form::TwoPushes, Own::None), &ctx()).is_empty());
    }

    /// A `Cracked` event of these squares on this slot.
    fn cracked(slot: u8, list: &[(i8, i8)]) -> Event {
        Event {
            slot,
            tap: 0,
            what: What::Cracked(sqs(list)),
        }
    }

    #[test]
    fn crack_repeats_run_on_along_the_line() {
        // Ruling 19: the Sousaphone's DOUBLE TIME cracks the square under the fighter, then the next one along.
        let sp = named("SOUSAPHONE", "DOUBLE TIME");
        let mut w = world(7, &[("SOUSAPHONE", 0, (0, 2)), ("BASS TRUMPET", 1, (2, 2))]);
        w.turn = 3;
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![cracked(0, &[(2, 2)]), cracked(2, &[(3, 2)])]);
        assert_eq!(w.cracks.len(), 2);
        assert!(w.cracks.iter().all(|c| c.falls_turn == 4));

        // The Timpani's CROSS-STICKING: two squares per slot, four in all when the line is long enough.
        let sp = named("TIMPANI", "CROSS-STICKING");
        let mut w = world(7, &[("TIMPANI", 0, (0, 2)), ("BASS TRUMPET", 1, (2, 2))]);
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(
            events,
            vec![cracked(0, &[(2, 2), (3, 2)]), cracked(2, &[(4, 2), (5, 2)])]
        );
        // A hole is passed over, and so is a square already cracked.
        let mut w = world(7, &[("TIMPANI", 0, (0, 2)), ("BASS TRUMPET", 1, (2, 2))]);
        w.holes.insert(sq(4, 2));
        w.cracks.push(Crack {
            sq: sq(5, 2),
            falls_turn: 9,
        });
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![cracked(0, &[(2, 2), (3, 2)]), cracked(2, &[(6, 2)])]);
        // The stage's end cuts the run.
        let mut w = world(7, &[("TIMPANI", 0, (1, 2)), ("BASS TRUMPET", 1, (4, 2))]);
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![cracked(0, &[(4, 2), (5, 2)]), cracked(2, &[(6, 2)])]);
        // A wall square cuts it too: nothing past the wall.
        let mut w = world(7, &[("TIMPANI", 0, (0, 2)), ("BASS TRUMPET", 1, (2, 2))]);
        w.walls.push(WallRun {
            sqs: vec![sq(5, 2)],
            until: 9.0,
        });
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![cracked(0, &[(2, 2), (3, 2)]), cracked(2, &[(4, 2)])]);

        // The Marimba's TREMOLO runs on along `Dir::of(mover, aimed square)`: here south-east.
        let sp = named("MARIMBA", "TREMOLO");
        let mut w = world(7, &[("MARIMBA", 0, (0, 0)), ("BASS TRUMPET", 1, (3, 2))]);
        let aim = at_fighter(&w, 1);
        let events = fire(&mut w, 0, sp, &aim);
        assert_eq!(
            events,
            vec![cracked(0, &[(3, 2)]), cracked(2, &[(4, 3)]), cracked(4, &[(5, 4)])]
        );
    }

    #[test]
    fn crack_repeat_with_no_square_left_gives_no_event() {
        // DOUBLE TIME at the stage's end: the repeat has no square left.
        let sp = named("SOUSAPHONE", "DOUBLE TIME");
        let mut w = world(5, &[("SOUSAPHONE", 0, (1, 2)), ("BASS TRUMPET", 1, (4, 2))]);
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(events, vec![cracked(0, &[(4, 2)])]);
        // TREMOLO against a wall square: the third push has no square left.
        let sp = named("MARIMBA", "TREMOLO");
        let mut w = world(7, &[("MARIMBA", 0, (0, 3)), ("BASS TRUMPET", 1, (4, 3))]);
        w.walls.push(WallRun {
            sqs: vec![sq(6, 3)],
            until: 9.0,
        });
        let aim = at_fighter(&w, 1);
        let events = fire(&mut w, 0, sp, &aim);
        assert_eq!(events, vec![cracked(0, &[(4, 3)]), cracked(2, &[(5, 3)])]);
    }

    #[test]
    fn three_pushes() {
        let sp = named("MELLOPHONE", "HORNS UP");
        let mut w = world(7, &[("MELLOPHONE", 0, (0, 3)), ("BASS TRUMPET", 1, (1, 3))]);
        assert!(special_aims(&w, 0, sp, &ctx()).contains(&Aim::line(Dir::E, 1)));
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(slots(&events), vec![0, 2, 4]);
        assert_eq!(w.fighters[1].sq, sq(6, 3));
        assert!(w.fighters[1].out);
        assert_eq!(
            moved(&events[2]).end,
            MoveEnd::Out {
                over: sq(6, 3),
                hole: false
            }
        );
    }

    #[test]
    fn many_pushes_four_of_one() {
        // The Viola has rested, but many pushes are pushes of 1; the fourth finds nobody left in its reach of 3.
        let sp = named("VIOLA", "MELODY AT LAST");
        let mut w = world(7, &[("VIOLA", 0, (0, 3)), ("BASS TRUMPET", 1, (1, 3))]);
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(slots(&events), vec![0, 1, 2, 3]);
        assert!(events.iter().all(|e| e.tap == 0));
        for e in &events[..3] {
            assert_eq!(moved(e).path.len(), 2);
        }
        assert_eq!(events[3].what, What::Nobody);
        assert_eq!(w.fighters[1].sq, sq(4, 3));
    }

    #[test]
    fn big_ring_outward_within_two() {
        let sp = named("TRUMPET", "FANFARE");
        let mut w = world(
            7,
            &[
                ("TRUMPET", 0, (0, 0)),
                ("BASS TRUMPET", 1, (3, 3)),
                ("BASS TRUMPET", 1, (5, 3)),
                ("BASS TRUMPET", 1, (4, 4)),
                ("BASS TRUMPET", 0, (2, 2)),
                ("BASS TRUMPET", 1, (3, 6)),
                ("BASS TRUMPET", 1, (3, 1)),
                ("BASS TRUMPET", 1, (3, 2)),
            ],
        );
        let aims = special_aims(&w, 0, sp, &ctx());
        assert!(aims.contains(&Aim::at(sq(3, 3))));
        assert!(aims.iter().all(|a| dist(sq(0, 0), a.sq.unwrap()) <= 4));
        fire(&mut w, 0, sp, &Aim::at(sq(3, 3)));
        // The one on the square stays; the two in a row northward both go, the farther first; the friend goes too.
        assert_eq!(
            at(&w),
            sqs(&[(0, 0), (3, 3), (6, 3), (5, 5), (1, 1), (3, 6), (3, 0), (3, 1)])
        );
        // Nobody within 2 of any square within 4: not offered.
        let w = world(8, &[("TRUMPET", 0, (0, 0)), ("BASS TRUMPET", 1, (7, 7))]);
        assert!(special_aims(&w, 0, sp, &ctx()).is_empty());
    }

    #[test]
    fn line_both_ways_through_walls() {
        let sp = named("PICCOLO", "OVER THE BAND");
        let mut w = world(
            7,
            &[
                ("PICCOLO", 0, (3, 3)),
                ("BASS TRUMPET", 1, (1, 3)),
                ("BASS TRUMPET", 1, (5, 3)),
                ("BASS TRUMPET", 1, (6, 3)),
                ("BASS TRUMPET", 1, (3, 5)),
            ],
        );
        w.walls.push(crate::world::WallRun {
            sqs: sqs(&[(2, 3)]),
            until: 9.0,
        });
        let aims = special_aims(&w, 0, sp, &ctx());
        assert_eq!(aims, vec![dir(Dir::E), dir(Dir::S)]);
        let events = fire(&mut w, 0, sp, &dir(Dir::E));
        assert_eq!(moved(&events[0]).who, 3);
        assert!(w.fighters[3].out);
        assert_eq!(at(&w)[..3], sqs(&[(3, 3), (0, 3), (6, 3)])[..]);
        assert_eq!(w.fighters[4].sq, sq(3, 5));
    }

    #[test]
    fn wave_moves_everyone_in_front() {
        let sp = named("ENGLISH HORN", "RIVER OF TUONELA");
        let mut w = world(
            7,
            &[
                ("ENGLISH HORN", 0, (3, 1)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 0, (3, 3)),
                ("BASS TRUMPET", 1, (0, 6)),
                ("BASS TRUMPET", 1, (5, 1)),
                ("BASS TRUMPET", 1, (6, 0)),
            ],
        );
        assert_eq!(special_aims(&w, 0, sp, &ctx()).len(), 4);
        fire(&mut w, 0, sp, &dir(Dir::S));
        assert_eq!(at(&w), sqs(&[(3, 1), (3, 3), (3, 4), (0, 6), (5, 1), (6, 0)]));
        assert!(w.fighters[3].out);
    }

    #[test]
    fn every_enemy_goes_one() {
        let sp = lv2(Form::EveryEnemy, Own::None);
        let mut w = world(
            7,
            &[
                ("BASS TRUMPET", 0, (3, 3)),
                ("BASS TRUMPET", 1, (3, 1)),
                ("BASS TRUMPET", 1, (5, 5)),
                ("BASS TRUMPET", 1, (6, 3)),
                ("BASS TRUMPET", 0, (2, 3)),
            ],
        );
        assert_eq!(special_aims(&w, 0, &sp, &ctx()), vec![Aim::at(sq(3, 3))]);
        fire(&mut w, 0, &sp, &Aim::at(sq(3, 3)));
        assert_eq!(at(&w), sqs(&[(3, 3), (3, 0), (6, 6), (6, 3), (2, 3)]));
        assert!(w.fighters[3].out);
    }

    #[test]
    fn swarm_three_nearest() {
        let sp = named("FLUTE", "SNAKE DANCE");
        let mut w = world(
            7,
            &[
                ("FLUTE", 0, (3, 3)),
                ("BASS TRUMPET", 1, (5, 3)),
                ("BASS TRUMPET", 1, (3, 1)),
                ("BASS TRUMPET", 1, (1, 1)),
                ("BASS TRUMPET", 1, (3, 4)),
                ("BASS TRUMPET", 0, (2, 3)),
            ],
        );
        let aim = special_aims(&w, 0, sp, &ctx());
        assert_eq!(aim, vec![Aim::at(sq(3, 3))]);
        fire(&mut w, 0, sp, &aim[0]);
        assert_eq!(at(&w), sqs(&[(3, 3), (6, 3), (3, 0), (1, 1), (3, 5), (2, 3)]));
    }

    #[test]
    fn drop_three_and_one_round() {
        let sp = lv2(Form::Drop, Own::None);
        let mut w = world(
            7,
            &[
                ("BASS TRUMPET", 0, (3, 0)),
                ("BASS TRUMPET", 1, (3, 3)),
                ("BASS TRUMPET", 1, (4, 4)),
                ("BASS TRUMPET", 1, (2, 3)),
                ("BASS TRUMPET", 1, (5, 3)),
            ],
        );
        let aims = special_aims(&w, 0, &sp, &ctx());
        assert!(aims.contains(&Aim::at(sq(3, 3))));
        assert!(aims.iter().all(|a| (1..=4).contains(&dist(sq(3, 0), a.sq.unwrap()))));
        let events = fire(&mut w, 0, &sp, &Aim::at(sq(3, 3)));
        assert_eq!(
            events[0],
            Event {
                slot: 0,
                tap: 0,
                what: What::Marked(sqs(&[(3, 3)]))
            }
        );
        assert!(events.iter().all(|e| e.slot == 0));
        // The one on the mark goes 3 away from the dropper; the ones round it 1 outward; the one 2 away stays.
        assert_eq!(at(&w), sqs(&[(3, 0), (3, 6), (5, 5), (1, 3), (5, 3)]));
    }

    #[test]
    fn giant_plus_two() {
        let sp = named("BASS CLARINET", "SLAP TONGUE");
        let mut w = world(
            7,
            &[
                ("BASS CLARINET", 0, (1, 3)),
                ("BASS TRUMPET", 1, (2, 3)),
                ("BASS TRUMPET", 1, (3, 5)),
            ],
        );
        let aims = special_aims(&w, 0, sp, &ctx());
        assert_eq!(aims, vec![at_fighter(&w, 1)]);
        fire(&mut w, 0, sp, &aims[0]);
        assert_eq!(w.fighters[1].sq, sq(5, 3));
        assert_eq!(w.fighters[2].sq, sq(3, 5));
    }

    #[test]
    fn giant_on_bass_clarinet_braces_after() {
        // Ruling 21: SLAP TONGUE is the Bass Clarinet's own push made bigger, so its endpin braces it afterwards.
        let sp = named("BASS CLARINET", "SLAP TONGUE");
        let mut w = world(7, &[("BASS CLARINET", 0, (1, 3)), ("BASS TRUMPET", 1, (2, 3))]);
        let aim = at_fighter(&w, 1);
        let events = fire(&mut w, 0, sp, &aim);
        assert_eq!(w.fighters[0].guard, Guard::Brace);
        assert_eq!(events.last().map(|e| &e.what), Some(&What::Guarded(vec![0])));
        // Bounced back off the stage, it is out and nothing braces it.
        let mut w = world(7, &[("BASS CLARINET", 0, (1, 3)), ("BASS TRUMPET", 1, (2, 3))]);
        w.fighters[1].guard = Guard::Bounce;
        let aim = at_fighter(&w, 1);
        let events = fire(&mut w, 0, sp, &aim);
        assert!(w.fighters[0].out);
        assert_eq!(w.fighters[0].guard, Guard::None);
        assert!(!events.iter().any(|e| matches!(e.what, What::Guarded(_))));
        // Ruling 29: on a turn it walked, SLAP TONGUE shoves without planting.
        let mut w = world(7, &[("BASS CLARINET", 0, (1, 3)), ("BASS TRUMPET", 1, (2, 3))]);
        w.fighters[0].walked = true;
        let aim = at_fighter(&w, 1);
        let events = fire(&mut w, 0, sp, &aim);
        assert_eq!(w.fighters[0].guard, Guard::None);
        assert!(!events.iter().any(|e| matches!(e.what, What::Guarded(_))));
        // Another fighter's Giant braces nobody.
        let sp = named("SUB-CONTRABASS SAX", "WORLD RECORD");
        let mut w = world(7, &[("SUB-CONTRABASS SAX", 0, (1, 3)), ("BASS TRUMPET", 1, (2, 3))]);
        let aim = at_fighter(&w, 1);
        fire(&mut w, 0, sp, &aim);
        assert_eq!(w.fighters[0].guard, Guard::None);
    }

    #[test]
    fn big_fan_five_lines() {
        let sp = named("FLUGELHORN", "FEATHER SHOWER");
        let mut w = world(
            7,
            &[
                ("FLUGELHORN", 0, (3, 3)),
                ("BASS TRUMPET", 1, (1, 3)),
                ("BASS TRUMPET", 1, (1, 1)),
                ("BASS TRUMPET", 1, (3, 1)),
                ("BASS TRUMPET", 1, (5, 1)),
                ("BASS TRUMPET", 1, (6, 3)),
                ("BASS TRUMPET", 1, (3, 5)),
            ],
        );
        assert!(special_aims(&w, 0, sp, &ctx()).contains(&dir(Dir::N)));
        let events = fire(&mut w, 0, sp, &dir(Dir::N));
        assert_eq!(events.len(), 5);
        // Its reach of 2 grows to 3: the one 3 squares east goes too.
        assert_eq!(at(&w), sqs(&[(3, 3), (0, 3), (0, 0), (3, 0), (6, 0), (6, 3), (3, 5)]));
        assert!(w.fighters[5].out);
    }

    #[test]
    fn chain_last_flies_three() {
        let sp = named("ELECTRIC", "DISTORTION");
        let mut w = world(
            7,
            &[
                ("ELECTRIC", 0, (0, 3)),
                ("BASS TRUMPET", 1, (1, 3)),
                ("BASS TRUMPET", 1, (2, 3)),
                ("BASS TRUMPET", 1, (3, 3)),
            ],
        );
        assert_eq!(special_aims(&w, 0, sp, &ctx()), vec![Aim::line(Dir::E, 1)]);
        fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(at(&w), sqs(&[(0, 3), (1, 3), (2, 3), (6, 3)]));
    }

    #[test]
    fn sticky_three() {
        let sp = named("CORNET", "DERBY HAT");
        let mut w = world(5, &[("CORNET", 0, (0, 2)), ("BASS TRUMPET", 1, (3, 2))]);
        assert_eq!(special_aims(&w, 0, sp, &ctx()), vec![Aim::line(Dir::E, 1)]);
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(
            events,
            vec![Event {
                slot: 0,
                tap: 0,
                what: What::Stuck { on: 1, dir: Dir::E }
            }]
        );
        assert_eq!(
            w.stickies,
            vec![StickyOn {
                on: 1,
                by: 0,
                dir: Dir::E,
                sends: 3
            }]
        );
    }

    #[test]
    fn guard_braces_and_still_pushes() {
        let sp = named("HORN", "STOPPED HORN");
        let mut w = world(
            7,
            &[
                ("HORN", 0, (0, 3)),
                ("BASS TRUMPET", 1, (1, 3)),
                ("BASS TRUMPET", 1, (2, 3)),
            ],
        );
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(events[0].what, What::Guarded(vec![0]));
        assert_eq!(w.fighters[0].guard, Guard::Brace);
        assert_eq!(at(&w), sqs(&[(0, 3), (2, 3), (3, 3)]));
        // Alone, it still braces: the push at nobody is offered.
        let w = world(7, &[("HORN", 0, (0, 3))]);
        assert_eq!(special_aims(&w, 0, sp, &ctx()), vec![Aim::nobody()]);
    }

    #[test]
    fn freeze_roots() {
        let sp = named("BASSOON", "BOCAL HOOK");
        let mut w = world(
            7,
            &[
                ("BASSOON", 0, (1, 3)),
                ("BASS TRUMPET", 1, (2, 3)),
                ("BASS TRUMPET", 1, (5, 5)),
            ],
        );
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(w.fighters[1].sq, sq(3, 3));
        assert!(w.fighters[1].rooted && !w.fighters[0].rooted && !w.fighters[2].rooted);
        assert_eq!(events.last().unwrap().what, What::Rooted(vec![1]));
        // The Marimba's DEAD STROKE moves nobody: the fighter on the square it cracks is the one it hits.
        let sp = named("MARIMBA", "DEAD STROKE");
        let mut w = world(7, &[("MARIMBA", 0, (0, 0)), ("BASS TRUMPET", 1, (2, 2))]);
        let aim = at_fighter(&w, 1);
        assert_eq!(special_aims(&w, 0, sp, &ctx()), vec![aim]);
        fire(&mut w, 0, sp, &aim);
        assert_eq!(
            w.cracks,
            vec![Crack {
                sq: sq(2, 2),
                falls_turn: 1
            }]
        );
        assert!(w.fighters[1].rooted);
    }

    #[test]
    fn fog_bank_across_the_stage() {
        let sp = named("CONTRABASS CLARINET", "FOG BANK");
        let mut w = world(
            7,
            &[
                ("CONTRABASS CLARINET", 0, (1, 3)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 1, (4, 4)),
                ("BASS TRUMPET", 0, (2, 0)),
            ],
        );
        w.cracks.push(Crack {
            sq: sq(3, 5),
            falls_turn: 1,
        });
        w.wall_until = 12.5;
        let aims = special_aims(&w, 0, sp, &ctx());
        assert_eq!(aims.len(), 1);
        let events = fire(&mut w, 0, sp, &aims[0]);
        let column = sqs(&[(3, 0), (3, 1), (3, 3), (3, 4), (3, 6)]);
        assert_eq!(events[0].what, What::WallUp(column.clone()));
        assert_eq!(
            w.walls,
            vec![crate::world::WallRun {
                sqs: column,
                until: 12.5
            }]
        );
        // Its neighbours are shoved 1 away; the one standing in the column and the builder stay.
        assert_eq!(at(&w), sqs(&[(1, 3), (3, 2), (5, 4), (1, 0)]));
        // On an even stage the column is the one in front of its side.
        for (side, c) in [(0, 2), (1, 3)] {
            let mut w = world(6, &[("CONTRABASS CLARINET", side, (0, 0))]);
            let aims = special_aims(&w, 0, sp, &ctx());
            fire(&mut w, 0, sp, &aims[0]);
            assert!(w.walls[0].sqs.iter().all(|s| s.c == c), "side {side}");
            assert_eq!(w.walls[0].sqs.len(), 6);
        }
    }

    #[test]
    fn low_sends_one_further() {
        let low = named("BASS TRUMPET", "SPLITTING THE ANVIL");
        assert_eq!(low.level, Level::Low);
        let same_at_lv2 = Special {
            level: Level::Lv2,
            ..*low
        };
        for (sp, to) in [(low, sq(6, 3)), (&same_at_lv2, sq(5, 3))] {
            let mut w = world(7, &[("BASS TRUMPET", 0, (3, 3)), ("BASS TRUMPET", 1, (4, 3))]);
            fire(&mut w, 0, sp, &Aim::at(sq(3, 3)));
            assert_eq!(w.fighters[1].sq, to);
        }
        // A LOW of its own push twice adds the square to each push.
        let sp = Special {
            level: Level::Low,
            ..lv2(Form::TwoPushes, Own::None)
        };
        let mut w = world(8, &[("BASS TRUMPET", 0, (0, 2)), ("BASS TRUMPET", 1, (1, 2))]);
        fire(&mut w, 0, &sp, &Aim::line(Dir::E, 1));
        assert_eq!(w.fighters[1].sq, sq(7, 2));
    }

    #[test]
    fn stop_time_roots_every_enemy() {
        let sp = named("CORNET", "STOP-TIME");
        let mut w = world(
            7,
            &[
                ("CORNET", 0, (0, 2)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 1, (5, 5)),
                ("BASS TRUMPET", 0, (1, 0)),
            ],
        );
        let aims = special_aims(&w, 0, sp, &ctx());
        assert!(aims.contains(&Aim::line(Dir::E, 1)));
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::E, 1));
        assert_eq!(w.stickies[0].sends, 3);
        assert_eq!(events.last().unwrap().what, What::Rooted(vec![1, 2]));
        assert!(w.fighters[1].rooted && w.fighters[2].rooted && !w.fighters[3].rooted);
        // With nobody in reach it still freezes the other side.
        let w = world(7, &[("CORNET", 0, (0, 0)), ("BASS TRUMPET", 1, (5, 5))]);
        assert_eq!(special_aims(&w, 0, sp, &ctx()), vec![Aim::nobody()]);
    }

    #[test]
    fn shield_charge_through_walls() {
        let sp = named("BASS TRUMPET", "SHIELD CHARGE");
        let mut w = world(7, &[("BASS TRUMPET", 0, (0, 3)), ("BASS TRUMPET", 1, (3, 3))]);
        w.walls.push(crate::world::WallRun {
            sqs: sqs(&[(2, 3), (5, 3)]),
            until: 9.0,
        });
        // A plain giant cannot see past the wall.
        assert!(special_aims(&w, 0, &lv2(Form::Giant, Own::None), &ctx()).is_empty());
        let aims = special_aims(&w, 0, sp, &ctx());
        assert_eq!(aims, vec![at_fighter(&w, 1)]);
        let events = fire(&mut w, 0, sp, &aims[0]);
        assert_eq!(
            moved(&events[0]).end,
            MoveEnd::Out {
                over: sq(6, 3),
                hole: false
            }
        );
    }

    #[test]
    fn sad_trombone_weakens() {
        let sp = named("TROMBONE", "SAD TROMBONE");
        let mut w = world(
            7,
            &[
                ("TROMBONE", 0, (0, 0)),
                ("BASS TRUMPET", 1, (4, 3)),
                ("BASS TRUMPET", 1, (3, 6)),
            ],
        );
        let events = fire(&mut w, 0, sp, &Aim::at(sq(3, 3)));
        assert_eq!(w.fighters[1].sq, sq(5, 3));
        assert!(w.fighters[1].weakened && !w.fighters[2].weakened && !w.fighters[0].weakened);
        assert_eq!(events.last().unwrap().what, What::Weakened(vec![1]));
    }

    #[test]
    fn whole_side_guards() {
        for (fighter, name) in [("TUBA", "BRASS WALL"), ("HARP", "ANGEL WINGS"), ("ORGAN", "CATHEDRAL")] {
            let sp = named(fighter, name);
            let mut w = world(
                7,
                &[
                    (fighter, 0, (3, 3)),
                    ("BASS TRUMPET", 0, (0, 0)),
                    ("BASS TRUMPET", 1, (6, 6)),
                    ("BASS TRUMPET", 0, (1, 1)),
                ],
            );
            w.fighters[3].out = true;
            let aims = special_aims(&w, 0, sp, &ctx());
            let events = fire(&mut w, 0, sp, &aims[0]);
            assert_eq!(events[0].what, What::Guarded(vec![0, 1]), "{name}");
            let guards: Vec<Guard> = w.fighters.iter().map(|f| f.guard).collect();
            assert_eq!(
                guards,
                vec![Guard::Brace, Guard::Brace, Guard::None, Guard::None],
                "{name}"
            );
        }
    }

    #[test]
    fn identity_crisis_copies_or_pushes_twice() {
        let sp = named("EUPHONIUM", "IDENTITY CRISIS");
        // Nothing to copy: its own push twice (a Lob), on the one and on two.
        let mut w = world(7, &[("EUPHONIUM", 0, (0, 3)), ("BASS TRUMPET", 1, (3, 3))]);
        let aims = special_aims(&w, 0, sp, &ctx());
        assert!(aims.contains(&Aim::at(sq(4, 3))));
        let events = fire(&mut w, 0, sp, &Aim::at(sq(4, 3)));
        assert_eq!(slots(&events), vec![0, 2]);
        assert_eq!(w.fighters[1].sq, sq(2, 3));
        // The other side last fired the Flute's SNAKE DANCE: the Euphonium swarms from its own square.
        let flute = kit("FLUTE").unwrap();
        let copy = SpecialCtx {
            enemy_last: Some((named("FLUTE", "SNAKE DANCE"), flute.power)),
            ..ctx()
        };
        let mut w = world(7, &[("EUPHONIUM", 0, (0, 3)), ("BASS TRUMPET", 1, (3, 3))]);
        assert_eq!(special_aims(&w, 0, sp, &copy), vec![Aim::at(sq(0, 3))]);
        act_special(&mut w, 0, sp, &Aim::at(sq(0, 3)), &copy);
        assert_eq!(w.fighters[1].sq, sq(4, 3));
    }

    #[test]
    fn shed_skin_decoy() {
        let sp = named("OPHICLEIDE", "SHED SKIN");
        let mut w = world(7, &[("OPHICLEIDE", 0, (3, 3)), ("BASS TRUMPET", 1, (1, 3))]);
        let events = fire(&mut w, 0, sp, &Aim::line(Dir::W, 1));
        assert_eq!(events[0].what, What::Guarded(vec![0]));
        assert_eq!(w.fighters[0].guard, Guard::Decoy);
        // The hook pulled the enemy in next to it; its shove now meets the decoy and the Ophicleide slips aside.
        assert_eq!(w.fighters[1].sq, sq(2, 3));
        let m = slide(
            &mut w,
            &[Push {
                who: 0,
                by: 1,
                dir: Dir::E,
                squares: 2,
                through_walls: false,
                unstoppable: false,
                past_puller: false,
            }],
        );
        assert_eq!(m[0].end, MoveEnd::Decoyed);
        assert_eq!(w.fighters[0].sq, sq(3, 4));
    }

    #[test]
    fn lights_out_anywhere() {
        let sp = named("BASS CLARINET", "LIGHTS OUT");
        let mut w = world(
            7,
            &[
                ("BASS CLARINET", 0, (0, 0)),
                ("BASS TRUMPET", 1, (5, 5)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 0, (6, 0)),
            ],
        );
        let aims = special_aims(&w, 0, sp, &ctx());
        assert_eq!(aims.len(), 8);
        assert!(aims.iter().all(|a| matches!(a.target, Some(1 | 2))));
        let west = aims
            .iter()
            .find(|a| a.target == Some(1) && a.dir == Some(Dir::W))
            .unwrap();
        fire(&mut w, 0, sp, west);
        // 3 squares, its own number: LOW adds none.
        assert_eq!(w.fighters[1].sq, sq(2, 5));
    }

    #[test]
    fn ill_wind_weakens_the_moved() {
        let sp = named("OBOE", "ILL WIND");
        let mut w = world(
            7,
            &[
                ("OBOE", 0, (3, 1)),
                ("BASS TRUMPET", 1, (3, 3)),
                ("BASS TRUMPET", 1, (0, 0)),
            ],
        );
        let events = fire(&mut w, 0, sp, &dir(Dir::S));
        assert_eq!(w.fighters[1].sq, sq(3, 5));
        assert!(w.fighters[1].weakened && !w.fighters[2].weakened);
        assert_eq!(events.last().unwrap().what, What::Weakened(vec![1]));
    }

    #[test]
    fn stage_dive_leaps_onto_the_mark() {
        let sp = named("TENOR SAX", "STAGE DIVE");
        let mut w = world(
            7,
            &[
                ("TENOR SAX", 0, (3, 0)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 1, (4, 2)),
            ],
        );
        let events = fire(&mut w, 0, sp, &Aim::at(sq(3, 2)));
        assert_eq!(events[0].what, What::Marked(sqs(&[(3, 2)])));
        // LOW: the one on the mark goes 4, the one beside it 2; the Tenor Sax lands on the mark.
        assert_eq!(at(&w), sqs(&[(3, 2), (3, 6), (6, 2)]));
        assert_eq!(
            events.last().unwrap().what,
            What::Leapt(Moved {
                who: 0,
                path: sqs(&[(3, 0), (3, 2)]),
                end: MoveEnd::Stopped
            })
        );
    }

    #[test]
    fn flippers_bounce_back() {
        let sp = named("BASS SAX", "FLIPPERS");
        let mut w = world(7, &[("BASS SAX", 0, (3, 3)), ("BASS TRUMPET", 1, (1, 6))]);
        let aims = special_aims(&w, 0, sp, &ctx());
        fire(&mut w, 0, sp, &aims[0]);
        assert_eq!(w.fighters[0].guard, Guard::Bounce);
        w.walls.clear();
        w.fighters[1].sq = sq(2, 3);
        let m = slide(
            &mut w,
            &[Push {
                who: 0,
                by: 1,
                dir: Dir::E,
                squares: 2,
                through_walls: false,
                unstoppable: false,
                past_puller: false,
            }],
        );
        assert_eq!(m[0].end, MoveEnd::Bounced);
        assert_eq!(at(&w), sqs(&[(3, 3), (0, 3)]));
    }

    #[test]
    fn your_own_size_makes_light() {
        let sp = named("SOPRILLO SAX", "YOUR OWN SIZE");
        let mut w = world(7, &[("SOPRILLO SAX", 0, (3, 3)), ("TUBA", 1, (3, 2))]);
        let aim = Aim {
            cw: true,
            ..Aim::at(sq(3, 3))
        };
        assert!(special_aims(&w, 0, sp, &ctx()).contains(&aim));
        let events = fire(&mut w, 0, sp, &aim);
        // Turned to NE, then shoved 1 on outward (ruling 31; heavy still sends 1) before it turns light.
        assert_eq!(w.fighters[1].sq, sq(5, 1));
        assert_eq!(w.fighters[1].size, Size::Light);
        assert_eq!(w.fighters[0].size, Size::Light);
        assert_eq!(events.last().unwrap().what, What::MadeLight(vec![1]));
        // The heavy Tuba now goes 2 for a push of 1.
        let p = Push {
            who: 1,
            by: 0,
            dir: Dir::W,
            squares: w.fighters[1].size.sent(1),
            through_walls: false,
            unstoppable: false,
            past_puller: false,
        };
        slide(&mut w, &[p]);
        assert_eq!(w.fighters[1].sq, sq(3, 1));
    }

    #[test]
    fn thirty_three_centimetres_unstoppable() {
        let sp = named("SOPRILLO SAX", "33 CENTIMETRES");
        let mut w = world(7, &[("SOPRILLO SAX", 0, (2, 3)), ("BASS TRUMPET", 1, (3, 3))]);
        w.fighters[1].guard = Guard::Brace;
        w.walls.push(crate::world::WallRun {
            sqs: sqs(&[(4, 3)]),
            until: 9.0,
        });
        let aims = special_aims(&w, 0, sp, &ctx());
        assert_eq!(aims, vec![Aim::line(Dir::E, 1)]);
        fire(&mut w, 0, sp, &aims[0]);
        // 2 squares, its own number (LOW adds none), through the brace and the wall.
        assert_eq!(w.fighters[1].sq, sq(5, 3));
    }

    #[test]
    fn double_kick_two_drops() {
        let sp = named("DRUMS", "DOUBLE KICK");
        let mut w = world(
            7,
            &[
                ("DRUMS", 0, (3, 0)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 1, (6, 4)),
                ("BASS TRUMPET", 1, (1, 1)),
            ],
        );
        let events = fire(&mut w, 0, sp, &Aim::at(sq(3, 2)));
        // The second mark is the enemy nearest an open edge.
        assert_eq!(events[0].what, What::Marked(sqs(&[(3, 2), (6, 4)])));
        assert_eq!(w.fighters[1].sq, sq(3, 6));
        let second: Vec<&Event> = events.iter().filter(|e| e.slot == 2).collect();
        assert_eq!(second.len(), 1);
        assert_eq!(moved(second[0]).who, 2);
        assert!(w.fighters[2].out && !w.fighters[3].out);
    }

    #[test]
    fn overture_three_drops() {
        let sp = named("BASS DRUM", "1812 OVERTURE");
        let mut w = world(
            7,
            &[
                ("BASS DRUM", 0, (0, 0)),
                ("BASS TRUMPET", 1, (2, 2)),
                ("BASS TRUMPET", 1, (6, 3)),
                ("BASS TRUMPET", 1, (3, 5)),
                ("BASS TRUMPET", 1, (3, 3)),
            ],
        );
        let events = fire(&mut w, 0, sp, &Aim::at(sq(2, 2)));
        assert_eq!(events[0].what, What::Marked(sqs(&[(2, 2), (6, 3), (3, 5)])));
        let mut drop_slots: Vec<u8> = events[1..].iter().map(|e| e.slot).collect();
        drop_slots.dedup();
        assert_eq!(drop_slots, vec![0, 2, 4]);
        assert!(
            events
                .iter()
                .any(|e| e.slot == 4 && matches!(&e.what, What::Moved(m) if m.who == 3))
        );
        assert!(w.fighters[2].out && w.fighters[3].out);
    }

    #[test]
    fn rewind_puts_the_side_back() {
        let sp = named("TURNTABLES", "REWIND");
        let before = world(
            7,
            &[
                ("TURNTABLES", 0, (3, 3)),
                ("BASS TRUMPET", 0, (5, 3)),
                ("BASS TRUMPET", 1, (2, 3)),
            ],
        );
        // In the other side's turn the friend dove off the side and the Turntables was shoved; the enemy took its square.
        let mut w = before.clone();
        w.fighters[1].sq = sq(6, 3);
        w.fighters[1].out = true;
        w.fighters[0].sq = sq(3, 4);
        w.fighters[2].sq = sq(3, 3);
        let rewind = SpecialCtx {
            before_enemy_turn: Some(&before),
            ..ctx()
        };
        let aims = special_aims(&w, 0, sp, &rewind);
        assert_eq!(aims, vec![Aim::at(sq(3, 4))]);
        let events = act_special(&mut w, 0, sp, &aims[0], &rewind);
        assert!(!w.fighters[1].out);
        // The taken square sends it to the nearest free square instead.
        assert_eq!(at(&w), sqs(&[(2, 2), (5, 3), (3, 3)]));
        let What::Rewound(back) = &events[0].what else {
            panic!("{events:?}")
        };
        assert_eq!(back.len(), 2);
    }

    #[test]
    fn tricks_not_offered_with_nothing_to_work_on() {
        // Nobody else on the stage.
        let w = world(7, &[("SOPRILLO SAX", 0, (3, 3))]);
        assert!(special_aims(&w, 0, named("SOPRILLO SAX", "YOUR OWN SIZE"), &ctx()).is_empty());
        assert!(special_aims(&w, 0, named("SOPRILLO SAX", "33 CENTIMETRES"), &ctx()).is_empty());
        let w = world(7, &[("BASS CLARINET", 0, (3, 3)), ("BASS TRUMPET", 0, (0, 0))]);
        assert!(special_aims(&w, 0, named("BASS CLARINET", "LIGHTS OUT"), &ctx()).is_empty());
        // Copy with nothing to copy and nobody in reach.
        let w = world(7, &[("EUPHONIUM", 0, (0, 0))]);
        assert!(special_aims(&w, 0, named("EUPHONIUM", "IDENTITY CRISIS"), &ctx()).is_empty());
        // Rewind with no turn before, or one that moved none of its side.
        let w = world(7, &[("TURNTABLES", 0, (3, 3)), ("BASS TRUMPET", 1, (0, 0))]);
        let sp = named("TURNTABLES", "REWIND");
        assert!(special_aims(&w, 0, sp, &ctx()).is_empty());
        let before = w.clone();
        let same = SpecialCtx {
            before_enemy_turn: Some(&before),
            ..ctx()
        };
        assert!(special_aims(&w, 0, sp, &same).is_empty());
    }

    #[test]
    fn free_for_all_readings() {
        // Sides 0, 0 and 1 as the world stands, but a Free For All: every other fighter is an enemy.
        let ffa = SpecialCtx { ffa: true, ..ctx() };
        let sp = lv2(Form::EveryEnemy, Own::None);
        let mut w = world(
            7,
            &[
                ("BASS TRUMPET", 0, (3, 3)),
                ("BASS TRUMPET", 0, (2, 3)),
                ("BASS TRUMPET", 1, (4, 3)),
            ],
        );
        act_special(&mut w, 0, &sp, &Aim::at(sq(3, 3)), &ffa);
        assert_eq!(at(&w), sqs(&[(3, 3), (1, 3), (5, 3)]));
        // The whole side is the fighter itself.
        let sp = named("TUBA", "BRASS WALL");
        let mut w = world(7, &[("TUBA", 0, (3, 3)), ("BASS TRUMPET", 0, (0, 0))]);
        act_special(&mut w, 0, sp, &Aim::nobody(), &ffa);
        assert_eq!((w.fighters[0].guard, w.fighters[1].guard), (Guard::Brace, Guard::None));
        // Swarm and the drops' extra marks look at every other fighter too.
        let sp = named("DRUMS", "DOUBLE KICK");
        let mut w = world(
            7,
            &[
                ("DRUMS", 0, (3, 0)),
                ("BASS TRUMPET", 1, (3, 2)),
                ("BASS TRUMPET", 0, (6, 4)),
            ],
        );
        let events = act_special(&mut w, 0, sp, &Aim::at(sq(3, 2)), &ffa);
        assert_eq!(events[0].what, What::Marked(sqs(&[(3, 2), (6, 4)])));
        // The other side's last turn is the turn just before: the match passes that stage as `before_enemy_turn`.
        let before = world(7, &[("TURNTABLES", 0, (3, 3)), ("BASS TRUMPET", 2, (0, 0))]);
        let mut w = before.clone();
        w.fighters[0].sq = sq(3, 5);
        let back = SpecialCtx {
            before_enemy_turn: Some(&before),
            ..ffa
        };
        let sp = named("TURNTABLES", "REWIND");
        act_special(&mut w, 0, sp, &Aim::at(sq(3, 5)), &back);
        assert_eq!(w.fighters[0].sq, sq(3, 3));
    }
}
