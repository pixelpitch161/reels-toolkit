//! Voice Engine 2, stage 7: the band's real instruments played by the fighters' voices (design
//! `docs/studio/2026-11-26-voice-engine-2-design.md`, "Stages"; `docs/studio/voice-engine-2-instruments.md`, "The band
//! (stage 7)").
//!
//! A theme's layer that is a real instrument (a bass, a piano, strings, brass, a guitar, an accordion, a wind where the
//! theme's instrument is one) plays its notes through [`play`]: under the Composed arrangement, where the fighter's
//! voice has a Voice Engine 2 instrument, the same notes at the same times and strengths through that instrument
//! ([`MusicCtx::note_played`]); otherwise (always under Classic, and so in a Studio theme's Classic cut, which plays
//! the same layers) today's sound, untouched. A section ([`STRINGS`], [`BRASS`], [`REEDS`]) is several players on
//! the same part, each a little off the others in time, tuning and level. Drums and percussion never come here: the
//! band's drums keep today's sound (Aedan, 2026-12-01).
//!
//! The band's rooms ([`CLUB`], [`HALL`] and the rest) are the theme's light room, shared by its pitched buses
//! (`bf_sound::polish::BandRoom`); the rigs ([`AMP`], [`BASS_AMP`]) put a band's rock guitar and bass through the
//! electric's and the bass guitar's amps.

use std::sync::Arc;

use bf_core::dmath;
use bf_core::py::round_nd;
use bf_sound::SRF;
use bf_sound::music::MusicCtx;
use bf_sound::music::layers::Instrument;
use bf_sound::voice::engine2::amp::Amp;
use bf_sound::voice::engine2::play::{Mute, Play, Register, Technique};
use bf_sound::voice::engine2::space::{Home, Space};

/// The voices of the band, by their Pixel Pitch names (the name a theme lists in its `voices`).
pub const CONTRABASS: &str = "CONTRABASS";
pub const BASS_GUITAR: &str = "BASS GUITAR";
pub const PIANO: &str = "PIANO";
pub const VIOLIN: &str = "VIOLIN";
pub const VIOLA: &str = "VIOLA";
pub const CELLO: &str = "CELLO";
pub const TRUMPET: &str = "TRUMPET";
pub const TROMBONE: &str = "TROMBONE";
pub const HORN: &str = "HORN";
pub const TUBA: &str = "TUBA";
pub const ACOUSTIC: &str = "ACOUSTIC";
/// The electric guitar's voice (its Pixel Pitch name is the retired `GUITAR`).
pub const ELECTRIC: &str = bf_core::fightfile::RETIRED[0];
pub const UKULELE: &str = "UKULELE";
pub const ACCORDION: &str = "ACCORDION";
pub const CLARINET: &str = "CLARINET";
pub const ALTO_SAX: &str = "ALTO SAX";
pub const TENOR_SAX: &str = "TENOR SAX";
pub const BASS_CLARINET: &str = "BASS CLARINET";
pub const FLUTE: &str = "FLUTE";

/// One player of a part: how far off the part's pitch (cents), how late (ms) and how loud (a factor).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub cents: f64,
    pub ms: f64,
    pub level: f64,
}

const fn player(cents: f64, ms: f64, level: f64) -> Player {
    Player { cents, ms, level }
}

/// One player.
pub const SOLO: &[Player] = &[player(0.0, 0.0, 1.0)];
/// Two players on one part (a pair of trumpets, of fiddles).
pub const PAIR: &[Player] = &[player(0.0, 0.0, 1.0), player(-4.0, 12.0, 0.85)];
/// A string section: three desks, a few cents and a few tens of milliseconds apart.
pub const STRINGS: &[Player] = &[player(0.0, 0.0, 1.0), player(-6.0, 14.0, 0.9), player(5.0, 27.0, 0.8)];
/// A brass section: three players, tighter in time than strings.
pub const BRASS: &[Player] = &[player(0.0, 0.0, 1.0), player(4.0, 9.0, 0.85), player(-5.0, 17.0, 0.75)];
/// A reed section.
pub const REEDS: &[Player] = &[player(0.0, 0.0, 1.0), player(-5.0, 11.0, 0.85), player(4.0, 20.0, 0.75)];

/// How a moved layer plays: its voice, its players, how long a note rings past its length (the cap is the length
/// plus this), its level against today's sound (measured per layer, so the band's balance stays as today's), and
/// the technique the part implies.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub voice: &'static str,
    pub players: &'static [Player],
    pub ring: f64,
    pub level: f64,
    pub how: How,
}

/// The way the part plays its notes, as the part already implies it (today's sound did the same thing its own way).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// As the instrument is usually played.
    Plain,
    /// A plucked string as given (fingers, a pick, a slap).
    Pluck(Technique),
    /// A palm-muted pick (a rock guitar's chug).
    Muted,
    /// Bowed (a contrabass's short notes are plucked otherwise).
    Arco,
    /// Stopped dead at the note's end (a ska guitar's choked upstroke).
    Choked,
    /// A bowed string's short, bouncing note (today's chops and spiccato strings).
    Spiccato,
    /// A bowed string plucked.
    Pizzicato,
    /// A bowed string's tremolo.
    Tremolo,
    /// An accordion on the given register.
    Reeds(Register),
}

/// The velocity every moved note is played at: the note cache keeps one note per velocity, and a band part's
/// strengths vary from note to note, so each note is played at this one and scaled to its strength (as the mambo's
/// and the hot jazz band's voices always were). Three velocities cost a third more render time than the +25% speed
/// limit allows on the string themes.
const VEL: f64 = 0.8;

/// An accent on the part's loudest strokes (a pattern's `X`).
const ACCENT_FROM: f64 = 0.95;
const ACCENT: f64 = 0.5;

/// The notes `notes` (a chord when more than one: a power chord's root, fifth and octave) of `part`, held `dur`
/// seconds at strength `vel`: through the fighter's Voice Engine 2 instrument under Composed, otherwise `today()`
/// (today's sound, so Classic never changes). A note the voice refuses falls back to `today()` too: a render never
/// stops for it.
pub fn play(
    ctx: &MusicCtx,
    part: &Part,
    notes: &[i32],
    dur: f64,
    vel: f64,
    today: impl FnOnce() -> Vec<f64>,
) -> Vec<f64> {
    if notes.is_empty() || ctx.engine2_of(part.voice).is_none() {
        return today();
    }
    match moved(ctx, part, notes, dur, vel) {
        Some(x) => x,
        None => today(),
    }
}

fn moved(ctx: &MusicCtx, part: &Part, notes: &[i32], dur: f64, vel: f64) -> Option<Vec<f64>> {
    let vq = VEL;
    let dur = round_nd(dur.max(0.02), 3);
    let cap = round_nd(dur + part.ring, 2);
    // the first player's notes, played; the others the same notes a little off in time, tuning and level
    let mut first: Vec<f64> = Vec::new();
    for &m in notes {
        let mut play = Play::plain(f64::from(m), dur, vq);
        play.together = notes.len().min(8) as u8;
        if vel >= ACCENT_FROM {
            play.accent = ACCENT;
        }
        match part.how {
            How::Plain => {}
            How::Pluck(t) => play.technique = t,
            How::Muted => {
                play.technique = Technique::Picked;
                play.mute = Mute::Muted;
            }
            How::Arco => play.technique = Technique::Arco,
            How::Choked => {
                play.technique = Technique::Picked;
                play.mute = Mute::Choked;
            }
            How::Spiccato => play.technique = Technique::Spiccato,
            How::Pizzicato => play.technique = Technique::Pizzicato,
            How::Tremolo => play.technique = Technique::Tremolo,
            How::Reeds(r) => play.register = Some(r),
        }
        let x = ctx.note_played(part.voice, &play, cap).ok()?;
        if first.len() < x.len() {
            first.resize(x.len(), 0.0);
        }
        for (o, v) in first.iter_mut().zip(x.iter()) {
            *o += v;
        }
    }
    let norm = part.players.iter().map(|p| p.level * p.level).sum::<f64>().sqrt();
    let scale = part.level * vel / vq / norm.max(1e-9);
    let mut out: Vec<f64> = Vec::new();
    for p in part.players {
        let at = (p.ms / 1000.0 * SRF) as usize;
        let x = detuned(&first, p.cents);
        if out.len() < at + x.len() {
            out.resize(at + x.len(), 0.0);
        }
        for (o, v) in out[at..].iter_mut().zip(&x) {
            *o += v * p.level * scale;
        }
    }
    Some(out)
}

/// `x` played `cents` sharp (flat when negative): read faster or slower, between its samples by a straight line.
fn detuned(x: &[f64], cents: f64) -> Vec<f64> {
    if cents == 0.0 || x.len() < 2 {
        return x.to_vec();
    }
    let rate = dmath::exp(cents / 1200.0 * std::f64::consts::LN_2);
    let n = ((x.len() - 1) as f64 / rate) as usize;
    (0..n)
        .map(|i| {
            let at = i as f64 * rate;
            let k = at as usize;
            let f = at - k as f64;
            let b = x.get(k + 1).copied().unwrap_or(0.0);
            x[k] * (1.0 - f) + b * f
        })
        .collect()
}

/// A layer instrument playing `f(ctx, note, seconds, velocity)` each stroke (for the themes whose own layer helper
/// takes an instrument).
pub fn instrument(f: fn(&MusicCtx, i32, f64, f64) -> Vec<f64>) -> Arc<dyn Instrument> {
    Arc::new(super::balkan_fire::layers::Play(f))
}

/// `x` times `vel`.
pub fn times(x: Vec<f64>, vel: f64) -> Vec<f64> {
    super::balkan_fire::layers::scaled(x, vel)
}

/// A light room of `length` seconds, `under` LU under the band, nothing under `hp` Hz.
const fn room(length: f64, under: f64, hp: f64) -> Home {
    Home { length, under, hp }
}

/// A small club: short and close (the jazz themes, a bar band).
pub const CLUB: Home = room(0.8, 17.0, 250.0);
/// A dance hall: a little longer, warm (the Latin and folk dances).
pub const DANCE_HALL: Home = room(1.2, 16.0, 250.0);
/// A concert hall: the orchestra's, longer and fuller, still well under the dry sound.
pub const HALL: Home = room(1.9, 15.0, 220.0);
/// A stadium: long and bright, kept far under (the big rock themes).
pub const STADIUM: Home = room(2.2, 17.0, 300.0);
/// A street or a tent: a short slap off the walls (the parades, the open-air bands).
pub const STREET: Home = room(0.6, 18.0, 300.0);
/// A rock room: short and tight, so a fast riff stays clear.
pub const GARAGE: Home = room(0.7, 18.0, 300.0);
/// A church: the longest (the gothic choir's).
pub const CHURCH: Home = room(2.4, 15.0, 250.0);

/// A rock guitar's rig: the electric's high-gain amp, no room or width of its own (the theme's room is shared).
pub const AMP: Space = Space {
    width: 0.0,
    tilt: 0.0,
    home: None,
    amp: Some(Amp::HIGH_GAIN),
};

/// A band bass guitar's rig: the bass guitar's amp.
pub const BASS_AMP: Space = Space {
    width: 0.0,
    tilt: 0.0,
    home: None,
    amp: Some(Amp::BASS_GRIT),
};

#[cfg(test)]
mod tests {
    use super::*;

    /// A section's players differ in time, tuning and level; none is a copy of another.
    #[test]
    fn a_sections_players_are_not_copies() {
        for section in [PAIR, STRINGS, BRASS, REEDS] {
            for (i, a) in section.iter().enumerate() {
                for b in &section[i + 1..] {
                    assert!(a.cents != b.cents && a.ms != b.ms, "{a:?} {b:?}");
                }
                assert!(a.cents.abs() <= 8.0 && a.ms <= 30.0 && a.level <= 1.0);
            }
        }
    }

    /// A detuned player reads the note faster when sharp: 1200 cents is an octave (half as long, every other
    /// sample); none is the note itself.
    #[test]
    fn a_detuned_player_reads_the_note_at_its_pitch() {
        let x: Vec<f64> = (0..1001).map(f64::from).collect();
        assert_eq!(detuned(&x, 0.0), x);
        let up = detuned(&x, 1200.0);
        assert_eq!(up.len(), 500);
        for (i, v) in up.iter().enumerate() {
            assert!((v - 2.0 * i as f64).abs() < 1e-9, "{i} {v}");
        }
        let flat = detuned(&x, -5.0);
        assert!(flat.len() > x.len() && flat.len() < x.len() + 4);
        assert!(flat.iter().zip(&x).all(|(a, b)| a <= b));
    }

    /// Every room is light: under the band by 15 LU or more, nothing under 200 Hz, at most 2.4 s.
    #[test]
    fn every_room_is_light() {
        for r in [CLUB, DANCE_HALL, HALL, STADIUM, STREET, GARAGE, CHURCH] {
            assert!(r.under >= 15.0 && r.hp >= 200.0 && r.length <= 2.4, "{r:?}");
        }
    }
}
