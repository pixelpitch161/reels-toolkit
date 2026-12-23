//! What the shooter's own instrument plays around a Bar Fight blow (design `r09-sound.md` 3.2 and 3.3 of the better
//! version): the gestures of its wind-up, the way its thing flies, and the strike where it lands. A blow is told from
//! the next with the eyes shut: by the path it came on, by what it does where it lands, by its form.
//!
//! Every figure here is drawn for all instruments alike, from the attack's flight, landing and form ([`Call`]), in the
//! chord of the moment and inside the instrument's tune range, with the instrument's own heavy-hit sound:
//!
//! - **the wind-up**: a short low note on each gesture's beat; the tune gives way to it (one line, never two);
//! - **the flight**: from the beat the thing leaves (`bf_barfight::cues`, the number the page and the camera read too)
//!   to the breath before the blow, a figure that has the shape of its path: a straight shot runs up to a step under
//!   the blow's note, a curve climbs to the top of its arc and glides down, a wave shakes faster and faster, a homing
//!   one comes closer and closer on one note, a bank is one note that jumps a third at the edge, steps are notes that
//!   walk;
//! - **the strike**: the blow's note as hard as the instrument goes, on a bus of its own which the master lays on at the
//!   blow's loudness ([`bf_sound::polish::blows`]); each later hit of the same shot is the figure's next note; a blast
//!   rolls on, a shot that goes through is held through, a split's three notes lie left, middle and right.
//!
//! The figures say what a shot does; the 200 attacks' own strikes, one by one, are another table's work.

use bf_barfight::cues::{self, Shown};
use bf_barfight::kit::{self, Flight, Form, Landing, Trick};
use bf_barfight::{Match, Play};
use bf_core::harmony::Harmony;
use bf_sound::music::bar::{BarScore, BarTurn, Blow, Force, SEAM_IN};
use bf_sound::voice::engine2::play::Technique;

use super::idiom::{Idiom, Kit, Way};
use super::performer::Told;
use crate::error::ContentError;

/// The breath before a blow starts here, in beats from it; no figure plays into it.
const BREATH: f64 = -0.5;
/// The shortest note a figure asks for, seconds: a quicker one does not speak.
const SPEAKS: f64 = 0.07;
/// How the parts of a figure lie beside the shooter's tune, dB: a gesture, the leaving, the flight, a bounce after the
/// first, a strike's rolling end.
const GESTURE_DB: f64 = -2.0;
const LEAVE_DB: f64 = 1.5;
const FLIGHT_DB: f64 = 0.0;
const BOUNCE_DB: f64 = -3.0;
const TAIL_DB: f64 = -5.0;
/// How far to a side the notes of a split, a fan or a swarm lie.
const WIDE: f64 = 0.6;

/// The attacks whose sound goes on through the breath before the blow (r09 3.2): the fighter and which of its four.
const THROUGH: [(&str, usize); 3] = [("HORN", 2), ("PIANO", 2), ("OBOE", 2)];

/// A turn's attack as the composer reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// Whose attack it is and which of its four; a copy shows what it copied.
    pub shown: Shown,
    /// How its shot flies, and what an ordinary shot does where it lands.
    pub flight: Flight,
    pub landing: Landing,
    /// A special's form.
    pub form: Option<Form>,
    /// In beats from the blow: when its thing leaves, the gestures before that, and the bounces or steps on its way.
    pub leaves: f64,
    pub gestures: Vec<f64>,
    pub corners: Vec<f64>,
    /// How often the side has fired this special before.
    pub before: u32,
}

impl Call {
    /// The attack of the turn `k` (its index in [`Match::turns`]) of `m`; `None` where nothing is fired.
    pub fn of(m: &Match, k: usize) -> Option<Call> {
        let turn = m.turns.get(k)?;
        let shown = cues::shown(m, k)?;
        let kit = kit::kit(shown.fighter)?;
        let form = match &turn.play {
            Play::Special { form, .. } => Some(*form),
            _ => None,
        };
        let beats = |what: cues::What| -> Vec<f64> {
            let all = cues::of_turn(m, k);
            all.iter().filter(|c| c.what == what).map(|c| c.beat).collect()
        };
        let mut corners = beats(cues::What::Bounce);
        corners.extend(beats(cues::What::Step));
        let before = m.turns[..k]
            .iter()
            .filter(|t| t.side == turn.side && matches!((&t.play, &turn.play), (Play::Special { level: a, .. }, Play::Special { level: b, .. }) if a == b))
            .count() as u32;
        Some(Call {
            shown,
            flight: turn.traces.first().map_or(kit.attack.flight, |t| t.flight),
            landing: kit.attack.landing,
            form,
            leaves: beats(cues::What::Leave).first().copied().unwrap_or(cues::A3),
            gestures: beats(cues::What::Gesture),
            corners,
            before,
        })
    }

    /// Whether its sound goes on through the breath before the blow.
    pub fn through(&self) -> bool {
        THROUGH.contains(&(self.shown.fighter, self.shown.attack))
    }
}

/// The figures of a flight: a straight shot's by default, or its form's own where the form is no single shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// A run up to a step under the blow's note.
    Run,
    /// Two long notes up to the top of the arc, then a glide down.
    Arc,
    /// Two notes to and fro, faster and faster.
    Shake,
    /// One note, closer and closer.
    Closing,
    /// Out: a turn of four notes.
    Out,
    /// One long note that jumps a third at each bounce.
    Bounce,
    /// A short note a step, walking.
    Walk,
    /// One note falling an octave from above.
    Fall,
    /// One note swelling, over a low one.
    Swell,
    /// A sweep over the whole instrument.
    Sweep,
    /// Short chords, one a beat.
    Stabs,
    /// A broken chord up.
    Fan,
    /// Neighbouring notes, buzzing.
    Buzz,
    /// Two low notes, waiting.
    Lurk,
    /// A high shake that stops dead.
    Freeze,
    /// A chord built note by note.
    Build,
    /// The same taken down.
    Unbuild,
    /// A run down, backwards.
    Back,
    /// Down by half steps, softer and softer.
    Shrink,
    /// A low growl out of nothing.
    Dark,
}

fn shape(call: &Call) -> Shape {
    let path = match call.flight {
        Flight::Straight => Shape::Run,
        Flight::Curve => Shape::Arc,
        Flight::Wave => Shape::Shake,
        Flight::Homing => Shape::Closing,
        Flight::Boomerang => Shape::Out,
        Flight::Bank => Shape::Bounce,
        Flight::Steps => Shape::Walk,
    };
    match call.form {
        None | Some(Form::TwoShots | Form::ThreeShots | Form::ManyShots | Form::Giant | Form::Chain) => path,
        Some(Form::BigRing | Form::Beam) => Shape::Swell,
        Some(Form::Wave) => Shape::Sweep,
        Some(Form::EveryBall) => Shape::Stabs,
        Some(Form::Crash) => Shape::Fall,
        Some(Form::Fan) => Shape::Fan,
        Some(Form::Swarm) => Shape::Buzz,
        Some(Form::Trap) => Shape::Lurk,
        Some(Form::Freeze) => Shape::Freeze,
        Some(Form::Shield) => Shape::Build,
        Some(Form::Cover) => Shape::Unbuild,
        Some(Form::Trick) => match special_of(call).and_then(|s| s.trick) {
            Some(Trick::Rewind) => Shape::Back,
            Some(Trick::Shrink) => Shape::Shrink,
            Some(Trick::LightsOut) => Shape::Dark,
            _ => path,
        },
    }
}

/// The special the call shows, as its fighter's kit has it.
fn special_of(call: &Call) -> Option<&'static kit::Special> {
    kit::kit(call.shown.fighter)?
        .specials
        .get(call.shown.attack.checked_sub(1)?)
}

/// One side's instrument at work on one match.
pub struct Figures<'a> {
    pub sheet: &'a Idiom,
    pub harmony: &'a Harmony,
    pub score: &'a BarScore,
}

/// Which of the `last + 1` chord tones of a range each of the four attacks strikes: the ordinary one `middle`, or the
/// next where that is the lowest of all; the first special two over it and the second one between them, or as near to
/// that as the range has room; the last resort the lowest `root`, or the lowest tone where another attack stands on that
/// root or under it. Four attacks, four notes, where the range has four.
fn places(middle: usize, root: usize, last: usize) -> [usize; 4] {
    let home = middle.max(1).min(last);
    let (first, second) = match last - home {
        0 => (home.saturating_sub(1), home.saturating_sub(2)),
        1 => (home + 1, home.saturating_sub(1)),
        _ => (home + 2, home + 1),
    };
    let low = if root < home.min(first).min(second) { root } else { 0 };
    [home, first, second, low]
}

/// The pieces of the kit `kit` for the attack `attack`, the one its blow strikes last: each attack leads with another
/// (its hard one, its highest drum, its lowest, its kick), and a figure goes on from there down the kit and round.
fn pieces(kit: &Kit, attack: usize) -> Vec<i32> {
    let mut round: Vec<i32> = Vec::new();
    for &p in [kit.back].iter().chain(kit.fills).chain([&kit.down]) {
        if !round.contains(&p) {
            round.push(p);
        }
    }
    let hard = kit.heavy.unwrap_or(kit.down);
    let lead = match attack {
        0 => hard,
        1 => kit.fills.iter().copied().find(|&p| p != hard).unwrap_or(hard),
        2 => kit.fills.last().copied().unwrap_or(hard),
        _ => kit.down,
    };
    let at = round.iter().position(|&p| p == lead).unwrap_or(0);
    round.rotate_left(at);
    round.reverse();
    round
}

/// The notes a figure may use at a moment, lowest first: the chord's tones, the scale's, and which chord tone the blow
/// strikes. A kit's are its pieces ([`pieces`]).
struct Tones {
    chord: Vec<i32>,
    scale: Vec<i32>,
    /// The blow's own note, as an index into `chord`, and those of the fighter's four attacks ([`places`]).
    blow: usize,
    four: [usize; 4],
}

impl Tones {
    /// The chord tone `by` steps over (under, if negative) the blow's.
    fn chord(&self, by: i32) -> i32 {
        let i = (self.blow as i32 + by).clamp(0, self.chord.len() as i32 - 1);
        self.chord[i as usize]
    }

    /// The chord tone `by` steps over (under) the blow's, or as near to it as none of the other attacks stands.
    fn free(&self, by: i32) -> i32 {
        let mut i = (self.blow as i32 + by).clamp(0, self.chord.len() as i32 - 1);
        while i != self.blow as i32 && self.four.contains(&(i as usize)) {
            i -= by.signum();
        }
        self.chord[i as usize]
    }

    /// The scale note `by` steps from the blow's note.
    fn step(&self, by: i32) -> i32 {
        let b = self.chord(0);
        let here = self.scale.iter().position(|&m| m == b);
        let at = here.unwrap_or_else(|| self.scale.partition_point(|&m| m < b)) as i32;
        let i = (at + by).clamp(0, self.scale.len() as i32 - 1);
        self.scale[i as usize]
    }
}

impl Figures<'_> {
    fn beat(&self) -> f64 {
        self.score.bar / 4.0
    }

    /// The notes for the attack `call` at `t`.
    fn tones(&self, call: Option<&Call>, t: f64) -> Result<Tones, ContentError> {
        let sheet = self.sheet;
        if let Some(kit) = sheet.kit().filter(|k| !k.tuned) {
            let pieces = pieces(kit, call.map_or(0, |c| c.shown.attack));
            return Ok(Tones {
                blow: pieces.len() - 1,
                four: [pieces.len() - 1; 4],
                scale: pieces.clone(),
                chord: pieces,
            });
        }
        let bad =
            |e: bf_core::harmony::HarmonyError| ContentError::Sound(format!("the strikes of the {}: {e}", sheet.name));
        let (lo, hi) = sheet.tune;
        let name = self.harmony.chord_at(t + 1e-6);
        let mut chord = self.harmony.chord_tones(lo, hi, name).map_err(bad)?;
        if chord.is_empty() {
            chord.push(sheet.centre);
        }
        let mut scale = self.harmony.scale_notes(lo, hi, Some(name)).map_err(bad)?;
        if scale.is_empty() {
            scale = chord.clone();
        }
        let near = |m: i32| {
            (0..chord.len())
                .min_by_key(|&i| ((chord[i] - m).abs(), chord[i]))
                .unwrap_or(0)
        };
        let root = self.harmony.root_above(name, lo).map_err(bad)?;
        let (attack, before) = call.map_or((0, 0), |c| (c.shown.attack, c.before as usize));
        let four = places(near(sheet.centre), near(root), chord.len() - 1);
        // a special that comes again is called a chord tone lower, never higher
        let again = if matches!(attack, 1 | 2) { before } else { 0 };
        Ok(Tones {
            chord,
            scale,
            blow: four[attack.min(3)].saturating_sub(again),
            four,
        })
    }

    /// The first way of the sheet's lists that shakes a held note.
    fn shaking(&self) -> Option<Way> {
        let shakes = |w: &Way| {
            matches!(
                w,
                Way::Tech(
                    Technique::Flutter
                        | Technique::Tremolo
                        | Technique::Shake
                        | Technique::Roll
                        | Technique::PressRoll
                        | Technique::OpenRoll
                )
            )
        };
        let all = self.sheet.heavy_hit.iter().copied();
        let mut all = all.chain(self.sheet.uses().map(|(_, u)| u.way));
        all.find(shakes)
    }

    /// How the instrument strikes the attack: its ordinary one with its heavy-hit sound; each special with another of
    /// its own showy ways (or one part of that sound, where it has none), so the four are told apart.
    fn ways(&self, call: Option<&Call>) -> Vec<Way> {
        let hit = self.sheet.heavy_hit.to_vec();
        let attack = call.map_or(0, |c| c.shown.attack);
        if let Some(kit) = self.sheet.kit() {
            // a drum holds a note by rolling it
            let held = matches!(call.and_then(|c| c.form), Some(Form::BigRing | Form::Beam));
            if let Some(roll) = self.shaking().filter(|_| held) {
                return vec![roll];
            }
            // a drum of one head has one note, so its attacks are told apart by the stroke: a plain one, two sticks
            // close together, its hard one, the last resort's beater
            let one = kit.heavy.is_none() && kit.fills.iter().all(|&p| p == kit.down);
            let flam = Way::Tech(Technique::Flam);
            match attack {
                _ if !one => return hit,
                0 => return Vec::new(),
                1 if self.sheet.middle.iter().any(|u| u.way == flam) => return vec![flam],
                _ => {}
            }
        }
        if attack == 0 {
            return hit;
        }
        // the last resort is struck with the hardest beater there is
        let mallet = |w: &Way| matches!(w, Way::Mallet(_));
        if attack == 3
            && let Some(beater) = self.sheet.heavy.iter().map(|u| u.way).find(mallet)
        {
            let mut ways = hit;
            ways.retain(|w| !mallet(w));
            ways.push(beater);
            return ways;
        }
        let mut showy: Vec<Way> = Vec::new();
        for way in [self.sheet.heavy, self.sheet.middle]
            .into_iter()
            .flatten()
            .map(|u| u.way)
        {
            let fits = matches!(
                way,
                Way::Tech(
                    Technique::Growl
                        | Technique::Flutter
                        | Technique::Shake
                        | Technique::Tremolo
                        | Technique::Slap
                        | Technique::Pop
                        | Technique::SnapPizz
                        | Technique::PinchHarmonic
                        | Technique::Martele
                        | Technique::Belt
                ) | Way::Sforzando
                    | Way::Trem
                    | Way::Octave
                    | Way::Doit(_)
                    | Way::Scoop(_)
                    | Way::Fall(_)
                    | Way::Bow(_)
                    | Way::BendUp(_)
            );
            if fits && !hit.contains(&way) && !showy.contains(&way) {
                showy.push(way);
            }
        }
        match attack {
            1 | 2 if !showy.is_empty() => {
                let mut ways = vec![showy[(attack - 1) % showy.len()]];
                // (one way of sounding the note, one of bending it)
                if let Some(&bend) = hit.iter().find(|w| matches!(w, Way::Fall(_) | Way::Scoop(_)))
                    && matches!(ways[0], Way::Tech(_))
                    && attack == 2
                {
                    ways.push(bend);
                }
                ways
            }
            1 | 2 if hit.len() > 1 => vec![hit[attack - 1]],
            _ => hit,
        }
    }

    /// The gestures and the flight of the attack `call` in `turn`, in time order: what sounds between the tune and the
    /// breath. Nothing starts before `from` beats from the blow (the opening's VS is over).
    pub fn flight(&self, turn: &BarTurn, call: &Call, from: f64) -> Result<Vec<Told>, ContentError> {
        let beat = self.beat();
        let one = turn.hit_bar() as f64 * self.score.bar;
        let tones = self.tones(Some(call), one - beat)?;
        let leave = call.leaves.max(from);
        let mut out: Vec<Told> = Vec::new();
        let mut put = |b: f64, len: f64, midi: i32, ways: &[Way], db: f64, slur: bool| {
            out.push(Told {
                ways: ways.to_vec(),
                slur,
                db,
                ..Told::plain(one + b * beat, len * beat, midi)
            });
        };
        for &g in call.gestures.iter().filter(|&&g| g < leave - 0.2 && g >= from) {
            put(g, 0.3, tones.chord(-3), &[Way::Stop], GESTURE_DB, false);
        }
        let end = if call.through() { 0.0 } else { BREATH };
        let room = end - leave;
        // (it leaves as the breath starts: nothing is heard of it before the blow)
        if room < 0.2 {
            return Ok(out);
        }
        // the shortest step of a figure, in beats, that the instrument still speaks on
        let quick = 0.25_f64
            .max((SPEAKS / beat * 8.0).ceil() / 8.0)
            .max(self.sheet.fastest / beat);
        let loud = [Way::Sforzando];
        match shape(call) {
            Shape::Run => {
                let n = ((room / quick + 1e-6) as i32).clamp(1, 5);
                let start = end - f64::from(n) * quick;
                if start - leave > 0.2 {
                    put(leave, (start - leave).min(1.0), tones.chord(-2), &loud, LEAVE_DB, false);
                }
                for i in 0..n {
                    let db = FLIGHT_DB + 0.5 * f64::from(i);
                    put(start + f64::from(i) * quick, quick, tones.step(i - n), &[], db, false);
                }
            }
            Shape::Arc => {
                put(leave, room * 0.34, tones.chord(-1), &loud, LEAVE_DB, false);
                put(leave + room * 0.34, room * 0.33, tones.chord(1), &[], FLIGHT_DB, true);
                put(
                    leave + room * 0.67,
                    room * 0.33,
                    tones.step(-1),
                    &[Way::Glide],
                    FLIGHT_DB,
                    true,
                );
            }
            Shape::Shake => {
                let mut b = leave;
                let mut i = 0;
                while b < end - 0.05 {
                    let gone = (b - leave) / room;
                    let step: f64 = if gone < 0.45 {
                        0.5
                    } else if gone < 0.75 {
                        0.25
                    } else {
                        0.125
                    };
                    let step = step.max(SPEAKS / beat).min(end - b);
                    let db = FLIGHT_DB + 2.0 * gone;
                    put(b, step, tones.step(if i % 2 == 0 { -1 } else { 0 }), &[], db, i > 0);
                    b += step;
                    i += 1;
                }
            }
            Shape::Closing => {
                // from the breath back: four quick ones, two eighths, then beats
                let mut steps = vec![quick; 4];
                steps.extend([0.5, 0.5, 1.0, 1.0, 1.0]);
                let mut b = end;
                let mut starts = Vec::new();
                for step in steps {
                    if b - step < leave - 0.05 {
                        break;
                    }
                    b -= step;
                    starts.push((b, step));
                }
                starts.reverse();
                let n = starts.len().max(1) as f64;
                for (i, (b, step)) in starts.into_iter().enumerate() {
                    put(
                        b,
                        step * 0.6,
                        tones.chord(-1),
                        &[Way::Staccato],
                        -2.0 + 4.0 * i as f64 / n,
                        false,
                    );
                }
            }
            Shape::Out => {
                let step = (room / 4.0).min(0.5).max(quick);
                for (i, by) in [-2, -1, 0, 1].into_iter().enumerate() {
                    let b = leave + i as f64 * step;
                    if b < end - 0.05 {
                        put(b, step.min(end - b), tones.chord(by), &[], FLIGHT_DB, i > 0);
                    }
                }
            }
            Shape::Bounce => {
                let mut at = vec![leave];
                at.extend(
                    call.corners
                        .iter()
                        .copied()
                        .filter(|&c| c > leave + 0.1 && c < end - 0.1),
                );
                for (i, &b) in at.iter().enumerate() {
                    let next = at.get(i + 1).copied().unwrap_or(end);
                    let (ways, db): (&[Way], f64) = if i == 0 { (&loud, LEAVE_DB) } else { (&[], BOUNCE_DB) };
                    put(b, next - b, tones.chord(i as i32 - 1), ways, db, false);
                }
            }
            Shape::Walk => {
                let mut at = vec![leave];
                at.extend(
                    call.corners
                        .iter()
                        .copied()
                        .filter(|&c| c > leave + 0.1 && c < end - 0.05),
                );
                // a long way between two steps has a step more
                let mut all = Vec::new();
                for (i, &b) in at.iter().enumerate() {
                    all.push(b);
                    let next = at.get(i + 1).copied().unwrap_or(end);
                    let more = ((next - b) / 0.75) as i32;
                    all.extend((1..=more).map(|k| b + (next - b) * f64::from(k) / f64::from(more + 1)));
                }
                let n = all.len() as i32;
                for (i, b) in all.into_iter().enumerate() {
                    put(b, 0.22, tones.step(i as i32 - n), &[Way::Staccato], LEAVE_DB, false);
                }
            }
            Shape::Fall => {
                put(leave, room, tones.chord(9), &[Way::Fall(-1200.0)], LEAVE_DB, false);
            }
            Shape::Swell => {
                put(leave, room, tones.chord(-1), &[Way::Swell], LEAVE_DB, false);
            }
            Shape::Sweep => {
                let n = ((room / quick + 1e-6) as i32).clamp(3, 9);
                let step = room / f64::from(n);
                for i in 0..n {
                    let db = FLIGHT_DB + 3.0 * f64::from(i) / f64::from(n);
                    put(leave + f64::from(i) * step, step, tones.step(i - n + 2), &[], db, i > 0);
                }
            }
            Shape::Stabs => {
                let mut b = (leave * 2.0).ceil() / 2.0;
                let mut i = 0;
                while b < end - 0.2 {
                    put(b, 0.25, tones.chord(-2 + (i % 3)), &[Way::Staccato], LEAVE_DB, false);
                    b += if i % 3 == 2 { 1.0 } else { 0.5 };
                    i += 1;
                }
            }
            Shape::Fan => {
                let n = ((room / quick + 1e-6) as i32).clamp(3, 6);
                let start = end - f64::from(n) * quick;
                for i in 0..n {
                    put(
                        start + f64::from(i) * quick,
                        quick,
                        tones.chord(i - n + 1),
                        &[],
                        FLIGHT_DB,
                        false,
                    );
                }
            }
            Shape::Buzz => {
                let step = quick.min(0.25).max(SPEAKS / beat);
                let n = (room / step + 1e-6) as i32;
                for i in 0..n {
                    let by = [0, 1, -1, 2, 0, -2][(i % 6) as usize];
                    let db = -3.0 + 4.0 * f64::from(i) / f64::from(n.max(1));
                    put(leave + f64::from(i) * step, step, tones.step(by), &[], db, false);
                }
            }
            Shape::Lurk => {
                put(leave, 0.3, tones.chord(-4), &[Way::Staccato], FLIGHT_DB, false);
                if room > 1.0 {
                    put(
                        leave + 0.75,
                        0.3,
                        tones.chord(-4),
                        &[Way::Staccato],
                        FLIGHT_DB - 2.0,
                        false,
                    );
                }
            }
            Shape::Freeze => {
                let step = 0.125_f64.max(SPEAKS / beat);
                let long = (room - 0.5).max(room * 0.5);
                let n = (long / step) as i32;
                for i in 0..n {
                    put(
                        leave + f64::from(i) * step,
                        step,
                        tones.step(3 + i % 2),
                        &[],
                        FLIGHT_DB,
                        i > 0,
                    );
                }
            }
            Shape::Build | Shape::Unbuild => {
                let up = shape(call) == Shape::Build;
                let step = (room / 4.0).min(0.5);
                for i in 0..4 {
                    let by = if up { i - 3 } else { -i };
                    let b = end - f64::from(4 - i) * step;
                    put(b, step, tones.chord(by), &[], FLIGHT_DB + f64::from(i), false);
                }
            }
            Shape::Back => {
                let n = ((room / quick + 1e-6) as i32).clamp(2, 8);
                let start = end - f64::from(n) * quick;
                for i in 0..n {
                    let db = -4.0 + 6.0 * f64::from(i) / f64::from(n);
                    put(
                        start + f64::from(i) * quick,
                        quick,
                        tones.step(n - 1 - i),
                        &[Way::Swell],
                        db,
                        false,
                    );
                }
            }
            Shape::Shrink => {
                let n = ((room / 0.25) as i32).clamp(2, 6);
                let step = room / f64::from(n);
                for i in 0..n {
                    let len = step * (1.0 - 0.6 * f64::from(i) / f64::from(n));
                    put(
                        leave + f64::from(i) * step,
                        len,
                        tones.step(2 - i),
                        &[],
                        1.0 - 1.5 * f64::from(i),
                        false,
                    );
                }
            }
            Shape::Dark => {
                let ways: Vec<Way> = [Some(Way::Swell), self.shaking()].into_iter().flatten().collect();
                put(leave, room * 0.45, tones.chord(-4), &ways, -4.0, false);
                put(leave + room * 0.55, room * 0.45, tones.chord(-3), &ways, 0.0, false);
            }
        }
        Ok(out)
    }

    /// The strikes of `turn`'s blows by this side's shooter with the attack `call`, each with what rings on after it.
    pub fn strikes(&self, turn: &BarTurn, call: &Call) -> Result<Vec<Told>, ContentError> {
        let beat = self.beat();
        let one = turn.hit_bar() as f64 * self.score.bar;
        let own = |b: &&Blow| b.t > one - 1e-6 && b.by == turn.side;
        let mine: Vec<&Blow> = turn.blows.iter().filter(own).collect();
        let Some(first) = mine.first() else {
            return Ok(Vec::new());
        };
        let tones = self.tones(Some(call), first.t)?;
        let ways = self.ways(Some(call));
        let end = (turn.hit_bar() + 1) as f64 * self.score.bar;
        let landing = if call.form.is_some() {
            Landing::Plain
        } else {
            call.landing
        };
        let mut out = Vec::new();
        for (i, b) in mine.iter().enumerate() {
            let next = mine.get(i + 1).map_or(end, |n| n.t);
            let room = next - b.t;
            let mut note = Told {
                ways: ways.clone(),
                hard: true,
                ..Told::plain(b.t, room.min(0.45 * beat), tones.chord(0))
            };
            if b.dome || b.force == Force::Sticks {
                // muted: a dome takes it, or it waits
                note.ways = vec![Way::Stop];
            }
            let i = i as i32;
            // which note, how long and where, by what the shot does
            match (call.form, landing) {
                (Some(Form::TwoShots | Form::ThreeShots | Form::ManyShots), _) => {
                    note.midi = tones.chord(if self.sheet.kit().is_some() { -i } else { i });
                    note.dur = room.min(0.6 * beat);
                }
                (Some(Form::BigRing | Form::Beam), _) => note.dur = room.min(1.8 * beat),
                (Some(Form::Wave | Form::Chain | Form::EveryBall), _) => {
                    note.midi = tones.chord(-i);
                    note.dur = room.min(0.6 * beat);
                    note.pan = if i % 2 == 0 { -WIDE / 2.0 } else { WIDE / 2.0 };
                }
                (Some(Form::Fan | Form::Swarm), _) => {
                    note.midi = tones.chord([0, 2, 1, -1, 3][(i % 5) as usize]);
                    note.pan = WIDE * [0.0, 0.7, -0.7, 1.0, -1.0][(i % 5) as usize];
                }
                (Some(Form::Freeze), _) => note.midi = tones.free(3),
                (Some(Form::Trap), _) | (None, Landing::Sticky) => note.dur = room.min(0.2 * beat),
                (Some(_), _) => note.dur = room.min(0.9 * beat),
                (None, Landing::Pierce) => {
                    // held through, a chord tone lower behind every ball
                    note.midi = tones.chord(-i);
                    note.dur = room.min(1.0 * beat);
                }
                (None, Landing::Chain) => {
                    note.midi = tones.chord(i);
                    note.pan = if i % 2 == 0 { 0.0 } else { WIDE };
                }
                (None, Landing::Split) => {
                    note.midi = tones.chord([0, 1, 2][(i % 3) as usize]);
                    note.pan = WIDE * [-1.0, 0.0, 1.0][(i % 3) as usize];
                }
                (None, Landing::Dig) => {
                    note.midi = tones.free(-3);
                    note.dur = room.min(0.8 * beat);
                }
                (None, Landing::Area { .. } | Landing::Plain | Landing::MakesCover) => {
                    // (an ordinary shot of several blasts)
                    note.midi = tones.chord(-i);
                }
            }
            match b.force {
                Force::Together(n) => {
                    // the side's chord closes on it
                    note.with = (1..i32::from(n)).map(|k| tones.chord(-k)).collect();
                    note.midi = tones.chord(0);
                }
                Force::Again | Force::Rolling if call.form.is_none() && call.flight == Flight::Boomerang => {
                    note.midi = tones.chord(-1);
                }
                Force::Cover => note.dur = note.dur.min(0.3 * beat),
                _ => {}
            }
            if i == 0 && call.shown.attack == 3 && tones.four[..3].contains(&tones.four[3]) {
                // a range of three tones has no fourth: the last resort takes the lowest and the highest at once
                note.with.extend(tones.chord.last());
            }
            note.with.retain(|&m| m != note.midi);
            let stops = note.t + note.dur;
            let midi = note.midi;
            out.push(note);
            // what goes on after it
            let area = match landing {
                Landing::Area { r } if call.form.is_none() => Some(if r > 50.0 { 1.0 } else { 0.5 }),
                _ if call.form == Some(Form::Giant) => Some(1.0),
                _ => None,
            };
            if let Some(beats) = area
                && b.force == Force::Full
                && !b.dome
            {
                let long = (beats * beat).min(next - stops);
                if long > SPEAKS {
                    out.push(Told {
                        ways: self.shaking().into_iter().collect(),
                        slur: self.sheet.kit().is_none(),
                        db: TAIL_DB,
                        ..Told::plain(stops, long, midi)
                    });
                }
            }
            if landing == Landing::MakesCover && b.force == Force::Full {
                // it writes: the chord goes up like a wall
                let quick = (beat / 4.0).max(SPEAKS);
                for k in 1..4 {
                    let t = b.t + 0.45 * beat + f64::from(k - 1) * quick;
                    if t + quick <= next {
                        out.push(Told {
                            db: TAIL_DB + f64::from(k),
                            ..Told::plain(t, quick, tones.chord(k))
                        });
                    }
                }
            }
            if call.form.is_none() && call.flight == Flight::Boomerang && i == 0 && room > 0.9 * beat {
                // on its way back: the way out, backwards
                let quick = (beat / 4.0).max(SPEAKS);
                for k in 0..3 {
                    let t = next - f64::from(3 - k) * quick;
                    out.push(Told {
                        db: TAIL_DB + f64::from(k),
                        ..Told::plain(t, quick, tones.chord(1 - k))
                    });
                }
            }
        }
        out.sort_by(|a, b| a.t.total_cmp(&b.t));
        Ok(out)
    }

    /// The strike of what this side left on a ball and what goes off at `t` as the next turn aims: the blow it saved up,
    /// and after it, `i` steps on, the ring that reaches the balls beside it.
    pub fn goes_off(&self, t: f64, call: Option<&Call>, i: i32) -> Result<Told, ContentError> {
        let tones = self.tones(call, t)?;
        Ok(Told {
            ways: self.sheet.heavy_hit.to_vec(),
            hard: true,
            ..Told::plain(t, 0.45 * self.beat(), tones.chord(-1 - i))
        })
    }

    /// The attack `call` of the other side, thrown back at `t` by this side's dome: its note, struck by this instrument.
    pub fn throws_back(&self, t: f64, call: &Call) -> Result<Told, ContentError> {
        let tones = self.tones(Some(call), t)?;
        Ok(Told {
            ways: self.sheet.heavy_hit.to_vec(),
            hard: true,
            ..Told::plain(t, 0.45 * self.beat(), tones.chord(0))
        })
    }

    /// The low sting at `t`: the side's last resort is ready. Its lowest root, held.
    pub fn sting(&self, t: f64) -> Result<Told, ContentError> {
        let tones = self.tones(None, t)?;
        let lowest = match self.sheet.kit().filter(|k| !k.tuned) {
            Some(kit) => kit.down,
            None => {
                let name = self.harmony.chord_at(t + 1e-6);
                let (lo, hi) = self.sheet.tune;
                let root = self.harmony.root_above(name, lo).unwrap_or(tones.chord(-9));
                if root <= hi { root } else { tones.chord(-9) }
            }
        };
        Ok(Told {
            ways: vec![Way::Sforzando],
            ..Told::plain(t, 0.45, lowest)
        })
    }

    /// The side's chord at `t` for `dur` seconds, as one: 0:00 and the K.O.
    pub fn chord(&self, t: f64, dur: f64) -> Result<Told, ContentError> {
        let tones = self.tones(None, t)?;
        let with = if self.sheet.kit().is_some_and(|k| !k.tuned) {
            Vec::new()
        } else {
            let mut under = vec![tones.chord(-1), tones.chord(-2)];
            under.retain(|&m| m != tones.chord(0));
            under.dedup();
            under
        };
        Ok(Told {
            with,
            hard: true,
            ..Told::plain(t.max(SEAM_IN), dur, tones.chord(0))
        })
    }
}

#[cfg(test)]
mod tests {
    use bf_barfight::kit::KITS;
    use bf_core::fightfile::Game;
    use bf_core::grid::Grid;
    use bf_core::harmony::scale;
    use bf_sound::heard;
    use bf_sound::mix::Mix;
    use bf_sound::music::bar::StrikeNote;
    use bf_sound::music::player::play_strikes;

    use super::*;
    use crate::bar_heard;
    use crate::bar_soundtrack::{BarSound, bar_context};
    use crate::composer2::performer::{Clock, perform_told};
    use crate::composer2::turns::write_turns;
    use crate::composer2::{guide, idiom};

    /// The bar the test's turn aims in, and its tempo.
    const AIM: usize = 5;
    const BPM: f64 = 118.0;

    /// Two bars of a song in D minor.
    fn song() -> (Grid, Harmony) {
        let grid = Grid::with_fight_bar(BPM, 1);
        let chords = ["Dm", "Bb", "F", "C"].map(String::from).to_vec();
        let bars = (0..grid.n_bars).map(|b| chords[b % chords.len()].clone()).collect();
        let harmony = Harmony::new(&grid, "D", scale("minor").unwrap(), bars, Some(chords), 2).unwrap();
        (grid, harmony)
    }

    /// Every attack of every fighter a Bar Fight offers, as it is fired the first time.
    fn every_call() -> Vec<Call> {
        let names = crate::offered(Game::BarFight);
        let kits = KITS.iter().filter(|k| names.contains(&k.fighter));
        kits.flat_map(|kit| {
            (0..4_usize).map(move |attack| {
                let special = attack.checked_sub(1).map(|i| kit.specials[i]);
                let flight = kit.attack.flight;
                Call {
                    shown: Shown {
                        fighter: kit.fighter,
                        attack,
                        copied: false,
                    },
                    flight,
                    landing: kit.attack.landing,
                    form: special.map(|s| s.form),
                    leaves: cues::leaves(kit.fighter, attack, flight),
                    gestures: cues::gestures(kit.fighter, attack).to_vec(),
                    corners: Vec::new(),
                    before: 0,
                }
            })
        })
        .collect()
    }

    /// The turn that fires `call`, with as many blows as it lands.
    fn turn(call: &Call, bar: f64) -> BarTurn {
        let kit = kit::kit(call.shown.fighter).expect("a kit");
        let beats = match call.shown.attack {
            0 => kit.attack.beats,
            n => kit.specials[n - 1].beats,
        };
        let one = (AIM + 1) as f64 * bar;
        let blows = (0..beats.len().clamp(1, 6)).map(|i| Blow {
            t: one + beats.get(i).map_or(0.0, |b| f64::from(b.0)) * bar / 8.0,
            force: if i == 0 { Force::Full } else { Force::Again },
            ..Blow::default()
        });
        BarTurn {
            aim_bar: AIM,
            level: Some(call.shown.attack as u8),
            blows: blows.collect(),
            ..BarTurn::default()
        }
    }

    /// The flight and the strikes of `call`.
    fn figures(call: &Call, (grid, harmony): &(Grid, Harmony)) -> (Vec<Told>, Vec<Told>) {
        let score = BarScore {
            bar: grid.bar,
            n_bars: grid.n_bars,
            ..BarScore::default()
        };
        let figures = Figures {
            sheet: idiom::sheet(call.shown.fighter).expect("a sheet"),
            harmony,
            score: &score,
        };
        let turn = turn(call, grid.bar);
        let flight = figures.flight(&turn, call, f64::NEG_INFINITY).expect("a flight");
        (flight, figures.strikes(&turn, call).expect("strikes"))
    }

    /// Every attack of the game is heard: it strikes on its blow, in its instrument's range, and nothing but the three
    /// calls that sound through goes into the breath before it.
    #[test]
    fn every_attack_sounds() {
        let song = song();
        let one = (AIM + 1) as f64 * song.0.bar;
        let breath = one + BREATH * song.0.beat;
        for call in every_call() {
            let who = format!("{} {}", call.shown.fighter, call.shown.attack);
            let (flight, strikes) = figures(&call, &song);
            assert!(strikes.iter().any(|n| (n.t - one).abs() < 1e-9), "{who}: no strike");
            assert!(
                strikes.iter().all(|n| n.t >= one - 1e-9 && n.dur > 0.0),
                "{who}: {strikes:?}"
            );
            let sheet = idiom::sheet(call.shown.fighter).expect("a sheet");
            for n in flight.iter().chain(&strikes) {
                let own = |m: i32| match sheet.kit().filter(|k| !k.tuned) {
                    Some(kit) => [kit.down, kit.back].contains(&m) || kit.fills.contains(&m) || kit.heavy == Some(m),
                    None => (sheet.tune.0..=sheet.tune.1).contains(&m),
                };
                assert!(own(n.midi) && n.with.iter().all(|&m| own(m)), "{who}: {n:?}");
            }
            let last = if call.through() { one } else { breath };
            let clear = flight.iter().all(|n| n.dur > 0.0 && n.t + n.dur <= last + 1e-6);
            assert!(clear, "{who}: a note in the breath, {flight:?}");
        }
    }

    /// With the eyes shut a fighter's four attacks are four: no two of them fly alike and strike alike, and no two first
    /// strikes are the same notes played the same way (how long they are held is no difference to a drum).
    #[test]
    fn a_fighters_four_attacks_differ() {
        let song = song();
        for four in every_call().chunks(4) {
            let sounds: Vec<_> = four.iter().map(|c| figures(c, &song)).collect();
            for i in 0..4 {
                for j in 0..i {
                    let (a, b) = (&sounds[i], &sounds[j]);
                    let who = four[i].shown.fighter;
                    assert!(a.0 != b.0 || a.1 != b.1, "{who}: attacks {j} and {i} are one sound");
                    let sound = |n: &Told| (n.midi, n.with.clone(), n.ways.clone());
                    assert!(
                        sound(&a.1[0]) != sound(&b.1[0]),
                        "{who}: attacks {j} and {i} strike alike"
                    );
                }
            }
        }
    }

    /// The same on the finished sound: the first moment of every attack's strike, played by its instrument, is another
    /// sound than those of its other three, by the limit of the render's own check (`bf_export::checks::bar::ALIKE`).
    #[test]
    #[ignore = "plays all 200 strikes, about half a minute: run it by name after a strike is changed"]
    fn no_two_attacks_sound_alike() {
        const LIMIT: f64 = 0.6;
        let names = crate::offered(Game::BarFight);
        let calls = every_call();
        let mut alike = Vec::new();
        for pair in names.chunks(2) {
            let mut ff = crate::starter(pair[0], pair.last().expect("a name")).expect("a starter");
            ff.game = Game::BarFight;
            ff.tempo_bpm = BPM;
            // (hard hits, for a K.O. soon)
            ff.handicap = vec![2.0, 2.0];
            let m = (1..100)
                .map(|seed| crate::bar_match(&ff, seed).expect("a Bar Fight"))
                .find(|m| m.winner.is_some())
                .expect("a K.O.");
            let sound = BarSound::of(&m).expect("the match's sound");
            let mut build = bar_context(&sound, &ff).expect("its parts");
            let theme = &ff.music.theme;
            write_turns(theme, &mut build.ctx, &sound.score, &sound.calls, &|s| s).expect("the turns");
            let grid = &build.ctx.show.grid;
            let song = (grid.clone(), build.ctx.harmony.clone());
            let one = (AIM + 1) as f64 * grid.bar;
            let clock = Clock {
                s16: grid.s16,
                swung: &|s| s,
            };
            for (name, part) in sound.show.names.iter().zip(&build.sounds) {
                let sheet = idiom::sheet(name).expect("a sheet");
                let strike = |call: &Call| {
                    let told = figures(call, &song).1;
                    let played = perform_told(&told, sheet, guide::guide_of(theme), &clock);
                    let notes: Vec<StrikeNote> =
                        played.into_iter().map(|(note, pan)| StrikeNote { note, pan }).collect();
                    let mut mix = Mix::new(grid.dur);
                    play_strikes(&build.ctx, part.as_ref(), &notes, "strike", &mut mix).expect("played");
                    mix.settle();
                    let bus = mix.bus("strike").expect("a strike");
                    heard::span(bus, one, one + bar_heard::ALIKE).to_vec()
                };
                let four: Vec<_> = calls
                    .iter()
                    .filter(|c| c.shown.fighter == name.as_str())
                    .map(strike)
                    .collect();
                for i in 0..four.len() {
                    for j in 0..i {
                        let by = bar_heard::same(&four[i], &four[j]);
                        if by > LIMIT {
                            alike.push(format!("{name}: attacks {j} and {i} by {by:.2}"));
                        }
                    }
                }
            }
        }
        assert!(alike.is_empty(), "{alike:#?}");
    }

    /// A special that comes a second time is called lower, never higher.
    #[test]
    fn the_second_call_is_lower() {
        let song = song();
        for call in every_call().into_iter().filter(|c| [1, 2].contains(&c.shown.attack)) {
            let again = Call {
                before: 1,
                ..call.clone()
            };
            let (first, second) = (figures(&call, &song).1[0].midi, figures(&again, &song).1[0].midi);
            assert!(second <= first, "{}: {second} after {first}", call.shown.fighter);
        }
    }
}
