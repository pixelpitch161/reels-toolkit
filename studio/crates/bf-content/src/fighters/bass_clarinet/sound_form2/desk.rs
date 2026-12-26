//! What the sounds of the Bass Clarinet's second form are made with: its reed, played every way a bass clarinet can be
//! ([`Desk::reed`]), how loud they are, and the silences.
//!
//! A move does not place its sounds itself. It writes them down ([`Desk::own`], [`Desk::fx`]), together with the
//! silences it needs ([`Desk::dip`]) and the times its own tune is quiet ([`Desk::rest`]). [`Desk::perform`] then cuts
//! the silences into everything that sounds already and puts the sounds on top, so that a silence never swallows the
//! blow after it.
//!
//! Every loudness here is a number from 0 to 1: a third is as loud as a note of its tune, 1 is the shoe. The mix turns
//! down whatever stands out of a fighter's own bus by more than 3 dB, and it does so to the last and loudest of three
//! blows more than to the first. So a loud sound has its first part on its own bus, up to [`OWN`], and the rest of it on
//! the shared effects.

use bf_core::event::Event;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::{TUNE_GAIN, loudest};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::voice::engine2::play::{Bend, Play, Swell, Technique, Vibrato};
use bf_sound::voice::pp;

use crate::fighters::shared::slap::{DUR as SLAP, slap};

/// Over how many seconds a sound's loudest stretch is taken.
const EAR: f64 = 0.15;
/// How loud a loudness of 1 is, in notes of its tune; how much of that its own bus takes.
const LOUD: f64 = 3.0;
const OWN: f64 = 1.4;
/// What a sound on the shared effects needs to be as loud as on its own bus, which the mix sets over the band.
const FX: f64 = 3.0;
/// What a noise peaks at when its loudness is 1.
const NOISE: f64 = 0.97;
/// The most one sound may peak at on a bus.
const PEAK: f64 = 0.75;
/// How fast a note is cut dead, seconds.
const CHOP: f64 = 0.012;

/// A seed from an event's time, so that two sounds of one kind are not the same samples.
pub(super) fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// The first `secs` seconds of `x`, the last `fade` of them faded out; all of it where it is not longer.
pub(super) fn upto(mut x: Vec<f64>, secs: f64, fade: f64) -> Vec<f64> {
    let n = (secs.max(0.0) * SRF) as usize;
    if n < x.len() {
        x.truncate(n);
        for (i, v) in x.iter_mut().enumerate() {
            let u = ((n - 1 - i) as f64 / SRF / fade.max(1e-4)).clamp(0.0, 1.0);
            *v *= u * u * (3.0 - 2.0 * u);
        }
    }
    x
}

/// `x` with the loudness going from `a` to `b` over it.
pub(super) fn ramp(mut x: Vec<f64>, a: f64, b: f64) -> Vec<f64> {
    let n = x.len().max(2) as f64;
    for (i, v) in x.iter_mut().enumerate() {
        *v *= a + (b - a) * i as f64 / (n - 1.0);
    }
    x
}

/// The note `m`, `dur` seconds long, as hard as it goes, as `technique`.
pub(super) fn hard(technique: Technique, m: f64, dur: f64) -> Play {
    Play {
        technique,
        accent: 1.0,
        ..Play::plain(m, dur, 1.0)
    }
}

/// A light note, `vel` hard, as `technique`.
pub(super) fn light(technique: Technique, m: f64, dur: f64, vel: f64) -> Play {
    Play {
        technique,
        ..Play::plain(m, dur, vel)
    }
}

/// `p` growing from `from` to `to` over all of it.
pub(super) fn grow(p: Play, from: f64, to: f64) -> Play {
    let over = p.dur;
    Play {
        swell: Some(Swell { from, to, over }),
        ..p
    }
}

/// `p` sliding by `cents` over `over` seconds, from its start.
pub(super) fn slide(p: Play, cents: f64, over: f64) -> Play {
    Play {
        bend: Some(Bend { cents, at: 0.0, over }),
        ..p
    }
}

/// `p` with a waver of `cents`, `hz` a second, from its start.
pub(super) fn waver(p: Play, cents: f64, hz: f64) -> Play {
    Play {
        vibrato: Some(Vibrato { cents, hz, wait: 0.0 }),
        ..p
    }
}

/// `p` slurred on from the note `from`, if there is one.
pub(super) fn slur(p: Play, from: Option<f64>) -> Play {
    Play { slur_from: from, ..p }
}

/// The bus a winner's solo is on.
const SOLO: &str = "solo";
/// The buses of the band's drums.
const DRUMS: [&str; 3] = ["drums", "kit", "perc"];

/// Everything that sounds gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dip {
    pub a: f64,
    pub z: f64,
    pub to: f64,
    /// How far down the drums are.
    pub drums: f64,
    /// How long it takes to go, and to come back, in seconds.
    pub go: f64,
    pub back: f64,
}

impl Dip {
    pub(super) fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / self.go.max(1e-6)).clamp(0.0, 1.0);
        let up = ((t - self.z) / self.back.max(1e-6)).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// A sound that waits for the silences to be cut.
struct Sounds {
    bus: String,
    x: Vec<f64>,
    t: f64,
    gain: f64,
    pan: f64,
}

/// Where its sounds are written down.
pub(super) struct Desk<'a, 'b> {
    pub ctx: &'a MusicCtx<'b>,
    pub k: usize,
    pub beat: f64,
    pub pan: f64,
    /// When the fight is over: nothing new starts then, and a long sound stops.
    pub t_ko: f64,
    bus: String,
    /// How loud a note of its tune is on its bus.
    note: f64,
    dips: Vec<Dip>,
    rests: Vec<(f64, f64)>,
    sounds: Vec<Sounds>,
}

impl<'a, 'b> Desk<'a, 'b> {
    pub(super) fn new(ctx: &'a MusicCtx<'b>, k: usize, pan: f64) -> Result<Desk<'a, 'b>, MusicError> {
        let plain = ctx.note(&ctx.cfg[k].pp, 52.0, 0.3, 0.6, 0.75)?;
        Ok(Desk {
            ctx,
            k,
            beat: ctx.show.grid.beat,
            pan,
            t_ko: ctx.show.t_ko,
            bus: ctx.bus_of(&ctx.show.names[k]),
            note: TUNE_GAIN * loudest(&plain, EAR),
            dips: Vec::new(),
            rests: Vec::new(),
            sounds: Vec::new(),
        })
    }

    /// The song's home from `low` up: the note its answer comes down to.
    pub(super) fn home(&self, low: i32) -> f64 {
        f64::from(low + (self.ctx.harmony.key_pc - low).rem_euclid(12))
    }

    /// One note on its reed as `p` says, `cap` seconds long at the most.
    ///
    /// Under the Classic arrangement its voice has one way to play: there a slap and a key are the old slap tongue, and a
    /// swell is laid over the rest.
    pub(super) fn reed(&self, p: &Play, cap: f64) -> Result<Vec<f64>, MusicError> {
        let name = &self.ctx.cfg[self.k].pp;
        let mut p = p.clone();
        p.dur = round_nd(p.dur.max(0.05), 3);
        let cap = round_nd(cap.max(0.08), 2);
        if self.ctx.engine2_of(name).is_some() {
            return Ok(self.ctx.note_played(name, &p, cap)?.to_vec());
        }
        if matches!(p.technique, Technique::Slap | Technique::KeyClick) {
            return Ok(pp::to_48k(&slap(synth::mtof(p.midi), p.vel, SLAP)));
        }
        let x = self.ctx.note(name, p.midi, p.dur, cap, p.vel)?.to_vec();
        Ok(match p.swell {
            Some(s) => ramp(x, s.from, s.to),
            None => x,
        })
    }

    /// The enemy's own voice on the note `m`, in the octave of its register that is nearest, `dur` seconds long.
    pub(super) fn enemy(&self, m: f64, dur: f64) -> Result<Vec<f64>, MusicError> {
        let foe = 1 - self.k;
        let (lo, hi) = self.ctx.voices[foe].register();
        let dur = round_nd(dur.max(0.05), 2);
        let m = fold(m, f64::from(lo), f64::from(hi));
        Ok(self.ctx.note(&self.ctx.cfg[foe].pp, m, dur, dur + 0.15, 0.9)?.to_vec())
    }

    fn over(&self, t: f64) -> bool {
        t > self.t_ko + 0.01
    }

    /// `x` on the bus `bus`, `gain` times as loud as a note of its tune.
    fn put(&mut self, bus: &str, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        let loud = loudest(&x, EAR);
        if self.over(t) || loud < 1e-9 || gain <= 0.0 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let gain = (gain * self.note / loud).min(PEAK / peak);
        self.sounds.push(Sounds {
            bus: bus.to_string(),
            x,
            t: t.max(0.0),
            gain,
            pan,
        });
    }

    /// `x`, a sound of its own reed, `loud` loud.
    pub(super) fn own(&mut self, x: Vec<f64>, t: f64, loud: f64) {
        self.own_at(x, t, loud, self.pan);
    }

    pub(super) fn own_at(&mut self, x: Vec<f64>, t: f64, loud: f64, pan: f64) {
        let bus = self.bus.clone();
        let g = LOUD * loud;
        if g > OWN {
            self.put("fx", x.clone(), t, FX * (g - OWN), pan);
        }
        self.put(&bus, x, t, g.min(OWN), pan);
    }

    /// A second voice of its own beside [`Desk::own`]: all of it on the shared effects.
    pub(super) fn beside(&mut self, x: Vec<f64>, t: f64, loud: f64, pan: f64) {
        self.put("fx", x, t, FX * LOUD * loud, pan);
    }

    /// `x`, a sound of its own reed, cut dead at `end` (or at the K.O.).
    pub(super) fn own_until(&mut self, x: Vec<f64>, t: f64, loud: f64, end: f64) {
        let (x, left) = self.cut(x, t, end);
        self.own(x, t, loud * left);
    }

    /// [`Desk::beside`], cut dead at `end` (or at the K.O.).
    pub(super) fn beside_until(&mut self, x: Vec<f64>, t: f64, loud: f64, pan: f64, end: f64) {
        let (x, left) = self.cut(x, t, end);
        self.beside(x, t, loud * left, pan);
    }

    /// A note that is cut dead at `end` (or at the K.O.) to make a silence. Its own bus has a hall behind it, and a
    /// hall goes on when the reed does not; so most of such a note is on the shared effects, which are dry.
    pub(super) fn dry_until(&mut self, x: Vec<f64>, t: f64, loud: f64, end: f64) {
        self.beside_until(x.clone(), t, 0.72 * loud, self.pan, end);
        self.own_until(x, t, 0.28 * loud, end);
    }

    /// `x` from `t` up to `end`, and how loud what is left is against all of it.
    fn cut(&self, x: Vec<f64>, t: f64, end: f64) -> (Vec<f64>, f64) {
        let loud = loudest(&x, EAR).max(1e-9);
        let x = upto(x, end.min(self.t_ko) - t, CHOP);
        let left = loudest(&x, EAR) / loud;
        (x, left)
    }

    /// The enemy's own voice: `x` on its bus.
    pub(super) fn foe(&mut self, x: Vec<f64>, t: f64, loud: f64) {
        let bus = self.ctx.bus_of(&self.ctx.show.names[1 - self.k]);
        let pan = -self.pan;
        self.put(&bus, x, t, LOUD * loud, pan);
    }

    /// The noise `x` on the shared effects at `t`, `loud` loud.
    pub(super) fn fx(&mut self, x: Vec<f64>, t: f64, loud: f64) {
        self.fx_at(x, t, loud, self.pan);
    }

    pub(super) fn fx_at(&mut self, x: Vec<f64>, t: f64, loud: f64, pan: f64) {
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        if self.over(t) || peak < 1e-9 {
            return;
        }
        self.sounds.push(Sounds {
            bus: "fx".to_string(),
            x,
            t: t.max(0.0),
            gain: NOISE * loud / peak,
            pan,
        });
    }

    /// A long noise, cut dead at `end` (or at the K.O.).
    pub(super) fn fx_until(&mut self, x: Vec<f64>, t: f64, loud: f64, end: f64) {
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let x = upto(x, end.min(self.t_ko) - t, CHOP);
        let left = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        if peak > 1e-9 {
            self.fx(x, t, loud * left / peak);
        }
    }

    /// The noise `x`, which goes across the picture from the pan `from` to `to`.
    pub(super) fn fx_across(&mut self, x: Vec<f64>, t: f64, loud: f64, from: f64, to: f64) {
        // (a half that is quieter than the whole stays quieter)
        let peak = |x: &[f64]| x.iter().fold(1e-9f64, |p, v| p.max(v.abs()));
        let all = peak(&x);
        for (x, pan) in [(ramp(x.clone(), 1.0, 0.0), from), (ramp(x, 0.0, 1.0), to)] {
            let loud = loud * peak(&x) / all;
            self.fx_at(x, t, loud, pan);
        }
    }

    /// Everything is down to `to` from `a` to `z`, and back at once. (It has gone down by `a`, before whatever gave way
    /// up to there comes back: else the band would be heard for a moment in the very cut.)
    pub(super) fn dip(&mut self, a: f64, z: f64, to: f64) {
        self.dip_slow(a - 0.022, z, to, CHOP, 0.004);
    }

    pub(super) fn dip_slow(&mut self, a: f64, z: f64, to: f64, go: f64, back: f64) {
        if z - back > a {
            let z = z - back;
            self.dips.push(Dip {
                a,
                z,
                to,
                drums: to,
                go,
                back,
            });
        }
    }

    /// [`Desk::dip_slow`] for something with a tune of its own: whoever has notes goes down to `to`, and the drums, which
    /// have none to rub against it, only to `drums`.
    pub(super) fn listen(&mut self, a: f64, z: f64, (to, drums): (f64, f64), go: f64, back: f64) {
        let n = self.dips.len();
        self.dip_slow(a, z, to, go, back);
        for d in self.dips.iter_mut().skip(n) {
            d.drums = drums;
        }
    }

    /// Its own tune is quiet from `a` to `z`.
    pub(super) fn rest(&mut self, a: f64, z: f64) {
        self.rests.push((a, z));
    }

    /// The silences, and then every sound that was written down.
    pub(super) fn perform(self, mix: &mut Mix) {
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in &names {
            let mut dips = self.dips.clone();
            if DRUMS.contains(&name.as_str()) {
                dips.iter_mut().for_each(|d| d.to = d.drums);
            }
            // (its solo after the fight has a bus of its own)
            if *name == self.bus || name == SOLO {
                dips.extend(self.rests.iter().map(|&(a, z)| Dip {
                    a,
                    z,
                    to: 0.0,
                    drums: 0.0,
                    go: 0.03,
                    back: 0.03,
                }));
            }
            let b = mix.gives_way(name);
            for d in &dips {
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = (((d.z + d.back) * SRF).max(0.0) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
        for s in self.sounds {
            mix.place(&s.bus, &Sig::Mono(s.x), s.t, s.gain, s.pan);
        }
    }
}

/// `m` moved by octaves to where it sticks out of `lo..hi` the least, and moved as little as that takes.
fn fold(m: f64, lo: f64, hi: f64) -> f64 {
    let out = |m: f64| (lo - m).max(0.0) + (m - hi).max(0.0);
    [0.0, -12.0, 12.0, -24.0, 24.0, -36.0, 36.0]
        .into_iter()
        .map(|by| m + by)
        .fold(m, |best, m| if out(m) < out(best) - 1e-9 { m } else { best })
}

/// What it did in the fight, in order.
pub(super) struct Mine<'a>(pub Vec<&'a Event>);

impl<'a> Mine<'a> {
    /// The events after the `i`th up to the first of `kinds`.
    pub(super) fn after(&self, i: usize, kinds: &[&str]) -> &[&'a Event] {
        let rest = self.0.get(i + 1..).unwrap_or(&[]);
        let n = rest.iter().position(|e| kinds.contains(&e.kind.as_str()));
        &rest[..n.unwrap_or(rest.len())]
    }
}

/// The first event of the kind `kind` in `of`.
pub(super) fn first<'a>(of: &[&'a Event], kind: &str) -> Option<&'a Event> {
    of.iter().find(|e| e.kind == kind).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing of the note is left when it has been cut dead.
    #[test]
    fn a_cut_is_over_in_a_hundredth_of_a_second() {
        let x = upto(vec![1.0; 48_000], 0.5, CHOP);
        assert_eq!(x.len(), (0.5 * bf_sound::SRF) as usize);
        assert!(x.last().is_some_and(|v| v.abs() < 1e-6));
        assert!((x[x.len() - 1 - (CHOP * bf_sound::SRF) as usize] - 1.0).abs() < 1e-3);
    }

    /// Everything is down in a silence, and back for the blow after it; outside it is untouched.
    #[test]
    fn a_silence_ends_before_the_blow() {
        let d = Dip {
            a: 10.0,
            z: 10.4,
            to: 0.0,
            drums: 0.0,
            go: 0.1,
            back: 0.02,
        };
        for (t, g) in [(9.9, 1.0), (10.05, 0.5), (10.2, 0.0), (10.41, 0.5), (10.42, 1.0)] {
            assert!((d.gain(t) - g).abs() < 1e-9, "{t}: {}", d.gain(t));
        }
    }

    /// The enemy plays the note it is hit on in its own octave.
    #[test]
    fn a_note_goes_to_the_nearest_octave_there_is() {
        assert_eq!(fold(62.0, 50.0, 70.0), 62.0);
        assert_eq!(fold(62.0, 26.0, 48.0), 38.0);
        assert_eq!(fold(62.0, 74.0, 98.0), 74.0);
        // (a register of less than an octave: as near as it gets)
        assert_eq!(fold(62.0, 64.0, 66.0), 62.0);
    }
}
