//! UKULELE's part, form 2, THE JUMPING FLEA: MY DOG HAS FLEAS, the tune every ukulele is tuned to, as a fight.
//!
//! The standard attack is the tune, one open string a beat: G it leaps, C it bites, E the enemy's leg comes up (and the
//! string is stopped, so the leg stands there in silence), A the enemy kicks itself. The tune never changes; the chords go on
//! under it. Then a bar of strumming, every stroke where the picture has it. FETCH! takes the A away twice: where it belongs
//! nothing happens and a nose goes into the ropes. FLEA CIRCUS puts the tune into circus trousers, and after a cannon the
//! whole ring can hear there is one harmonic, a beat late: minus one. BLESS YOU plays it at half speed for a nose as big as a
//! door, and leaves the last note out until nobody can stand it: the enemy plays it. All it won or lost with is the same four
//! notes again ([`finale::plays`]).
//!
//! The band gives way ([`Dip`]) where a joke is a silence. Its own notes are as loud as the notes of a written tune times
//! their gain ([`Desk::say`]); wood, iron, rope and powder go to the shared effects.

use bf_core::event::Event;
use bf_core::harmony::parse_chord;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::Technique;

mod noises;
mod strings;

use strings::Four;

/// The name the part's errors carry.
const H: &str = "UKULELE";
/// The open strings, G C E A: *my dog has fleas*.
const GCEA: Four = [67.0, 60.0, 64.0, 69.0];
/// How loud a note of its tune is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.062;
const EAR: f64 = 0.15;
/// The most one of its own sounds may peak at on its bus.
const PEAK: f64 = 0.8;
/// How low the band goes in its silences, and the enemy's own notes with it.
const HUSH: f64 = 0.06;
const FOE: f64 = 0.3;

/// Whether the UKULELE on side `k` surfs: only the rework's brain says what it does this way.
pub(super) fn surfs(ctx: &MusicCtx, k: usize) -> bool {
    ctx.rec.events.iter().any(|e| e.kind == "uk_pose" && e.who() == Some(k))
}

/// How many half steps the whole ukulele is tuned up or down for a fight in `key`: C6 (or A minor 7, the same four strings)
/// becomes the key's own, by as little as it can.
fn tuning(key: i32, minor: bool) -> i32 {
    let by = (key - if minor { 9 } else { 0 }).rem_euclid(12);
    if by > 6 { by - 12 } else { by }
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// The band gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    /// How low the enemy's own notes go at the most.
    foe: f64,
    /// How long it takes to go, and to come back, in seconds.
    go: f64,
    back: f64,
}

impl Dip {
    /// A silence before something that has to be loud: gone at once, and back with the blow.
    fn before(a: f64, z: f64, to: f64) -> Dip {
        Dip {
            a,
            z,
            to,
            foe: FOE,
            go: 0.05,
            back: 0.02,
        }
    }

    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / self.go.max(1e-6)).clamp(0.0, 1.0);
        let up = ((t - self.z) / self.back.max(1e-6)).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// One of its specials: its events, when it began, and when it was over (or broken off, or the fight was).
struct Special<'a> {
    of: Vec<&'a Event>,
    t0: f64,
    end: f64,
}

impl Special<'_> {
    fn at(&self, kind: &str) -> Option<f64> {
        self.of.iter().find(|e| e.kind == kind).map(|e| e.t)
    }

    /// When the `n`th event of `kind` was.
    fn nth(&self, kind: &str, n: usize) -> Option<f64> {
        self.of.iter().filter(|e| e.kind == kind).nth(n).map(|e| e.t)
    }
}

/// Where its sounds go.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    k: usize,
    bus: String,
    pan: f64,
    beat: f64,
    /// When the fight is over: nothing new starts then.
    over: f64,
    open: Four,
}

impl<'a, 'b> Desk<'a, 'b> {
    fn new(ctx: &'a MusicCtx<'b>, mix: &'a mut Mix, k: usize, bus: &str) -> Desk<'a, 'b> {
        let h = &ctx.harmony;
        let minor = h.scale.contains(&3) && !h.scale.contains(&4);
        let by = f64::from(tuning(h.key_pc, minor));
        Desk {
            ctx,
            mix,
            k,
            bus: bus.to_string(),
            pan: if k == 0 { -0.2 } else { 0.2 },
            beat: ctx.show.grid.beat,
            over: f64::MAX,
            open: GCEA.map(|m| m + by),
        }
    }

    /// `x` on its own bus at `t`, `gain` times as loud as a note of a written tune.
    fn say(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        let bus = self.bus.clone();
        self.say_on(&bus, x, t, gain, self.pan);
    }

    fn say_on(&mut self, bus: &str, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        let loud = loudest(&x, EAR);
        if t > self.over + 0.01 || loud < 1e-9 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let g = (gain * NOTE / loud).min(PEAK / peak);
        self.mix.place(bus, &Sig::Mono(x), t, g, pan);
    }

    /// `x` on the shared effects at `t`.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        if t <= self.over + 0.01 {
            self.mix.place("fx", &Sig::Mono(x), t, gain, self.pan);
        }
    }

    /// A long effect, stopped at `end`.
    fn fx_until(&mut self, x: Vec<f64>, t: f64, gain: f64, end: f64) {
        let x = strings::upto(x, end.min(self.over) - t, 0.04);
        if !x.is_empty() {
            self.fx(x, t, gain);
        }
    }

    /// The chord at `t` under the hand: on each string the first of its notes from the open one up.
    fn shape(&self, t: f64) -> Result<Four, MusicError> {
        let ch = parse_chord(self.ctx.harmony.chord_at(t.max(0.0))).map_err(|e| MusicError::new(H, e.to_string()))?;
        let pcs = ch.pcs();
        Ok(self.open.map(|o| {
            let o = o as i32;
            f64::from((o..o + 12).find(|m| pcs.contains(&m.rem_euclid(12))).unwrap_or(o))
        }))
    }

    /// Its home chord with the hand on it (C 0003, or A minor 2000), and the one that leads there politely (F 2010, D minor
    /// 2210): amen.
    fn amen(&self) -> (Four, Four) {
        let minor = self.ctx.harmony.scale.contains(&3) && !self.ctx.harmony.scale.contains(&4);
        let held = |f: Four| [0, 1, 2, 3].map(|j| self.open[j] + f[j]);
        if minor {
            (held([2.0, 2.0, 1.0, 0.0]), held([2.0, 0.0, 0.0, 0.0]))
        } else {
            (held([2.0, 0.0, 1.0, 0.0]), held([0.0, 0.0, 0.0, 3.0]))
        }
    }

    /// Open string `j`, plucked.
    fn string(&mut self, j: usize, t: f64, hard: f64, ring: f64, gain: f64) {
        let how = if hard > 0.6 {
            Technique::Nails
        } else {
            Technique::Fingers
        };
        let x = strings::pick(self.open[j], j, hard, ring, how, seed_at(t));
        self.say(x, t, gain);
    }

    /// The fourth note: the string, and the thumb on the wood under it.
    fn fleas(&mut self, t: f64, ring: f64, gain: f64) {
        self.string(3, t, 1.0, ring, gain);
        self.fx(noises::knock(0.9, seed_at(t)), t, 0.30 * gain);
    }

    /// The fourth note as large as this instrument gets: all four strings and the flat of the hand.
    fn all_four(&mut self, t: f64, ring: f64, gain: f64) {
        let x = strings::roll(&self.open.clone(), 1.0, 0.011, false, ring, seed_at(t));
        self.say(x, t, gain);
        self.fx(noises::knock(1.0, seed_at(t)), t, 0.30 * gain);
    }

    fn chunk(&mut self, t: f64, gain: f64) -> Played {
        let c = self.shape(t)?;
        self.say(strings::chunk(&c, 0.95, seed_at(t)), t, 0.75 * gain);
        self.fx(noises::knock(0.35, seed_at(t)), t, 0.16 * gain);
        Ok(())
    }

    /// One stroke of a strummed bar: 0 down, 1 up, 2 a chunk, 3 the hand lies on the strings.
    fn stroke(&mut self, kind: i64, t: f64, ring: f64, gain: f64) -> Played {
        let c = self.shape(t)?;
        match kind {
            0 => self.say(strings::roll(&c, 0.85, 0.013, false, ring, seed_at(t)), t, 0.95 * gain),
            1 => self.say(
                strings::roll(&c, 0.6, 0.010, true, 0.7 * ring, seed_at(t)),
                t,
                0.62 * gain,
            ),
            2 => self.chunk(t, 0.9 * gain)?,
            _ => {}
        }
        Ok(())
    }

    /// The note `midi` in the enemy's own voice, in the octave its instrument has it in.
    fn enemy(&mut self, midi: f64, t: f64, dur: f64, gain: f64) -> Played {
        let foe = 1 - self.k;
        let pp = self.ctx.cfg[foe].pp.clone();
        let x = self.ctx.note(&pp, midi, dur, round_nd(dur + 0.3, 2), 0.8)?.to_vec();
        let bus = self.ctx.bus_of(&self.ctx.show.names[foe]);
        self.say_on(&bus, x, t, gain, -self.pan);
        Ok(())
    }

    /// Everything gives way through `dips`: the band all the way, the enemy's own notes down to [`FOE`], what it says itself
    /// and the effects not at all.
    fn hush(&mut self, dips: &[Dip]) {
        let foe = self.ctx.bus_of(&self.ctx.show.names[1 - self.k]);
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names.iter().filter(|n| **n != self.bus && *n != "fx") {
            let b = self.mix.bus_mut(name);
            for d in dips {
                let floor = if *name == foe { d.foe } else { 0.0 };
                let d = Dip {
                    to: d.to.max(floor),
                    ..*d
                };
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = (((d.z + d.back) * SRF).max(0.0) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

/// `m` in the octave where `register` has it: the nearest, or the one that sticks out the least.
fn within(m: f64, (lo, hi): (i32, i32)) -> f64 {
    let out = |x: f64| (f64::from(lo) - x).max(0.0) + (x - f64::from(hi)).max(0.0);
    (0..=5)
        .flat_map(|k| [-12.0 * f64::from(k), 12.0 * f64::from(k)])
        .fold(m, |best, by| if out(m + by) < out(best) - 1e-9 { m + by } else { best })
}

/// What it did in the fight, in order.
fn mine<'a>(ctx: &'a MusicCtx, k: usize) -> Vec<&'a Event> {
    ctx.rec
        .events
        .iter()
        .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
        .filter(|e| {
            e.who() == Some(k)
                && ["uk_", "ukf_", "ukc_", "ukb_"].iter().any(|p| e.kind.starts_with(p))
                && e.kind != "uk_pose"
        })
        .collect()
}

/// Its specials, each with its own events.
fn specials<'a>(mine: &[&'a Event], t_ko: f64) -> Vec<Special<'a>> {
    let mut all: Vec<Special> = Vec::new();
    for e in mine {
        let Some((_, what)) = e.kind.split_once('_') else {
            continue;
        };
        if e.kind.starts_with("uk_") {
            continue;
        }
        if what == "start" {
            all.push(Special {
                of: Vec::new(),
                t0: e.t,
                end: t_ko,
            });
        }
        if let Some(s) = all.last_mut() {
            s.of.push(e);
            if what == "end" {
                s.end = e.t.min(t_ko);
            }
        }
    }
    all
}

// ------------------------------------------------------------------ the fight
pub(super) fn play(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize, _bus: &str) -> Played {
    Ok(())
}
pub(super) fn give_way(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize, _bus: &str) -> Played {
    Ok(())
}
pub(super) fn title_blast(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize, _bus: &str, _t: f64) -> Played {
    Ok(())
}
pub(super) fn count_in(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize, _bus: &str) -> Played {
    Ok(())
}
pub(super) fn fall_apart(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize) -> Played {
    Ok(())
}
pub(super) fn stinger(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize, _tw: f64) -> Played {
    Ok(())
}
pub(super) fn solo(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize, _t0: f64) -> Played {
    Ok(())
}
pub(super) fn reassemble(_ctx: &MusicCtx, _mix: &mut Mix, _k: usize) -> Played {
    Ok(())
}
