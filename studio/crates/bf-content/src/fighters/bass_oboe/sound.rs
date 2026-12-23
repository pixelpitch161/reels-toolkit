//! BASS OBOE's part: a clock you can hear closing. The instrument has two halves and each has its sound: the long body
//! is wood and TICKs, the silver crook TOCKs, both tuned to the chord; its reed says the same notes low and warm.
//!
//! CLOSING TIME (`bo_*`): the hands open on the root and its fifth. TICK is the root, TOCK is **the angle between the
//! hands as an interval**: a fifth at ten past ten, the chord's third at forty degrees, a scale step when the enemy's
//! own bouncing has ratcheted them nearly shut; DONG, both close on the root and a bell strikes it. A knock that breaks
//! the clock plays it backwards. The enemy's decades ring a bell each, every one lower.
//!
//! THE WORKS (`bow_*`): the low root swells as the canvas opens; each heave of the lever is a tooth of a brass wheel and
//! a step up the chord; the wheels choke, a flutter-tongued tritone strains against them, and the second bite lets it
//! go home to the root.
//!
//! HAPPY RETURNS (`bor_*`): one chord tone up for each candle that lights; a breath through the horn; the blow, an
//! octave down; nothing at all; a spark, and the one great fire, with the horn's low note under it.
//!
//! THE LAST GRAIN (`bog_*`): the clock stops ticking. Under the sand a slow line falls towards the root and never gets
//! there. TINK, and everybody is silent ([`BassOboeSound::give_way`]) but for the last grain's tick; the glass cracks,
//! bursts, and there is the root.
//!
//! When it wins, the loser's last years tick by, 97 to 100, and it plays the hour.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::grid::Grid;
use bf_core::harmony::{Harmony, HarmonyError};
use bf_core::py::{py_max, round_nd, wrap_pi};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, q16};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique};

use super::voice::{self, Art};

mod foley;

/// The name the part's errors carry.
const H: &str = "BASS OBOE";
/// The lowest root of its part: its lowest note, B2.
const LOW: i32 = 47;
/// Its highest note.
const TOP: i32 = 77;

/// The angle between a hand and noon from which TOCK is still the fifth, and from which the chord's third (degrees):
/// ten past ten is 55, the TICK's 40, a touch takes 3 off, the least is 28 (`bf_sim`'s `closing.rs`: keep in sync).
const FIFTH: f64 = 48.0;
const THIRD: f64 = 34.0;

/// THE WORKS in quarter beats from its start: the first bite, the second, and where the broken teeth land (`bf_sim`'s
/// `works.rs`, `bf_picture`'s: keep in sync).
mod works {
    pub const CLANK: f64 = 4.0;
    pub const BITE: f64 = 12.0;
    pub const TEETH: [f64; 4] = [17.1, 17.7, 18.6, 20.2];
    pub const SHUT: f64 = 23.6;
}

/// HAPPY RETURNS in quarter beats from its start (`bf_sim`'s `returns.rs`, `bf_picture`'s: keep in sync).
mod returns {
    pub const LIGHT: (f64, f64) = (5.0, 10.5);
    pub const BREATH: f64 = 12.0;
    pub const OUT: f64 = 14.0;
    pub const SPARK: f64 = 17.0;
    pub const RELIGHT: f64 = 18.0;
    pub const FIRE: f64 = 20.0;
    pub const ROPES: f64 = 24.0;
    pub const DIES: (f64, f64) = (22.6, 24.8);
    pub const HOME: f64 = 24.8;
    pub const SINKS: f64 = 25.5;
    pub const HOLE: f64 = 27.2;
}

/// The quarter beats on which THE LAST GRAIN's falling line steps down: from the scale's seventh to its second. The last
/// one is held until the TINK.
const LINE: [f64; 6] = [0.0, 4.0, 8.0, 12.0, 16.0, 18.0];
const HELD: f64 = 19.8;
/// The three bells after the glass has burst: beats from it, and how loud.
const KNELL: [(f64, f64); 3] = [(2.0, 0.1), (4.0, 0.07), (6.0, 0.045)];

/// The years after the K.O. (quarter beats: 97, 98, 99, 100), the last tick, and the ash's fall (`bf_picture`'s `ash.rs`:
/// keep in sync).
const YEARS: [f64; 4] = [0.0, 1.0, 2.0, 3.0];
const LAST_TICK: f64 = 8.0;
const ASH: (f64, f64) = (8.2, 12.8);

/// An event this many seconds after the K.O. is still the K.O.'s own blow (the show's time of it is rounded).
const SAME: f64 = 0.01;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// Where a sound goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Out {
    /// The reed: its own bus.
    Own,
    /// The clock: the effects' bus.
    Fx,
    /// The clock in THE LAST GRAIN's silence: put on the effects' bus once that is hushed.
    Alone,
}

/// What makes a sound.
#[derive(Clone, Debug)]
enum Make {
    /// A note of its reed, as loud as the cue's `gain` says (RMS).
    Reed(Box<Play>),
    /// A thing of the clock's, its peak at `gain`.
    Thing(Vec<f64>),
}

/// One sound of the part.
#[derive(Clone, Debug)]
struct Cue {
    what: &'static str,
    t: f64,
    make: Make,
    out: Out,
    gain: f64,
    pan: f64,
    /// Where it is cut if it is still sounding: a loop or a held note of a move that is broken off, or the K.O.
    stop: f64,
}

/// The note with the name of `of` that is nearest to `m`.
fn nearest(of: i32, m: i32) -> i32 {
    m - 6 + (of - m + 6).rem_euclid(12)
}

/// `play` swelling from `from` to `to` over all of it.
fn swelling(play: Play, from: f64, to: f64) -> Play {
    let over = play.dur;
    Play {
        swell: Some(Swell { from, to, over }),
        ..play
    }
}

/// `play` a semitone or more lower (`semis` under 0) by its end.
fn falling(play: Play, semis: f64) -> Play {
    let over = 0.45 * play.dur;
    Play {
        bend: Some(Bend {
            cents: 100.0 * semis,
            at: play.dur - over,
            over,
        }),
        ..play
    }
}

/// The part as a list of sounds, from the run's events.
struct Plan<'a> {
    harmony: &'a Harmony,
    grid: &'a Grid,
    t_ko: f64,
    pan: f64,
    /// When the written tune sounds: the clock leaves the reed to it then, and only strikes.
    tune: Vec<(f64, f64)>,
    /// When the special that is on is broken off (else the K.O.).
    until: f64,
    /// Its start and its quarter beat, seconds.
    t0: f64,
    q: f64,
    /// The bearings the minute and the hour hand point at, and the touches between them since they opened.
    hands: [f64; 2],
    touches: i64,
    cues: Vec<Cue>,
}

impl<'a> Plan<'a> {
    fn new(harmony: &'a Harmony, grid: &'a Grid, t_ko: f64, pan: f64, tune: Vec<(f64, f64)>) -> Plan<'a> {
        Plan {
            harmony,
            grid,
            t_ko,
            pan,
            tune,
            until: t_ko,
            t0: 0.0,
            q: 0.25 * grid.beat,
            hands: [0.0; 2],
            touches: 0,
            cues: Vec::new(),
        }
    }

    /// The chord's root in its bottom octave, its third and its fifth, at `t`.
    fn triad(&self, t: f64) -> Result<[i32; 3], MusicError> {
        let ch = self.harmony.chord_at(t);
        let r = self.harmony.root_above(ch, LOW).map_err(bad)?;
        let pcs = self.harmony.chord_pcs(ch).map_err(bad)?;
        let up = |i: usize, or: i32| pcs.get(i).map_or(or, |p| (p - r).rem_euclid(12));
        Ok([r, r + up(1, 4), r + up(2, 7)])
    }

    /// The scale's note nearest to `m` at `t`.
    fn step(&self, t: f64, m: i32) -> Result<i32, MusicError> {
        let ch = self.harmony.chord_at(t);
        let notes = self.harmony.scale_notes(m - 2, m + 2, Some(ch)).map_err(bad)?;
        Ok(notes.into_iter().min_by_key(|x| ((x - m).abs(), *x)).unwrap_or(m))
    }

    /// TOCK's note over the root: the angle of the hour hand from noon as an interval.
    fn tock(&self, t: f64, noon: f64) -> Result<i32, MusicError> {
        let [r, third, fifth] = self.triad(t)?;
        let angle = wrap_pi(self.hands[1] - noon).abs().to_degrees();
        Ok(if angle >= FIFTH {
            fifth
        } else if angle >= THIRD {
            third
        } else {
            let ch = self.harmony.chord_at(t);
            let near = self.harmony.scale_notes(r + 1, r + 3, Some(ch)).map_err(bad)?;
            near.first().copied().unwrap_or(r + 2)
        })
    }

    fn put(&mut self, cue: Cue) {
        if cue.t <= cue.stop.min(self.t_ko) + SAME {
            self.cues.push(cue);
        }
    }

    /// A thing struck at `t`: it rings out whatever happens after.
    fn hit(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, pan: f64) {
        if t <= self.until + SAME {
            self.put(Cue {
                what,
                t,
                make: Make::Thing(x),
                out: Out::Fx,
                gain,
                pan,
                stop: f64::INFINITY,
            });
        }
    }

    /// A thing that goes on (sand, a creak, a fire): it stops where the move is broken off, and at the K.O.
    fn run(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, pan: f64) {
        let stop = self.until;
        self.put(Cue {
            what,
            t,
            make: Make::Thing(x),
            out: Out::Fx,
            gain,
            pan,
            stop,
        });
    }

    /// A thing heard in THE LAST GRAIN's silence.
    fn alone(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.run(what, t, x, gain, 0.0);
        if let Some(c) = self.cues.last_mut().filter(|c| c.what == what) {
            c.out = Out::Alone;
        }
    }

    /// A note of its reed at `t`, cut where the move is broken off.
    fn note(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        let (pan, stop) = (self.pan, self.until);
        self.put(Cue {
            what,
            t,
            make: Make::Reed(Box::new(play)),
            out: Out::Own,
            gain,
            pan,
            stop,
        });
    }

    /// The note of a blow: it is held to its end, over the K.O. too (and never waits for the grid until after it).
    fn blow(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        self.note(what, t.min(self.t_ko), play, gain);
        if let Some(c) = self.cues.last_mut().filter(|c| c.what == what) {
            c.stop = f64::INFINITY;
        }
    }

    /// Whether the written tune sounds at any time from `t` for `secs`.
    fn busy(&self, t: f64, secs: f64) -> bool {
        self.tune.iter().any(|&(a, z)| a < t + secs && z > t)
    }

    /// A note of the clock's, if the tune leaves room for it.
    fn say(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        if !self.busy(t, play.dur) {
            self.note(what, t, play, gain);
        }
    }

    /// Where the hand `which` is heard: a little to the side it points to.
    fn side(&self, which: usize) -> f64 {
        0.35 * dmath::cos(self.hands[which.min(1)])
    }

    /// The part up to the K.O.
    fn all(mut self, events: &[&Event]) -> Result<Vec<Cue>, MusicError> {
        for (i, e) in events.iter().enumerate() {
            if e.t > self.until + SAME {
                self.until = self.t_ko;
            }
            match e.kind.get(..4) {
                Some("bow_") => self.works(e, &events[i..])?,
                Some("bor_") => self.returns(e, &events[i..])?,
                Some("bog_") => self.grain(e, &events[i..])?,
                _ if e.kind.starts_with("bo_") => self.closing(e, &events[i..])?,
                _ => {}
            }
        }
        Ok(self.cues)
    }

    /// A special starts with `rest[0]`: from now on its loops end where it is broken off (`end`'s first field is 1, or
    /// `torn`), or at the K.O.
    fn begin(&mut self, rest: &[&Event], end: &str, torn: &str) {
        self.t0 = rest[0].t;
        self.until = (rest.iter())
            .find(|e| e.kind == torn || e.kind == end)
            .filter(|e| e.kind == torn || e.i(3) == 1)
            .map_or(self.t_ko, |e| e.t.min(self.t_ko));
    }

    /// CLOSING TIME, and the clock's walk and bells.
    fn closing(&mut self, e: &Event, rest: &[&Event]) -> Played {
        let (t, beat, s16) = (e.t, self.grid.beat, self.grid.s16);
        let tq = q16(t, s16);
        let [r, third, fifth] = self.triad(tq)?;
        // the clock is two octaves over the reed
        let up = |m: i32| f64::from(m + 24);
        match e.kind.as_str() {
            "bo_walk" => {
                self.hit("step", t, synth::pluck(f64::from(r - 12), 0.25), 0.05, self.pan);
                self.hit("step", t, synth::thud(0.05, 180.0, 90.0, seed_at(t)), 0.07, self.pan);
            }
            "bo_open" => {
                self.touches = 0;
                let [m, h] = [self.side(0), self.side(1)];
                self.hit("open", t, foley::wood(up(r)), 0.2, m);
                self.hit("open", t, foley::silver(up(fifth)), 0.16, h);
                self.hit("open", t, foley::air(0.12, 300.0, 1500.0, true, seed_at(t)), 0.05, 0.0);
                self.say("open", tq, Play::plain(f64::from(fifth), 0.16, 0.55), 0.035);
            }
            "bo_hand" => {
                self.hands[usize::from(e.i(3) == 1)] = e.f(5);
                // the hour hand whirls home the long way round (`Why::Whirl`)
                if e.i(7) == 5 {
                    let x = foley::ratchet(e.f(6), 7, up(fifth), false);
                    self.run("whirl", t, x, 0.035, 0.0);
                }
            }
            "bo_tick" => {
                let push = (0.55 + 0.05 * self.touches as f64).min(0.8);
                let (what, m) = if e.i(3) == 1 {
                    ("tick", r)
                } else {
                    ("tock", self.tock(t, e.f(5))?)
                };
                let (x, pan) = if e.i(3) == 1 {
                    (foley::wood(up(m)), self.side(0))
                } else {
                    (foley::silver(up(m)), self.side(1))
                };
                self.hit(what, t, x, if what == "tick" { 0.6 } else { 0.42 } * push, pan);
                self.say(what, tq, Play::plain(f64::from(m), 0.1, push), 0.06 * push);
            }
            "bo_touch" => {
                self.touches = e.i(4);
                let tones = self.chord_up(t, r + 24, 6)?;
                let m = f64::from(tones[(e.i(4) - 1).clamp(0, 5) as usize]);
                let which = usize::from(e.i(3) == 1);
                let x = if which == 0 { foley::wood(m) } else { foley::silver(m) };
                self.hit("touch", t, x, 0.09 + 0.01 * e.i(4) as f64, self.side(which));
            }
            "bo_pin" => {
                for j in 0..4 {
                    let x = foley::wood(up(if j % 2 == 0 { r } else { third }));
                    self.hit("pin", t + 0.05 * j as f64, x, 0.08 - 0.015 * j as f64, self.pan);
                }
            }
            "bo_turn" => self.run("turn", t, foley::ratchet(0.2, 5, up(r), true), 0.05, self.pan),
            "bo_shut" if e.i(3) == 1 => {
                // a special that starts on the clap has the next note
                let next = rest[1..]
                    .iter()
                    .find(|n| n.kind.ends_with("_start") || n.kind == "bo_open")
                    .map_or(f64::INFINITY, |n| n.t - t);
                let secs = (1.5 * beat).min(next).max(0.4 * beat);
                let held = swelling(Play::plain(f64::from(r), 0.95 * secs, 0.85), 1.0, 0.35);
                let gain = if self.busy(tq, secs) { 0.046 } else { 0.056 };
                self.blow("dong", tq, held, gain);
                self.hit("dong", t, foley::bell(f64::from(r), 0.9, third - r == 4), 0.75, 0.0);
                self.hit("dong", t, foley::wood(up(r)), 0.35, self.side(0));
                self.hit("dong", t, foley::silver(up(r)), 0.35, self.side(1));
                self.hit("dong", t, foley::boom(0.25, 120.0, 45.0, seed_at(t)), 0.36, 0.0);
            }
            "bo_shut" => {
                self.hit("clap", t, foley::wood(up(r)), 0.24, self.side(0));
                self.hit("clap", t, foley::silver(up(r)), 0.12, self.side(1));
                self.say("clap", tq, Play::plain(f64::from(r), 0.12, 0.6), 0.035);
            }
            "bo_taut" => {
                let x = foley::creak(e.f(5).max(0.05), 24.0, 70.0, 520.0, seed_at(t));
                self.run("taut", t, x, 0.06, 0.0);
            }
            "bo_boink" => {
                self.hit(
                    "boink",
                    t,
                    foley::boink(f64::from(r + 12), f64::from(r + 19)),
                    0.17,
                    0.0,
                );
                self.hit("boink", t, synth::thud(0.12, 200.0, 90.0, seed_at(t)), 0.12, 0.0);
            }
            // the clock springs back: TOCK, TICK, each from its end to its start
            "bo_kcot" => {
                self.hit("kcot", t, foley::reversed(foley::silver(up(fifth))), 0.28, self.pan);
                self.hit(
                    "kcot",
                    t + 0.6 * s16,
                    foley::reversed(foley::wood(up(r))),
                    0.36,
                    self.pan,
                );
                let short = |m: i32| Play::plain(f64::from(m), 0.09, 0.6);
                self.say("kcot", tq, short(fifth), 0.035);
                self.say("kcot", tq + s16, short(r), 0.035);
            }
            "bo_fold" => self.hit("fold", t, foley::wood(up(r - 12)), 0.08, self.pan),
            "bo_age" => {
                // twenty is the smallest bell, eighty the deepest; a bell has a minor third in it, so on a major chord
                // the third is struck and its own third is the chord's fifth
                let nth = (e.i(3) / 20).clamp(1, 4) as i32;
                let name = if third - r == 4 { third } else { r };
                let m = nearest(name, 72 - 5 * nth);
                let x = foley::bell(f64::from(m), 1.0 + 0.4 * f64::from(nth), false);
                self.hit("age", t, x, 0.18, -1.5 * self.pan);
            }
            _ => {}
        }
        Ok(())
    }

    /// `n` chord tones up from `lo` at `t`.
    fn chord_up(&self, t: f64, lo: i32, n: usize) -> Result<Vec<i32>, MusicError> {
        let ch = self.harmony.chord_at(t);
        let mut x = self.harmony.chord_tones(lo, lo + 36, ch).map_err(bad)?;
        x.truncate(n);
        Ok(x)
    }

    /// When quarter beat `q` of the special comes.
    fn at(&self, q: f64) -> f64 {
        self.t0 + q * self.q
    }

    /// A move broken off: the canvas closes over it.
    fn whump(&mut self, t: f64) {
        self.hit("broken", t, synth::thud(0.18, 130.0, 55.0, seed_at(t)), 0.16, 0.0);
        self.hit(
            "broken",
            t,
            foley::air(0.2, 200.0, 900.0, false, seed_at(t) + 1),
            0.06,
            0.0,
        );
    }

    /// THE WORKS.
    fn works(&mut self, e: &Event, rest: &[&Event]) -> Played {
        let (t, seed) = (e.t, seed_at(e.t));
        let tq = q16(t, self.grid.s16);
        let [r, third, fifth] = self.triad(tq)?;
        match e.kind.as_str() {
            "bow_wind" => {
                self.begin(rest, "bow_end", "bow_free");
                let secs = e.f(3).max(0.1);
                self.run(
                    "wind",
                    t,
                    foley::ratchet(secs, 6, f64::from(r + 24), true),
                    0.07,
                    self.pan,
                );
                self.run("wind", t, foley::air(secs, 180.0, 1200.0, true, seed), 0.06, self.pan);
            }
            "bow_start" => {
                self.begin(rest, "bow_end", "bow_free");
                self.q = e.f(9);
                let (q, wood) = (self.q, foley::wood(f64::from(r + 12)));
                if e.i(4) == 0 {
                    self.hit("bat", t, wood, 0.2, self.pan);
                    self.hit("bat", t, synth::thud(0.2, 190.0, 70.0, seed), 0.25, 0.0);
                }
                self.run("canvas", t, foley::rip(3.6 * q, seed + 1), 0.1, 0.0);
                let low = swelling(Play::plain(f64::from(r), 3.7 * q, 0.85), 0.35, 0.95);
                self.note("low", tq, low, 0.034);
                // the wheels turn: a pawl on every quarter beat, until they choke, and running out after
                for j in works::CLANK as i32 + 1..works::SHUT as i32 {
                    let (n, before) = (f64::from(j), f64::from(j) < works::BITE);
                    if before || n > works::TEETH[0] {
                        let left = 1.0 - (n - works::TEETH[0]) / (works::SHUT - works::TEETH[0]);
                        let g = if before { 0.05 } else { 0.05 * left };
                        let m = f64::from(if j % 2 == 0 { r + 24 } else { fifth + 24 });
                        self.hit("wheels", self.at(n), foley::brass(m, 0.05), g, 0.0);
                    }
                }
            }
            "bow_clank" => {
                self.hit("clank", t, foley::brass(f64::from(r + 12), 0.4), 0.28, 0.0);
                self.hit("clank", t, foley::boom(0.2, 140.0, 58.0, seed), 0.24, 0.0);
            }
            // a heave of the lever: the pawl lets go, the tooth lands, and the horn is a step further up the chord
            "bow_tooth" => {
                let n = e.i(3).clamp(1, 3);
                let m = [r, third, fifth][(n - 1) as usize];
                self.hit("pawl", t - 0.04, foley::wood(f64::from(m + 24)), 0.14, self.pan);
                self.hit("tooth", t, foley::brass(f64::from(m + 24), 0.22), 0.22, 0.0);
                self.hit("tooth", t, synth::thud(0.12, 160.0, 70.0, seed), 0.14, 0.0);
                self.run("groan", t, foley::creak(0.17, 40.0, 24.0, 130.0, seed), 0.12, 0.0);
                let heave = Play {
                    accent: 0.3,
                    ..Play::plain(f64::from(m), 0.16, 0.7 + 0.08 * n as f64)
                };
                self.note("heave", tq, heave, 0.036);
            }
            "bow_crunch" if e.i(3) == 1 => {
                self.hit("bite", t, foley::crunch(1.0, seed), 0.62, 0.0);
                let secs = 3.8 * self.q;
                self.run(
                    "strain",
                    t + 0.05,
                    foley::creak(secs - 0.05, 18.0, 60.0, 560.0, seed),
                    0.2,
                    0.0,
                );
                let growl = Play {
                    technique: Technique::Flutter,
                    ..Play::plain(f64::from(r + 6), secs, 0.9)
                };
                self.note("strain", tq, swelling(growl, 0.4, 1.0), 0.036);
            }
            "bow_crunch" => {
                self.hit("bite", t, foley::crunch(1.4, seed), 0.9, 0.0);
                self.hit("cork", t + 0.03, foley::cork(seed), 0.13, self.pan);
                self.hit("clack", t + 0.09, foley::brass(f64::from(r + 12), 0.3), 0.24, 0.0);
                let home = Play {
                    accent: 0.6,
                    ..Play::plain(f64::from(r), 1.9 * self.grid.beat, 1.0)
                };
                self.blow("home", tq, swelling(home, 1.0, 0.3), 0.036);
            }
            // the broken teeth land on the canvas, one after another
            "bow_mesh" => {
                let tones = self.chord_up(tq, r + 19, 4)?;
                for ((n, m), g) in works::TEETH
                    .iter()
                    .zip(tones.iter().rev())
                    .zip([0.18, 0.13, 0.095, 0.07])
                {
                    let at = self.at(*n);
                    self.hit(
                        "teeth",
                        at,
                        foley::brass(f64::from(*m), 0.16),
                        g,
                        0.4 * self.pan.signum(),
                    );
                    self.hit("teeth", at, synth::thud(0.05, 210.0, 100.0, seed), 0.6 * g, 0.0);
                }
            }
            // the lever is torn out: the spring runs down
            "bow_free" => {
                self.hit("torn", t, foley::ratchet(0.4, 9, f64::from(r + 24), false), 0.1, 0.0);
                self.hit("torn", t, foley::cork(seed), 0.12, self.pan);
                self.blow(
                    "torn",
                    tq,
                    falling(Play::plain(f64::from(fifth), 0.35, 0.9), -5.0),
                    0.05,
                );
            }
            "bow_shut" => {
                self.hit("shut", t, synth::thud(0.14, 140.0, 60.0, seed), 0.2, 0.0);
                self.hit("shut", t, foley::air(0.16, 200.0, 900.0, false, seed + 1), 0.05, 0.0);
            }
            "bow_end" if e.i(3) == 1 => self.whump(t),
            _ => {}
        }
        Ok(())
    }

    /// HAPPY RETURNS.
    fn returns(&mut self, e: &Event, rest: &[&Event]) -> Played {
        use returns::{BREATH, DIES, FIRE, HOLE, HOME, LIGHT, OUT, RELIGHT, ROPES, SINKS, SPARK};
        let (t, seed) = (e.t, seed_at(e.t));
        let r = self.triad(q16(t, self.grid.s16))?[0];
        match e.kind.as_str() {
            "bor_start" => {
                self.begin(rest, "bor_end", "bor_end");
                self.q = 0.25 * self.grid.beat;
                let q = self.q;
                // the enemy goes down into the cake
                self.run("down", t, foley::air(3.9 * q, 220.0, 1500.0, false, seed), 0.07, 0.0);
                let low = swelling(Play::plain(f64::from(r), 3.6 * q, 0.7), 0.4, 0.8);
                self.note("low", q16(t, self.grid.s16), low, 0.036);
                self.hit(
                    "match",
                    self.at(LIGHT.0) - 0.1,
                    foley::scratch(0.18, seed + 1),
                    0.08,
                    self.pan,
                );
                self.candles(e.i(7).clamp(1, 12) as usize)?;
                // it breathes in, and blows: an octave down, and out
                let breath = foley::air((OUT - BREATH) * q, 320.0, 1700.0, true, seed + 2);
                self.run("breath", self.at(BREATH), breath, 0.09, self.pan);
                self.run(
                    "out",
                    self.at(OUT),
                    foley::air(1.8 * q, 260.0, 2000.0, false, seed + 3),
                    0.14,
                    0.0,
                );
                let r = self.triad(self.at(OUT))?[0];
                let high = Play {
                    accent: 0.4,
                    tie: true,
                    ..Play::plain(f64::from(r + 12), 0.95 * q, 0.95)
                };
                let low = Play {
                    slur_from: Some(f64::from(r + 12)),
                    ..Play::plain(f64::from(r), 0.95 * q, 1.0)
                };
                self.note("out", self.at(OUT), high, 0.05);
                self.note("out", self.at(OUT + 1.0), low, 0.055);
                // dark; a spark runs back up the wick, and it is all alight again
                self.hit("spark", self.at(SPARK), foley::scratch(0.16, seed + 4), 0.1, 0.0);
                self.hit("relight", self.at(RELIGHT), foley::whoomp(seed + 5), 0.2, 0.0);
                for (j, m) in self.chord_up(self.at(RELIGHT), r + 24, 3)?.into_iter().enumerate() {
                    let at = self.at(RELIGHT) + 0.03 * j as f64;
                    self.hit("relight", at, foley::silver(f64::from(m)), 0.12, self.pan * j as f64);
                }
                let fire = foley::fire((DIES.1 - RELIGHT) * q, (DIES.1 - DIES.0) * q, seed + 6);
                self.run("fire", self.at(RELIGHT), fire, 0.2, 0.0);
                // the horn goes home, the cake sinks, the hole shuts
                let r = self.triad(self.at(HOME))?[0];
                let bye = swelling(Play::plain(f64::from(r), 1.7 * q, 0.6), 0.9, 0.4);
                self.note("home", self.at(HOME), bye, 0.035);
                self.run(
                    "sinks",
                    self.at(SINKS),
                    foley::air(1.6 * q, 150.0, 700.0, false, seed + 7),
                    0.06,
                    0.0,
                );
                self.hit(
                    "hole",
                    self.at(HOLE),
                    synth::thud(0.14, 140.0, 60.0, seed + 8),
                    0.16,
                    0.0,
                );
            }
            "bor_cake" => {
                let g = if e.i(3) == 1 { 0.3 } else { 0.18 };
                self.hit("splat", t, foley::splat(seed), g, 0.0);
            }
            "bor_fire" => {
                let g = if e.i(3) == 1 { 0.34 } else { 0.2 };
                self.hit("one fire", t, foley::whoomp(seed), g, 0.0);
                self.hit("one fire", t, foley::crunch(0.8, seed + 1), 0.4 * g, 0.0);
                let high = Play {
                    accent: 0.6,
                    ..Play::plain(f64::from(r), 1.1 * self.grid.beat, 1.0)
                };
                self.blow("one fire", q16(t, self.grid.s16), swelling(high, 1.0, 0.35), 0.032);
                if e.i(3) == 1 {
                    let at = t + (ROPES - FIRE) * self.q;
                    self.hit("ropes", at, synth::thud(0.16, 160.0, 62.0, seed + 2), 0.18, 0.0);
                    self.hit("ropes", at, synth::pluck(f64::from(r), 0.5), 0.09, 0.0);
                }
            }
            "bor_end" if e.i(3) == 1 => self.whump(t),
            _ => {}
        }
        Ok(())
    }

    /// `n` candles light: a silver chord tone up for each, and the reed with as many of them as a bass oboe can tongue.
    fn candles(&mut self, n: usize) -> Played {
        let (from, to) = returns::LIGHT;
        let gap = (to - from) * self.q / n as f64;
        let every = (0.1 / gap).ceil().max(1.0) as usize;
        let tones = self.chord_up(self.at(from), LOW, n + 1)?;
        for (i, m) in tones.iter().enumerate().take(n) {
            let at = self.at(from) + gap * i as f64;
            let up = i as f64 / n as f64;
            self.hit(
                "candle",
                at,
                foley::silver(f64::from(m + 24)),
                0.1 + 0.05 * up,
                self.pan,
            );
            if i % every == 0 {
                let secs = (0.8 * gap * every as f64).min(0.12);
                let play = Play::plain(f64::from((*m).min(TOP)), secs, 0.6 + 0.25 * up);
                self.note("candle", at, play, 0.034);
            }
        }
        Ok(())
    }

    /// THE LAST GRAIN.
    fn grain(&mut self, e: &Event, rest: &[&Event]) -> Played {
        let (t, beat, seed) = (e.t, self.grid.beat, seed_at(e.t));
        let [r, third, fifth] = self.triad(q16(t, self.grid.s16))?;
        match e.kind.as_str() {
            "bog_start" => {
                self.begin(rest, "bog_end", "bog_end");
                self.q = e.f(3);
                // the clock's last tick, and it stops
                self.hit("stops", t, foley::wood(f64::from(r + 24)), 0.12, self.pan);
                self.run(
                    "drawn",
                    t,
                    foley::air(3.8 * self.q, 160.0, 1000.0, true, seed),
                    0.06,
                    0.0,
                );
                self.line(r)?;
            }
            "bog_meet" => {
                self.hit("thoom", t, foley::boom(0.5, 92.0, 38.0, seed), 0.34, 0.0);
                self.hit("thoom", t, foley::glass(f64::from(fifth + 24), 0.9), 0.07, 0.0);
            }
            "bog_pour" => self.run("sand", t, foley::sand(e.f(3).max(0.1), 0.35, 1.0, seed), 0.14, 0.0),
            "bog_turn" => {
                let secs = e.f(3).max(0.1);
                self.run("turn", t, foley::creak(secs, 15.0, 24.0, 240.0, seed), 0.24, 0.0);
                self.run("turn", t, foley::air(secs, 160.0, 900.0, true, seed + 1), 0.18, 0.0);
            }
            "bog_cork" => {
                self.hit("corked", t, foley::cork(seed), 0.24, 0.0);
                self.hit("corked", t, foley::boom(0.12, 150.0, 65.0, seed), 0.24, 0.0);
            }
            "bog_raise" => {
                self.run(
                    "raise",
                    t,
                    foley::air(e.f(3).max(0.1), 160.0, 1200.0, true, seed),
                    0.14,
                    self.pan,
                );
            }
            "bog_tink" => self.alone("tink", t, foley::glass(f64::from(nearest(fifth, 93)), 0.5), 0.34),
            "bog_tap" => self.alone("tap", t, foley::glass(f64::from(nearest(third, 84)), 0.12), 0.035),
            "bog_tick" => self.alone("last grain", t, foley::wood(f64::from(r + 24)), 0.05),
            "bog_crack" => {
                self.run("cracks", t, foley::cracks(e.f(3).max(0.1), 16, seed), 0.3, 0.0);
                let secs = e.f(3).max(0.1);
                self.run("cracks", t, foley::creak(secs, 20.0, 70.0, 420.0, seed), 0.07, 0.0);
            }
            // the glass bursts, and there is the root the line never reached
            "bog_burst" => {
                let g = if e.i(5) == 1 { 0.9 } else { 0.45 };
                self.hit("burst", t, foley::shatter(seed), g, 0.0);
                let root = Play {
                    accent: 0.6,
                    ..Play::plain(f64::from(r), 1.9 * beat, 1.0)
                };
                self.blow("root", q16(t, self.grid.s16), swelling(root, 1.0, 0.35), 0.05);
                for (n, g) in KNELL {
                    let at = t + n * beat;
                    let [r, third, _] = self.triad(at)?;
                    let x = foley::bell(f64::from(r), 1.5, third - r == 4);
                    self.hit("knell", at, x, g, 0.0);
                }
            }
            "bog_free" => {
                self.hit("free", t, foley::air(0.2, 240.0, 1500.0, true, seed), 0.06, 0.0);
            }
            "bog_end" if e.i(3) == 1 => self.whump(t),
            _ => {}
        }
        Ok(())
    }

    /// The slow line that falls towards the root `r` and never gets there, slurred, held into the TINK.
    fn line(&mut self, r: i32) -> Played {
        let ch = self.harmony.chord_at(self.t0);
        let down = self.harmony.scale_notes(r + 1, r + 11, Some(ch)).map_err(bad)?;
        let mut steps = LINE.iter().zip(down.iter().rev()).peekable();
        let mut from = None;
        while let Some((&q, &m)) = steps.next() {
            let next = steps.peek().map(|(q, _)| **q);
            let play = Play {
                slur_from: from,
                tie: next.is_some(),
                ..Play::plain(f64::from(m), (next.unwrap_or(HELD) - q) * self.q, 0.55)
            };
            self.note("line", self.at(q), play, 0.036);
            from = Some(f64::from(m));
        }
        Ok(())
    }
}

/// THE LAST GRAIN's silences: from each TINK until the glass cracks (or the move ends, or the fight).
fn silences(events: &[&Event], t_ko: f64) -> Vec<(f64, f64)> {
    let tinks = events.iter().enumerate().filter(|(_, e)| e.kind == "bog_tink");
    tinks
        .map(|(i, e)| {
            let end = events[i..]
                .iter()
                .find(|n| matches!(n.kind.as_str(), "bog_crack" | "bog_end"));
            (e.t, end.map_or(t_ko, |n| n.t.min(t_ko)))
        })
        .collect()
}

/// How loud everything else is at `t` round the silence from `a` to `b`: gone within 40 ms, back within 20.
fn hush(t: f64, (a, b): (f64, f64)) -> f64 {
    if t < a || t >= b {
        return 1.0;
    }
    let (down, up) = ((t - a) / 0.04, (t - (b - 0.02)) / 0.02);
    (1.0 - down).max(up).clamp(0.0, 1.0)
}

/// BASS OBOE's part.
#[derive(Clone, Copy, Debug)]
pub struct BassOboeSound {
    k: usize,
}

impl BassOboeSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassOboeSound {
        BassOboeSound { k }
    }

    /// A little to its own side.
    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// Its events up to the K.O.
    fn mine<'a>(&self, ctx: &'a MusicCtx) -> Vec<&'a Event> {
        ctx.rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + SAME)
            .filter(|e| e.who() == Some(self.k))
            .collect()
    }

    fn plan<'a>(&self, ctx: &'a MusicCtx) -> Plan<'a> {
        let part = ctx.written.as_ref().and_then(|w| w.parts.get(self.name(ctx)));
        let tune = part.map_or(Vec::new(), |p| {
            p.notes.iter().map(|n| (n.t, n.t + n.play.dur)).collect()
        });
        Plan::new(&ctx.harmony, &ctx.show.grid, ctx.show.t_ko, self.pan(), tune)
    }

    /// `play` on its reed, `rms` loud while the note is held: the built instrument under Composed, its own synth under
    /// Classic.
    fn reed(&self, ctx: &MusicCtx, play: &Play, rms: f64) -> Result<Vec<f64>, MusicError> {
        let play = Play {
            dur: round_nd(play.dur, 3),
            vel: round_nd(play.vel, 2),
            ..play.clone()
        };
        let cap = round_nd(play.dur + 0.3, 2);
        let pp = &ctx.cfg[self.k].pp;
        let mut x = match crate::fighters::clarinet::sound::built_reed(ctx, pp, &play, cap, None)? {
            Some(x) => x.to_vec(),
            None => {
                let art = match &play {
                    p if p.technique == Technique::Flutter => Art::FLUTTER,
                    p if p.bend.is_some() => Art::FALL,
                    p if p.accent > 0.0 => Art::ACCENT,
                    p if p.dur < 0.2 => Art::STACCATO,
                    _ => Art::LEGATO,
                };
                voice::note_48k(play.midi, play.dur, play.vel, &art)
            }
        };
        // a double reed gets brighter far more than louder: the player's breath does the rest of a swell
        if let Some(s) = play.swell {
            for (j, v) in x.iter_mut().enumerate() {
                let u = (j as f64 / (s.over * SRF)).min(1.0);
                *v *= (s.from + (s.to - s.from) * u) / s.from.max(s.to);
            }
        }
        let head = ((play.dur * SRF) as usize).clamp(1, x.len());
        let level = (x[..head].iter().map(|v| v * v).sum::<f64>() / head as f64).sqrt() + 1e-9;
        x.iter_mut().for_each(|v| *v *= rms / level);
        Ok(x)
    }

    /// Puts `cues` into the mix.
    fn sound<'c>(&self, ctx: &MusicCtx, mix: &mut Mix, cues: impl Iterator<Item = &'c Cue>) -> Played {
        let own = self.bus(ctx);
        for c in cues {
            let (mut x, gain) = match &c.make {
                Make::Reed(play) => {
                    let x = self.reed(ctx, play, c.gain);
                    (x.map_err(|e| MusicError::new(H, format!("{}: {e}", c.what)))?, 1.0)
                }
                Make::Thing(x) => (x.clone(), c.gain),
            };
            let left = (py_max(0.0, c.stop - c.t) * SRF).min(1e9) as usize;
            if left < x.len() {
                // cut: it falls away over 30 ms
                let fade = (0.03 * SRF) as usize;
                x.truncate(left + fade);
                for (j, v) in x.iter_mut().skip(left).enumerate() {
                    *v *= 1.0 - j as f64 / fade as f64;
                }
            }
            let bus = if c.out == Out::Own { own.as_str() } else { "fx" };
            mix.place(bus, &Sig::Mono(x), c.t, gain, c.pan);
        }
        Ok(())
    }

    /// A few sounds outside the fight, by a plan that ends nowhere.
    fn outside(&self, ctx: &MusicCtx, mix: &mut Mix, write: impl FnOnce(&mut Plan) -> Played) -> Played {
        let mut plan = Plan::new(&ctx.harmony, &ctx.show.grid, f64::INFINITY, self.pan(), Vec::new());
        write(&mut plan)?;
        self.sound(ctx, mix, plan.cues.iter())
    }
}

impl Sound for BassOboeSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.6
    }

    fn send(&self) -> f64 {
        0.24
    }

    fn band(&self) -> (f64, f64) {
        (110.0, 2400.0)
    }

    /// Its name slams in on the hour: DONG.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        self.outside(ctx, mix, |p| {
            let [r, third, _] = p.triad(t)?;
            let secs = 6.0 * p.grid.s16;
            let held = Play {
                accent: 0.5,
                ..Play::plain(f64::from(r), secs, 0.95)
            };
            p.note("title", t, swelling(held, 1.0, 0.5), 0.07);
            p.hit("title", t, foley::bell(f64::from(r), 1.2, third - r == 4), 0.16, p.pan);
            p.hit("title", t, foley::wood(f64::from(r + 24)), 0.12, p.pan);
            Ok(())
        })
    }

    /// The count: TICK, TOCK, TICK, and a low note into the fight.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        self.outside(ctx, mix, |p| {
            let [r, _, fifth] = p.triad(p.grid.bar)?;
            for (j, (t, _)) in p.grid.count.iter().take(3).enumerate() {
                let (m, x) = if j % 2 == 0 {
                    (r, foley::wood(f64::from(r + 24)))
                } else {
                    (fifth, foley::silver(f64::from(fifth + 24)))
                };
                p.hit("count", *t, x, 0.12, p.pan);
                p.note("count", *t, Play::plain(f64::from(m), 0.14, 0.65), 0.05);
            }
            let secs = 2.0 * p.grid.s16;
            let up = swelling(Play::plain(f64::from(fifth), 0.95 * secs, 0.8), 0.5, 0.9);
            p.note("count", p.grid.t_fight - secs, up, 0.05);
            Ok(())
        })
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let cues = self.plan(ctx).all(&self.mine(ctx))?;
        self.sound(ctx, mix, cues.iter().filter(|c| c.out != Out::Alone))
    }

    /// THE LAST GRAIN: from the TINK until the glass cracks there is nothing but the clock.
    fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let quiet = silences(&mine, ctx.show.t_ko);
        if quiet.is_empty() {
            return Ok(());
        }
        let names: Vec<String> = mix.bus_names().iter().map(|s| s.to_string()).collect();
        for name in &names {
            let b = mix.bus_mut(name);
            for &w in &quiet {
                let to = ((w.1 * SRF) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(to).skip((w.0 * SRF) as usize) {
                    let g = hush(i as f64 / SRF, w);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
        let cues = self.plan(ctx).all(&mine)?;
        self.sound(ctx, mix, cues.iter().filter(|c| c.out == Out::Alone))
    }

    /// It lost: the clock springs back, two notes down, and its spring runs out.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t = ctx.show.t_hs;
        self.outside(ctx, mix, |p| {
            let [r, _, fifth] = p.triad(t)?;
            p.hit(
                "kcot",
                t,
                foley::reversed(foley::silver(f64::from(fifth + 24))),
                0.12,
                p.pan,
            );
            p.hit(
                "kcot",
                t + 0.16,
                foley::reversed(foley::wood(f64::from(r + 24))),
                0.14,
                p.pan,
            );
            p.note("falls", t, Play::plain(f64::from(fifth), 0.15, 0.8), 0.06);
            p.note(
                "falls",
                t + 0.17,
                falling(Play::plain(f64::from(r), 0.6, 0.8), -4.0),
                0.06,
            );
            p.hit(
                "spring",
                t + 0.25,
                foley::ratchet(1.0, 14, f64::from(r + 24), false),
                0.08,
                p.pan,
            );
            Ok(())
        })
    }

    /// It won: the loser's last years, a tick each; one more; the ash falls; and the clock plays the hour.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let (t_ko, t_solo) = (ctx.show.t_ko, ctx.show.t_solo);
        self.outside(ctx, mix, |p| {
            p.t0 = t_ko;
            let [r, third, _] = p.triad(t_ko)?;
            for (j, n) in YEARS.iter().enumerate() {
                let m = f64::from(r + 24);
                let x = if j % 2 == 0 { foley::wood(m) } else { foley::silver(m) };
                p.hit("years", p.at(*n), x, 0.2 + 0.03 * j as f64, 0.0);
            }
            p.hit(
                "last tick",
                p.at(LAST_TICK),
                foley::wood(f64::from(third + 24)),
                0.25,
                0.0,
            );
            let ash = foley::sand((ASH.1 - ASH.0) * p.q, 1.0, 0.2, seed_at(t_ko));
            p.hit("ash", p.at(ASH.0), ash, 0.09, 0.0);
            // the quarter chime: third, root, the step between them, and the fifth below
            let [r, third, fifth] = p.triad(tw)?;
            let gap = 2.0 * p.grid.s16;
            let step = p.step(tw, r + 2)?;
            for (j, m) in [third, r, step, fifth - 12].into_iter().enumerate() {
                let t = tw + gap * j as f64;
                if t < t_solo - 0.5 * gap {
                    let last = j == 3;
                    let play = Play::plain(f64::from(m + 12), if last { 1.9 * gap } else { 0.95 * gap }, 0.85);
                    p.note("chime", t, play, 0.075);
                    p.hit(
                        "chime",
                        t,
                        foley::bell(f64::from(m + 12), 0.9, third - r == 4),
                        0.07,
                        0.0,
                    );
                }
            }
            for c in p.cues.iter_mut().filter(|c| c.what == "chime") {
                c.pan = 0.0;
            }
            Ok(())
        })
    }

    /// It is wound up again: the ticks come back, quicker and quicker, over the chord.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t = ctx.q16(ctx.show.grid.t_reassemble);
        self.outside(ctx, mix, |p| {
            let tones = p.triad(t)?;
            p.hit(
                "wound",
                t,
                foley::ratchet(3.0 * p.grid.s16, 8, f64::from(tones[0] + 24), true),
                0.07,
                0.0,
            );
            for (j, m) in tones.into_iter().enumerate() {
                let at = t + j as f64 * p.grid.s16;
                p.note("wound", at, Play::plain(f64::from(m), 0.9 * p.grid.s16, 0.6), 0.045);
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value;
    use bf_core::harmony::{chords_for, scale};

    use super::*;

    const LOOP: [&str; 8] = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"];
    /// A quarter beat at 140.
    const Q: f64 = 60.0 / 140.0 / 4.0;

    /// A fight in D minor at 140.
    fn harmony() -> (Harmony, Grid) {
        let g = Grid::new(140.0);
        let s = |x: &[&str]| x.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let chords = chords_for(&s(&["Dm", "A7"]), &s(&LOOP), &s(&["Bb7", "A7"]), g.n_bars);
        let h = Harmony::new(&g, "D", scale("harmonic minor").unwrap(), chords, Some(s(&LOOP)), 2).unwrap();
        (h, g)
    }

    /// An event of the left fighter's: whole numbers in `rest` are whole numbers.
    fn event(t: f64, kind: &str, rest: &[f64]) -> Event {
        let mut fields = vec![Value::Int(0)];
        fields.extend(rest.iter().map(|v| {
            if v.fract() == 0.0 {
                Value::Int(*v as i64)
            } else {
                Value::Float(*v)
            }
        }));
        Event {
            t,
            kind: kind.to_string(),
            fields,
        }
    }

    fn plan(t_ko: f64, tune: &[(f64, f64)], events: &[Event]) -> Vec<Cue> {
        let (h, g) = harmony();
        let mine: Vec<&Event> = events.iter().take_while(|e| e.t <= t_ko + SAME).collect();
        Plan::new(&h, &g, t_ko, -0.15, tune.to_vec()).all(&mine).unwrap()
    }

    /// When `c` stops sounding.
    fn end(c: &Cue) -> f64 {
        let secs = match &c.make {
            Make::Reed(p) => p.dur,
            Make::Thing(x) => x.len() as f64 / SRF,
        };
        (c.t + secs).min(c.stop)
    }

    /// The reed's notes called `what`.
    fn notes(cues: &[Cue], what: &str) -> Vec<i32> {
        cues.iter()
            .filter(|c| c.what == what)
            .filter_map(|c| match &c.make {
                Make::Reed(p) => Some(p.midi as i32),
                Make::Thing(_) => None,
            })
            .collect()
    }

    fn works(t: f64) -> Vec<Event> {
        let at = |q: f64| t + q * Q;
        let mut x = vec![
            event(t, "bow_start", &[1.0, 1.0, 0.1, 0.2, 0.3, 0.4, Q]),
            event(at(4.0), "bow_clank", &[]),
        ];
        x.extend((1..=3).map(|n| event(at(4.0 + 2.0 * f64::from(n)), "bow_tooth", &[f64::from(n)])));
        x.push(event(at(12.0), "bow_crunch", &[1.0]));
        x.push(event(at(16.0), "bow_crunch", &[2.0]));
        x.push(event(at(17.0), "bow_mesh", &[]));
        x.push(event(at(23.6), "bow_shut", &[]));
        x.push(event(at(24.0), "bow_end", &[0.0, 24.0]));
        x
    }

    fn returns(t: f64, candles: f64) -> Vec<Event> {
        let at = |q: f64| t + q * Q;
        vec![
            event(
                t,
                "bor_start",
                &[0.1, 0.2, 1.0, 45.5, candles, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ),
            event(at(4.0), "bor_cake", &[1.0, 46.5]),
            event(at(20.0), "bor_fire", &[1.0]),
            event(at(28.0), "bor_end", &[0.0]),
        ]
    }

    fn grain(t: f64) -> Vec<Event> {
        let at = |q: f64| t + q * Q;
        vec![
            event(t, "bog_start", &[Q, 1.0, 0.1, 0.2, 0.3, 0.4, 1.0]),
            event(at(4.0), "bog_meet", &[0.1, 0.2]),
            event(at(4.6), "bog_pour", &[5.4 * Q]),
            event(at(10.5), "bog_turn", &[5.5 * Q, 1.0]),
            event(at(16.0), "bog_cork", &[0.1, 0.2]),
            event(at(16.6), "bog_raise", &[3.4 * Q]),
            event(at(20.0), "bog_tink", &[0.1, 0.2]),
            event(at(21.2), "bog_finger", &[2.8 * Q]),
            event(at(24.0), "bog_tap", &[]),
            event(at(24.3), "bog_fall", &[3.7 * Q]),
            event(at(28.0), "bog_tick", &[]),
            event(at(28.1), "bog_crack", &[3.9 * Q]),
            event(at(32.0), "bog_burst", &[0.1, 0.2, 1.0]),
            event(at(33.2), "bog_free", &[]),
            event(at(36.0), "bog_end", &[0.0, 36.0]),
        ]
    }

    /// Every event of the clock and of the specials that is heard is heard when it happens (the finger and the falling
    /// grain are silent; the broken teeth fall a moment after; a special's end is its last sound's).
    #[test]
    fn every_event_makes_its_sound_when_it_happens() {
        let clock = [
            event(5.0, "bo_open", &[1.5, 1.0, 1.0, 45.5]),
            event(5.1, "bo_walk", &[0.1, 0.2, 0.3, 0.4, 0.1]),
            event(5.2, "bo_hand", &[1.0, 0.1, 0.2, 0.26, 5.0]),
            event(5.5, "bo_tick", &[1.0, 0.0, 1.5]),
            event(5.6, "bo_touch", &[0.0, 1.0, 0.1, 0.2, 3.5]),
            event(5.7, "bo_touch", &[1.0, 6.0, 0.1, 0.2, 3.5]),
            event(5.8, "bo_pin", &[0.1, 0.2]),
            event(5.9, "bo_turn", &[1.5]),
            event(6.0, "bo_tick", &[2.0, 1.0, 1.5]),
            event(6.5, "bo_shut", &[1.0, 1.5, 0.1, 0.2, 0.3, 0.4, 5.0, 1.0]),
            event(6.6, "bo_taut", &[0.1, 0.2, 0.31, 0.3, 0.4]),
            event(6.9, "bo_boink", &[0.1, 0.2, 0.3, 0.4]),
            event(7.4, "bo_shut", &[0.0, 1.5, 0.1, 0.2, 0.3, 0.4, 0.0, 0.0]),
            event(7.9, "bo_kcot", &[0.1, 0.2, 2.5]),
            event(8.1, "bo_fold", &[0.0, 0.1, 1.5]),
            event(8.2, "bo_age", &[60.0, 0.1, 0.2]),
        ];
        let torn = [
            event(5.0, "bow_wind", &[0.43]),
            event(5.5, "bow_start", &[1.0, 0.0, 0.1, 0.2, 0.3, 0.4, Q]),
            event(6.0, "bow_free", &[2.0]),
            event(6.1, "bow_end", &[1.0, 5.6]),
        ];
        let quiet = ["bow_mesh", "bow_end", "bog_finger", "bog_fall", "bog_end", "bor_end"];
        for (events, all) in [
            (clock.to_vec(), true),
            (torn.to_vec(), true),
            (works(6.0), false),
            (returns(6.0, 6.0), false),
            (grain(6.0), false),
        ] {
            let cues = plan(50.0, &[], &events);
            for e in &events {
                let heard = cues.iter().any(|c| (c.t - e.t).abs() < 1e-6);
                assert!(
                    heard || (!all && quiet.contains(&e.kind.as_str())),
                    "{} at {}",
                    e.kind,
                    e.t
                );
            }
            assert!(cues.iter().all(|c| c.gain > 0.0 && c.gain < 1.0), "too loud");
        }
    }

    /// The hour hand's angle is TOCK's interval: the clap closes from a fifth to a step and lands on the root.
    #[test]
    fn the_hands_are_heard_closing() {
        let tock = |angle: f64| {
            let noon = 1.5;
            let events = [
                event(5.0, "bo_hand", &[1.0, 0.1, noon - angle.to_radians(), 0.04, 2.0]),
                event(5.5, "bo_tick", &[2.0, 1.0, noon]),
            ];
            notes(&plan(50.0, &[], &events), "tock")[0]
        };
        let r = notes(&plan(50.0, &[], &[event(5.5, "bo_tick", &[1.0, 0.0, 1.5])]), "tick")[0];
        assert_eq!([tock(55.0) - r, tock(40.0) - r], [7, 3]);
        assert!((1..=2).contains(&(tock(28.0) - r)), "{}", tock(28.0) - r);
        let shut = event(5.5, "bo_shut", &[1.0, 1.5, 0.1, 0.2, 0.3, 0.4, 5.0, 0.0]);
        assert_eq!(notes(&plan(50.0, &[], &[shut]), "dong"), [r]);
    }

    /// While the written tune sounds, the clock strikes and the reed is the tune's.
    #[test]
    fn the_clock_leaves_the_reed_to_the_tune() {
        let events = [event(5.5, "bo_tick", &[1.0, 0.0, 1.5])];
        assert_eq!(plan(50.0, &[(5.4, 5.7)], &events).len(), 1);
        assert_eq!(plan(50.0, &[(4.0, 5.3)], &events).len(), 2);
    }

    /// A special sounds from its start to its end: nothing but the silences it is written with is longer than half a beat.
    #[test]
    fn the_specials_sound_for_their_whole_length() {
        for (events, secs, still) in [
            (works(6.0), 23.6, (0.0, 0.0)),
            (returns(6.0, 4.0), 27.2, (16.0, 17.0)),
            (returns(6.0, 9.0), 27.2, (16.0, 17.0)),
            (grain(6.0), 33.2, (20.0, 28.0)),
        ] {
            let cues = plan(50.0, &[], &events);
            let mut q = 0.0;
            while q < secs {
                let t = 6.0 + q * Q;
                let near = |c: &&Cue| c.t < t + 2.0 * Q && end(c) > t;
                let hushed = q >= still.0 && q < still.1;
                assert!(
                    hushed || cues.iter().any(|c| near(&c)),
                    "{} is silent at {q}",
                    events[0].kind
                );
                q += 0.5;
            }
        }
    }

    /// Whatever the K.O. or a break falls into, nothing starts after it and every loop and held note ends with it.
    #[test]
    fn the_ko_and_a_break_end_every_loop() {
        for (events, secs) in [(works(6.0), 24.0), (returns(6.0, 9.0), 28.0), (grain(6.0), 36.0)] {
            let mut q = 0.3;
            while q < secs {
                let t = 6.0 + q * Q;
                let cues = plan(t, &[], &events);
                assert!(cues.iter().all(|c| c.t <= t + SAME), "a sound after the K.O. at {q}");
                let kind = events[0].kind.get(..3).unwrap();
                let mut cut: Vec<Event> = events.iter().filter(|e| e.t < t).cloned().collect();
                cut.push(event(t, &format!("{kind}_end"), &[1.0, q]));
                let broken = plan(50.0, &[], &cut);
                assert!(broken.iter().all(|c| c.t <= t + SAME), "a sound after the break at {q}");
                for c in cues.iter().chain(&broken).filter(|c| c.stop == f64::INFINITY) {
                    // what may ring on is struck, or the note of a blow
                    assert!(end(c) - c.t < 1.7, "{} goes on for {}", c.what, end(c) - c.t);
                }
                q += 1.7;
            }
        }
    }

    /// The blow of the K.O. itself is heard whole, though the show's time of the K.O. is a hair before the event's.
    #[test]
    fn the_blow_of_the_ko_sounds() {
        for (events, blow, what) in [
            (works(6.0), "bow_crunch", "bite"),
            (returns(6.0, 5.0), "bor_fire", "one fire"),
            (grain(6.0), "bog_burst", "burst"),
        ] {
            let t = events.iter().rfind(|e| e.kind == blow).unwrap().t;
            let cues = plan(t - 4e-5, &[], &events);
            let of = |c: &&Cue| (c.t - t).abs() < 0.06 && c.stop == f64::INFINITY;
            assert!(
                cues.iter().filter(of).any(|c| c.what == what && c.out == Out::Fx),
                "{blow}"
            );
            assert!(cues.iter().filter(of).any(|c| c.out == Out::Own), "{blow}: no note");
        }
    }

    /// THE LAST GRAIN's line falls all the way and never plays the root; the burst does.
    #[test]
    fn the_line_never_reaches_the_root_and_the_burst_does() {
        for bar in 2..12 {
            let (h, g) = harmony();
            let t = g.bar_t(f64::from(bar));
            let r = h.root_above(h.chord_at(t), LOW).unwrap();
            let cues = plan(50.0, &[], &grain(t));
            let line = notes(&cues, "line");
            assert_eq!(line.len(), LINE.len());
            assert!(
                line.windows(2).all(|w| w[1] < w[0]) && line[5] > r,
                "bar {bar}: {line:?} over {r}"
            );
            assert_eq!(notes(&cues, "root").len(), 1);
        }
    }

    /// The candles climb the chord one by one, as many of them as there are, within the instrument's range.
    #[test]
    fn the_candles_climb() {
        for n in 4..=9 {
            let cues = plan(50.0, &[], &returns(6.0, f64::from(n)));
            let lit = cues.iter().filter(|c| c.what == "candle" && c.out == Out::Fx).count();
            assert_eq!(lit, n as usize);
            let up = notes(&cues, "candle");
            assert!(
                up.windows(2).all(|w| w[1] > w[0]) && up.iter().all(|m| (LOW..=TOP).contains(m)),
                "{up:?}"
            );
        }
    }

    /// From the TINK until the glass cracks everything else is gone, and comes back at once.
    #[test]
    fn the_last_grain_falls_in_silence() {
        let events = grain(6.0);
        let mine: Vec<&Event> = events.iter().collect();
        let quiet = silences(&mine, 50.0);
        assert_eq!(quiet, [(6.0 + 20.0 * Q, 6.0 + 28.1 * Q)]);
        assert_eq!(silences(&mine[..7], 9.0), [(6.0 + 20.0 * Q, 9.0)]);
        let (a, z) = quiet[0];
        assert_eq!([hush(a - 0.01, quiet[0]), hush(z, quiet[0])], [1.0, 1.0]);
        assert_eq!([hush(a + 0.05, quiet[0]), hush(z - 0.05, quiet[0])], [0.0, 0.0]);
        let alone: Vec<&str> = (plan(50.0, &[], &events).iter())
            .filter(|c| c.out == Out::Alone)
            .map(|c| c.what)
            .collect();
        assert_eq!(alone, ["tink", "tap", "last grain"]);
    }
}
