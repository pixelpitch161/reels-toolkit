//! ACOUSTIC's second form (`bf_sim::brain::acoustic`), heard. He plays with his bare thumb over the neck, a few middle strings at a time, for he has
//! lost his pick; the moment he has it again he plays all six strings, hard, by the bridge ([`technique`]). One sound says where the pick is, and
//! nothing else ever makes it: TOCK.
//!
//! Broken things go down in pitch, never up. Nobody says a word: whoever looks about, shakes his head or
//! points gets a short note of his own instrument for each move of it. SMASH HIT is a crack, the box and the song's chord sagging; each price has its
//! own strings. JUST TUNING is a note of the ENEMY's, wound up, let down and tuned until it stops beating. PRESS F is a true F, dead under the barre
//! first and then clean. LOST PICK has the longest silence of the fight in it, and after it one real strum.
//!
//! Everything of this form is placed after the band and the tunes have made room for it ([`AcousticSound::hush`]), what comes after the K.O. once the
//! last bars are in the mix.

use bf_core::event::Event;
use bf_core::py::round_nd;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError, Samples};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::{Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Technique};

use super::super::ending::{self, Ending};
use super::{AcousticSound, OPEN, bad, bass_pair, strum_shape, wood};

/// How loud a note of the written tune is on his bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.075;
const EAR: f64 = 0.15;
/// The most one of his own sounds may peak at on its bus.
const PEAK: f64 = 0.8;
/// The level of wood, glass and wire against the strings.
const FX: f64 = 0.55;

/// How a string is plucked.
#[derive(Clone, Copy)]
struct Hand {
    how: Technique,
    at: f64,
    mute: Mute,
}

/// Without the pick: the thumb, over the neck.
const THUMB: Hand = Hand {
    how: Technique::Thumb,
    at: 0.4,
    mute: Mute::Open,
};
/// The palm on the strings.
const MUTED: Hand = Hand {
    how: Technique::Thumb,
    at: 0.35,
    mute: Mute::Muted,
};
/// With the pick, by the bridge.
const PICK: Hand = Hand {
    how: Technique::Picked,
    at: 0.09,
    mute: Mute::Open,
};
/// A finger comes down on a string.
const HAMMER: Hand = Hand {
    how: Technique::Tapped,
    at: 0.3,
    mute: Mute::Open,
};

/// The price tags whose strings have a sound of their own (`bf_sim::brain::acoustic::smash`).
const TWENTY: i64 = 0;
const GOLD: i64 = 2;
const NOT_MINE: i64 = 3;
const MUSEUM: i64 = 4;
const TOY: i64 = 5;
/// What falls out of them, by the recording's numbers.
const THINGS: [&str; 8] = [
    "dust_bunny",
    "keys",
    "sock",
    "gnome",
    "toaster",
    "sandwich",
    "glasses",
    "plant",
];

/// The band gives way from `a` to `z`, down to `to`, and takes `go` seconds to go and `back` to come back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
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

/// Everything on `mix` but the buses `but` gives way through `dips`.
fn hush(mix: &mut Mix, dips: &[Dip], but: &[&str]) {
    let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
    for name in names.iter().filter(|n| !but.contains(&n.as_str())) {
        let b = mix.gives_way(name);
        for d in dips.iter().filter(|d| d.z > d.a) {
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

/// Bus `name` from `a` to `z` as somebody in a box is heard outside it.
fn boxed(mix: &mut Mix, name: &str, a: f64, z: f64) {
    if z <= a || !mix.bus_names().contains(&name) {
        return;
    }
    let b = mix.bus_mut(name);
    let (i0, i1) = (
        ((a.max(0.0) * SRF) as usize).min(b.len()),
        ((z.max(0.0) * SRF) as usize).min(b.len()),
    );
    let fade = 0.04 * SRF;
    for c in 0..2 {
        let x: Vec<f64> = b[i0..i1].iter().map(|s| s[c]).collect();
        let low = synth::lp(&x, 480.0, FILTER_O);
        for (i, (s, l)) in b[i0..i1].iter_mut().zip(low).enumerate() {
            let k = (i as f64 / fade).min((i1 - i0 - i) as f64 / fade).clamp(0.0, 1.0);
            s[c] += (1.5 * l - s[c]) * k;
        }
    }
}

/// Where his sounds go.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    me: &'a AcousticSound,
    bus: String,
    pan: f64,
    beat: f64,
    /// Nothing new starts after this.
    end: f64,
}

impl Desk<'_, '_> {
    /// One string at pitch `m`, held `dur` seconds.
    fn string(&self, m: f64, dur: f64, vel: f64, hand: Hand, bend: Option<Bend>) -> Samples {
        let play = Play {
            technique: hand.how,
            position: Some(hand.at),
            mute: hand.mute,
            bend,
            ..Play::plain(m, round_nd(dur, 3), round_nd(vel, 2))
        };
        Ok(self
            .ctx
            .note_played(&self.ctx.cfg[self.me.k].pp, &play, round_nd(dur + 0.9, 2))?
            .to_vec())
    }

    /// Strings one after another, `spread` seconds apart, as loud together as one.
    fn strings(
        &self,
        ms: &[f64],
        spread: f64,
        dur: f64,
        vel: f64,
        hand: Hand,
        bend: impl Fn(usize) -> Option<Bend>,
    ) -> Samples {
        let mut out: Vec<f64> = Vec::new();
        for (j, &m) in ms.iter().enumerate() {
            let x = self.string(m, dur, vel * if j == 0 { 1.0 } else { 0.92 }, hand, bend(j))?;
            let i0 = (j as f64 * spread * SRF) as usize;
            if out.len() < i0 + x.len() {
                out.resize(i0 + x.len(), 0.0);
            }
            for (o, v) in out[i0..].iter_mut().zip(&x) {
                *o += v;
            }
        }
        Ok(out)
    }

    /// The song's chord at `t`: its shape on the guitar, six strings if he has them.
    fn chord(&self, t: f64) -> Result<Vec<f64>, MusicError> {
        let ch = strum_shape(self.ctx.harmony.chord_at(t.max(0.0)))?;
        Ok(AcousticSound::full_six(&ch).into_iter().map(f64::from).collect())
    }

    /// The chord's root on the low strings.
    fn root(&self, t: f64) -> Result<f64, MusicError> {
        Ok(f64::from(bass_pair(self.ctx.harmony.chord_at(t.max(0.0)))?.0))
    }

    /// The song's scale on the chord at `t` from its root over `low`: `[1, 2, 3, 4, 5, 6, 7, 8]`.
    fn scale(&self, t: f64, low: i32) -> Result<[f64; 8], MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t.max(0.0));
        let r = h.root_above(ch, low).map_err(bad)?;
        let mut s = [r, r + 2, r + 4, r + 5, r + 7, r + 9, r + 11, r + 12];
        let up = h.scale_notes(r, r + 11, Some(ch)).map_err(bad)?;
        if up.len() == 7 {
            s[..7].copy_from_slice(&up);
        }
        Ok(s.map(f64::from))
    }

    /// The enemy's scale at `t`, in the middle of its register.
    fn foe_scale(&self, t: f64) -> Result<[f64; 8], MusicError> {
        let (lo, hi) = self.ctx.voices[1 - self.me.k].register();
        self.scale(t, (lo + hi) / 2 - 8)
    }

    /// A note of the enemy's own instrument.
    fn foe(&self, m: f64, dur: f64, vel: f64) -> Samples {
        let play = Play::plain(m.round(), round_nd(dur, 3), round_nd(vel, 2));
        Ok(self
            .ctx
            .note_played(&self.ctx.cfg[1 - self.me.k].pp, &play, round_nd(dur + 0.3, 2))?
            .to_vec())
    }

    /// `x` on his bus at `t`, `gain` times as loud as a note of his tune.
    fn say(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        self.say_at(x, t, gain, self.pan);
    }

    fn say_at(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        let loud = loudest(&x, EAR);
        if t > self.end || loud < 1e-9 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let g = (gain * NOTE / loud).min(PEAK / peak);
        let bus = self.bus.clone();
        self.mix.place(&bus, &Sig::Mono(x), t, g, pan);
    }

    /// `x` on the shared effects at `t`, `gain` loud.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        self.fx_at(x, t, gain, self.pan);
    }

    fn fx_at(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.end {
            self.mix.place("fx", &Sig::Mono(x), t, FX * gain, pan);
        }
    }

    /// The pick lands on glass.
    fn tock(&mut self, t: f64) {
        self.fx(wood::tock(), t, 0.9);
    }

    /// It turns over twice from `a` to `z`: a tick each half turn.
    fn turns(&mut self, a: f64, z: f64) {
        for j in 0..4u32 {
            let t = a + (z - a) * (f64::from(j) + 0.6) / 4.4;
            self.fx(wood::tick(0.2, 31), t, 0.22);
        }
    }

    /// Somebody shakes his head: 5 and 1, short and low.
    fn no(&mut self, t: f64, foe: bool) -> Played {
        let half = 0.32 * self.beat;
        for (j, step) in [4usize, 0].into_iter().enumerate() {
            let at = t + j as f64 * half;
            let x = if foe {
                let s = self.foe_scale(t)?;
                self.foe(s[step] - 12.0 * f64::from(u8::from(s[step] > 66.0)), 0.5 * half, 0.8)?
            } else {
                self.string(self.scale(t, 43)?[step], 0.6 * half, 0.85, MUTED, None)?
            };
            self.say(x, at, 0.8);
        }
        Ok(())
    }

    /// The enemy points at the pick, three jabs `each` seconds apart: 5, 4, 2 of the scale, in the enemy's voice.
    fn jabs(&mut self, t: f64, each: f64) -> Played {
        let s = self.foe_scale(t)?;
        for (j, step) in [4usize, 3, 1].into_iter().enumerate() {
            let x = self.foe(s[step], 0.5 * each, 0.85)?;
            self.say_at(x, t + j as f64 * each, 1.0, -self.pan);
        }
        Ok(())
    }
}

/// How he plays a note of the written part at `t`: the pick is lost, or he has it.
fn technique(play: &Play, found: bool) -> Play {
    let plain = matches!(
        play.technique,
        Technique::Normal | Technique::Fingers | Technique::Nails | Technique::Picked | Technique::Thumb
    );
    let mut out = play.clone();
    if !plain {
        return out;
    }
    if found {
        out.technique = Technique::Picked;
        out.position = Some(out.position.unwrap_or(0.1).min(0.1));
        if out.mute == Mute::Muted {
            out.mute = Mute::Open;
        }
    } else {
        out.technique = if play.vel > 0.8 {
            Technique::Fingers
        } else {
            Technique::Thumb
        };
        out.position = Some(out.position.unwrap_or(0.4).max(0.32));
    }
    out
}

/// Whether a chord needs a barre: the ones a beginner leaves out.
fn needs_barre(ch: &str) -> bool {
    matches!(ch, "F" | "Bm") || !OPEN.iter().any(|(k, _)| *k == ch)
}

/// What he did in the fight, in order.
struct Mine<'a>(Vec<&'a Event>);

impl<'a> Mine<'a> {
    fn of(ctx: &'a MusicCtx, k: usize) -> Mine<'a> {
        let own = |e: &&Event| {
            e.who() == Some(k)
                && ["ag_", "agt_", "agf_", "agl_"].iter().any(|p| e.kind.starts_with(p))
                && e.kind != "ag_pose"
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

    /// The first `kind` from event `i` on that comes before the next `until`.
    fn next(&self, i: usize, kind: &str, until: &str) -> Option<&'a Event> {
        self.0[i + 1..]
            .iter()
            .take_while(|e| e.kind != until)
            .find(|e| e.kind == kind)
            .copied()
    }
}

impl AcousticSound {
    pub(super) fn second_form(&self, ctx: &MusicCtx) -> bool {
        ending::second_form(&ctx.rec.events, self.k)
    }

    /// When he has his pick again.
    fn found_at(&self, ctx: &MusicCtx) -> f64 {
        ctx.rec
            .events
            .iter()
            .find(|e| e.kind == "agl_strum" && e.who() == Some(self.k))
            .map_or(f64::INFINITY, |e| e.t)
    }

    fn desk<'a, 'b>(&'a self, ctx: &'a MusicCtx<'b>, mix: &'a mut Mix, end: f64) -> Desk<'a, 'b> {
        Desk {
            ctx,
            mix,
            me: self,
            bus: self.bus(ctx),
            pan: 0.7 * self.pan(),
            beat: ctx.show.grid.beat,
            end,
        }
    }

    /// A note of his written part: bare fingers until he has his pick.
    pub(super) fn written_form2(&self, ctx: &MusicCtx, play: &Play, cap: f64, t: f64) -> Option<Samples> {
        let pp = &ctx.cfg[self.k].pp;
        if !self.second_form(ctx) || ctx.engine2_of(pp).is_none() {
            return None;
        }
        let play = technique(play, t >= self.found_at(ctx) - 1e-6);
        Some(ctx.note_played(pp, &play, cap).map(|x| x.to_vec()))
    }

    /// The count-in: one strum with the pick, it goes up in the air, and TOCK, there it sits.
    pub(super) fn count_in_form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let t0 = ctx.show.grid.count[0].0;
        let mut d = self.desk(ctx, mix, f64::MAX);
        let beat = d.beat;
        let ch = d.chord(t0)?;
        let x = d.strings(&ch, 0.012, 1.8 * beat, 0.95, PICK, |_| None)?;
        d.say(wood::upto(x, 2.0 * beat, 0.04), t0, 1.5);
        d.turns(t0 + beat, t0 + 2.0 * beat);
        d.tock(t0 + 2.0 * beat);
        Ok(())
    }

    /// What gives way for him, and all he plays in the fight.
    pub(super) fn fight_form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = Mine::of(ctx, self.k);
        let beat = ctx.show.grid.beat;
        let t_ko = ctx.show.t_ko;
        let foe = ctx.bus_of(&ctx.show.names[1 - self.k]);
        for (i, e) in mine.0.iter().enumerate() {
            if e.kind == "agl_go" {
                let t0 = e.f(11);
                let end = mine.next(i, "agl_end", "agl_start").map_or(t_ko, |q| q.t);
                boxed(mix, &foe, t0 + 2.0 * beat, (t0 + 6.5 * beat).min(end).min(t_ko));
            }
        }
        let (dips, all) = AcousticSound::dips(&mine, beat, t_ko);
        hush(mix, &dips, &["fx"]);
        hush(mix, &all, &[]);
        let mut d = self.desk(ctx, mix, t_ko + 0.01);
        self.looks(&mut d)?;
        for i in 0..mine.0.len() {
            smash(&mut d, &mine, i)?;
            tuning(&mut d, &mine, i)?;
            press(&mut d, &mine, i)?;
            lost(&mut d, &mine, i)?;
        }
        Ok(())
    }

    /// The silences of the fight: those in which the effects go on, and those in which nothing does.
    fn dips(mine: &Mine, beat: f64, t_ko: f64) -> (Vec<Dip>, Vec<Dip>) {
        let (mut dips, mut all) = (Vec::new(), Vec::new());
        let mut dip = |a: f64, z: f64, to: f64, go: f64, back: f64| {
            dips.push(Dip {
                a,
                z: z.min(t_ko),
                to,
                go,
                back,
            });
        };
        for (i, e) in mine.0.iter().enumerate() {
            let t = e.t;
            match e.kind.as_str() {
                // that was nine thousand dollars
                "ag_smash" if e.i(3) == GOLD && e.i(6) != 0 => dip(t + 0.05, t + 0.6 * beat, 0.05, 0.05, 0.08),
                "agt_peg" if e.i(8) != 0 => {
                    let end = mine.next(i, "agt_end", "agt_go").map_or(t_ko, |q| q.t);
                    let ok = t + 3.0 * beat;
                    dip(t, (ok + 1.5 * beat).min(end), 0.28, 0.1, 0.1);
                    // (the two notes come together: one must hear them beat)
                    dip(ok - 0.3 * beat, (ok + 1.5 * beat).min(end), 0.4, 0.2, 0.1);
                }
                "agt_more" => {
                    let end = mine
                        .next(i, "agt_pling", "agt_go")
                        .or(mine.next(i, "agt_end", "agt_go"))
                        .map_or(t_ko, |q| q.t);
                    dip(t - 0.03, end, 0.06, 0.05, 0.05);
                }
                "agf_fall" => {
                    let end = mine.next(i, "agf_end", "agf_start").map_or(t_ko, |q| q.t);
                    let z = mine
                        .next(i, "agf_clean", "agf_start")
                        .map_or(end, |c| c.t + if c.i(3) != 0 { 1.4 } else { 0.8 } * beat);
                    dip(t, z.min(end), 0.03, 0.12, 0.25);
                }
                "agl_go" => {
                    let t0 = e.f(11);
                    let end = mine.next(i, "agl_end", "agl_start").map_or(t_ko, |q| q.t);
                    let at = |b: f64| (t0 + b * beat).min(end);
                    dip(at(2.0), at(6.4), 0.5, 0.1, 0.1);
                    dip(at(8.4), at(9.7), 0.3, 0.3, 0.1);
                    dip(at(12.0), at(14.95), 0.03, 0.01, 0.06);
                    all.push(Dip {
                        a: at(9.7),
                        z: at(12.0) - 0.004,
                        to: 0.0,
                        go: 0.06,
                        back: 0.004,
                    });
                }
                _ => {}
            }
        }
        (dips, all)
    }

    /// He looks left, right, left, and up (`pick/man.rs`), the bare thumb for the first time: 1 1 1 5, and the last one is bent up.
    fn looks(&self, d: &mut Desk) -> Played {
        let t = d.ctx.show.grid.t_fight + ending::FIRST_LOOK * d.beat;
        let s = d.scale(t, 48)?;
        for (j, step) in [0usize, 0, 0, 4].into_iter().enumerate() {
            let up = (j == 3).then_some(Bend {
                cents: 200.0,
                at: 0.08,
                over: 0.18,
            });
            let x = d.string(s[step], 0.3 * d.beat * if j == 3 { 3.0 } else { 1.0 }, 0.9, THUMB, up)?;
            d.say(x, t + 0.5 * j as f64 * d.beat, 1.3);
        }
        Ok(())
    }

    /// He lost: his strings go slack one after the other.
    pub(super) fn slack(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let t = ctx.show.t_hs;
        let mut d = self.desk(ctx, mix, f64::MAX);
        d.bus = "solo".into();
        let ch = d.chord(t)?;
        for (j, m) in ch.into_iter().rev().enumerate() {
            let down = Bend {
                cents: -500.0 - 60.0 * j as f64,
                at: 0.05,
                over: 0.5,
            };
            let x = d.string(m, 0.6, 0.85, THUMB, Some(down))?;
            d.say_at(x, t + 0.11 * j as f64, 1.2 - 0.08 * j as f64, 0.1 * (j as f64 - 2.5));
        }
        d.fx(wood::crack(77), t, 1.0);
        for j in 0..3 {
            d.fx(wood::splinter(81 + j), t + 0.35 + 0.24 * j as f64, 0.5);
        }
        Ok(())
    }

    /// After the K.O., over whatever the winner plays.
    pub(super) fn after_form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let e = Ending::of(ctx.show, &ctx.rec.events, self.k);
        let beat = e.beat;
        if !e.won {
            let mut d = self.desk(ctx, mix, f64::MAX);
            d.bus = "solo".into();
            // up it goes, and it lands on the winner
            d.turns(e.hs, e.hs + ending::FLIES);
            d.tock(e.hs + ending::FLIES);
            // his broken neck points, on his own strings: one jab less every time
            for i in 0..ending::TRIES {
                let Some(t) = e.tries(i) else { break };
                let s = d.scale(t, 50)?;
                for (j, step) in [4usize, 3, 1].into_iter().skip(i).enumerate() {
                    let x = d.string(s[step], 0.4 * beat, 0.8, THUMB, None)?;
                    d.say(x, t + 0.5 * j as f64 * beat, 1.6);
                }
            }
            return Ok(());
        }
        let late = |b: f64| e.from + (b - ending::LATE) * beat;
        let mut dips = vec![
            Dip {
                a: e.at(ending::CHORD) - 0.06,
                z: e.at(ending::CHORD + 1.3),
                to: 0.2,
                go: 0.05,
                back: 0.3,
            },
            Dip {
                a: e.at(ending::SLIP),
                z: e.at(ending::TURN - 0.2),
                to: 0.05,
                go: 0.1,
                back: 0.3,
            },
        ];
        if !e.found {
            dips.push(Dip {
                a: late(ending::SEES - 0.7),
                z: late(ending::SEES + 1.2),
                to: 0.05,
                go: 0.2,
                back: 0.3,
            });
        }
        hush(mix, &dips, &[]);
        let mut d = self.desk(ctx, mix, f64::MAX);
        d.bus = "solo".into();
        if !e.found {
            // he looks left and right, and down on the floor
            let s = d.scale(late(0.0), 48)?;
            for (at, step) in ending::LOOKS.into_iter().chain([ending::BENDS]).zip([4usize, 2, 0]) {
                let x = d.string(s[step], 0.35 * beat, 0.85, THUMB, None)?;
                d.say(x, late(at), 1.2);
            }
            d.fx(wood::squeak(0.8 * beat, 1900.0, 1200.0, 61), late(ending::SLIDES), 0.12);
        }
        let t = e.at(ending::CHORD);
        let ch = d.chord(t)?;
        let x = d.strings(&ch, 0.04, 2.2 * beat, 0.95, PICK, |_| None)?;
        // (from fright he damps it)
        d.say(wood::upto(x, (ending::PLINK - ending::CHORD) * beat, 0.05), t, 2.1);
        d.turns(e.at(ending::SLIP), e.at(ending::PLINK));
        for (j, (at, g)) in [(0.0, 1.0), (0.11, 0.7), (0.19, 0.5), (0.245, 0.35)]
            .into_iter()
            .enumerate()
        {
            let t = e.at(ending::PLINK) + at;
            d.fx(wood::tick(1.0, 41 + j as u64), t, g);
            d.fx(wood::knock(0.6, 51 + j as u64), t, 0.3 * g);
        }
        for n in (0..60).take_while(|n| e.fits(*n)) {
            let t = e.at(ending::SHAKE + ending::EACH * n as f64);
            let seed = 200 + n as u64;
            d.fx_at(wood::knock(1.0, seed), t, 0.5, -0.2);
            d.fx_at(wood::knock(0.9, seed + 50), t + 0.12, 0.35, 0.2);
            let name = ending::THINGS.get(n).copied().unwrap_or("pick");
            if let Some(x) = wood::thing(name, seed) {
                d.fx(x, t + 0.47, 0.5);
            }
        }
        Ok(())
    }
}

/// SMASH HIT.
fn smash(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    let seed = 1000 + i as u64;
    match e.kind.as_str() {
        "ag_guitar" => {
            let (tag, long) = (e.i(4), e.i(6) != 0);
            let until = mine.next(i, "ag_smash", "ag_guitar").map_or(e.f(5), |q| q.t);
            if e.i(8) > 0 || tag == TOY {
                return Ok(());
            }
            let r = d.root(t)?;
            let x = d.string(r, 0.8 * beat, 0.7, THUMB, None)?;
            d.say(x, t, 0.6);
            if long && tag == GOLD {
                // in the mirror: the most beautiful chord of the fight, and it rings until he breaks it
                let at = t + 1.25 * beat;
                let ch = d.chord(at)?;
                let x = d.strings(&ch, 0.018, until - at, 0.8, Hand { at: 0.18, ..THUMB }, |_| None)?;
                d.say(wood::upto(x, until - at, 0.03), at, 1.3);
            } else if long && tag == MUSEUM {
                d.fx(wood::creak(0.9 * beat, 330.0, seed), t + 0.8 * beat, 0.35);
                let at = t + 2.0 * beat;
                let ch = d.chord(at)?;
                let x = d.strings(&ch, 0.03, 0.8 * beat, 0.6, THUMB, |_| None)?;
                d.say(synth::lp(&x, 700.0, FILTER_O), at, 0.8);
            }
        }
        "ag_smash" => {
            let (tag, hit) = (e.i(3), e.i(6) != 0);
            if !hit {
                // BOING: one slack string
                let n = (0.7 * SRF) as usize;
                let x = d.string(d.root(t)?, 0.6, 0.9, THUMB, None)?;
                let x = wood::glide(&x, n as f64 / SRF, |s| -150.0 + 40.0 * bf_core::dmath::sin(44.0 * s));
                d.say(x, t, 1.0);
                d.fx(wood::knock(0.9, seed), t, 0.4);
                return Ok(());
            }
            if tag == TOY {
                // a small thing has a small sound
                let x = d.string(64.0, 0.06, 0.6, MUTED, None)?;
                d.say(x, t, 0.35);
                d.fx(wood::tick(1.0, seed), t, 0.4);
                return Ok(());
            }
            d.fx(wood::crack(seed), t, if tag == TWENTY { 0.8 } else { 1.1 });
            // its neck gives way: every string sags at its own speed
            let ch = d.chord(t)?;
            let sag = |j: usize| {
                Some(Bend {
                    cents: -350.0 - 60.0 * ((j * 7 + i) % 6) as f64,
                    at: 0.02,
                    over: 0.26 + 0.03 * ((j * 5) % 6) as f64,
                })
            };
            let hold = if tag == TWENTY { 0.2 } else { 0.5 };
            let ms: Vec<f64> = ch
                .iter()
                .enumerate()
                .map(|(j, m)| {
                    if tag == TWENTY {
                        m + 0.25 * ((j * 3) % 5) as f64 / 2.0 - 0.25
                    } else {
                        *m
                    }
                })
                .collect();
            let x = d.strings(&ms, 0.002, hold, 0.95, THUMB, sag)?;
            let x = match tag {
                TWENTY => synth::bp(&x, 220.0, 1100.0, FILTER_O),
                MUSEUM => synth::lp(&x, 800.0, FILTER_O),
                _ => x,
            };
            d.say(wood::upto(x, 0.75, 0.2), t, 1.7);
        }
        "ag_drop" => {
            let what = e.i(3);
            let name = usize::try_from(what).ok().and_then(|i| THINGS.get(i));
            if let Some(x) = name.and_then(|n| wood::thing(n, seed)) {
                d.fx(x, t + 0.9 * beat, 0.55);
            }
            // (the picture shakes a head 1.1 beats after the blow)
            let blow = mine.0[..i].iter().rfind(|q| q.kind == "ag_smash").map_or(t, |q| q.t);
            d.no(blow + 1.15 * beat, e.i(8) != 0)?;
        }
        "ag_strum" => {
            let pick = e.i(7) != 0;
            let tag = mine.0[..i].iter().rfind(|q| q.kind == "ag_smash").map_or(1, |q| q.i(3));
            let ch = d.ctx.harmony.chord_at(t);
            let has_f = mine.0[..i].iter().any(|q| q.kind == "agf_clean" && q.i(3) != 0);
            if tag == NOT_MINE && !pick {
                // whose guitar was it? You hear it
                let s = d.foe_scale(t)?;
                let up = e.i(3) % 2 == 1;
                for (j, step) in (if up { [4usize, 2, 0] } else { [0usize, 2, 4] })
                    .into_iter()
                    .enumerate()
                {
                    let x = d.foe(s[step], 0.16 * beat, 0.8)?;
                    d.say(x, t + 0.035 * j as f64, 0.8);
                }
                return Ok(());
            }
            if !pick && !has_f && needs_barre(ch) {
                // he can't play that one: he knocks
                d.fx(wood::knock(0.85, seed), t, 0.7);
                d.fx(wood::splinter(seed + 1), t, 0.2);
                return Ok(());
            }
            let ms = d.chord(t)?;
            let mut ms = if pick {
                ms
            } else {
                ms[ms.len().min(5) - 3..ms.len().min(5)].to_vec()
            };
            if e.i(3) % 2 == 1 {
                ms.reverse();
            }
            let x = if pick {
                d.strings(&ms, 0.012, 0.8 * beat, 0.95, PICK, |_| None)?
            } else {
                d.strings(&ms, 0.02, 0.3 * beat, 0.8, THUMB, |_| None)?
            };
            d.say(x, t, if pick { 1.5 } else { 1.0 });
            // (a loose brace rattles)
            d.fx(wood::buzz(0.05, 190.0, seed), t + 0.01, 0.12);
        }
        "ag_say" => d.jabs(t, 0.5 * beat)?,
        "ag_grab" => d.fx(wood::squeak(0.13, 1500.0, 2900.0, seed), t, 0.3),
        "ag_sling" => {
            let secs = (e.f(8) - t).clamp(0.2, 1.6);
            let x = synth::whoosh(secs, 250.0, 2600.0, synth::WHOOSH_RISE, seed);
            d.fx(x, t, 0.22);
        }
        "ag_burst" => {
            let x = d.string(d.root(t)?, beat, 1.0, THUMB, None)?;
            d.say(x, t, 1.3);
            d.fx(wood::crack(seed + 7), t, 0.8);
            for (j, at) in [0.45, 0.95, 1.6].into_iter().enumerate() {
                d.fx(wood::splinter(seed + j as u64), t + at * beat, 0.45 - 0.1 * j as f64);
            }
        }
        "ag_off" if e.i(5) > 0 => {
            for j in 0..2 {
                d.fx(wood::splinter(seed + j), t + 0.4 * j as f64 * beat, 0.35);
            }
        }
        "ag_knock" => {
            d.turns(t, t + beat);
            d.tock(t + beat);
        }
        _ => {}
    }
    Ok(())
}

/// JUST TUNING: the note is the enemy's.
fn tuning(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    match e.kind.as_str() {
        "agt_peg" => {
            if e.i(8) == 0 {
                d.fx(wood::tick(0.6, 5), t, 0.4);
                return Ok(());
            }
            d.fx(wood::thock(), t, 0.9);
            // the guitar gives the note, a harmonic
            let home = d.scale(t, 52)?[0];
            let x = d.string(
                home,
                2.6 * beat,
                0.7,
                Hand {
                    how: Technique::Harmonic(2),
                    ..THUMB
                },
                None,
            )?;
            d.say(x, t + 0.35 * beat, 0.7);
        }
        "agt_crank" => {
            let which = e.i(3);
            // (from, to, how long the turn takes, how long the note is)
            let (a, z, turn, hold) = match which {
                0 => (0.0, 300.0, 0.45, 0.95),
                1 => (300.0, -300.0, 0.55, 0.95),
                2 => (-300.0, 0.0, 0.5, 1.6),
                _ => (0.0, 45.0, 0.9, 1.0),
            };
            let m = d.foe_scale(t)?[0];
            let raw = d.foe(m, 2.0 * hold * beat, 0.85)?;
            let secs = hold * beat;
            let bend = |s: f64| {
                let u = (s / (turn * beat)).clamp(0.0, 1.0);
                a + (z - a) * u * u * (3.0 - 2.0 * u)
            };
            let mut x = wood::glide(&raw, secs, bend);
            if which == 2 {
                // two notes come together, and one hears them beat: slower, slower, still
                let near = wood::glide(&raw, secs, |s| {
                    let u = (s / secs).clamp(0.0, 1.0);
                    bend(s) + 26.0 * (1.0 - u) * (1.0 - u)
                });
                for (o, v) in x.iter_mut().zip(near) {
                    *o = 0.6 * (*o + v);
                }
            } else if which == 0 {
                // wound up it is thin
                x = synth::hp(&x, 420.0, FILTER_O);
            }
            d.say_at(wood::upto(x, secs, 0.08), t, 1.1, -d.pan);
            d.fx(wood::ratchet(4, turn * beat, 300 + 10 * which.unsigned_abs()), t, 0.4);
        }
        // he stops, and thinks of one more
        "agt_more" => {
            let s = d.scale(t, 43)?;
            for (j, step) in [0usize, 4].into_iter().enumerate() {
                let x = d.string(s[step], 0.14, 0.85, MUTED, None)?;
                d.say(x, t + 0.12 + 0.4 * j as f64 * beat, 0.8);
            }
        }
        "agt_pling" => {
            d.fx(wood::snap(), t, 1.9);
            let x = d.string(
                d.scale(t, 64)?[0],
                0.5,
                1.0,
                Hand { at: 0.05, ..PICK },
                Some(Bend {
                    cents: -900.0,
                    at: 0.03,
                    over: 0.35,
                }),
            )?;
            d.say(x, t, 1.2);
            let x = d.string(d.root(t + beat)?, beat, 1.0, THUMB, None)?;
            d.say(x, t + beat, 1.1);
        }
        _ => {}
    }
    Ok(())
}

/// PRESS F: a true F, whatever the song is in (the band is hushed). On the six strings: F2 C3 F3 A3 C4 F4.
const F: [f64; 6] = [41.0, 48.0, 53.0, 57.0, 60.0, 65.0];
/// What the three fingers hold, by the recording's numbers: the middle finger A3, the ring finger C3, the little one F3.
const HELD: [f64; 3] = [57.0, 48.0, 53.0];

fn press(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    let seed = 2000 + i as u64;
    match e.kind.as_str() {
        "agf_finger" => {
            let m = HELD[(e.i(3).max(0) as usize).min(2)];
            let x = d.string(m, 0.45 * beat, 0.95, HAMMER, None)?;
            d.say(x, t, 0.8);
            d.fx(wood::knock(0.9, seed), t, 0.75);
        }
        "agf_fall" => d.fx(wood::knock(1.5, seed), t, 1.2),
        "agf_buzz" => {
            // the three that the fingers hold sound; the three the barre should hold are dead
            let x = d.strings(&[48.0, 53.0, 57.0], 0.022, 0.7 * beat, 0.85, THUMB, |_| None)?;
            d.say(x, t, 0.8);
            for (j, m) in [41.0, 60.0, 65.0].into_iter().enumerate() {
                let x = d.string(m, 0.08, 0.9, MUTED, None)?;
                d.say(x, t + 0.03 * j as f64, 0.5);
                let f = 440.0 * bf_core::dmath::pow(2.0, (m - 69.0) / 12.0);
                d.fx(wood::buzz(0.5, f, seed + j as u64), t + 0.03 * j as f64, 0.55);
            }
            d.fx(wood::drip(), t + 0.8 * beat, 0.35);
        }
        "agf_press" => {
            for (j, f) in [470.0, 400.0, 330.0].into_iter().enumerate() {
                d.fx(wood::creak(0.14, f, seed + j as u64), t + 0.16 * j as f64 * beat, 0.5);
            }
        }
        "agf_clean" => {
            let hand = if mine.0[..i].iter().any(|q| q.kind == "agl_strum") {
                PICK
            } else {
                Hand {
                    how: Technique::Nails,
                    at: 0.2,
                    mute: Mute::Open,
                }
            };
            let x = d.strings(&F, 0.022, 1.4 * beat, 1.0, hand, |_| None)?;
            d.say(wood::upto(x, 1.9 * beat, 0.3), t, 2.0);
            if e.i(3) != 0 {
                d.fx(wood::squeak(0.2, 900.0, 2600.0, seed), t + 0.02, 0.3);
            }
        }
        _ => {}
    }
    Ok(())
}

/// LOST PICK.
fn lost(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    let seed = 3000 + i as u64;
    match e.kind.as_str() {
        "agl_start" => {
            // the giant's thickest string: an octave below any guitar's
            let x = d.string(d.root(t)?, 1.6 * beat, 1.0, THUMB, None)?;
            let x = wood::glide(&x, 2.2 * beat, |_| -1200.0);
            d.say(x, t, 1.2);
            d.fx(synth::whoosh(beat, 120.0, 700.0, synth::WHOOSH_RISE, seed), t, 0.3);
        }
        "agl_in" => d.fx(wood::knock(1.7, seed), t, 1.3),
        "agl_shake" => {
            let which = e.i(3);
            d.fx_at(wood::knock(1.5, seed), t, 0.8, -0.35);
            d.fx_at(wood::knock(1.35, seed + 1), t + 0.13, 0.6, 0.35);
            // and all its strings hum along
            let ch = d.chord(t)?;
            let x = d.strings(&ch, 0.004, 0.6 * beat, 0.4, THUMB, |_| None)?;
            d.say(x, t, 0.4);
            // (a sock makes no sound at all)
            if let Some(x) = wood::thing(["coin", "sock", "pick"][(which.max(0) as usize).min(2)], seed) {
                d.fx(x, t + 0.8 * beat, 0.6);
            }
            if which == 2 {
                d.no(t + 0.5 * beat, false)?;
            }
        }
        "agl_slap" => {
            d.fx(wood::knock(2.0, seed), t, 1.8);
            d.fx(wood::knock(1.0, seed + 1), t, 0.9);
            d.fx(wood::pour(2.2 * beat, seed), t + 0.03, 1.0);
            // his shoulders sink
            let down = Bend {
                cents: -500.0,
                at: 0.1,
                over: 0.45,
            };
            let at = t + 2.0 * beat;
            if mine.next(i, "agl_red", "agl_end").is_some_and(|q| q.t > at) {
                let x = d.string(d.root(at)?, 0.8, 0.8, THUMB, Some(down))?;
                d.say(x, at, 0.8);
            }
        }
        "agl_red" => d.fx(wood::squeak(0.42 * beat, 2300.0, 1300.0, seed), t, 0.16),
        "agl_tock" => d.tock(t),
        // `OH.` has no sound. This is the first thing one hears again:
        "agl_strum" => {
            let ch = d.chord(t)?;
            let x = d.strings(&ch, 0.06, 2.6 * beat, 1.0, PICK, |_| None)?;
            d.say(x, t, 2.2);
        }
        "agl_wave" => {
            let j = e.i(3).clamp(0, 5) as usize;
            let ch = d.chord(t)?;
            let x = d.string(ch[j.min(ch.len() - 1)], 0.5 * beat, 1.0, PICK, None)?;
            d.say(x, t, 1.3);
            d.fx(wood::pour(0.12, seed), t, 0.5);
        }
        "agl_end" if e.i(3) != 0 => {
            // home, low
            let r = d.root(t)?;
            let x = d.strings(&[r, r + 7.0, r + 12.0], 0.008, 1.2 * beat, 1.0, PICK, |_| None)?;
            d.say(x, t, 1.5);
            d.fx(wood::knock(1.3, seed), t, 0.9);
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_silence_is_a_silence_and_the_band_is_back() {
        let d = Dip {
            a: 10.0,
            z: 11.0,
            to: 0.0,
            go: 0.1,
            back: 0.05,
        };
        for (t, g) in [
            (9.9, 1.0),
            (10.05, 0.5),
            (10.5, 0.0),
            (11.0, 0.0),
            (11.025, 0.5),
            (11.1, 1.0),
        ] {
            assert!((d.gain(t) - g).abs() < 1e-9, "{t}: {}", d.gain(t));
        }
    }

    #[test]
    fn he_plays_with_bare_fingers_until_he_has_his_pick() {
        let play = Play::plain(60.0, 0.4, 0.7);
        let (before, after) = (technique(&play, false), technique(&play, true));
        assert_eq!(before.technique, Technique::Thumb);
        assert_eq!(after.technique, Technique::Picked);
        assert!(before.position > Some(0.3) && after.position < Some(0.15));
        // what the string itself does stays
        let slide = Play {
            technique: Technique::Hammer,
            ..play
        };
        assert_eq!(technique(&slide, true), slide);
    }

    #[test]
    fn a_beginner_leaves_the_barre_chords_out() {
        assert!(["F", "Bm", "Bb", "Fm", "C#m"].iter().all(|c| needs_barre(c)));
        assert!(!["C", "G", "Am", "D7", "E"].iter().any(|c| needs_barre(c)));
    }
}
