//! A Bar Fight played (design sections 5 and 9): [`run`] sets a match up from its [`Setup`] and plays it, turn by
//! turn, into its record, a [`Match`].
//!
//! The seed's generator draws the balls' spots, then the cover, then the coin toss (side A opens where its draw is
//! below 0.5), then each turn's brain its jitter, then each shot as it lands its spreads ([`SPREAD`]), one for each
//! planned hit and then one for each left damage; nothing else draws. Each side's 1000 HP is split over its balls (the
//! last takes what is left: 333, 333 and 334). The sides take turns from the opener, and turn `n`:
//!
//! 1. At its aim, the damage left on balls goes off, ball by ball in their order, each in the order it was left: a
//!    hit of the turn it was left in by the ball that left it, landed as any hit lands ([`apply`]): a dome takes it
//!    whole and breaks, it takes at most what the ball has, and a ball at 0 pops. Where it leaves a side with no ball,
//!    the match ends there ([`Play::Over`]).
//! 2. The side's shooter is its next ball in order from where its order stands, past popped balls and frozen ones,
//!    which thaw. A side whose live balls are all frozen loses the turn ([`Play::Lost`]), and they all thaw.
//! 3. The brain ([`decide`]) picks the shot, from the normal attack and the specials ready: the LV2 from the aim at
//!    0:12 on and the LV3 from 0:24 on, each back on the side's second own turn after the one it fired it on (a lost
//!    turn counts); the low special once a match, while the side's balls add up to under 250. Every number of the
//!    shot is times the kit's power, the side's handicap, the fight's damage scale, [`scale`] and 0.6 where the
//!    shooter is weakened, which spends its weakness.
//! 4. The shot lands, on the eighths of the hit bar. Each hit, and each damage it leaves, is times a draw between
//!    0.85 and 1.15. The hit that pops a side's last ball wins the match: nothing the shot would do after that eighth
//!    happens.
//!
//! A match that has had all the turns its clock holds ends with no winner.

use std::mem;

use bf_core::fightfile::BALLS;
use bf_core::rng::Generator;

use crate::Side;
use crate::brain::{Choice, decide, fired_as, ignores_aim};
use crate::flight::Path;
use crate::geom::dist;
use crate::kit::{Form, Level, Special};
use crate::page::{BALL_R, CoverGrid, Owner, cover_pieces, spots};
use crate::record::{Aim, BallInfo, Bite, Chord, Hit, HitKind, Mark, Match, Play, Status, Turn, Unlock, Write};
use crate::setup::Setup;
use crate::shot::{Planned, PlannedHit, Trace, share};
use crate::special::SpecialCtx;
use crate::time::{Clock, HP_SIDE, LOW_UNDER, LV2_AT, LV3_AT, ko_mean};
use crate::world::{BallState, StatusKind, World, apply};

/// Each team size's damage next to 3 a side's, the kits' reference (`TEAM[balls - 1]`), tuned in test matches
/// (`examples/tune.rs`, Task 10): for each team size, the factor whose K.O.s fall most often on the clock's K.O. turn
/// at the most bar counts and covers, the desk's cover first.
pub const TEAM: [f64; 4] = [0.8, 1.05, 1.0, 1.05];
/// The turn the kits' numbers are made to K.O. on.
const KO_TURN: f64 = 13.0;
/// A weakened shooter's shot: this share of its numbers.
const WEAK: f64 = 0.6;
/// The target ring drawn round the ball aimed at: this much wider than the ball.
const RING: f64 = 12.0;
/// Each hit's damage, and each damage a shot leaves to go off later, is times a draw between `1 - SPREAD` and
/// `1 + SPREAD` as the shot lands; the brain plans with the numbers before the draw. So the turns a side needs to
/// pop a ball are no longer the same whole number in every match of a set-up (the balance's response is smooth).
pub const SPREAD: f64 = 0.15;
/// The notes of a chord: a side's third shot in a row on one ball closes it.
const CHORD: u8 = 3;

/// The multiplier on every shot's numbers for a match on `clock` with `balls` a side: 13 (the kits' numbers are made for
/// a K.O. on turn 13) over the mean of the clock's K.O. turns, times `TEAM[balls - 1]`, a team size outside 1 to 4
/// counting as the nearer end.
pub fn scale(clock: &Clock, balls: u8) -> f64 {
    let n = usize::from(balls.clamp(BALLS.0, BALLS.1));
    KO_TURN / ko_mean(clock) * TEAM[n - 1]
}

/// Plays the match `setup` makes: its record, with what only the picture draws (the traces' paths, the bites, the
/// writes and the marks) where `record` is true.
pub fn run(setup: &Setup, record: bool) -> Match {
    let mut fight = Fight::new(setup, record);
    for n in 1..=setup.clock.max_turns() {
        if fight.turn(n) {
            break;
        }
    }
    fight.finish()
}

/// Each ball's HP when `n` balls a side share their side's 1000, in their order: the same share each, rounded down,
/// and the last the rest.
fn hp_split(n: u8) -> Vec<f64> {
    let each = (HP_SIDE / f64::from(n)).floor();
    let mut hp = vec![each; usize::from(n)];
    hp[usize::from(n) - 1] = HP_SIDE - each * f64::from(n - 1);
    hp
}

/// A match being played: the set-up, the seed's generator, the world, each side's state and the record so far.
struct Fight<'s> {
    setup: &'s Setup,
    /// Whether the record keeps what only the picture draws.
    record: bool,
    rng: Generator,
    world: World,
    /// Side A's, then side B's.
    sides: [Team; 2],
    m: Match,
}

/// What a side keeps from turn to turn.
struct Team {
    /// Its balls: their indices in the world, in order.
    balls: Vec<usize>,
    /// Where its turn order stands: the place in `balls` its next shooter is looked for from.
    at: usize,
    /// How many turns of its own it has had, the one being played included.
    turns: u32,
    /// The own turns it last fired its LV2 and its LV3 on.
    fired: [Option<u32>; 2],
    /// Whether it has fired its low special.
    low_fired: bool,
    /// The last special it fired, as its kit has it (a copy is a copy).
    last: Option<&'static Special>,
    /// Whether it has opened cover on purpose.
    opened: bool,
    /// The ball it is hunting ([`Turn::chord`]).
    chord: Option<Chord>,
}

/// A hit of a plan as it lands: the hit (its place in the plan's hits), the HP it takes off, whether a dome took it
/// and whether it popped its ball.
struct Landed {
    k: usize,
    damage: f64,
    shielded: bool,
    popped: bool,
}

impl<'s> Fight<'s> {
    /// The match `setup` makes, before its first turn: the page drawn and the coin tossed.
    fn new(setup: &'s Setup, record: bool) -> Fight<'s> {
        let mut rng = Generator::new(setup.seed);
        let placed = spots(setup.bar.balls, &mut rng);
        let cover = cover_pieces(setup.bar.cover, setup.bar.mix, &placed, &mut rng);
        let opener = if rng.random() < 0.5 { Side::A } else { Side::B };
        // the team size as `spots` keeps it in range
        let hp = hp_split(setup.bar.balls.clamp(BALLS.0, BALLS.1));
        let balls: Vec<BallState> = (placed.iter())
            .map(|p| BallState {
                side: p.side,
                idx: p.idx,
                x: p.x,
                y: p.y,
                hp: hp[usize::from(p.idx)],
                hp0: hp[usize::from(p.idx)],
                shield: false,
                frozen: false,
                weakened: false,
                pending: Vec::new(),
            })
            .collect();
        let team = |side: Side| Team {
            balls: (0..balls.len()).filter(|&i| balls[i].side == side).collect(),
            at: 0,
            turns: 0,
            fired: [None; 2],
            low_fired: false,
            last: None,
            opened: false,
            chord: None,
        };
        let sides = [team(Side::A), team(Side::B)];
        let info = (balls.iter())
            .map(|b| BallInfo {
                side: b.side,
                idx: b.idx,
                x: b.x,
                y: b.y,
                hp0: b.hp0,
            })
            .collect();
        Fight {
            setup,
            record,
            rng,
            world: World {
                balls,
                cover: CoverGrid::from_pieces(&cover),
            },
            sides,
            m: Match {
                names: setup.names.clone(),
                seed: setup.seed,
                clock: setup.clock,
                settings: setup.bar,
                balls: info,
                cover,
                opener,
                turns: Vec::new(),
                unlocks: Vec::new(),
                winner: None,
                ko_turn: None,
                t_ko: None,
            },
        }
    }

    /// Plays turn `n` into the record: whether the match ended in it.
    fn turn(&mut self, n: u32) -> bool {
        let clock = &self.setup.clock;
        let side = if n % 2 == 1 {
            self.m.opener
        } else {
            self.m.opener.other()
        };
        let mut turn = Turn::new(n, side, clock);
        let over = if let Some(loser) = self.go_off(&mut turn) {
            turn.play = Play::Over;
            self.won(loser.other(), n, turn.t_aim);
            true
        } else {
            self.shoot(&mut turn)
        };
        // a stable sort: what happened at one time stays in the order it happened
        turn.status.sort_by(|a, b| a.t.total_cmp(&b.t));
        turn.hp = self.world.balls.iter().map(|b| b.hp).collect();
        turn.chord = (self.sides[side.index()].chord).filter(|c| self.world.balls[c.ball].alive());
        self.m.turns.push(turn);
        over
    }

    /// The damage left on balls goes off at the turn's aim (step 1 of the module's notes), into `turn`: the side left
    /// with no ball, where one is.
    fn go_off(&mut self, turn: &mut Turn) -> Option<Side> {
        for i in 0..self.world.balls.len() {
            for p in mem::take(&mut self.world.balls[i].pending) {
                let ball = &self.world.balls[i];
                if !ball.alive() {
                    // an earlier one popped it
                    break;
                }
                let (side, by_side) = (ball.side, self.world.balls[p.by].side);
                let plan = Planned {
                    hits: vec![PlannedHit {
                        slot: 0,
                        ball: i,
                        damage: p.damage,
                        x: ball.x,
                        y: ball.y,
                        kind: HitKind::GoesOff,
                    }],
                    ..Planned::default()
                };
                let owner = Owner {
                    side: by_side,
                    turn: p.from_turn,
                    on_purpose: false,
                };
                let was = self.total(side);
                let done = apply(&mut self.world, &plan, owner);
                let shielded = done.status.contains(&(i, StatusKind::ShieldBroken));
                turn.hits.push(Hit {
                    t: turn.t_aim,
                    ball: i,
                    by: p.by,
                    from_turn: p.from_turn,
                    damage: done.dealt[0].1,
                    friendly: by_side == side,
                    popped: !done.popped.is_empty(),
                    shielded,
                    x: plan.hits[0].x,
                    y: plan.hits[0].y,
                    full: p.damage,
                    kind: HitKind::GoesOff,
                });
                if shielded {
                    turn.status.push(Status {
                        t: turn.t_aim,
                        ball: i,
                        what: StatusKind::ShieldBroken,
                    });
                }
                self.low_unlock(side, was, self.total(side), turn.t_aim);
                if !self.world.balls.iter().any(|b| b.side == side && b.alive()) {
                    return Some(side);
                }
            }
        }
        None
    }

    /// The side's shooter shoots (steps 2 to 4 of the module's notes), into `turn`: whether the shot won the match.
    fn shoot(&mut self, turn: &mut Turn) -> bool {
        let team = &mut self.sides[turn.side.index()];
        team.turns += 1;
        let (shooter, thawed) = team.take(&mut self.world);
        for ball in thawed {
            turn.status.push(Status {
                t: turn.t_aim,
                ball,
                what: StatusKind::Thawed,
            });
        }
        let Some(shooter) = shooter else {
            // a lost turn
            return false;
        };
        turn.ball = Some(shooter);
        let weakened = self.world.balls[shooter].weakened;
        let (plan, form) = self.pick(turn, shooter, weakened);
        let won = self.land(turn, shooter, plan, form);
        if weakened {
            // the shot spent its weakness
            self.world.balls[shooter].weakened = false;
            turn.status.push(Status {
                t: turn.t_one,
                ball: shooter,
                what: StatusKind::Recovered,
            });
        }
        won
    }

    /// The brain picks the shot of the ball `shooter` (step 3 of the module's notes), `weakened` or not: its play and
    /// aim go into `turn`; its plan, and the form of the special it fired, if it fired one.
    fn pick(&mut self, turn: &mut Turn, shooter: usize, weakened: bool) -> (Planned, Option<Form>) {
        let (side, s) = (turn.side, turn.side.index());
        let kit = self.setup.kits[s];
        let avail = self.avail(side, turn.t_aim);
        let ctx = self.ctx(side);
        let next = self.sides[s].peek(&self.world).filter(|&b| b != shooter);
        let weak = if weakened { WEAK } else { 1.0 };
        let dmg = kit.power
            * self.setup.handicap[s]
            * self.setup.dmg_scale
            * scale(&self.setup.clock, self.setup.bar.balls)
            * weak;
        let decision = decide(&self.world, side, shooter, kit, &avail, dmg, &ctx, next, &mut self.rng);
        let (play, aimed, form) = match decision.choice {
            Choice::Shot { target, .. } => (Play::Shot, Some(target), None),
            Choice::Open { blocked, .. } => (Play::Open, Some(blocked), None),
            Choice::Special { level, target, .. } => {
                let sp = (kit.specials.iter())
                    .find(|sp| sp.level == level)
                    .expect("a kit has a special of each level");
                let fired = fired_as(sp, &ctx).expect("the brain fires only a special with something to fire as");
                self.fired(side, sp);
                let play = Play::Special {
                    level,
                    name: sp.name.to_string(),
                    form: fired.form,
                };
                (play, (!ignores_aim(fired)).then_some(target), Some(fired.form))
            }
        };
        turn.play = play;
        turn.aim = aimed.map(|ball| {
            let b = &self.world.balls[ball];
            Aim {
                ball,
                x: b.x,
                y: b.y,
                ring: BALL_R + RING,
            }
        });
        (decision.planned, form)
    }

    /// Lands `plan`, the shot of the ball `shooter` (step 4 of the module's notes), into `turn`, `form` the form of the
    /// special it fired: whether it won the match.
    fn land(&mut self, turn: &mut Turn, shooter: usize, mut plan: Planned, form: Option<Form>) -> bool {
        turn.forecast = turn.aim.as_ref().map(|aim| forecast(&self.world, &plan, aim.ball));
        // each hit's spread, then each left damage's, in the plan's order (the module's notes)
        for h in &mut plan.hits {
            h.damage *= self.rng.uniform(1.0 - SPREAD, 1.0 + SPREAD);
        }
        for (_, p) in &mut plan.pending {
            p.damage *= self.rng.uniform(1.0 - SPREAD, 1.0 + SPREAD);
        }
        let (n, side, s) = (turn.n, turn.side, turn.side.index());
        let clock = self.setup.clock;
        // where it wins the match, what it would do after that eighth does not happen
        let (mut landed, mut ko) = landings(&self.world, &plan);
        if let Some(slot) = ko.map(|k| plan.hits[landed[k].k].slot)
            && cut(&mut plan, slot)
        {
            (landed, ko) = landings(&self.world, &plan);
        }
        let owner = Owner {
            side,
            turn: n,
            on_purpose: turn.play == Play::Open,
        };
        if owner.on_purpose {
            // whether it bites cover, tried on a copy of the cover
            let mut cover = self.world.cover.clone();
            turn.opened = plan.bites.iter().any(|b| cover.bite(b.x, b.y, b.r, owner) > 0);
        }
        let hits_enemy = (landed.iter()).any(|l| self.world.balls[plan.hits[l.k].ball].side != side);
        // the holes as they were before this shot
        turn.through_hole = hits_enemy && self.sides[s].opened && through_hole(&self.world.cover, &plan.traces, side);

        let mut hp: Vec<f64> = self.world.balls.iter().map(|b| b.hp).collect();
        let done = apply(&mut self.world, &plan, owner);
        // when each ball was first hit, and when a dome over it broke
        let (mut first, mut broke) = (vec![None; hp.len()], vec![None; hp.len()]);
        for l in &landed {
            let h = &plan.hits[l.k];
            debug_assert_eq!(l.damage, done.dealt[l.k].1, "the hits land as `apply` lands them");
            let t = clock.eighth(n, h.slot);
            let hit_side = self.world.balls[h.ball].side;
            let was = side_total(&self.world, &hp, hit_side);
            hp[h.ball] -= l.damage;
            self.low_unlock(hit_side, was, side_total(&self.world, &hp, hit_side), t);
            first[h.ball].get_or_insert(t);
            if l.shielded {
                broke[h.ball] = Some(t);
            }
            turn.hits.push(Hit {
                t,
                ball: h.ball,
                by: shooter,
                from_turn: n,
                damage: l.damage,
                friendly: hit_side == side,
                popped: l.popped,
                shielded: l.shielded,
                x: h.x,
                y: h.y,
                full: h.damage,
                kind: h.kind,
            });
        }
        self.sides[s].chord = self.chord_after(side, turn);
        for &(ball, what) in &done.status {
            let t = match what {
                // domes go up before the hits
                StatusKind::Shield => None,
                StatusKind::ShieldBroken => broke[ball],
                _ => first[ball],
            };
            turn.status.push(Status {
                t: t.unwrap_or(turn.t_one),
                ball,
                what,
            });
        }
        self.sides[s].opened |= turn.opened;
        // the side the K.O. left with no ball, and when
        let ko = ko.map(|k| {
            let h = &plan.hits[landed[k].k];
            (self.world.balls[h.ball].side, clock.eighth(n, h.slot))
        });
        self.write_down(turn, plan, form);
        let Some((loser, t_ko)) = ko else {
            return false;
        };
        self.won(loser.other(), n, t_ko);
        true
    }

    /// The chord of `side` after its shot `turn`: a note more where the shot hit the chord's ball and left it in, the
    /// third closing it; else a new one on the first enemy ball it hit and left in; the old one where it hit no enemy
    /// ball. A blow a dome took hits nobody.
    fn chord_after(&self, side: Side, turn: &Turn) -> Option<Chord> {
        let old = self.sides[side.index()].chord;
        let struck: Vec<usize> = (turn.hits.iter())
            .filter(|h| h.from_turn == turn.n && h.damage > 0.0)
            .map(|h| h.ball)
            .filter(|&b| self.world.balls[b].side != side)
            .collect();
        if struck.is_empty() {
            return old;
        }
        let mut in_play = struck.into_iter().filter(|&b| self.world.balls[b].alive());
        match old {
            Some(c) if in_play.clone().any(|b| b == c.ball) => (c.notes + 1 < CHORD).then_some(Chord {
                notes: c.notes + 1,
                ..c
            }),
            _ => in_play.next().map(|ball| Chord { ball, notes: 1 }),
        }
    }

    /// Puts what the shot drew into `turn`: its traces, and where the record keeps them, its bites, writes and marks
    /// (`form` the form of the special that left the marks); else the traces' contacts alone.
    fn write_down(&self, turn: &mut Turn, plan: Planned, form: Option<Form>) {
        let (clock, n) = (&self.setup.clock, turn.n);
        if !self.record {
            turn.traces = (plan.traces.into_iter())
                .map(|tr| Trace {
                    path: Path {
                        pts: Vec::new(),
                        back_from: None,
                    },
                    ..tr
                })
                .collect();
            return;
        }
        turn.bites = (plan.bites.iter())
            .map(|b| Bite {
                t: clock.eighth(n, b.slot),
                x: b.x,
                y: b.y,
                r: b.r,
            })
            .collect();
        turn.bites.sort_by(|a, b| a.t.total_cmp(&b.t));
        turn.writes = (plan.writes.iter())
            .map(|&piece| Write { t: turn.t_one, piece })
            .collect();
        if let Some(form) = form {
            turn.marks = (plan.marks.iter())
                .map(|k| Mark {
                    t: clock.eighth(n, k.slot),
                    x: k.x,
                    y: k.y,
                    r: k.r,
                    form,
                })
                .collect();
            turn.marks.sort_by(|a, b| a.t.total_cmp(&b.t));
        }
        turn.traces = plan.traces;
    }

    /// The side fired its special `sp` on the own turn it is playing: an LV2 or LV3 rests two own turns, the low
    /// special is spent, and it is the side's last special.
    fn fired(&mut self, side: Side, sp: &'static Special) {
        let team = &mut self.sides[side.index()];
        match sp.level {
            Level::Lv2 => team.fired[0] = Some(team.turns),
            Level::Lv3 => team.fired[1] = Some(team.turns),
            Level::Low => team.low_fired = true,
        }
        team.last = Some(sp);
    }

    /// `side` wins, on turn `n` at `t`.
    fn won(&mut self, side: Side, n: u32, t: f64) {
        (self.m.winner, self.m.ko_turn, self.m.t_ko) = (Some(side), Some(n), Some(t));
    }

    /// The record, with the LV2 and LV3 unlocks of both sides that came while the match was on.
    fn finish(mut self) -> Match {
        let end = (self.m.t_ko)
            .or_else(|| self.m.turns.last().map(|t| t.t_end))
            .unwrap_or(0.0);
        for (t, level) in [(LV2_AT, Level::Lv2), (LV3_AT, Level::Lv3)] {
            if t < end {
                for side in [Side::A, Side::B] {
                    self.m.unlocks.push(Unlock { t, side, level });
                }
            }
        }
        // a stable sort: unlocks at one time keep the order they came in
        self.m.unlocks.sort_by(|a, b| a.t.total_cmp(&b.t));
        self.m
    }

    /// The levels of `side`'s specials ready at its turn's aim `t_aim`, in the kit's order, on the own turn it is
    /// playing.
    fn avail(&self, side: Side, t_aim: f64) -> Vec<Level> {
        let team = &self.sides[side.index()];
        let back = |fired: Option<u32>| fired.is_none_or(|j| team.turns >= j + 2);
        let mut levels = Vec::new();
        if t_aim >= LV2_AT && back(team.fired[0]) {
            levels.push(Level::Lv2);
        }
        if t_aim >= LV3_AT && back(team.fired[1]) {
            levels.push(Level::Lv3);
        }
        if !team.low_fired && self.total(side) < LOW_UNDER {
            levels.push(Level::Low);
        }
        levels
    }

    /// What `side`'s specials work on: the enemy's last special, and what each of the side's balls lost in the
    /// enemy's last turn (the damage that went off at its aim included), hit by hit.
    fn ctx(&self, side: Side) -> SpecialCtx {
        let enemy = side.other();
        let lost = (self.m.turns.iter().rev())
            .find(|t| t.side == enemy)
            .map(|t| {
                (t.hits.iter())
                    .filter(|h| h.damage > 0.0 && self.world.balls[h.ball].side == side)
                    .map(|h| (h.ball, h.damage))
                    .collect()
            })
            .unwrap_or_default();
        SpecialCtx {
            enemy_last: self.sides[enemy.index()].last,
            lost_last_enemy_turn: lost,
        }
    }

    /// The HP `side`'s balls add up to.
    fn total(&self, side: Side) -> f64 {
        (self.world.balls.iter()).filter(|b| b.side == side).map(|b| b.hp).sum()
    }

    /// The low special of `side` becomes ready at `t` where its balls went from `was` to `now`, under 250 from not:
    /// while it has a ball left and has not fired it. Every such fall unlocks it, so it re-arms (ruling R57): a side
    /// that a rewind healed back over 250 before it fired its low special (which [`Fight::avail`] then holds back)
    /// unlocks it again at its next fall under 250, and its low sting sounds again.
    fn low_unlock(&mut self, side: Side, was: f64, now: f64, t: f64) {
        if was >= LOW_UNDER && now < LOW_UNDER && now > 0.0 && !self.sides[side.index()].low_fired {
            self.m.unlocks.push(Unlock {
                t,
                side,
                level: Level::Low,
            });
        }
    }
}

impl Team {
    /// The side's shooter for the turn it is playing, and the frozen balls passed over, which thaw: its next live
    /// ball that is not frozen, from where its order stands, which moves on past it. `None` where every live ball is
    /// frozen (they all thaw).
    fn take(&mut self, world: &mut World) -> (Option<usize>, Vec<usize>) {
        let n = self.balls.len();
        let mut thawed = Vec::new();
        for step in 0..n {
            let place = (self.at + step) % n;
            let i = self.balls[place];
            let ball = &mut world.balls[i];
            if !ball.alive() {
                continue;
            }
            if ball.frozen {
                ball.frozen = false;
                thawed.push(i);
                continue;
            }
            self.at = (place + 1) % n;
            return (Some(i), thawed);
        }
        (None, thawed)
    }

    /// The ball that would shoot the side's next turn as `world` stands: its next live ball that is not frozen, from
    /// where its order stands.
    fn peek(&self, world: &World) -> Option<usize> {
        let n = self.balls.len();
        (0..n)
            .map(|step| self.balls[(self.at + step) % n])
            .find(|&i| world.balls[i].alive() && !world.balls[i].frozen)
    }
}

/// What the hits `plan` lands on `ball` can take from it, least and most ([`Turn::forecast`]): their sum, but for the one
/// a dome over it takes, times the ends of the spread.
fn forecast(world: &World, plan: &Planned, ball: usize) -> [f64; 2] {
    let mut dome = world.balls[ball].shield || plan.status.contains(&(ball, StatusKind::Shield));
    let mut hits: Vec<&PlannedHit> = plan.hits.iter().filter(|h| h.ball == ball).collect();
    hits.sort_by_key(|h| h.slot);
    let sum: f64 = (hits.iter())
        .filter(|_| !mem::replace(&mut dome, false))
        .map(|h| h.damage)
        .sum();
    [sum * (1.0 - SPREAD), sum * (1.0 + SPREAD)]
}

/// The HP `side`'s balls add up to in `hp` (every ball's, in their order).
fn side_total(world: &World, hp: &[f64], side: Side) -> f64 {
    (world.balls.iter().zip(hp))
        .filter(|(b, _)| b.side == side)
        .map(|(_, &hp)| hp)
        .sum()
}

/// How the hits of `plan` would land on `world`, worked out as [`apply`] lands them: the plan's domes go up, then its
/// hits land in slot order (the plan's order within a slot), a dome taking a hit whole and breaking, any other hit
/// taking at most what its ball has. A hit on a ball that has popped does nothing and is left out. With the place
/// among them of the hit that leaves a side with no ball, where one does.
fn landings(world: &World, plan: &Planned) -> (Vec<Landed>, Option<usize>) {
    let balls = &world.balls;
    let mut hp: Vec<f64> = balls.iter().map(|b| b.hp).collect();
    let mut shield: Vec<bool> = balls.iter().map(|b| b.shield).collect();
    for &(i, what) in &plan.status {
        if what == StatusKind::Shield && hp[i] > 0.0 {
            shield[i] = true;
        }
    }
    let mut order: Vec<usize> = (0..plan.hits.len()).collect();
    order.sort_by_key(|&k| plan.hits[k].slot);
    let (mut landed, mut ko) = (Vec::with_capacity(order.len()), None);
    for k in order {
        let i = plan.hits[k].ball;
        if hp[i] <= 0.0 {
            continue;
        }
        if mem::replace(&mut shield[i], false) {
            landed.push(Landed {
                k,
                damage: 0.0,
                shielded: true,
                popped: false,
            });
            continue;
        }
        let damage = plan.hits[k].damage.min(hp[i]);
        hp[i] -= damage;
        let popped = hp[i] <= 0.0;
        landed.push(Landed {
            k,
            damage,
            shielded: false,
            popped,
        });
        let side = balls[i].side;
        if popped && ko.is_none() && !(0..balls.len()).any(|j| balls[j].side == side && hp[j] > 0.0) {
            ko = Some(landed.len() - 1);
        }
    }
    (landed, ko)
}

/// Cuts `plan` at the eighth `slot`, where it wins the match: its hits, bites and marks after it go, and so do its
/// traces' contacts after it (a split's piece or a chain's jump whose contacts all came after it goes whole; the paths
/// stay as they flew), and what it would do to a ball none of whose hits are left (a freeze, a weakening, damage left
/// to go off); its domes and heals stay. Whether it cut anything: nothing where the plan does nothing after that
/// eighth.
fn cut(plan: &mut Planned, slot: u8) -> bool {
    let after = plan.hits.iter().any(|h| h.slot > slot)
        || plan.bites.iter().any(|b| b.slot > slot)
        || plan.marks.iter().any(|m| m.slot > slot);
    if !after {
        return false;
    }
    let hit: Vec<usize> = plan.hits.iter().map(|h| h.ball).collect();
    plan.hits.retain(|h| h.slot <= slot);
    plan.bites.retain(|b| b.slot <= slot);
    plan.marks.retain(|m| m.slot <= slot);
    let gone = |ball: usize| hit.contains(&ball) && !plan.hits.iter().any(|h| h.ball == ball);
    plan.status
        .retain(|&(ball, what)| matches!(what, StatusKind::Shield | StatusKind::Healed(_)) || !gone(ball));
    plan.pending.retain(|&(ball, _)| !gone(ball));
    let mut own = true;
    plan.traces.retain_mut(|tr| {
        let touched = !tr.contacts.is_empty();
        tr.contacts.retain(|&(_, s)| s <= slot);
        // the shot's own way stays: it flew
        mem::replace(&mut own, false) || !touched || !tr.contacts.is_empty()
    });
    true
}

/// Whether one of the ways `traces` flies through a hole `side` opened on purpose: a point of its path, up to its last
/// contact, on a cell of `cover` that side opened on purpose. A way that touched nothing flew through nothing.
fn through_hole(cover: &CoverGrid, traces: &[Trace], side: Side) -> bool {
    traces.iter().any(|tr| {
        let Some(&(last, _)) = tr.contacts.last() else {
            return false;
        };
        let pts = &tr.path.pts;
        // how far along the path each point lies, summed as `shot::lengths` sums it, so the contact's point is at
        // its contact's share exactly
        let length: f64 = pts.windows(2).fold(0.0, |l, w| l + dist(w[0], w[1]));
        let mut along = 0.0;
        pts.iter().enumerate().any(|(i, &p)| {
            if i > 0 {
                along += dist(pts[i - 1], p);
            }
            share(along, length) <= last && cover.opener_at(p[0], p[1]).is_some_and(|o| o.side == side)
        })
    })
}

#[cfg(test)]
mod tests;
