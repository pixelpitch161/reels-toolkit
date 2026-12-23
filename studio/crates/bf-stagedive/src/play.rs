//! Playing a match from a set-up and a seed (design sections 5.4, 5.8 and 5.9).
//!
//! `Generator::new(seed)` makes every draw: first the coin (or a Free For All's turn order), then the brains' draws
//! turn by turn. Each turn the side's guards end and its stickies pop at the turn's start, the brain decides, the
//! mover walks on beats 2 and 3, walls whose time is up come down, the play lands from the one of the second bar,
//! and cracks due this turn give way after it.

use crate::brain::{BrainCtx, Play, decide, give_way, holder_of};
use crate::kit::{Kit, Level, Power, Special, kit, no_moves};
use crate::lineup::{Formation, Kind, formation};
use crate::power::{Aim, Event, What, act, push};
use crate::record::{FighterInfo, Floor, Match, Out, TimedEvent, Turn, TurnPlay, Unlock};
use crate::special::{SpecialCtx, act_special};
use crate::stage::{STAGE_RANGE, Sq, Stage, size_for};
use crate::time::{Clock, LV2_AT, LV3_AT, TurnTimes};
use crate::world::{FighterState, Guard, MoveEnd, Moved, World, slide};
use bf_core::fightfile::{self, FightFile, NameStatus};
use bf_core::rng::Generator;
use std::collections::BTreeSet;
use std::fmt;

/// Why a set-up was refused, in plain words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiveError(pub String);

impl fmt::Display for DiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DiveError {}

/// Everything a match is played from.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The kind of match.
    pub kind: Kind,
    /// Each side's kits in line-up order (a Free For All: one each).
    pub sides: Vec<Vec<&'static Kit>>,
    /// The stage's side in squares.
    pub stage: u8,
    /// The start squares, fighter by fighter, side by side.
    pub squares: Vec<Sq>,
    /// The video's clock.
    pub clock: Clock,
    /// The seed.
    pub seed: u64,
    /// How much each brain minds its own danger (1 the plain weight).
    pub caution: f64,
    /// The brains' warm-up: how many turns a fighter must have moved before putting it out is worth anything
    /// ([`WARM_UP`]).
    pub warm_up: u16,
}

impl Setup {
    /// A set-up from the fighters' roster keys, side by side (a Free For All: one a side). Each fighter needs a
    /// Stage Dive row, and the counts must fit the kind (ruling 9): a one on one 1 v 1; squads 2 to 4 a side, one
    /// instrument a side; mixed pairs 2 a side of two different instruments; a Free For All 3 to 6, one each.
    /// `stage` None takes [`size_for`] the head count, else 5 to 8; `squares` None takes the formation's squares
    /// (Ring for a Free For All), else they must be one a fighter, on the stage and apart. Caution is [`CAUTION`]
    /// and the warm-up [`WARM_UP`].
    pub fn new(
        kind: Kind,
        names: &[Vec<String>],
        stage: Option<u8>,
        squares: Option<Vec<Sq>>,
        formation_preset: Formation,
        clock: Clock,
        seed: u64,
    ) -> Result<Setup, DiveError> {
        let refuse = |words: &str| Err(DiveError(words.to_string()));
        let mut sides = Vec::with_capacity(names.len());
        for side in names {
            let mut kits = Vec::with_capacity(side.len());
            for name in side {
                match kit(name) {
                    Some(k) => kits.push(k),
                    None => return refuse(&no_moves(name)),
                }
            }
            sides.push(kits);
        }
        check_counts(kind, &sides)?;
        let counts: Vec<u8> = sides.iter().map(|s| s.len() as u8).collect();
        let heads: usize = sides.iter().map(Vec::len).sum();
        let n = match stage {
            None => size_for(heads),
            Some(n) if (STAGE_RANGE.0..=STAGE_RANGE.1).contains(&n) => n,
            Some(_) => return refuse("the stage is 5 by 5 to 8 by 8"),
        };
        let squares = squares.unwrap_or_else(|| formation(n, &counts, formation_preset));
        let board = Stage { n };
        let apart = squares.iter().collect::<BTreeSet<_>>().len() == squares.len();
        if squares.len() != heads || !apart || !squares.iter().all(|&s| board.on(s)) {
            return refuse("start squares must be on the stage, one a fighter");
        }
        Ok(Setup {
            kind,
            sides,
            stage: n,
            squares,
            clock,
            seed,
            caution: CAUTION,
            warm_up: WARM_UP,
        })
    }

    /// The set-up a Stage Dive fight file holds, played from `seed`: its `[stage_dive]` settings
    /// ([`bf_core::fightfile::DiveSettings`]) on the clock of its tempo. The file is checked as `validate` checks it
    /// (every name counts as in the roster here) and then as [`Setup::new`] checks a set-up, so a fighter without a
    /// Stage Dive row is refused in plain words; a file of another game is "not a Stage Dive file". Squares in the
    /// file are the start; without them the start's preset (Line, Wall, Arrow or Ring) places the fighters.
    pub fn from_fight_file(ff: &FightFile, seed: u64) -> Result<Setup, DiveError> {
        if ff.game != fightfile::Game::StageDive {
            return Err(DiveError("not a Stage Dive file".to_string()));
        }
        ff.validate(&|_| NameStatus::Known)
            .map_err(|e| DiveError(e.to_string()))?;
        let d = &ff.dive;
        // the old rules on the new file, until the new engine has taken over: any stage is the plain square
        let one_instrument = d.sides.iter().all(|s| s.iter().all(|n| *n == s[0]));
        let kind = match d.kind.as_str() {
            "teams" if !one_instrument => Kind::Pairs,
            "teams" => Kind::Squads,
            word => Kind::from_word(word).ok_or_else(|| DiveError(format!("{word} is no kind of match")))?,
        };
        // `validate` lets only these words through; the dice and by hand come with their squares
        let preset = match d.start.as_str() {
            "wall" => Formation::Wall,
            "arrow" => Formation::Arrow,
            "apart" => Formation::Ring,
            _ => Formation::Line,
        };
        let squares =
            (!d.squares.is_empty()).then(|| d.squares.iter().map(|&[c, r]| Sq::new(c as i8, r as i8)).collect());
        Setup::new(
            kind,
            &d.sides,
            None,
            squares,
            preset,
            Clock::of_tempo(ff.tempo_bpm),
            seed,
        )
    }

    /// The same set-up with another seed.
    pub fn with_seed(&self, seed: u64) -> Setup {
        Setup { seed, ..self.clone() }
    }
}

/// How much the brains mind their own danger (IB3: guard the team), the same at every bar count: the plain weight.
/// Measured with `examples/tune.rs` once the warm-up was one turn (ruling 28): caution barely moves the pace, 0.15 and
/// 1.0 keep a fit share of at least 1 percent at every setting (0.3 and 0.5 dipped to 0.8 percent on one, mixed pairs
/// at 36 bars, near the line either way), so the highest is taken; a teetering teammate then costs 83 against the
/// brain's tie-break draw of 6 either way.
pub const CAUTION: f64 = 1.0;

/// The brains' warm-up, the same for every set-up (ruling 28): a fighter is cold until it has been its side's mover
/// once, so nobody is put out before it has pushed (FT3). A warm-up from the clock would be a clock game (IP1).
pub const WARM_UP: u16 = 1;

/// Whether the sides fit the kind (ruling 9).
fn check_counts(kind: Kind, sides: &[Vec<&'static Kit>]) -> Result<(), DiveError> {
    let refuse = |words: &str| Err(DiveError(words.to_string()));
    let one_instrument = |s: &[&Kit]| s.iter().all(|k| k.fighter == s[0].fighter);
    match kind {
        Kind::Duel if sides.len() != 2 || sides.iter().any(|s| s.len() != 1) => {
            refuse("a one on one has one fighter a side")
        }
        Kind::Squads if sides.len() != 2 || sides.iter().any(|s| !(2..=4).contains(&s.len())) => {
            refuse("a squad side has 2 to 4 fighters")
        }
        Kind::Squads if !sides.iter().all(|s| one_instrument(s)) => refuse("a squad side is one instrument"),
        Kind::Pairs if sides.len() != 2 || sides.iter().any(|s| s.len() != 2) => {
            refuse("mixed pairs have 2 fighters a side")
        }
        Kind::Pairs if sides.iter().any(|s| one_instrument(s)) => refuse("a mixed pair is two different instruments"),
        Kind::FreeForAll if !(3..=6).contains(&sides.len()) || sides.iter().any(|s| s.len() != 1) => {
            refuse("a Free For All has 3 to 6 fighters, one each")
        }
        _ => Ok(()),
    }
}

/// Plays the match from its seed. With `record` false the steps, the slides' paths and the floor are left empty
/// (the search does not draw); everything else is the same.
pub fn run(setup: &Setup, record: bool) -> Match {
    let mut game = Game::new(setup, record);
    for n in 1..=setup.clock.max_turns() {
        if game.winner.is_some() {
            break;
        }
        game.turn(n);
    }
    game.finish()
}

/// The levels LV2 and LV3, which come back after firing, in the order of a holder's `ready_at`.
const CLOCKED: [(Level, f64); 2] = [(Level::Lv2, LV2_AT), (Level::Lv3, LV3_AT)];

/// One set of specials and its state.
#[derive(Clone, Debug)]
struct Holder {
    /// The fighter holding it.
    fighter: usize,
    /// Its side.
    side: u8,
    /// LV2, LV3 and LOW lit now.
    lit: [bool; 3],
    /// For LV2 and LV3: the holder's side's own turn from which it is back (0: never fired).
    ready_at: [u32; 2],
    /// Whether its LOW has fired.
    low_used: bool,
}

/// The index of a level in a holder's `lit`.
fn slot_of(level: Level) -> usize {
    match level {
        Level::Lv2 => 0,
        Level::Lv3 => 1,
        Level::Low => 2,
    }
}

/// A match being played.
struct Game<'s> {
    setup: &'s Setup,
    record: bool,
    ffa: bool,
    world: World,
    rng: Generator,
    /// The sides in opening order (a Free For All's drawn turn order).
    order: Vec<u8>,
    /// Two sides: the side to move next.
    next: u8,
    /// A Free For All: where in `order` to look for the next mover.
    ffa_pos: usize,
    /// How many fighters each side started with.
    counts: Vec<usize>,
    /// Own turns taken by each side.
    side_turns: Vec<u32>,
    holders: Vec<Holder>,
    /// Each side's last special as fired, with the turn and its mover's power.
    last_special: Vec<Option<(u32, &'static Special, Power)>>,
    /// Whether each side has fired an LV2 and an LV3 this match.
    levels_fired: Vec<[bool; 2]>,
    /// Two sides: the stage before each side's last turn.
    before: Vec<Option<World>>,
    /// A Free For All: the stage before the turn just played.
    before_last: Option<World>,
    /// The round being played (one on one).
    round: u8,
    rounds: Vec<u8>,
    /// A one on one: the next turn is the round card, and this side lost the round.
    card: Option<u8>,
    turns: Vec<Turn>,
    unlocks: Vec<Unlock>,
    winner: Option<u8>,
    ko_turn: Option<u32>,
    t_ko: Option<f64>,
    /// The stage just before the last turn's walk, for the tests' walk check.
    #[cfg(test)]
    walked_from: Option<World>,
    /// The specials offered to the side on the last turn its brain decided, for the tests' holder check.
    #[cfg(test)]
    offered: Vec<(usize, Level)>,
}

impl<'s> Game<'s> {
    /// The fighters on their start squares, and the first draw: the coin, or a Free For All's turn order.
    fn new(setup: &'s Setup, record: bool) -> Game<'s> {
        let mut fighters = Vec::with_capacity(setup.squares.len());
        for (side, kits) in setup.sides.iter().enumerate() {
            for &k in kits {
                fighters.push(FighterState::new(side as u8, k, setup.squares[fighters.len()]));
            }
        }
        let world = World::new(Stage { n: setup.stage }, fighters);
        let mut rng = Generator::new(setup.seed);
        let ffa = setup.kind == Kind::FreeForAll;
        let k = setup.sides.len();
        let order: Vec<u8> = if ffa {
            rng.permutation(k).into_iter().map(|s| s as u8).collect()
        } else {
            let opener = u8::from(rng.random() >= 0.5);
            vec![opener, 1 - opener]
        };
        let holders = (0..world.fighters.len())
            .filter(|&f| setup.kind != Kind::Squads || f == 0 || world.fighters[f - 1].side != world.fighters[f].side)
            .map(|f| Holder {
                fighter: f,
                side: world.fighters[f].side,
                lit: [false; 3],
                ready_at: [0; 2],
                low_used: false,
            })
            .collect();
        Game {
            setup,
            record,
            ffa,
            world,
            rng,
            next: order[0],
            order,
            ffa_pos: 0,
            counts: setup.sides.iter().map(Vec::len).collect(),
            side_turns: vec![0; k],
            holders,
            last_special: vec![None; k],
            levels_fired: vec![[false; 2]; k],
            before: vec![None; k],
            before_last: None,
            round: 1,
            rounds: Vec::new(),
            card: None,
            turns: Vec::new(),
            unlocks: Vec::new(),
            winner: None,
            ko_turn: None,
            t_ko: None,
            #[cfg(test)]
            walked_from: None,
            #[cfg(test)]
            offered: Vec::new(),
        }
    }

    /// The match as played.
    fn finish(self) -> Match {
        let fighters = self
            .setup
            .sides
            .iter()
            .flatten()
            .zip(&self.world.fighters)
            .zip(&self.setup.squares)
            .map(|((k, f), &start)| FighterInfo {
                side: f.side,
                name: k.fighter.to_string(),
                size: k.size,
                start,
            })
            .collect();
        Match {
            kind: self.setup.kind,
            stage: self.setup.stage,
            seed: self.setup.seed,
            clock: self.setup.clock,
            fighters,
            order: self.order,
            turns: self.turns,
            unlocks: self.unlocks,
            rounds: self.rounds,
            winner: self.winner,
            ko_turn: self.ko_turn,
            t_ko: self.t_ko,
        }
    }

    /// The side to move: two sides alternate; a Free For All goes round its order, skipping the fallen.
    fn next_side(&mut self) -> u8 {
        if !self.ffa {
            return self.next;
        }
        let k = self.order.len();
        for j in 0..k {
            let i = (self.ffa_pos + j) % k;
            let side = self.order[i];
            if self.world.alive(side) > 0 {
                self.ffa_pos = i + 1;
                return side;
            }
        }
        self.order[self.ffa_pos % k]
    }

    /// Whether a holder's set can still be fired: a squad's while its side has someone in, a one on one's always
    /// (both come back each round), otherwise while the holder is in.
    fn usable(&self, h: &Holder) -> bool {
        match self.setup.kind {
            Kind::Squads => self.world.alive(h.side) > 0,
            Kind::Duel => true,
            Kind::Pairs | Kind::FreeForAll => !self.world.fighters[h.fighter].out,
        }
    }

    /// Lights LV2 and LV3 at a turn's start `t`: from the clock for a holder that never fired one, or back from a
    /// recharge on the moving side's own turn.
    fn light_clocked(&mut self, t: f64, moving: Option<u8>) {
        for i in 0..self.holders.len() {
            if !self.usable(&self.holders[i]) {
                continue;
            }
            let h = &mut self.holders[i];
            for (k, &(level, at)) in CLOCKED.iter().enumerate() {
                let back =
                    h.ready_at[k] == 0 || (moving == Some(h.side) && self.side_turns[h.side as usize] >= h.ready_at[k]);
                if !h.lit[k] && t >= at && back {
                    h.lit[k] = true;
                    self.unlocks.push(Unlock {
                        t,
                        holder: h.fighter,
                        side: h.side,
                        level,
                    });
                }
            }
        }
    }

    /// Lights the LOW of the holders on `side` (or, `None`, of every holder still usable) at `t`, once a match.
    fn light_low(&mut self, side: Option<u8>, t: f64) {
        for i in 0..self.holders.len() {
            let h = &self.holders[i];
            if h.lit[2] || h.low_used || side.is_some_and(|s| s != h.side) || !self.usable(h) {
                continue;
            }
            let h = &mut self.holders[i];
            h.lit[2] = true;
            self.unlocks.push(Unlock {
                t,
                holder: h.fighter,
                side: h.side,
                level: Level::Low,
            });
        }
    }

    /// LOW after outs (squads and pairs: a side first down a fighter; a Free For All: the last two). A one on one's
    /// LOW lights at the round's end instead.
    fn low_after(&mut self, outs: &[Out]) {
        match self.setup.kind {
            Kind::Squads | Kind::Pairs => {
                for side in 0..2u8 {
                    if self.world.alive(side) < self.counts[side as usize]
                        && let Some(o) = outs.iter().find(|o| self.world.fighters[o.who].side == side)
                    {
                        self.light_low(Some(side), o.t);
                    }
                }
            }
            Kind::FreeForAll => {
                let left = self.world.fighters.iter().filter(|f| !f.out).count();
                if left <= 2
                    && let Some(o) = outs.last()
                {
                    self.light_low(None, o.t);
                }
            }
            Kind::Duel => {}
        }
    }

    /// The side that has won the round or match after a play by `mover_side`, if any (ruling 23: when nobody is
    /// left at all, the mover's side).
    fn decided(&self, mover_side: u8) -> Option<u8> {
        if self.ffa {
            let mut left = self.world.fighters.iter().filter(|f| !f.out);
            return match (left.next(), left.next()) {
                (None, _) => Some(mover_side),
                (Some(f), None) => Some(f.side),
                _ => None,
            };
        }
        match (self.world.alive(0) == 0, self.world.alive(1) == 0) {
            (true, true) => Some(mover_side),
            (true, false) => Some(1),
            (false, true) => Some(0),
            _ => None,
        }
    }

    /// A round or the match is won by `w` on turn `n`, its last dive landing at `t`.
    fn win(&mut self, w: u8, n: u32, t: f64) {
        if self.setup.kind == Kind::Duel {
            self.rounds.push(w);
            if self.rounds.iter().filter(|&&r| r == w).count() < 2 {
                self.card = Some(1 - w);
                self.light_low(Some(1 - w), t);
                return;
            }
        }
        self.winner = Some(w);
        self.ko_turn = Some(n);
        self.t_ko = Some(t);
    }

    /// Plays turn `n` and records it.
    fn turn(&mut self, n: u32) {
        #[cfg(test)]
        {
            self.walked_from = None;
            self.offered.clear();
        }
        let clock = self.setup.clock;
        let t_start = clock.t_aim(n);
        let t_one = clock.t_one(n);
        if let Some(loser) = self.card.take() {
            self.round_card(n, loser);
            return;
        }
        let s = self.next_side();
        self.world.turn = n;
        self.world.wall_until = clock.t_one(n + 2);
        let snapshot = self.world.clone();
        for f in self.world.fighters.iter_mut().filter(|f| f.side == s) {
            f.guard = Guard::None;
        }
        let mut outs = Vec::new();
        let pops = self.pop_stickies(s, t_start, &mut outs);
        let enemy_before = if self.ffa {
            self.before_last.replace(snapshot)
        } else {
            self.before[s as usize] = Some(snapshot);
            self.before[1 - s as usize].take()
        };
        self.side_turns[s as usize] += 1;
        self.light_clocked(t_start, Some(s));
        self.count_outs(&outs);
        self.low_after(&outs);
        if let Some(w) = self.decided(s) {
            let t = outs.iter().map(|o| o.t).fold(t_start, f64::max);
            self.win(w, n, t);
            self.push_turn(
                n,
                s,
                None,
                TurnPlay::Over,
                pops,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                outs,
            );
            return;
        }
        if self.world.alive(s) == 0 {
            self.world.walls.retain(|w| w.until > t_one);
            let first_new = outs.len();
            let falls = self.give_way(n, &mut outs);
            self.low_after(&outs[first_new..]);
            if let Some(w) = self.decided(s) {
                let t = outs.iter().map(|o| o.t).fold(t_start, f64::max);
                self.win(w, n, t);
            }
            self.push_turn(n, s, None, TurnPlay::Over, pops, Vec::new(), Vec::new(), falls, outs);
            self.after_play(s, &[], None);
            return;
        }
        self.play(n, s, pops, outs, enemy_before);
    }

    /// The side's turn proper: the brain decides, the mover walks and plays, cracks give way, and the round or
    /// match may end.
    fn play(&mut self, n: u32, s: u8, pops: Vec<TimedEvent>, mut outs: Vec<Out>, enemy_before: Option<World>) {
        let clock = self.setup.clock;
        let (t_start, t_one) = (clock.t_aim(n), clock.t_one(n));
        // Rooted and weakened apply to this turn and clear at its end; weakened pushes 1 less (ruling 13).
        let flagged: Vec<usize> = (0..self.world.fighters.len())
            .filter(|&f| {
                let x = &self.world.fighters[f];
                x.side == s && (x.rooted || x.weakened)
            })
            .collect();
        let mut saved = Vec::new();
        for &f in &flagged {
            let x = &mut self.world.fighters[f];
            if x.weakened {
                saved.push((f, x.power));
                x.power.sends = weaker(x.power.sends);
                x.power.rested = weaker(x.power.rested);
            }
        }
        let available: Vec<(usize, Level)> = self
            .holders
            .iter()
            .filter(|h| h.side == s)
            .flat_map(|h| {
                [Level::Lv2, Level::Lv3, Level::Low]
                    .into_iter()
                    .filter(|&l| h.lit[slot_of(l)])
                    .map(|l| (h.fighter, l))
            })
            .collect();
        // The other side's last special; in a Free For All the latest fired by anyone else.
        let enemy_last = (0..self.last_special.len())
            .filter(|&o| o != s as usize)
            .filter_map(|o| self.last_special[o])
            .max_by_key(|l| l.0)
            .map(|l| (l.1, l.2));
        let ctx = BrainCtx {
            turn: n,
            available,
            special: SpecialCtx {
                enemy_last,
                before_enemy_turn: enemy_before.as_ref(),
                ffa: self.ffa,
            },
            caution: self.setup.caution,
            warm_up: self.setup.warm_up,
            fired: self.levels_fired[s as usize],
            ffa: self.ffa,
        };
        let choice = decide(&self.world, s, &ctx, &mut self.rng);
        let mover = choice.mover;
        self.world.fighters[mover].moves = self.world.fighters[mover].moves.saturating_add(1);
        #[cfg(test)]
        {
            self.walked_from = Some(self.world.clone());
            self.offered = ctx.available.clone();
        }
        let mut steps = Vec::new();
        let times = clock.step_times(n, choice.walk.len() as u8);
        assert_eq!(times.len(), choice.walk.len(), "one step time per walk square");
        for (&t, &sq) in times.iter().zip(&choice.walk) {
            self.world.fighters[mover].sq = sq;
            if self.record {
                steps.push((t, sq));
            }
        }
        self.world.fighters[mover].walked = !choice.walk.is_empty();
        self.world.walls.retain(|w| w.until > t_one);
        let was_out: Vec<bool> = self.world.fighters.iter().map(|f| f.out).collect();
        let power = self.world.fighters[mover].power;
        let (events, play) = match choice.play {
            Play::Move(aim) => (act(&mut self.world, mover, &power, &aim, 0), TurnPlay::Move),
            Play::Nobody => (act(&mut self.world, mover, &power, &Aim::nobody(), 0), TurnPlay::Nobody),
            Play::Special { level, aim } => {
                let holder = holder_of(&self.world, mover, level, &ctx.available, self.ffa)
                    .expect("the brain fires only a special the side holds");
                let sp = self.world.fighters[holder]
                    .kit
                    .specials
                    .iter()
                    .find(|x| x.level == level)
                    .expect("every kit has a special of each level");
                let events = act_special(&mut self.world, mover, sp, &aim, &ctx.special);
                self.fired(holder, s, level);
                let full = saved.iter().find(|x| x.0 == mover).map_or(power, |x| x.1);
                self.last_special[s as usize] = Some((n, sp, full));
                let play = TurnPlay::Special {
                    level,
                    name: sp.name.to_string(),
                    form: sp.form,
                };
                (events, play)
            }
        };
        let first_new = outs.len();
        let events = self.time_events(n, mover, events, &mut outs);
        let falls = self.give_way(n, &mut outs);
        // A fighter put out with no event of its own: recorded at the one, over its last square.
        for (f, (x, &was)) in self.world.fighters.iter().zip(&was_out).enumerate() {
            if x.out && !was && !outs[first_new..].iter().any(|o| o.who == f) {
                let friendly = f != mover && x.side == s;
                outs.push(Out {
                    t: t_one,
                    who: f,
                    by: (f != mover).then_some(mover),
                    over: x.sq,
                    hole: self.world.holes.contains(&x.sq),
                    friendly,
                });
            }
        }
        self.count_outs(&outs[first_new..]);
        self.low_after(&outs[first_new..]);
        for (f, p) in saved {
            self.world.fighters[f].power = p;
        }
        self.after_play(s, &flagged, Some(mover));
        if let Some(w) = self.decided(s) {
            let t = outs.iter().map(|o| o.t).fold(t_start, f64::max);
            self.win(w, n, t);
        }
        self.push_turn(n, s, Some(mover), play, pops, steps, events, falls, outs);
    }

    /// Marks a special fired: LV2 and LV3 come back on the side's own turn two after this one, LOW never.
    fn fired(&mut self, holder: usize, s: u8, level: Level) {
        let own = self.side_turns[s as usize];
        let h = self
            .holders
            .iter_mut()
            .find(|h| h.fighter == holder)
            .expect("a holder fires");
        h.lit[slot_of(level)] = false;
        match level {
            Level::Low => h.low_used = true,
            Level::Lv2 | Level::Lv3 => {
                h.ready_at[slot_of(level)] = own + 2;
                self.levels_fired[s as usize][slot_of(level)] = true;
            }
        }
    }

    /// The side's stickies pop at the turn's start `t`, each a push of its `sends` (by its fighter's size now) along
    /// its way; a sticky on a fighter already out does nothing.
    fn pop_stickies(&mut self, s: u8, t: f64, outs: &mut Vec<Out>) -> Vec<TimedEvent> {
        if self.world.stickies.is_empty() {
            return Vec::new();
        }
        let (mine, rest): (Vec<_>, Vec<_>) = self
            .world
            .stickies
            .iter()
            .partition(|st| self.world.fighters[st.by].side == s);
        self.world.stickies = rest;
        let mut pops = Vec::new();
        for st in mine {
            if self.world.fighters[st.on].out {
                continue;
            }
            let p = push(&self.world, st.on, st.by, st.dir, st.sends);
            let moved = slide(&mut self.world, &[p]);
            let events = moved
                .into_iter()
                .map(|m| Event {
                    slot: 0,
                    tap: 0,
                    what: What::Moved(m),
                })
                .collect::<Vec<_>>();
            let mut bouncer = None;
            for e in events {
                pops.push(self.timed(e, t, t, st.by, &mut bouncer, outs));
            }
        }
        pops
    }

    /// Times the play's events and records the outs they make. Each lands on its slot and tap of the second bar (a
    /// drop's marks at the turn's start); one that puts someone out is struck a beat before it lands.
    fn time_events(&mut self, n: u32, mover: usize, events: Vec<Event>, outs: &mut Vec<Out>) -> Vec<TimedEvent> {
        let clock = self.setup.clock;
        let mut bouncer = None;
        let mut timed = Vec::with_capacity(events.len());
        for e in events {
            let t = if matches!(e.what, What::Marked(_)) {
                clock.t_aim(n)
            } else {
                clock.t_tap(n, e.slot, e.tap)
            };
            // A beat before it lands: beat 4 of the first bar for a push on the one.
            let strike = if (e.slot, e.tap) == (0, 0) {
                clock.t_strike_off(n)
            } else {
                t - clock.beat()
            };
            timed.push(self.timed(e, t, strike, mover, &mut bouncer, outs));
        }
        timed
    }

    /// One event at `t` (struck at `strike` when it puts someone out), its outs recorded with `by` the pusher (or,
    /// for a pusher put out by a bounce, the fighter that bounced it). Paths are dropped when not recording.
    fn timed(
        &mut self,
        e: Event,
        t: f64,
        strike: f64,
        by: usize,
        bouncer: &mut Option<usize>,
        outs: &mut Vec<Out>,
    ) -> TimedEvent {
        let mut what = e.what;
        let mut puts_out = false;
        if let What::Moved(m) | What::Thrown(m) = &what {
            if m.end == MoveEnd::Bounced {
                *bouncer = Some(m.who);
            }
            if m.who != by && (m.path.len() > 1 || matches!(m.end, MoveEnd::Out { .. })) {
                self.world.fighters[by].pushes = self.world.fighters[by].pushes.saturating_add(1);
            }
            if let MoveEnd::Out { over, hole } = m.end {
                puts_out = true;
                let pusher = if m.who == by { *bouncer } else { Some(by) };
                outs.push(Out {
                    t,
                    who: m.who,
                    by: pusher,
                    over,
                    hole,
                    friendly: pusher.is_some_and(|p| self.world.fighters[p].side == self.world.fighters[m.who].side),
                });
            }
        }
        if !self.record {
            strip_paths(&mut what);
        }
        TimedEvent {
            t,
            t_strike: if puts_out { strike } else { t },
            what,
        }
    }

    /// Cracks due on turn `n` give way at its one: whoever stands on one drops through.
    fn give_way(&mut self, n: u32, outs: &mut Vec<Out>) -> Vec<(f64, Sq)> {
        let t_one = self.setup.clock.t_one(n);
        let falling: Vec<Sq> = self
            .world
            .cracks
            .iter()
            .filter(|c| c.falls_turn == n)
            .map(|c| c.sq)
            .collect();
        for &sq in &falling {
            if let Some(f) = self.world.at(sq) {
                outs.push(Out {
                    t: t_one,
                    who: f,
                    by: None,
                    over: sq,
                    hole: true,
                    friendly: false,
                });
            }
        }
        give_way(&mut self.world);
        falling.into_iter().map(|sq| (t_one, sq)).collect()
    }

    /// Adds each out to its pusher's count, when it was an enemy.
    fn count_outs(&mut self, outs: &[Out]) {
        for o in outs {
            if let Some(by) = o.by.filter(|_| !o.friendly) {
                self.world.fighters[by].outs = self.world.fighters[by].outs.saturating_add(1);
            }
        }
    }

    /// The end of the side's turn: rooted and weakened clear for the fighters they held this turn, the mover is
    /// marked its side's last, and the other side moves next.
    fn after_play(&mut self, s: u8, flagged: &[usize], mover: Option<usize>) {
        for &f in flagged {
            self.world.fighters[f].rooted = false;
            self.world.fighters[f].weakened = false;
        }
        for (i, f) in self.world.fighters.iter_mut().enumerate() {
            if f.side == s {
                f.moved_last = mover == Some(i);
            }
        }
        if !self.ffa {
            self.next = 1 - s;
        }
    }

    /// A one on one's round card: no mover; at its end the stage is clean (holes, walls, cracks, wet, stickies,
    /// guards, roots and weakening cleared, sizes kept) and both fighters stand on their start squares. The round's
    /// loser opens the next.
    fn round_card(&mut self, n: u32, loser: u8) {
        self.round += 1;
        let wins = |side: u8| self.rounds.iter().filter(|&&r| r == side).count() as u8;
        let score = [wins(0), wins(1)];
        let w = &mut self.world;
        w.turn = n;
        w.holes.clear();
        w.walls.clear();
        w.cracks.clear();
        w.wet.clear();
        w.stickies.clear();
        for (f, &start) in w.fighters.iter_mut().zip(&self.setup.squares) {
            f.sq = start;
            f.out = false;
            f.guard = Guard::None;
            f.rooted = false;
            f.weakened = false;
        }
        self.before = vec![None; self.before.len()];
        self.next = loser;
        self.light_clocked(self.setup.clock.t_aim(n), None);
        let round = self.round;
        self.push_turn(
            n,
            loser,
            None,
            TurnPlay::RoundCard { round, score },
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
    }

    /// Records turn `n` as the stage stands at its end.
    #[allow(clippy::too_many_arguments)]
    fn push_turn(
        &mut self,
        n: u32,
        side: u8,
        mover: Option<usize>,
        play: TurnPlay,
        pops: Vec<TimedEvent>,
        steps: Vec<(f64, Sq)>,
        events: Vec<TimedEvent>,
        falls: Vec<(f64, Sq)>,
        outs: Vec<Out>,
    ) {
        let clock = self.setup.clock;
        let w = &self.world;
        let floor = if self.record {
            let mut walls: Vec<Sq> = w.walls.iter().flat_map(|r| r.sqs.iter().copied()).collect();
            walls.sort();
            walls.dedup();
            let mut cracks: Vec<Sq> = w.cracks.iter().map(|c| c.sq).collect();
            cracks.sort();
            Floor {
                holes: w.holes.iter().copied().collect(),
                walls,
                cracks,
                wet: w.wet.iter().copied().collect(),
            }
        } else {
            Floor::default()
        };
        self.turns.push(Turn {
            n,
            round: self.round,
            side,
            mover,
            t_start: clock.t_aim(n),
            t_one: clock.t_one(n),
            t_end: clock.t_end(n),
            play,
            pops,
            steps,
            events,
            falls,
            outs,
            on_stage: (0..self.counts.len() as u8).map(|s| w.alive(s) as u8).collect(),
            teetering: (0..w.fighters.len()).filter(|&f| w.teetering(f)).collect(),
            floor,
        });
    }
}

/// A weakened push: 1 less, but a push of 1 stays 1 and a power that pushes nobody stays at 0.
fn weaker(sends: u8) -> u8 {
    if sends <= 1 { sends } else { sends - 1 }
}

/// Empties every path in the event (the search does not draw).
fn strip_paths(what: &mut What) {
    let clear = |m: &mut Moved| m.path = Vec::new();
    match what {
        What::Moved(m) | What::Thrown(m) | What::Leapt(m) => clear(m),
        What::Rewound(list) => list.iter_mut().for_each(clear),
        _ => {}
    }
}

#[cfg(test)]
mod tests;
