//! VIBRAPHONE's part in the score: its four moves as music, from the fight's own events, on its own bars
//! ([`super::bars`]) and on what those bars can be made to say ([`noises`]).
//!
//! SLEEPWALK ([`road`]): every bar of the road is a note, the enemy's feet play a tune that stops one note short of
//! home, everything holds its breath, and the SMACK is that note. The bars it flies back over play the tune backwards.
//! COUNTING SHEEP ([`flock`]): 5, 3, 1, a boing a beat, each rounder than the last; then one chord held while its motor
//! runs down, a growl under it, and SNAP. VIBE CHECK ([`plate`]): three long notes of the bow, 5, 3, 1, the sand hissing
//! until it lies still, the sheet going up lower each time, and a verdict it hums. SWEET DREAMS ([`dream`]): the band
//! drowns in a trill whose motor starts to turn, and the enemy, held by the leg, plays the tune with its own voice.
//!
//! The band gives way ([`Dip`]) in the breath before a SMACK, under the wolf, under the bow and in the dream; what must
//! be heard inside the dream is placed after that ([`Sound::give_way`]). A long sound stops with the move that makes it,
//! whatever broke it off, and at the K.O.: under the hand, in a few hundredths of a second.
//!
//! Its own notes are as loud as the notes of its tune times their gain ([`Desk::say`]), whatever the bars make of them;
//! wool, sand, iron and breath go to the shared effects.

use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::py_max;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::traits::{Bed, Played, Sound};

use super::bars;

mod dream;
mod flock;
mod noises;
mod plate;
mod road;

/// The name the part's errors carry.
const H: &str = "VIBRAPHONE";
/// The lowest home note: the 1 of every tune is the chord's root from here up, so that its 8 is F#5 at most.
const HOME: i32 = 55;
/// The lowest bar it has.
const LOWEST: i32 = 53;
/// How loud a note of its tune is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.062;
const EAR: f64 = 0.15;
/// The most one of its own sounds may peak at on its bus: a dead stroke is short, and as loud as a note it would be a
/// spike.
const PEAK: f64 = 0.75;
/// The level of its effects, wool and sand and iron and breath, against its own notes.
const FX: f64 = 1.8;
/// How long the band takes to come back after a blow it made room for, seconds: the blow has its own first moment.
const BACK: f64 = 0.22;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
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
    /// How long it takes to go, and to come back, in seconds.
    go: f64,
    back: f64,
}

impl Dip {
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / self.go.max(1e-6)).clamp(0.0, 1.0);
        let up = ((t - self.z) / self.back.max(1e-6)).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// Where its sounds go.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    bus: String,
    pan: f64,
    beat: f64,
    /// When the fight is over.
    t_ko: f64,
}

/// The song's scale on a chord, from its root up: `at(1)` is home, `at(8)` its octave.
#[derive(Clone, Copy, Debug)]
struct Scale([i32; 8]);

impl Scale {
    fn at(&self, step: usize) -> f64 {
        f64::from(self.0[step.clamp(1, 8) - 1])
    }

    /// Home as the big head strikes it: 1, 5 and 8 (without the 5 where the chord has no plain fifth).
    fn home(&self) -> Vec<f64> {
        let r = self.at(1);
        if self.0[4] - self.0[0] == 7 {
            vec![r, r + 7.0, r + 12.0]
        } else {
            vec![r, r + 12.0]
        }
    }
}

impl Desk<'_, '_> {
    /// The song's scale on the chord at `t`, from the chord's root over `low`.
    fn scale(&self, t: f64, low: i32) -> Result<Scale, MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t.max(0.0));
        let r = h.root_above(ch, low).map_err(bad)?;
        let mut s = [r, r + 2, r + 4, r + 5, r + 7, r + 9, r + 11, r + 12];
        let up = h.scale_notes(r, r + 11, Some(ch)).map_err(bad)?;
        if up.len() == 7 {
            s[..7].copy_from_slice(&up);
        }
        Ok(Scale(s))
    }

    /// The next tone of the chord at `t` under the note `last` (a whole step under it at the least).
    fn lower(&self, t: f64, last: f64) -> Result<f64, MusicError> {
        let h = &self.ctx.harmony;
        let last = last as i32;
        let tones = h.chord_tones(last - 9, last - 2, h.chord_at(t.max(0.0))).map_err(bad)?;
        Ok(f64::from(tones.last().copied().unwrap_or(last - 3).max(LOWEST - 5)))
    }

    /// Whether the fight is over at `t`: nothing new starts then. (The blow that ends it does.)
    fn over(&self, t: f64) -> bool {
        t > self.t_ko + 0.01
    }

    /// `x` on its own bus at `t`, `gain` times as loud as a note of its tune.
    fn say(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        let bus = self.bus.clone();
        self.say_on(&bus, x, t, gain, self.pan);
    }

    fn say_on(&mut self, bus: &str, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        let loud = loudest(&x, EAR);
        if self.over(t) || loud < 1e-9 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let g = (gain * NOTE / loud).min(PEAK / peak);
        self.mix.place(bus, &Sig::Mono(x), t, g, pan);
    }

    /// A long sound: `x` on its bus at `t`, stopped at `end` (or at the K.O.) over `fade` seconds.
    fn say_until(&mut self, x: Vec<f64>, t: f64, gain: f64, end: f64, fade: f64) {
        self.say_long(x, t, gain, end.min(self.t_ko), fade);
    }

    /// [`Desk::say_until`] for a blow, which rings on through the K.O.
    fn say_long(&mut self, x: Vec<f64>, t: f64, gain: f64, end: f64, fade: f64) {
        // (as loud as it was meant, however soon it is stopped)
        let loud = loudest(&x, EAR);
        let x = noises::upto(x, end - t, fade);
        let left = loudest(&x, EAR);
        if loud > 1e-9 {
            self.say(x, t, gain * left / loud);
        }
    }

    /// `x` on the shared effects at `t`, `gain` loud.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        self.fx_at(x, t, gain, self.pan);
    }

    fn fx_at(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if !self.over(t) {
            self.mix.place("fx", &Sig::Mono(x), t, FX * gain, pan);
        }
    }

    /// A long effect, stopped at `end` over a few hundredths of a second.
    fn fx_until(&mut self, x: Vec<f64>, t: f64, gain: f64, end: f64) {
        let x = noises::upto(x, end.min(self.t_ko) - t, 0.04);
        if !x.is_empty() {
            self.fx(x, t, gain);
        }
    }

    /// Everything but the buses `but` gives way through `dips`.
    fn hush(&mut self, dips: &[Dip], but: &[&str]) {
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names.iter().filter(|n| !but.contains(&n.as_str())) {
            let b = self.mix.gives_way(name);
            for d in dips {
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = ((((d.z + d.back) * SRF).max(0.0)) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

/// What it did in the fight, in order: its own events, by move.
struct Mine<'a>(Vec<&'a Event>);

impl<'a> Mine<'a> {
    /// The events of one move from its `start`th on, up to where the next one like it (or another move) begins.
    fn move_from(&self, start: usize) -> &[&'a Event] {
        let begins = |e: &&Event| matches!(e.kind.as_str(), "vb_road" | "vs_start" | "vp_start" | "vb_tune");
        let rest = &self.0[start..];
        let n = rest.iter().skip(1).position(begins).map_or(rest.len(), |i| i + 1);
        &rest[..n]
    }
}

/// The time of the first event of `kinds` in `of`.
fn when(of: &[&Event], kinds: &[&str]) -> Option<f64> {
    of.iter().find(|e| kinds.contains(&e.kind.as_str())).map(|e| e.t)
}

/// VIBRAPHONE's part.
#[derive(Clone, Copy, Debug)]
pub struct VibraphoneSound {
    k: usize,
}

impl VibraphoneSound {
    /// The part of the fighter on side `k`.
    pub fn new(k: usize) -> VibraphoneSound {
        VibraphoneSound { k }
    }

    fn desk<'a, 'b>(&self, ctx: &'a MusicCtx<'b>, mix: &'a mut Mix) -> Desk<'a, 'b> {
        Desk {
            ctx,
            mix,
            bus: self.bus(ctx),
            pan: if self.k == 0 { -0.15 } else { 0.15 },
            beat: ctx.show.grid.beat,
            t_ko: ctx.show.t_ko,
        }
    }

    /// What it did up to the K.O.
    fn mine<'a>(&self, ctx: &'a MusicCtx) -> Mine<'a> {
        let own = |e: &&Event| {
            e.who() == Some(self.k)
                && ["vb_", "vs_", "vp_", "vd_"].iter().any(|p| e.kind.starts_with(p))
                && e.kind != "vb_pose"
        };
        Mine(
            ctx.rec
                .events
                .iter()
                .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
                .filter(own)
                .collect(),
        )
    }
}

impl Sound for VibraphoneSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    fn send(&self) -> f64 {
        0.26
    }

    fn band(&self) -> (f64, f64) {
        (150.0, 2600.0)
    }

    /// Its name on the card: the club lands on home.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        // (a frame late: the video loops from a quiet end to here, and a pop on its first sample is a step)
        let t = t + 0.03;
        let mut d = self.desk(ctx, mix);
        let s = d.scale(t, HOME)?;
        d.say(bars::smack_on(&s.home(), 0.95, 1.0), t, 1.5);
        d.fx(noises::wool(1.0, 5), t, 0.2);
        // and the motor turns under what is left of it
        let ring = [s.at(3), s.at(6)];
        d.say(bars::chord(&ring, 0.5, 1.1, bars::MOTOR), t + 0.5 * d.beat, 0.55);
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let mut d = self.desk(ctx, mix);
        let seed = ctx.ff.picture.shard_seed;
        let mut walked = 0;
        for (j, e) in mine.0.iter().enumerate() {
            let of = mine.move_from(j);
            match e.kind.as_str() {
                "vb_road" => {
                    road::play(&mut d, of, road::tune(seed, walked))?;
                    walked += usize::from(when(of, &["vb_catch"]).is_some());
                }
                "vs_start" => flock::play(&mut d, of)?,
                "vp_start" => plate::play(&mut d, of)?,
                "vb_tune" => dream::fall_asleep(&mut d, of)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// The band's silences, and then what sounds in the longest of them.
    fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let mut d = self.desk(ctx, mix);
        let own = d.bus.clone();
        let mut dips = Vec::new();
        for (j, e) in mine.0.iter().enumerate() {
            let of = mine.move_from(j);
            match e.kind.as_str() {
                "vb_road" => dips.extend(road::dips(of, d.beat, d.t_ko)),
                "vs_start" => dips.extend(flock::dips(of, d.beat, d.t_ko)),
                "vp_start" => dips.extend(plate::dips(of, d.beat, d.t_ko)),
                _ => {}
            }
        }
        // (its own sounds and the effects are what the band makes room for)
        d.hush(&dips, &[&own, "fx"]);
        let enemy = self.enemy();
        for (j, e) in mine.0.iter().enumerate() {
            if e.kind == "vb_tune" {
                let of = mine.move_from(j);
                d.hush(&dream::dips(of, d.beat, d.t_ko), &[&own]);
                dream::play(&mut d, of, enemy)?;
            }
        }
        Ok(())
    }

    /// It lost: the dream comes over once more, for itself, and stops dead.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t = ctx.show.t_hs;
        let mut d = self.desk(ctx, mix);
        d.t_ko = f64::MAX;
        let by = dream::moved(ctx.harmony.key_pc);
        let step = d.beat / 4.0;
        let x = bars::shimmer_at(by, 6.0 * d.beat, step);
        // (a hand on all the bars at once, and the bar that slipped from under it)
        let end = t + 2.25 * d.beat;
        d.say_until(x, t, 1.0, end, 0.02);
        let s = d.scale(end, LOWEST)?;
        d.say(bars::dead(s.at(1), 0.7), end, 0.8);
        d.fx(noises::wool(0.5, 21), end, 0.12);
        Ok(())
    }

    /// It won: its last chord, 1 3 5 and the 6 on top of it, late, and left ringing until the motor stands still.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let mut d = self.desk(ctx, mix);
        d.t_ko = f64::MAX;
        let s = d.scale(tw, HOME)?;
        let beat = d.beat;
        d.say(bars::step(s.at(5), 0.55, 0.5 * beat), tw, 0.8);
        d.say(bars::step(s.at(2), 0.5, 0.5 * beat), tw + 0.5 * beat, 0.7);
        let last = [s.at(1), s.at(3), s.at(5), s.at(6)];
        d.say(bars::hold(&last, 4.2, bars::MOTOR), tw + beat, 1.2);
        d.fx(noises::breath(1.1, false, 23), tw + 2.0 * beat, 0.04);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The band goes down for the breath before a SMACK and is back for it; outside it is untouched.
    #[test]
    fn the_band_gives_way_in_the_silences() {
        let d = Dip {
            a: 10.0,
            z: 10.4,
            to: 0.4,
            go: 0.1,
            back: 0.02,
        };
        for (t, g) in [(9.9, 1.0), (10.05, 0.7), (10.2, 0.4), (10.41, 0.7), (10.5, 1.0)] {
            assert!((d.gain(t) - g).abs() < 1e-9, "{t}: {}", d.gain(t));
        }
    }

    #[test]
    fn home_leaves_out_a_fifth_the_chord_does_not_have() {
        assert_eq!(Scale([55, 57, 58, 60, 62, 63, 66, 67]).home(), [55.0, 62.0, 67.0]);
        assert_eq!(Scale([55, 56, 58, 60, 61, 63, 65, 67]).home(), [55.0, 67.0]);
    }
}
