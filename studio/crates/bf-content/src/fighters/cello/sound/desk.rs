//! What the sounds of the Cello's second form are made with: its strings, played every way a cello can be ([`Desk::cello`]),
//! how loud they are, and the silences.
//!
//! A move does not place its sounds itself. It writes them down ([`Desk::own`], [`Desk::fx`]), together with the
//! silences it needs ([`Desk::dip`]) and the times its own tune is quiet ([`Desk::rest`]). [`Desk::perform`] then cuts
//! the silences into everything that sounds already and puts the sounds on top, so that a silence never swallows the
//! blow after it.
//!
//! Every loudness here is a number from 0 to 1: a third is as loud as a note of its tune, 1 is a THUNK. The mix turns
//! down whatever stands out of a fighter's own bus by more than 3 dB, and it does so to the last and loudest of three
//! blows more than to the first. So a loud sound has its first part on its own bus, up to [`OWN`], and the rest of it on
//! the shared effects.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::{TUNE_GAIN, loudest};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique, Vibrato};

use crate::fighters::viola::sound::pizz;

/// The name the part's errors carry.
const H: &str = "CELLO";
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
pub(super) const CHOP: f64 = 0.012;
/// The lowest string: no note is lower.
pub(super) const LOWEST: i32 = 36;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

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

/// All of `xs` at once.
pub(super) fn sum(xs: &[Vec<f64>]) -> Vec<f64> {
    let mut out = vec![0.0; xs.iter().map(Vec::len).max().unwrap_or(0)];
    for x in xs {
        for (o, v) in out.iter_mut().zip(x) {
            *o += v;
        }
    }
    out
}

/// `(what to play, for how long)` with a hard start, as `technique`.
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

/// `p` stopped dead by the hand.
pub(super) fn dead(p: Play) -> Play {
    Play {
        mute: Mute::Choked,
        ..p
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

/// `p` without the player's vibrato: a note that holds its breath.
pub(super) fn still(p: Play) -> Play {
    Play {
        vibrato: Some(Vibrato {
            cents: 0.0,
            hz: 5.0,
            wait: 0.0,
        }),
        ..p
    }
}

/// Everything that sounds gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dip {
    pub a: f64,
    pub z: f64,
    pub to: f64,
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

/// The song's scale on a chord, from its root up: `at(1)` is home, `at(8)` its octave, `at(10)` the third over that.
#[derive(Clone, Copy, Debug)]
pub(super) struct Scale([i32; 7]);

impl Scale {
    pub(super) fn at(&self, step: usize) -> f64 {
        let i = step.max(1) - 1;
        f64::from(self.0[i % 7] + 12 * (i / 7) as i32)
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

    /// The song's scale on the chord at `t`, from the chord's root over `low`.
    pub(super) fn scale(&self, t: f64, low: i32) -> Result<Scale, MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t.max(0.0));
        let r = h.root_above(ch, low.max(LOWEST)).map_err(bad)?;
        let mut s = [r, r + 2, r + 4, r + 5, r + 7, r + 9, r + 11];
        let up = h.scale_notes(r, r + 11, Some(ch)).map_err(bad)?;
        if up.len() == 7 {
            s.copy_from_slice(&up);
        }
        Ok(Scale(s))
    }

    /// One note on its strings as `p` says, `cap` seconds long at the most.
    ///
    /// Under the Classic arrangement its voice has one way to play: there the plucked and struck notes are a plain
    /// plucked string, and a swell is laid over the bowed ones.
    pub(super) fn cello(&self, p: &Play, cap: f64) -> Result<Vec<f64>, MusicError> {
        let pp = &self.ctx.cfg[self.k].pp;
        let mut p = p.clone();
        p.dur = round_nd(p.dur.max(0.05), 3);
        let cap = round_nd(cap.max(0.08), 2);
        if self.ctx.engine2_of(pp).is_some() {
            return Ok(self.ctx.note_played(pp, &p, cap)?.to_vec());
        }
        let up = match p.technique {
            Technique::Harmonic(2) => 12.0,
            Technique::Harmonic(3) => 19.0,
            Technique::Harmonic(_) => 24.0,
            _ => 0.0,
        };
        match p.technique {
            Technique::Pizzicato | Technique::SnapPizz | Technique::LeftHandPizz | Technique::ColLegno => {
                pizz(p.midi.round() as i32, p.vel, p.mute != Mute::Open)
            }
            _ => {
                let x = self.ctx.note(pp, p.midi + up, p.dur, cap, p.vel)?.to_vec();
                Ok(match p.swell {
                    Some(s) => ramp(x, s.from, s.to),
                    None => x,
                })
            }
        }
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

    /// `x`, a sound of its own strings, `loud` loud.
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

    /// `x`, a sound of its own strings, cut dead at `end` (or at the K.O.).
    pub(super) fn own_until(&mut self, x: Vec<f64>, t: f64, loud: f64, end: f64) {
        let (x, left) = self.cut(x, t, end);
        self.own(x, t, loud * left);
    }

    /// [`Desk::beside`], cut dead at `end` (or at the K.O.).
    pub(super) fn beside_until(&mut self, x: Vec<f64>, t: f64, loud: f64, pan: f64, end: f64) {
        let (x, left) = self.cut(x, t, end);
        self.beside(x, t, loud * left, pan);
    }

    /// A note that is cut dead at `end` (or at the K.O.) to make a silence. The Cello's own bus has a hall behind it, and
    /// a hall goes on when the string does not; so most of such a note is on the shared effects, which are dry.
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
        self.fx_at(ramp(x.clone(), 1.0, 0.0), t, loud, from);
        self.fx_at(ramp(x, 0.0, 1.0), t, loud, to);
    }

    /// Everything goes down to `to` from `a` to `z`, and is back at once.
    pub(super) fn dip(&mut self, a: f64, z: f64, to: f64) {
        self.dip_slow(a, z, to, CHOP, 0.004);
    }

    pub(super) fn dip_slow(&mut self, a: f64, z: f64, to: f64, go: f64, back: f64) {
        if z - back > a {
            let z = z - back;
            self.dips.push(Dip { a, z, to, go, back });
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
            if *name == self.bus {
                dips.extend(self.rests.iter().map(|&(a, z)| Dip {
                    a,
                    z,
                    to: 0.0,
                    go: 0.03,
                    back: 0.03,
                }));
            }
            let b = mix.bus_mut(name);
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

/// A band of `x` of its own: over `f` Hz.
pub(super) fn thin(x: &[f64], f: f64) -> Vec<f64> {
    synth::hp(x, f, 2)
}

/// A soft hand clap of many people: `synth::clap` a few times within a few hundredths of a second.
pub(super) fn claps(seed: u64) -> Vec<f64> {
    let one = synth::clap();
    let mut out = vec![0.0; one.len() + (0.06 * SRF) as usize];
    for i in 0..5u64 {
        let u = ((seed + 1) * (i + 3) * 7919 % 1000) as f64 / 1000.0;
        let at = (u * 0.055 * SRF) as usize;
        let g = 0.6 + 0.4 * dmath::cos(9.0 * u);
        for (o, v) in out.iter_mut().skip(at).zip(&one) {
            *o += g * v;
        }
    }
    out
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
            go: 0.1,
            back: 0.02,
        };
        for (t, g) in [(9.9, 1.0), (10.05, 0.5), (10.2, 0.0), (10.41, 0.5), (10.42, 1.0)] {
            assert!((d.gain(t) - g).abs() < 1e-9, "{t}: {}", d.gain(t));
        }
    }

    #[test]
    fn a_scale_goes_on_over_its_octave() {
        let s = Scale([48, 50, 51, 53, 55, 56, 58]);
        assert_eq!([1, 5, 8, 10, 12].map(|n| s.at(n)), [48.0, 55.0, 60.0, 63.0, 67.0]);
    }
}
