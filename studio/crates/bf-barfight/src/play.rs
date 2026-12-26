//! A Bar Fight played (design sections 5 and 9): [`run`] sets a match up from its [`Setup`] and plays it, turn by
//! turn, into its record, a [`Match`].
//!
//! The seed's generator draws the balls' spots, then the cover, then the coin toss (side A opens where its draw is
//! below 0.5), then each turn's brain which of two ways as good it takes, then each shot as it lands its spreads
//! ([`SPREAD`]), one for each planned hit (but the note that joins a chord, which is a share of them) and then one for each
//! left damage, then for each ball knocked away its new place; nothing else draws. Each side's 1000 HP is split over its balls (the last takes what is left: 333, 333
//! and 334). The sides take turns from the opener, but ice steals one: the side that ices a ball shoots again at once.
//! Turn `n`:
//!
//! 1. At its aim, the damage left on balls goes off, ball by ball in their order, each in the order it was left: a
//!    hit of the turn it was left in by the ball that left it; an eighth later its ring reaches the team mates of that
//!    ball whose edge is within [`BOMB_R`] of its middle, for half. Where it leaves a side with no ball, the match ends
//!    there ([`Play::Over`]).
//! 2. The side's shooter is its next ball in order from where its order stands, past popped balls.
//! 3. The brain ([`decide`]) picks the shot, from the normal attack and the specials ready: the LV2 from the aim at
//!    0:08 on and the LV3 from 0:24 on, each back on the side's second own turn after the one it fired it on, and each at
//!    most [`CHARGES`] times a match; the low special once a match, while the side's balls add up to under 250. Every
//!    number of the shot is times the kit's power, the side's handicap, the fight's damage scale, [`scale`], how loud the
//!    match is ([`LOUD`]) and 0.6 where the shooter is weakened, which spends its weakness.
//! 4. The shot lands ([`apply`]), on the eighths of the hit bar. Each hit, and each damage it leaves, is times a draw
//!    between 0.85 and 1.15. A shot on the ball the side's last shot hit rings after it: the chord ([`Chord`]). The hit
//!    that leaves a side with no ball ends the match, and nothing lands after it: the shooter's own side may be the one,
//!    where a dome throws the blow back.
//! 5. With one or two balls a side a ball of which a blow burst a glass ([`crate::world::glass_ends`]) and that is still in
//!    is knocked to another free place of the page ([`elsewhere`], one draw a knock, after the shot's spreads) by the last
//!    blow the turn's shot lands on it, and is there for all that comes after: the note that joins its chord rings there,
//!    the next turn finds it there. What goes off at an aim knocks a ball before the turn's shooter looks.
//! 6. At its end the domes of the side that did not shoot fold up, and what was iced before the turn thaws.
//!
//! A match that has had all the turns its clock holds ends with no winner.

use std::mem;

use bf_core::fightfile::BALLS;
use bf_core::rng::Generator;

use crate::Side;
use crate::brain::{Choice, Turned, decide, fired_as, ignores_aim};
use crate::cues;
use crate::flight::Path;
use crate::geom::dist;
use crate::kit::{Form, Level, Special, Trick};
use crate::page::{BALL_R, CoverGrid, Owner, cover_pieces, elsewhere, spots};
use crate::read::ending;
use crate::record::{Aim, BallInfo, Bite, Chord, Hit, HitKind, Knock, Mark, Match, Play, Status, Turn, Unlock, Write};
use crate::setup::Setup;
use crate::shot::{Planned, PlannedBite, PlannedHit, Trace, facing, tune_chord};
use crate::special::SpecialCtx;
use crate::time::{Clock, HP_SIDE, LOW_UNDER, LV2_AT, LV3_AT, ko_mean};
use crate::world::{Applied, BallState, Landed, StatusKind, World, apply, shells};

/// Each team size's damage next to 3 a side's, the kits' reference (`TEAM[balls - 1]`), tuned in test matches
/// (`examples/tune.rs`): for each team size, the factor whose K.O.s fall most often on the clock's K.O. turns at the most
/// bar counts and covers, the desk's cover first.
pub const TEAM: [f64; 4] = [0.61, 0.58, 0.58, 0.52];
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
/// How hard a turn's shot hits by how loud the match is at its aim ([`Turn::loud`]): *f*, *ff*, *fff*.
pub const LOUD: [f64; 3] = [1.0, 1.25, 1.5];
/// How often a side can fire its LV2, and its LV3, in a match: nobody sees the same show a third time.
pub const CHARGES: u8 = 2;
/// How far the ring of what goes off on a ball reaches, from its middle to a team mate's edge.
const BOMB_R: f64 = 100.0;
/// What the ring of what goes off does to each team mate it reaches: this share of it.
const BOMB_RING: f64 = 0.5;
/// Whether a side that pops an enemy ball shoots again at once, once in a row. The owner's word is asked for it, so it is
/// off.
const POP_SHOOTS_AGAIN: bool = false;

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
    /// The side whose turn is next, and whether it shoots again after its own.
    next: (Side, bool),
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
    /// The own turns it last fired its LV2 and its LV3 on, and how often it has fired each.
    fired: [(Option<u32>, u8); 2],
    /// Whether it has fired its low special.
    low_fired: bool,
    /// The last special it fired, as its kit has it (a copy is a copy).
    last: Option<&'static Special>,
    /// The ball it is hunting ([`Turn::chord`]).
    chord: Option<Chord>,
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
                shells: shells(setup.bar.balls),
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
            fired: [(None, 0); 2],
            low_fired: false,
            last: None,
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
            next: (opener, false),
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
        let (side, again) = self.next;
        let mut turn = Turn::new(n, side, &self.setup.clock);
        let iced: Vec<usize> = (0..self.world.balls.len())
            .filter(|&i| self.world.balls[i].frozen)
            .collect();
        let over = if let Some(loser) = self.go_off(&mut turn) {
            turn.play = Play::Over;
            let t = turn.hits.last().map_or(turn.t_aim, |h| h.t);
            self.won(loser.other(), n, t);
            true
        } else {
            self.shoot(&mut turn)
        };
        if !over {
            self.fold(&mut turn, &iced);
        }
        // a stable sort: what happened at one time stays in the order it happened
        turn.status.sort_by(|a, b| a.t.total_cmp(&b.t));
        turn.hp = self.world.balls.iter().map(|b| b.hp).collect();
        turn.chord = (self.sides[side.index()].chord).filter(|c| self.world.balls[c.ball].alive());
        let iced = turn.status.iter().any(|s| s.what == StatusKind::Frozen);
        let popped = POP_SHOOTS_AGAIN && !again && turn.hits.iter().any(|h| h.popped && !h.friendly);
        self.next = if iced || popped {
            (side, true)
        } else {
            (side.other(), false)
        };
        self.m.turns.push(turn);
        over
    }

    /// The end of `turn` (step 6 of the module's notes): the domes of the side that did not shoot fold up, and the balls
    /// `iced` before it thaw.
    fn fold(&mut self, turn: &mut Turn, iced: &[usize]) {
        for (i, b) in self.world.balls.iter_mut().enumerate() {
            let dome = b.side != turn.side && mem::replace(&mut b.shield, false);
            let ice = iced.contains(&i) && mem::replace(&mut b.frozen, false);
            for what in [
                dome.then_some(StatusKind::ShieldGone),
                ice.then_some(StatusKind::Thawed),
            ] {
                if let (Some(what), true) = (what, b.alive()) {
                    turn.status.push(Status {
                        t: turn.t_end,
                        ball: i,
                        what,
                    });
                }
            }
        }
    }

    /// The damage left on balls goes off at the turn's aim (step 1 of the module's notes), into `turn`: the side left
    /// with no ball, where one is.
    fn go_off(&mut self, turn: &mut Turn) -> Option<Side> {
        let mut loser = None;
        'all: for i in 0..self.world.balls.len() {
            for p in mem::take(&mut self.world.balls[i].pending) {
                let ball = &self.world.balls[i];
                if !ball.alive() {
                    // an earlier one popped it
                    break;
                }
                let (side, middle) = (ball.side, [ball.x, ball.y]);
                let blow = |slot, ball, damage, [x, y]: [f64; 2], kind| PlannedHit {
                    slot,
                    ball,
                    damage,
                    x,
                    y,
                    kind,
                };
                let mut hits = vec![blow(0, i, p.damage, middle, HitKind::GoesOff)];
                for (j, mate) in self.world.balls.iter().enumerate() {
                    let at = [mate.x, mate.y];
                    if j != i && mate.side == side && dist(middle, at) - BALL_R <= BOMB_R {
                        hits.push(blow(1, j, BOMB_RING * p.damage, facing(at, middle), HitKind::Ring));
                    }
                }
                let plan = Planned {
                    by: p.by,
                    hits,
                    ..Planned::default()
                };
                let owner = Owner {
                    side: self.world.balls[p.by].side,
                    turn: p.from_turn,
                };
                let hp: Vec<f64> = self.world.balls.iter().map(|b| b.hp).collect();
                let done = apply(&mut self.world, &plan, owner);
                let from = (turn.t_aim, p.from_turn);
                loser = self.landed(turn, &done.landed, hp, from, &done.status);
                if loser.is_some() {
                    break 'all;
                }
                self.knock(turn, &done, turn.t_aim);
            }
        }
        // (a stable sort: the rings came after all that went off)
        turn.hits.sort_by(|a, b| a.t.total_cmp(&b.t));
        loser
    }

    /// Writes the blows `landed` of the shot of the turn `from.1`, and what changed on balls with them, into `turn`, the
    /// eighths counted from the time `from.0`; `hp` is every ball's before them. The side left with no ball, where one
    /// is.
    fn landed(
        &mut self,
        turn: &mut Turn,
        landed: &[Landed],
        mut hp: Vec<f64>,
        from: (f64, u32),
        status: &[(usize, StatusKind, u8)],
    ) -> Option<Side> {
        let eighth = self.setup.clock.bar / 8.0;
        let at = |slot: u8| from.0 + f64::from(slot) * eighth;
        let mut ko = None;
        for l in landed {
            let h = &l.hit;
            let side = self.world.balls[h.ball].side;
            let was = side_total(&self.world, &hp, side);
            hp[h.ball] -= l.dealt;
            self.low_unlock(side, was, side_total(&self.world, &hp, side), at(h.slot));
            // whose blow it was: one a dome threw back is still the shooter's own
            let shooters = if h.kind == HitKind::ThrownBack {
                self.world.balls[l.by].side.other()
            } else {
                self.world.balls[l.by].side
            };
            turn.hits.push(Hit {
                t: at(h.slot),
                ball: h.ball,
                by: l.by,
                from_turn: from.1,
                damage: l.dealt,
                friendly: side == shooters,
                popped: l.popped,
                shielded: l.shielded,
                x: h.x,
                y: h.y,
                full: h.damage,
                kind: h.kind,
            });
            if l.popped && !(self.world.balls.iter().zip(&hp)).any(|(b, &hp)| b.side == side && hp > 0.0) {
                ko = Some(side);
            }
        }
        turn.status.extend(status.iter().map(|&(ball, what, slot)| Status {
            t: at(slot),
            ball,
            what,
        }));
        ko
    }

    /// Knocks away the balls of which the shot that did `done`, its eighths counted from `from`, burst a glass and left them
    /// in (step 5 of the module's notes), into `turn`.
    fn knock(&mut self, turn: &mut Turn, done: &Applied, from: f64) {
        let mut burst: Vec<usize> = (done.status.iter())
            .filter(|&&(i, what, _)| what == StatusKind::Shell && self.world.balls[i].alive())
            .map(|&(i, ..)| i)
            .collect();
        burst.sort_unstable();
        burst.dedup();
        let eighth = self.setup.clock.bar / 8.0;
        for i in burst {
            let blow = |l: &&Landed| l.hit.ball == i && !matches!(l.hit.kind, HitKind::Chord(_));
            let Some(slot) = done.landed.iter().rfind(blow).map(|l| l.hit.slot) else {
                continue;
            };
            let me = &self.world.balls[i];
            let (side, old) = (me.side, [me.x, me.y]);
            let middles = |of: &dyn Fn(usize, &BallState) -> bool| -> Vec<[f64; 2]> {
                (self.world.balls.iter().enumerate())
                    .filter(|&(j, b)| of(j, b))
                    .map(|(_, b)| [b.x, b.y])
                    .collect()
            };
            let others = middles(&|j, _| j != i);
            let enemies = middles(&|_, b| b.side != side && b.alive());
            let draw = self.rng.random();
            let Some([x, y]) = elsewhere(side, old, &others, &enemies, &self.world.cover, draw) else {
                continue;
            };
            let t = from + f64::from(slot) * eighth;
            // (what joins in later lands on it where it is by then)
            for h in turn.hits.iter_mut().filter(|h| h.ball == i && h.t > t) {
                (h.x, h.y) = (h.x + x - old[0], h.y + y - old[1]);
            }
            let ball = &mut self.world.balls[i];
            (ball.x, ball.y) = (x, y);
            turn.knocks.push(Knock { t, ball: i, x, y });
        }
        turn.knocks.sort_by(|a, b| a.t.total_cmp(&b.t));
    }

    /// The side's shooter shoots (steps 2 to 4 of the module's notes), into `turn`: whether the shot ended the match.
    fn shoot(&mut self, turn: &mut Turn) -> bool {
        let team = &mut self.sides[turn.side.index()];
        team.turns += 1;
        let shooter = team.take(&self.world);
        turn.ball = Some(shooter);
        let weakened = self.world.balls[shooter].weakened;
        let (plan, form) = self.pick(turn, shooter, weakened);
        let over = self.land(turn, plan, form);
        if weakened {
            // the shot spent its weakness
            self.world.balls[shooter].weakened = false;
            turn.status.push(Status {
                t: turn.t_one,
                ball: shooter,
                what: StatusKind::Recovered,
            });
        }
        over
    }

    /// The brain picks the shot of the ball `shooter` (step 3 of the module's notes), `weakened` or not: its play and
    /// aim go into `turn`; its plan, and the form of the special it fired, if it fired one.
    fn pick(&mut self, turn: &mut Turn, shooter: usize, weakened: bool) -> (Planned, Option<Form>) {
        let (side, s) = (turn.side, turn.side.index());
        let kit = self.setup.kits[s];
        let avail = self.avail(side, turn.t_aim);
        let ctx = self.ctx(side);
        let weak = if weakened { WEAK } else { 1.0 };
        let dmg = kit.power
            * self.setup.handicap[s]
            * self.setup.dmg_scale
            * scale(&self.setup.clock, self.setup.bar.balls)
            * LOUD[usize::from(turn.loud).min(LOUD.len() - 1)]
            * weak;
        let turned = Turned {
            ctx: &ctx,
            chord: self.sides[s].chord,
        };
        let decision = decide(&self.world, side, shooter, kit, &avail, dmg, &turned, &mut self.rng);
        let (play, aimed, form) = match decision.choice {
            Choice::Shot { target, .. } => (Play::Shot, Some(target), None),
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

    /// Lands `plan`, the shot of `turn` (step 4 of the module's notes), into it, `form` the form of the special it fired:
    /// whether it ended the match.
    fn land(&mut self, turn: &mut Turn, mut plan: Planned, form: Option<Form>) -> bool {
        turn.forecast = turn.aim.as_ref().map(|aim| forecast(&self.world, &plan, aim.ball));
        // each hit's spread, then each left damage's, in the plan's order (the module's notes)
        for h in plan.hits.iter_mut().filter(|h| !matches!(h.kind, HitKind::Chord(_))) {
            h.damage *= self.rng.uniform(1.0 - SPREAD, 1.0 + SPREAD);
        }
        tune_chord(&mut plan);
        for (_, p) in &mut plan.pending {
            p.damage *= self.rng.uniform(1.0 - SPREAD, 1.0 + SPREAD);
        }
        let (n, side, s) = (turn.n, turn.side, turn.side.index());
        let owner = Owner { side, turn: n };
        let hp: Vec<f64> = self.world.balls.iter().map(|b| b.hp).collect();
        let done = apply(&mut self.world, &plan, owner);
        if let Some((_, slot)) = done.ko {
            cut(&mut plan, slot);
        }
        let from = (turn.t_one, n);
        let loser = self.landed(turn, &done.landed, hp, from, &done.status);
        if loser.is_none() {
            self.knock(turn, &done, turn.t_one);
        }
        self.sides[s].chord = self.chord_after(side, turn);
        self.write_down(turn, plan, form);
        let Some(loser) = loser else {
            return false;
        };
        let t = turn.hits.last().map_or(turn.t_one, |h| h.t);
        self.won(loser.other(), n, t);
        true
    }

    /// The chord of `side` after its shot `turn`: a note more where the shot itself hit the chord's ball and left it in,
    /// the third closing it; else a new one on the first enemy ball it hit and left in; the old one where it hit no enemy
    /// ball. A blow a dome took hits nobody, and what only flew on to a ball adds no note to its chord.
    fn chord_after(&self, side: Side, turn: &Turn) -> Option<Chord> {
        let old = self.sides[side.index()].chord;
        let struck = |h: &&Hit| h.from_turn == turn.n && h.damage > 0.0 && self.world.balls[h.ball].side != side;
        if !turn.hits.iter().any(|h| struck(&h)) {
            return old;
        }
        let in_play = |h: &&Hit| struck(h) && self.world.balls[h.ball].alive();
        let joined = |c: &Chord| {
            (turn.hits.iter().filter(in_play)).any(|h| h.ball == c.ball && !matches!(h.kind, HitKind::FlyOn(_)))
        };
        match old {
            Some(c) if joined(&c) => (c.notes + 1 < CHORD).then_some(Chord {
                notes: c.notes + 1,
                ..c
            }),
            _ => (turn.hits.iter().find(in_play)).map(|h| Chord { ball: h.ball, notes: 1 }),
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
        // how long before it meets a ball a way from the shooter leaves
        let flies = self.flies(turn, &plan);
        turn.bites = (plan.bites.iter())
            .map(|b| Bite {
                t: clock.eighth(n, b.slot) - passing(b) * flies,
                x: b.x,
                y: b.y,
                r: b.r,
                on_way: b.on_way.is_some(),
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

    /// How long the shot of `turn`, planned as `plan`, flies from its leaving to its first contact, in seconds: the time
    /// the page shows it by ([`cues::leaves`]).
    fn flies(&self, turn: &Turn, plan: &Planned) -> f64 {
        let (own, enemy) = (self.setup.kits[turn.side.index()], turn.side.other().index());
        // whose attack it shows, and which of the four: a kit has its specials in the levels' order
        let (kit, attack) = match &turn.play {
            Play::Special { level, .. } if own.specials[*level as usize].trick == Some(Trick::Copy) => {
                let copied = self.sides[enemy].last.map_or(0, |last| last.level as usize + 1);
                (self.setup.kits[enemy], copied)
            }
            Play::Special { level, .. } => (own, *level as usize + 1),
            _ => (own, 0),
        };
        let flight = plan.traces.first().map_or(kit.attack.flight, |t| t.flight);
        // (an ordinary attack's endings may leave at another beat)
        let shots = (self.m.turns.iter()).filter(|t| t.side == turn.side && t.ball.is_some() && t.play == Play::Shot);
        let nth = ending(shots.count(), self.m.seed, turn.side);
        -cues::leaves(kit.fighter, attack, nth, flight) * self.setup.clock.bar / 4.0
    }

    /// The side fired its special `sp` on the own turn it is playing: an LV2 or LV3 rests two own turns and has a charge
    /// less, the low special is spent, and it is the side's last special.
    fn fired(&mut self, side: Side, sp: &'static Special) {
        let team = &mut self.sides[side.index()];
        match sp.level {
            Level::Lv2 => team.fired[0] = (Some(team.turns), team.fired[0].1 + 1),
            Level::Lv3 => team.fired[1] = (Some(team.turns), team.fired[1].1 + 1),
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
        let back = |(fired, times): (Option<u32>, u8)| times < CHARGES && fired.is_none_or(|j| team.turns >= j + 2);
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
        let last = self.m.turns.iter().rfind(|t| t.side == enemy);
        let lost = (last.iter().flat_map(|t| &t.hits))
            .filter(|h| h.damage > 0.0 && self.world.balls[h.ball].side == side)
            .map(|h| (h.ball, h.damage))
            .collect();
        SpecialCtx {
            enemy_last: self.sides[enemy.index()].last,
            lost_last_enemy_turn: lost,
            enemy_shooter: last.and_then(|t| t.ball),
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
    /// The side's shooter for the turn it is playing: its next live ball from where its order stands, which moves on past
    /// it.
    fn take(&mut self, world: &World) -> usize {
        let i = self.peek(world);
        let place = self.balls.iter().position(|&b| b == i).unwrap_or(0);
        self.at = (place + 1) % self.balls.len();
        i
    }

    /// The ball that would shoot the side's next turn as `world` stands: its next live ball from where its order stands.
    ///
    /// # Panics
    /// When no ball of the side is left: the match is over then.
    fn peek(&self, world: &World) -> usize {
        let n = self.balls.len();
        (0..n)
            .map(|step| self.balls[(self.at + step) % n])
            .find(|&i| world.balls[i].alive())
            .expect("a live ball: the match is not over")
    }
}

/// How much of its way to its first contact a shot still has before it when it tears the bite `b` in passing: 0 for a bite
/// where it lands.
fn passing(b: &PlannedBite) -> f64 {
    b.on_way.map_or(0.0, |share| 1.0 - share)
}

/// What the hits `plan` lands on `ball` can take from it, least and most ([`Turn::forecast`]): their sum times the ends of
/// the spread; nothing where a dome over it takes them.
fn forecast(world: &World, plan: &Planned, ball: usize) -> [f64; 2] {
    if world.balls[ball].shield && !plan.pierces {
        return [0.0; 2];
    }
    let sum: f64 = plan.hits.iter().filter(|h| h.ball == ball).map(|h| h.damage).sum();
    [sum * (1.0 - SPREAD), sum * (1.0 + SPREAD)]
}

/// The HP `side`'s balls add up to in `hp` (every ball's, in their order).
fn side_total(world: &World, hp: &[f64], side: Side) -> f64 {
    (world.balls.iter().zip(hp))
        .filter(|(b, _)| b.side == side)
        .map(|(_, &hp)| hp)
        .sum()
}

/// Cuts `plan` at the eighth `slot`, where it ended the match, for the record: its bites and marks after it go, and so do
/// its traces' contacts after it (a way from ball to ball whose contacts all came after it goes whole; the paths stay as
/// they flew).
fn cut(plan: &mut Planned, slot: u8) {
    plan.bites.retain(|b| b.slot <= slot);
    plan.marks.retain(|m| m.slot <= slot);
    let mut own = true;
    plan.traces.retain_mut(|tr| {
        let touched = !tr.contacts.is_empty();
        tr.contacts.retain(|&(_, s)| s <= slot);
        // the shot's own way stays: it flew
        mem::replace(&mut own, false) || !touched || !tr.contacts.is_empty()
    });
}

#[cfg(test)]
mod tests;
