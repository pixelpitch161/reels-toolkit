//! What a Bar Fight lays over its mastered music (design `r09-sound.md` 3.2 to 3.4 of the better version): from the
//! score to the master's list of blows, breaths and single sounds ([`Late`]). The master makes each as loud as it is
//! written here, in the finished video, whatever the theme and the fighters ([`crate::polish::blows`]).
//!
//! One turn, in the ear: the band leans in over the aim bar, the tune lets go in its last eighth (and before the hardest
//! blows the band, too), the blow falls, the band is back an eighth later. A match, in the ear: it starts a little under itself and ends well over.

use bf_core::dmath;

use crate::music::bar::{BarScore, BarTurn, Blow, Breath, Force, Replay, SEAM_IN, Strikes, Tail, What};
use crate::music::blow::{self, Kit, Weight};
use crate::music::{MusicCtx, MusicError};
use crate::polish::Late;
use crate::polish::blows::{Aim, Hush, LETS_GO, LateHit, Ride, Who};
use crate::traits::Bed;
use crate::{heard, synth};

/// How loud the first blow of an ordinary shot is, by the instrument's weight, LUFS over its first instant.
const ORDINARY: [f64; 3] = [-11.0, -10.7, -10.2];
/// How loud a special's is: its LV2, its LV3, its last resort.
const SPECIAL: [f64; 3] = [-10.0, -9.8, -9.8];
/// The K.O., the loudest thing of the video, over the whole time it is held.
const KO: f64 = -9.0;
/// The build of the last bar lands on this at 0:00, and VS is this loud.
const LANDING: f64 = -10.0;
const VS: f64 = -10.5;
/// What is seen to knock on a shot's way (a bounce off the page's edge): the rim of a drum with the shooter's note.
const KNOCK: f64 = -20.0;
/// What a blow that is not a shot's first loses, dB: a second hit; a ring running over the other balls; one that only
/// cover takes; one that sticks; a shot flying on from a popped ball; the side's chord of two and of three.
const AGAIN: f64 = -2.5;
const ROLLING: f64 = -4.0;
const COVER: f64 = -3.0;
const STICKS: f64 = -1.5;
/// The same for a blow a dome takes: a knock on glass.
const DOMED: f64 = -1.0;
const FLY_ON: f64 = -1.0;
const TWO: f64 = -6.0;
const THREE: f64 = -3.0;
/// The single sounds, LUFS each by itself: a ball's note of the opening, the glass of a pop, the sting of a last resort
/// that is ready, the three notes of a special that is, a ball's thaw.
const BALL: f64 = -13.0;
/// Balls' notes closer than this sound into each other, seconds: each is softer then, and the row as loud.
const SPACED: f64 = 0.25;
const GLASS: f64 = -16.0;
const STING: f64 = -13.0;
const READY: f64 = -17.0;
const THAW: f64 = -19.0;
/// A shell of glass that breaks off a ball: a step under a whole ball's glass. The winners' glasses that meet.
const SHELL: f64 = -17.0;
const CLINK: f64 = -19.0;
/// The two sides' glasses that bang together on the fight bill once more after VS (on VS they are in its kit), LUFS, and
/// how much of VS's kit they are.
const BANG: f64 = -14.0;
const BANG_IN_VS: f64 = 0.15;
/// How quickly a hand stills them, seconds.
const STILL: f64 = 0.08;
/// How far the sounds of a second act stay under the blow they come after, dB: it is the event, they are what comes of it.
const ACT_UNDER: f64 = 3.0;
/// A dome's glass under a ball's, dB.
const DOME: f64 = -3.0;
/// The dry ticks of stop time from the aim bar's first beat to its last, and those of a shot that sticks to a ball.
const TICKS: [f64; 4] = [-26.0, -24.7, -23.3, -22.0];
const STUCK: f64 = -24.0;
/// After the K.O.: the timpani in the sinking band, the bass drum of the losers' rail, the pick-up into the victory.
const TIMPANI: f64 = -16.0;
const RAIL: f64 = -20.0;
const PICK_UP: [f64; 3] = [-21.0, -19.0, -17.0];

/// The last blow once more ([`Replay`]), LUFS each by itself: the boards that sweep across at both its ends, the drone of
/// a room in which time has slowed down, a heart on its beats, the glass that bursts slowly.
const BOARD: f64 = -14.5;
const DRONE: f64 = -25.0;
const HEART: f64 = -20.5;
const SLOW_GLASS: f64 = -22.5;
/// How far its blow is under the K.O.'s, dB (half as loud, to the ear), and how many times as slow: an octave lower.
const HALF: f64 = -10.0;
pub(crate) const SLOWED: f64 = 2.0;
/// How loud the band is there, LUFS: behind the wall ([`Late::walls`]) and far away.
const FAR: f64 = -36.0;
/// How many beats a board takes to cross, how far apart the pieces of the slow glass fall, seconds, and how many fall.
const CROSSES: f64 = 0.9;
const PIECES: (f64, usize, usize) = (0.13, 4, 10);
/// How fast time runs in it, as the picture has it (`bf_picture::page::replay`): far from the blow, on it, and how many
/// beats from the blow it is halfway between the two.
const PACE: (f64, f64, f64) = (0.9, 0.12, 1.2);

/// How the bed leans into a blow: its level on the aim bar's four beats, dB.
const LEAN: [f64; 4] = [-2.5, -1.5, -0.5, 0.0];
/// What the band gives in the first eighth of a blow, and of a special's, dB.
const UNDER: f64 = -3.5;
const UNDER_SPECIAL: f64 = -6.0;
/// How loud the breath before a blow may be, LUFS, before the whole is brought to its loudness (as [`CALL`]): where the
/// band plays on, where its hats do, where nobody does ([`Breath`]).
const PLAYS_ON: f64 = -19.0;
const HATS: f64 = -25.0;
const SILENCE: f64 = -44.0;
/// How loud the bed may get in a turn, LUFS, before the whole is brought to its loudness (which puts 1 to 2 dB on top):
/// in the call, in the flight, in the beat in which the band is back, in the answer. A tune louder than that would take
/// the blow its place; the shape of a turn is a climb, a hole, a blow, a full beat and a step back.
const CALL: f64 = -16.5;
const FLIGHT: f64 = -15.5;
const BACK: f64 = -14.5;
const ANSWER: f64 = -17.0;
/// The same for the two bars of victory and the climb into 0:00: the K.O. stays the loudest, and the climb lands on
/// something.
const AFTER: f64 = -12.5;
/// The loudest the bed may be there in the finished video, LUFS, however far the whole is turned up in the end: a bit
/// under an ordinary blow's hit, two steps under the K.O.; from the blow on, where the blows ring over it, less; and in
/// the first turns ([`EARLY`]) lower by as much as they are.
const TOP: f64 = -11.5;
const TOP_UNDER: f64 = -13.0;
/// How far over its lid a held breath may end up in the finished video, dB.
const LIFTED: f64 = 3.0;
/// What the band gives from the blow on until it is back alone, dB: as much as the groove loses while the tune is silent.
const FULL: f64 = 5.0;
/// A bus that is out, dB.
const OUT: f64 = -60.0;
/// The empty beat of a pop, dB; and what the band gives as a ball freezes.
const EMPTY: f64 = -40.0;
const FREEZE: f64 = -6.0;
/// What the band gives under a call that sounds through the breath, dB.
const THROUGH: f64 = -8.0;
/// What the band gives to an attack that asks for more, as a rule, dB; it gets all it asks for only where nothing silenced
/// the band for so many turns before.
const ROOM: f64 = -6.0;
const ROOMS_APART: usize = 5;
/// How loud the match is against itself, by how far into the fight a turn aims (up to this part of it, dB), and in its
/// last turns (the [`BarTurn::loud`] of 1 and 2).
const EARLY: [(f64, f64); 3] = [(0.15, -2.4), (0.35, -1.6), (0.55, -0.8)];
const FINAL: [f64; 3] = [0.0, 0.8, 1.8];

/// How long a cymbal rings, seconds: behind an ordinary blow, behind a special's.
const CRASH: f64 = 0.7;
const BIG_CRASH: f64 = 2.0;
/// How hard the K.O.'s kit is pressed together ([`blow::press`]): it is held, where another blow is over in an instant,
/// and a phone hears its lows by their overtones.
const PRESSED: f64 = 6.0;
/// How near to a blow no other single sound may start, seconds.
const CLEAR: f64 = 0.1;

/// The master's list for `score`, whose sides strike `strikes`: see the module notes. `struck` is what their instruments
/// give at the K.O., as they play it, from its instant on: it is heard once more in the replay.
///
/// # Errors
/// The band's own drummer or its brightest layer cannot sound, or a chord has no tones.
pub fn late(
    ctx: &MusicCtx,
    bed: &dyn Bed,
    score: &BarScore,
    strikes: &Strikes,
    struck: &[Vec<[f64; 2]>; 2],
) -> Result<Late, MusicError> {
    let mut desk = Desk {
        ctx,
        score,
        strikes,
        beat: score.bar / 4.0,
        drummer: bed.drummer(ctx)?,
        ko: Vec::new(),
        out: Late::default(),
    };
    desk.opening()?;
    for turn in &score.turns {
        desk.aim(turn);
        for b in &turn.blows {
            desk.blow(turn, b)?;
        }
    }
    if let Some((from, to)) = score.last_breath() {
        desk.breath(from, to, SILENCE);
    }
    desk.acts();
    desk.moments(bed)?;
    desk.after_the_ko()?;
    desk.clinks()?;
    if let Some(replay) = score.replay {
        desk.once_more(&replay, struck)?;
    }
    let bars = score.victory.map_or(0..0, |v| v..score.n_bars);
    for t in bars.map(|b| b as f64 * score.bar) {
        let end = t + score.bar;
        // (behind its wall the band has a lid of its own)
        let parts = match score.replay {
            Some(r) => vec![(t, end.min(r.from)), (t.max(r.back), end)],
            None => vec![(t, end)],
        };
        for (a, b) in parts.into_iter().filter(|(a, b)| b - a > 1e-6) {
            desk.lid(a, b, AFTER, TOP);
        }
    }
    let mut out = desk.out;
    out.grooves = score.grooves();
    out.hits.sort_by(|a, b| a.t.total_cmp(&b.t));
    Ok(out)
}

/// What the band gives of the room the attacks ask for (from when to when, seconds, and by how much, dB): each is written
/// as if it were the only one of the match to want silence, so all of it is granted only now and then ([`ROOMS_APART`]) and
/// otherwise [`ROOM`] at the most (Aedan, Dec 25, 2026: attacks may cut out the music sometimes, not most of the time).
fn granted(score: &BarScore, asked: &[(f64, f64, f64)]) -> Vec<(f64, f64, f64)> {
    // (an attack's room lies in its turn's two bars; what leaves with the bar line belongs to the next)
    let turn = |t: f64| {
        let of = score
            .turns
            .iter()
            .rposition(|u| u.aim_bar as f64 * score.bar <= t + 1e-6);
        of.unwrap_or(0)
    };
    let events: Vec<usize> = (0..score.turns.len()).filter(|&i| score.turns[i].event).collect();
    let mut asked = asked.to_vec();
    asked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut last: Option<usize> = None;
    asked
        .into_iter()
        .map(|(from, to, db)| {
            let n = turn(from);
            let far = |m: usize| n == m || n.abs_diff(m) >= ROOMS_APART;
            let all = db < ROOM && last.is_none_or(far) && events.iter().all(|&e| far(e));
            if all {
                last = Some(n);
            }
            (from, to, if all { db } else { db.max(ROOM) })
        })
        .collect()
}

/// The work on one match.
struct Desk<'a> {
    ctx: &'a MusicCtx<'a>,
    score: &'a BarScore,
    strikes: &'a Strikes,
    beat: f64,
    /// The band's own kick and snare, if it has a drummer.
    drummer: Vec<Vec<f64>>,
    /// The kit of the K.O.'s blow, once it has fallen, before it winds down.
    ko: Vec<[f64; 2]>,
    out: Late,
}

impl Desk<'_> {
    /// Whether side `k` strikes something at `t`.
    fn struck(&self, k: usize, t: f64) -> bool {
        self.strikes.notes[k].iter().any(|n| (n.note.t - t).abs() < 0.045)
    }

    /// One more late sound; a blow's kit makes room for the strike in it.
    fn push(&mut self, t: f64, mut kit: Vec<[f64; 2]>, strikes: [bool; 2], aim: Aim) {
        if strikes != [false; 2] && !matches!(aim, Aim::Alone(_)) {
            kit = blow::part(&kit);
        }
        self.out.hits.push(LateHit { t, kit, strikes, aim });
    }

    fn ride(&mut self, from: f64, to: f64, who: Who, db: f64) {
        self.out.rides.push(Ride { from, to, who, db });
    }

    fn lid(&mut self, from: f64, to: f64, lufs: f64, top: f64) {
        self.out.hushes.push(Hush {
            from,
            to,
            lufs,
            top,
            breath: false,
        });
    }

    /// A held breath, `lufs` loud, before a blow.
    fn breath(&mut self, from: f64, to: f64, lufs: f64) {
        self.out.hushes.push(Hush {
            from,
            to,
            lufs,
            top: lufs + LIFTED,
            breath: true,
        });
    }

    /// Two full glasses that bang together at `t`: in the chord, and lower than the winners' [`Desk::clinks`].
    fn bang(&self, t: f64) -> Result<Vec<[f64; 2]>, MusicError> {
        let c = self.tones(t)?;
        let at = |i: usize| c.get(i).or(c.last()).copied().unwrap_or(72) + 12;
        Ok(blow::clink([at(0), at(1)]))
    }

    /// 0:00: the build lands, the balls' notes come one after another, VS falls. The band waits.
    fn opening(&mut self) -> Result<(), MusicError> {
        let both = [0, 1].map(|k| self.struck(k, SEAM_IN));
        let landing = blow::kit(&Kit {
            snare: true,
            boom: true,
            crash: BIG_CRASH,
            drummer: self.drummer.clone(),
            ..Kit::default()
        });
        self.push(SEAM_IN, landing, both, Aim::Blow(LANDING));
        let row = &self.strikes.opening;
        let step = row.windows(2).map(|w| w[1].0 - w[0].0).fold(SPACED, f64::min);
        let ball = BALL + 10.0 * dmath::log10(step.max(SEAM_IN) / SPACED);
        for &(t, side) in row.iter().filter(|(t, _)| *t > SEAM_IN + CLEAR / 2.0) {
            self.push(t, Vec::new(), [side == 0, side == 1], Aim::Alone(ball));
        }
        let Some(vs) = self.strikes.vs else {
            return Ok(());
        };
        let mut kit = blow::kit(&Kit {
            snare: true,
            crash: CRASH,
            drummer: self.drummer.clone(),
            ..Kit::default()
        });
        // the two sides go for each other on VS and on the beat after it: full glasses, hard
        let bang = self.bang(vs)?;
        for (o, x) in kit.iter_mut().zip(&bang) {
            o[0] += BANG_IN_VS * x[0];
            o[1] += BANG_IN_VS * x[1];
        }
        self.push(vs, kit, [0, 1].map(|k| self.struck(k, vs)), Aim::Blow(VS));
        let again = self.score.bar - self.beat;
        if again > vs + CLEAR {
            let mut bang = self.bang(again)?;
            if self.score.opens_aiming() {
                // (the first shot falls on the next one: the glasses are still by its breath)
                blow::cut(&mut bang, self.beat / 2.0, STILL);
            }
            self.push(again, bang, [false; 2], Aim::Alone(BANG));
        }
        if !self.score.opens_aiming() {
            // the drummer picks up into the first turn
            for (i, &l) in PICK_UP.iter().enumerate() {
                let t = self.score.bar - (3 - i) as f64 * self.beat / 4.0;
                self.push(t, blow::snare(), [false; 2], Aim::Alone(l));
            }
        }
        Ok(())
    }

    /// The aim bar of `turn` up to its blow: the bed leans in, then holds its breath; and how loud the turn is as a
    /// whole. Nothing for a turn that fires nothing: its groove goes on.
    fn aim(&mut self, turn: &BarTurn) {
        let (score, beat) = (self.score, self.beat);
        let aim = turn.aim_bar as f64 * score.bar;
        let one = aim + score.bar;
        let end = one + score.bar;
        // the whole match rises
        let until = score.ko.map_or(score.n_bars as f64 * score.bar, |(ko, _)| ko);
        let into = aim / until.max(1e-9);
        let early = EARLY.iter().find(|(part, _)| into < *part).map_or(0.0, |&(_, db)| db);
        let level = early + FINAL[usize::from(turn.loud).min(2)];
        let (top, under) = (TOP + level.min(0.0), TOP_UNDER + level.min(0.0));
        if level != 0.0 {
            self.ride(aim, end, Who::All, level);
        }
        let ko = turn.blows.iter().any(|b| score.is_ko(b.t));
        if !score.fires(turn) {
            self.lid(aim, end, FLIGHT + level, top);
            return;
        }
        // (where the band plays on through the breath, its stroke on the first instant of it is a part of it)
        let ahead = if turn.breath(ko) == Breath::PlaysOn {
            LETS_GO
        } else {
            0.0
        };
        // the call, its flight and the answer each stay under the blow
        let (breath, half) = (one - beat / 2.0 - ahead, aim + 2.0 * beat);
        self.lid(aim, half, CALL + level, top);
        self.lid(half, breath, FLIGHT + level, top);
        if !ko {
            // the band crashes in under the blow and carries the turn alone until the tune answers
            let to = score.back(turn).map_or(end, |(_, to)| to);
            self.ride(one + beat / 2.0, to, Who::Band, FULL);
            self.lid(one, to, BACK + level, under);
            if to < end - 1e-6 {
                self.lid(to, end, ANSWER + level, top);
            }
        }
        for (i, &db) in LEAN.iter().enumerate().filter(|(_, db)| **db != 0.0) {
            let t = aim + i as f64 * beat;
            self.ride(t, t + beat, Who::All, db);
        }
        if turn.through {
            // (it swells through the breath, and still stays under the blow it leads to)
            self.ride(breath, one, Who::Band, THROUGH);
            self.lid(breath, one, FLIGHT + level, top);
        } else {
            // (a softer blow steps out of a deeper breath)
            let softer = turn
                .blows
                .iter()
                .find(|b| (b.t - one).abs() < 1e-6)
                .map_or(0.0, |b| self.less(turn, b));
            let lufs = match turn.breath(ko) {
                Breath::Silent => SILENCE,
                Breath::Hats => HATS + softer,
                Breath::PlaysOn => PLAYS_ON + softer,
            };
            self.breath(breath, one, lufs);
        }
        for &t in &turn.knocks {
            self.push(t, blow::tick(), [false; 2], Aim::Alone(KNOCK));
        }
        if turn.event {
            for (i, &l) in TICKS.iter().enumerate() {
                let t = aim + i as f64 * beat;
                if turn.blows.iter().all(|b| (b.t - t).abs() > CLEAR) {
                    self.push(t.max(SEAM_IN), blow::tick(), [false; 2], Aim::Alone(l));
                }
            }
        }
    }

    /// How far the blow `b` is under a full one of its turn, dB.
    fn less(&self, turn: &BarTurn, b: &Blow) -> f64 {
        if self.score.is_ko(b.t) {
            return 0.0;
        }
        let less = match b.force {
            Force::Full | Force::Sticks if turn.under != 0.0 => turn.under,
            Force::Full | Force::GoesOff => 0.0,
            Force::Again => AGAIN,
            Force::Rolling => ROLLING,
            Force::FlyOn => FLY_ON,
            Force::Cover => COVER,
            Force::Sticks => STICKS,
            Force::Together(3..) => THREE,
            Force::Together(_) => TWO,
        };
        // what falls less than a beat ahead of the K.O. is its run-up
        let ko = self.score.ko.map_or(f64::NEG_INFINITY, |(t, _)| t);
        let runs_up = ko > b.t + 1e-6 && ko < b.t + self.beat - 1e-6;
        let less = if runs_up { less.min(AGAIN) } else { less };
        less + if b.dome { DOMED } else { 0.0 }
    }

    /// Which of the shooter's attacks the blow `b` of `turn` is part of: 0 its ordinary one, 1 to 3 a special's level. What
    /// an earlier shot left on a ball is no part of this turn's special.
    fn level(&self, turn: &BarTurn, b: &Blow) -> u8 {
        let left = b.t < turn.hit_bar() as f64 * self.score.bar - 1e-6;
        if left { 0 } else { turn.level.unwrap_or(0) }
    }

    /// How loud the blow `b` of `turn` is, all in all, LUFS.
    fn loud(&self, turn: &BarTurn, b: &Blow) -> f64 {
        let whole = match self.level(turn, b) {
            _ if self.score.is_ko(b.t) => KO,
            0 => ORDINARY[self.score.weights[usize::from(b.by.min(1))] as usize],
            l => SPECIAL[usize::from(l - 1).min(2)],
        };
        whole + self.less(turn, b)
    }

    /// The blow `b` of `turn`.
    fn blow(&mut self, turn: &BarTurn, b: &Blow) -> Result<(), MusicError> {
        let beat = self.beat;
        let ko = self.score.is_ko(b.t);
        let k = usize::from(b.by.min(1));
        let weight = self.score.weights[k];
        let special = self.level(turn, b);
        let full = matches!(b.force, Force::Full | Force::GoesOff | Force::FlyOn);
        // the shot's own blow rings on; what comes before and after it does not
        let first = matches!(b.force, Force::Full | Force::Sticks);
        // a drummer's own strike is the kit of its blow: the band's kick and snare give way
        let own = self.ctx.written.as_ref().is_some_and(|w| {
            let name = &self.ctx.show.names[k];
            w.parts.get(name).is_some_and(|p| p.own_levels)
        });
        let tail = if ko || !first { Tail::Dry } else { turn.tail };
        let roll = match tail {
            Tail::Roll(beats) => beats * beat,
            Tail::Buried => 2.0 * beat,
            _ => 0.0,
        };
        let crash = match (ko, tail) {
            (true, _) => BIG_CRASH,
            (_, Tail::Choked) => beat / 2.0,
            // (a dome stops the cymbal short, too)
            _ if first && b.dome => beat / 2.0,
            (_, Tail::Buried | Tail::Written) => 0.0,
            // (in the very last turns every blow has its cymbal)
            _ if full && !b.dome && turn.loud > 1 && special == 0 => CRASH,
            _ if !first || b.dome => 0.0,
            _ if special > 0 => BIG_CRASH,
            _ => CRASH,
        };
        let kit = Kit {
            // (glass gives a knock, whatever strikes it)
            weight: if b.dome && !ko { Weight::Light } else { weight },
            snare: ko || (full && !own),
            boom: ko || (full && !b.dome && (weight == Weight::Heavy || special >= 2)),
            crash,
            roll,
            wood: b.force == Force::Cover,
            tom: b.force == Force::Rolling && !ko,
            dull: tail == Tail::Buried,
            drummer: if own { Vec::new() } else { self.drummer.clone() },
        };
        let mut x = blow::kit(&kit);
        if ko {
            self.ko.clone_from(&x);
            // all the glass there is, then everything winds down with the music
            let glass = blow::glass(&self.glass_of(b.t)?);
            let at = (beat / 4.0 * crate::SRF) as usize;
            if let Some((from, length)) = self.score.winds_down() {
                x.resize(
                    ((from - b.t + length) * crate::SRF) as usize + glass.len() + at,
                    [0.0; 2],
                );
                for (o, g) in x[at..].iter_mut().zip(&glass) {
                    o[0] += 0.12 * g[0];
                    o[1] += 0.12 * g[1];
                }
                x = synth::tape_stop(&x, from - b.t, length);
            }
            blow::press(&mut x, PRESSED);
            let both = [0, 1].map(|k| self.struck(k, b.t));
            self.push(b.t, x, both, Aim::Held(self.loud(turn, b)));
            self.ride(b.t, b.t + beat / 2.0, Who::Band, UNDER);
            return Ok(());
        }
        let strikes = [0, 1].map(|s| s == k && self.struck(s, b.t));
        self.push(b.t, x, strikes, Aim::Blow(self.loud(turn, b)));
        // the tune is out of the blow's way, the band under it
        let (from, to) = (b.t, b.t + beat / 2.0);
        self.ride(from, to, Who::Sides, OUT);
        let under = if first && special > 0 { UNDER_SPECIAL } else { UNDER };
        self.ride(from, to, Who::Band, under);
        if tail == Tail::Ticks {
            for n in 1..4 {
                let t = b.t + f64::from(n) * beat;
                self.push(t, blow::tick(), [false; 2], Aim::Alone(STUCK));
            }
        }
        if b.pops > 0 {
            self.ride(b.t + beat, b.t + 2.0 * beat, Who::All, EMPTY);
        }
        if b.pops > 0 || b.dome {
            let glass = blow::glass(&self.glass_of(b.t)?);
            let l = if b.pops > 0 { GLASS } else { GLASS + DOME };
            self.push(b.t + beat / 4.0, glass, [false; 2], Aim::Alone(l));
        } else if b.shells > 0 {
            let notes = self.glass_of(b.t)?;
            let shell = blow::shell([notes[0], notes[2], notes[1]]);
            self.push(b.t + beat / 4.0, shell, [false; 2], Aim::Alone(SHELL));
        }
        Ok(())
    }

    /// The chord's tones at `t` from the middle of the keyboard up, lowest first.
    fn tones(&self, t: f64) -> Result<Vec<i32>, MusicError> {
        let harmony = &self.ctx.harmony;
        harmony
            .chord_tones(60, 84, harmony.chord_at(t + 1e-6))
            .map_err(|e| MusicError::new("late", e.to_string()))
    }

    /// The five falling notes of a ball's glass in the chord of the moment `t`.
    fn glass_of(&self, t: f64) -> Result<Vec<i32>, MusicError> {
        let c = self.tones(t)?;
        let at = |i: usize| c.get(i).or(c.last()).copied().unwrap_or(72);
        Ok(vec![at(3) + 24, at(2) + 24, at(1) + 24, at(0) + 24, at(2) + 12])
    }

    /// The loudest blow of `side` in the hit bar the moment `t` lies in, LUFS.
    fn struck_before(&self, side: u8, t: f64) -> Option<f64> {
        let bar = |turn: &BarTurn| turn.hit_bar() as f64 * self.score.bar;
        let turn = self
            .score
            .turns
            .iter()
            .find(|u| (0.0..self.score.bar).contains(&(t - bar(u))))?;
        let its = turn.blows.iter().filter(|b| b.by == side && b.t > bar(turn) - 1e-6);
        // (what is soft on purpose is only the run-up: what comes of it may be as loud as after a full blow)
        its.map(|b| self.loud(turn, b) - turn.under).reduce(f64::max)
    }

    /// What happens after the blows, each sound by itself over a band that makes room for it, and under its blow.
    fn acts(&mut self) {
        for &(t, side, lufs) in &self.strikes.acts {
            let most = self.struck_before(side, t).map_or(lufs, |blow| blow - ACT_UNDER);
            self.push(t, Vec::new(), [side == 0, side == 1], Aim::Act(lufs.min(most)));
        }
        for (from, to, db) in granted(self.score, &self.strikes.room) {
            self.ride(from, to, Who::Band, db);
        }
    }

    /// The match's small moments: each by a sound of its own, on the grid, never over a blow and never in the breath
    /// before one.
    fn moments(&mut self, bed: &dyn Bed) -> Result<(), MusicError> {
        let (score, beat) = (self.score, self.beat);
        let end = score.ko.map_or(f64::INFINITY, |(ko, _)| ko - beat);
        let busy = |t: f64| score.blows().any(|(_, b)| (b.t - t).abs() < CLEAR);
        for (t, side) in score.stings() {
            let strikes = [0, 1].map(|s| s == usize::from(side) && self.struck(s, t));
            self.push(t, blow::kit(&Kit::default()), strikes, Aim::Alone(STING));
        }
        let mut ready: Vec<f64> = Vec::new();
        for m in &score.moments {
            match m.what {
                What::Ready(_) => {
                    // the third beat of the next hit bar
                    let next = score.turns.iter().map(|t| (t.hit_bar() as f64 + 0.5) * score.bar);
                    if let Some(t) = next.into_iter().find(|&t| t >= m.t - 1e-6)
                        && t < end
                        && !busy(t)
                        && !ready.iter().any(|r| (r - t).abs() < 1e-6)
                    {
                        ready.push(t);
                        let notes = bed.rising(self.ctx, t, beat)?;
                        let mut x: Vec<[f64; 2]> = Vec::new();
                        for (i, n) in notes.iter().enumerate() {
                            let at = (i as f64 * beat / 4.0 * crate::SRF) as usize;
                            x.resize(x.len().max(at + n.len()), [0.0; 2]);
                            for (o, v) in x[at..].iter_mut().zip(n) {
                                o[0] += v;
                                o[1] += v;
                            }
                        }
                        self.push(t, x, [false; 2], Aim::Alone(READY));
                    }
                }
                What::Frozen => {
                    if m.t + beat < end {
                        self.ride(m.t + beat, m.t + 2.0 * beat, Who::Band, FREEZE);
                    }
                }
                What::Thawed => {
                    let t = m.t.max(SEAM_IN);
                    if t < end && !busy(t) {
                        let c = self.tones(t)?;
                        let two: Vec<i32> = c.iter().skip(1).take(2).map(|m| m + 24).collect();
                        self.push(t, blow::bells(&two, beat / 2.0), [false; 2], Aim::Alone(THAW));
                    }
                }
                // the drummer plays it (`Bed::play_bar_fight`)
                What::Lead => {}
                // (above)
                What::Low(_) => {}
            }
        }
        Ok(())
    }

    /// The last blow once more. A board sweeps by, and behind it the room is slow: the band as if through a wall, a low
    /// drone that throbs slower and slower, a heart. Then the K.O.'s own blow, what the instruments strike in it too, an
    /// octave lower and half as loud, and its glass falls a piece at a time. Another board, and the band is back.
    fn once_more(&mut self, r: &Replay, struck: &[Vec<[f64; 2]>; 2]) -> Result<(), MusicError> {
        let beat = self.beat;
        self.out.walls.push((r.from, r.back));
        self.lid(r.from, r.back, FAR, FAR + LIFTED);
        for t in [r.from, r.to] {
            let by = blow::board(CROSSES * beat);
            self.push(t - CROSSES / 2.0 * beat, by, [false; 2], Aim::Alone(BOARD));
        }
        let harmony = &self.ctx.harmony;
        let root = harmony
            .root_above(harmony.chord_at(r.from + 1e-6), 34)
            .map_err(|e| MusicError::new("late", e.to_string()))?;
        let pace = |t: f64| {
            let (fast, slow, half) = PACE;
            let x = (t * beat + r.from - r.again) / beat / half;
            fast - (fast - slow) / (1.0 + x * x)
        };
        let drone = blow::drone(root, (r.back - r.from) / beat, beat, &pace);
        self.push(r.from, drone, [false; 2], Aim::Alone(DRONE));
        for t in (1..)
            .map(|k| r.from + f64::from(k) * beat)
            .take_while(|t| *t < r.again - 1e-6)
        {
            self.push(t, blow::heart(), [false; 2], Aim::Alone(HEART));
        }
        // as loud as each other, the kit and each side's strike, and pressed together as they were
        let left = r.back - r.again;
        let mut x: Vec<[f64; 2]> = Vec::new();
        for part in struck.iter().chain([&self.ko]) {
            let part = heard::span(part, 0.0, left / SLOWED);
            let first = heard::k_weight(heard::span(part, 0.0, 0.2));
            let power: f64 = first.iter().flatten().map(|v| v * v).sum();
            if power <= 0.0 {
                continue;
            }
            x.resize(x.len().max(part.len()), [0.0; 2]);
            for (o, v) in x.iter_mut().zip(part) {
                o[0] += v[0] / power.sqrt();
                o[1] += v[1] / power.sqrt();
            }
        }
        blow::press(&mut x, PRESSED / 2.0);
        let mut x = blow::slowed(&x, SLOWED);
        blow::cut(&mut x, left - 0.01, left / 3.0);
        self.push(r.again, x, [false; 2], Aim::Alone(KO + HALF));
        let high = self.glass_of(r.again)?;
        let mut notes: Vec<i32> = high.iter().flat_map(|n| [n - 12, n - 24]).collect();
        notes.sort_unstable_by(|a, b| b.cmp(a));
        notes.dedup();
        let (apart, least, most) = PIECES;
        let falls = r.again + beat / 2.0;
        let pieces = (((r.to - falls) / apart) as usize).clamp(least, most).min(notes.len());
        let glass = blow::glass_slowly(&notes[..pieces], (r.to - falls) / pieces as f64);
        self.push(falls, glass, [false; 2], Aim::Alone(SLOW_GLASS));
        Ok(())
    }

    /// The winners' glasses, each time they meet: high up in the chord, over the victory they play themselves; not where
    /// the picture shows the past.
    fn clinks(&mut self) -> Result<(), MusicError> {
        let (score, beat) = (self.score, self.beat);
        let past = |t: f64| score.replay.is_some_and(|r| (r.from - beat / 2.0..r.back).contains(&t));
        for &t in score.clinks.iter().filter(|t| !past(**t)) {
            let c = self.tones(t)?;
            let at = |i: usize| c.get(i).or(c.last()).copied().unwrap_or(72) + 24;
            self.push(t, blow::clink([at(0), at(2)]), [false; 2], Aim::Alone(CLINK));
        }
        Ok(())
    }

    /// The beats between the K.O. and the victory: one low timpani stroke in the sinking band, one dull bass drum after
    /// it, the snare's pick-up on the last. A longer wait goes on in turn.
    fn after_the_ko(&mut self) -> Result<(), MusicError> {
        let (Some((ko, _)), Some(v)) = (self.score.ko, self.score.victory) else {
            return Ok(());
        };
        let (beat, v) = (self.beat, v as f64 * self.score.bar);
        let left = ((v - ko) / beat + 1e-6).floor() as i32;
        let singles: Vec<f64> = (2..=left)
            .rev()
            .map(|k| v - f64::from(k) * beat)
            .filter(|t| *t > ko + 0.75 * beat)
            .collect();
        let harmony = &self.ctx.harmony;
        let root = harmony
            .root_above(harmony.chord_at(ko + 1e-6), 41)
            .map_err(|e| MusicError::new("late", e.to_string()))?;
        // the last single before the pick-up is the bass drum: the losers' rail is up
        let n = singles.len();
        for (i, t) in singles.into_iter().enumerate() {
            if (n - i) % 2 == 1 {
                self.push(t, blow::bass_drum(), [false; 2], Aim::Alone(RAIL));
            } else {
                self.push(t, blow::timpani(root), [false; 2], Aim::Alone(TIMPANI));
            }
        }
        for (i, &l) in PICK_UP.iter().enumerate() {
            let t = v - (3 - i) as f64 * beat / 4.0;
            if t > ko + beat / 2.0 {
                self.push(t, blow::snare(), [false; 2], Aim::Alone(l));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Attacks that all want the band out get it now and then, and a softer band otherwise; none near a turn the match
    /// stands still for.
    #[test]
    fn the_band_makes_all_the_room_only_now_and_then() {
        let bar = 2.0;
        let mut score = BarScore {
            bar,
            turns: (0..12)
                .map(|i| BarTurn {
                    aim_bar: 1 + 2 * i,
                    ..BarTurn::default()
                })
                .collect(),
            ..BarScore::default()
        };
        let from = |i: usize| (1 + 2 * i) as f64 * bar + 0.5;
        let mut asked: Vec<(f64, f64, f64)> = (0..12).map(|i| (from(i), from(i) + 1.0, OUT)).collect();
        asked.push((from(3) + 2.0, from(3) + 3.0, -4.0));
        let deep = |score: &BarScore| -> Vec<f64> {
            let all = granted(score, &asked);
            assert_eq!(all.len(), asked.len());
            assert!(all.iter().any(|r| r.2 == -4.0), "a small wish is granted as it is");
            assert!(all.iter().all(|r| r.2 == OUT || r.2 >= ROOM));
            all.iter().filter(|r| r.2 == OUT).map(|r| r.0).collect()
        };
        assert_eq!(deep(&score), [from(0), from(5), from(10)]);
        score.turns[5].event = true;
        assert_eq!(deep(&score), [from(0), from(5), from(10)]);
        score.turns[7].event = true;
        score.turns[5].event = false;
        assert_eq!(deep(&score), [from(0), from(7)]);
    }
}
