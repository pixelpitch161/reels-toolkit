//! What a finished Bar Fight soundtrack sounds like where it has to (design `r09-sound.md` 3.5 of the better version):
//! measured on the samples of the video, after everything. The render's checks read it
//! (`bf_export::checks::bar`), and `ballfight sound` prints it.
//!
//! In a turn-based fight the blow is the event, so what is measured is the blow: how far it steps out of the breath
//! before it, how far the shooter's own instrument stands over everything else in it, whether the K.O. is the loudest
//! moment of all, and whether two attacks sound alike.

use bf_barfight::Match;
use bf_core::dmath;
use bf_core::fightfile::FightFile;
use bf_sound::dsp::{self, FilterKind, butter_sos};
use bf_sound::master::Soundtrack;
use bf_sound::polish::MEET;
use bf_sound::polish::blows::{KIT, SPEAKS, STRIKES};
use bf_sound::{SRF, heard};

use crate::bar_soundtrack::{BarSound, bar_fighter_buses};
use crate::composer2::idiom;
use crate::error::ContentError;

/// How long the loudest moment is measured over, seconds: BS.1770's own block.
const MOMENT: f64 = 0.4;
/// The blow of the K.O. and a moment that overlaps it are one and the same moment.
const APART: f64 = 0.45;
/// Under this it is as good as silent, LUFS.
const SILENT: f64 = -40.0;
/// How long the start and the end of the fight are that are weighed against each other, seconds.
const STRETCH: f64 = 15.0;
/// How much of two strikes is compared, seconds.
pub(crate) const ALIKE: f64 = 0.4;

/// One turn's blow as it came out.
#[derive(Clone, Debug, PartialEq)]
pub struct TurnHeard {
    /// The turn's number.
    pub n: u32,
    /// Whether a special is fired in it, and whether its shot makes the K.O.
    pub special: bool,
    pub ko: bool,
    /// Whether its call sounds on through the breath, on purpose.
    pub through: bool,
    /// How loud the eighth before the blow is, and the blow over its first eighth, LUFS.
    pub breath: f64,
    pub blow: f64,
    /// How far the shooter's strike stands over everything else of the blow where the ear tells instruments apart, dB (of
    /// the K.O. both sides' strikes); `None` where no strike sounds, and for a drummer, whose strike is one drum more.
    pub lead: Option<f64>,
}

impl TurnHeard {
    /// How far the blow steps out of its breath, dB.
    pub fn step(&self) -> f64 {
        self.blow - self.breath
    }
}

/// The two attacks of the match whose strikes are the most alike.
#[derive(Clone, Debug, PartialEq)]
pub struct Alike {
    /// The numbers of the turns that fire them.
    pub turns: [u32; 2],
    /// How far their first [`ALIKE`] seconds are the same sound: 1 is the same samples.
    pub by: f64,
}

/// What the checks read of a finished soundtrack.
#[derive(Clone, Debug, PartialEq)]
pub struct BarHeard {
    /// The loudness, LUFS, and the true peak, dB.
    pub lufs: f64,
    pub peak: f64,
    /// How far each side stands over the band where its turns play plain groove, dB, with half of what its lows add on
    /// full-range speakers, as the master weighs it ([`bf_sound::polish::MEET`]); `None` for a side with none.
    pub over_band: [Option<f64>; 2],
    /// Every turn that fires something.
    pub turns: Vec<TurnHeard>,
    /// The first second, LUFS: what a phone hears of the video first.
    pub first_second: f64,
    /// How far the K.O.'s loudest [`MOMENT`] stands over every other one's, dB.
    pub ko_over: f64,
    /// The longest stretch that is as good as silent, seconds.
    pub silence: f64,
    /// How much louder the last [`STRETCH`] seconds before the K.O. are than the first ones, dB; `None` where the fight
    /// is too short to have both.
    pub rise: Option<f64>,
    pub alike: Option<Alike>,
}

/// The loudness of stretches of a sound, summed up beforehand so that asking is quick.
struct Loud(Vec<f64>);

impl Loud {
    fn of(x: &[[f64; 2]]) -> Loud {
        let mut sum = 0.0;
        let mut all = Vec::with_capacity(x.len() + 1);
        all.push(0.0);
        for f in heard::k_weight(x) {
            sum += f[0] * f[0] + f[1] * f[1];
            all.push(sum);
        }
        Loud(all)
    }

    /// The loudness from `from` to `to` seconds, LUFS.
    fn lufs(&self, from: f64, to: f64) -> f64 {
        let at = |t: f64| ((t.max(0.0) * SRF).round() as usize).min(self.0.len() - 1);
        let (a, b) = (at(from), at(to));
        -0.691 + 10.0 * dmath::log10((self.0[b] - self.0[a]).max(0.0) / b.saturating_sub(a).max(1) as f64 + 1e-12)
    }
}

/// The sum of `x . y`.
fn inner(x: &[[f64; 2]], y: &[[f64; 2]]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a[0] * b[0] + a[1] * b[1]).sum()
}

/// How far `x` and `y` are the same sound: 1 is the same samples, however loud.
pub(crate) fn same(x: &[[f64; 2]], y: &[[f64; 2]]) -> f64 {
    inner(x, y).abs() / (inner(x, x) * inner(y, y)).sqrt()
}

/// How the soundtrack `st` of the match `m` under `ff` came out.
///
/// # Errors
/// As [`bar_fighter_buses`]; or the match has no K.O.
pub fn bar_heard(m: &Match, ff: &FightFile, st: &Soundtrack) -> Result<BarHeard, ContentError> {
    let buses = bar_fighter_buses(ff)?;
    let sound = BarSound::of(m)?;
    let score = &sound.score;
    let (ko, eighth) = (sound.show.t_ko, score.bar / 8.0);
    let loud = Loud::of(&st.master);
    let speech = |x: &[[f64; 2]]| dsp::sosfilt_stereo(&butter_sos(FilterKind::Bp, &[SPEAKS.0, SPEAKS.1], 2, SRF), x);
    let all = speech(&st.master);
    let strikes = STRIKES.map(|bus| st.stems.get(bus).map_or(vec![[0.0; 2]; all.len()], |x| speech(x)));
    // the shooter's strike over the rest of the sound in the first `long` seconds of the blow that lands at `t`
    let lead = |sides: [bool; 2], t: f64, long: f64| -> Option<f64> {
        let mut own = vec![[0.0; 2]; heard::span(&all, t, t + long).len()];
        for x in strikes.iter().zip(sides).filter(|(_, on)| *on).map(|(x, _)| x) {
            for (o, f) in own.iter_mut().zip(heard::span(x, t, t + long)) {
                (o[0], o[1]) = (o[0] + f[0], o[1] + f[1]);
            }
        }
        let whole = heard::span(&all, t, t + long);
        let mine = inner(&own, &own);
        let rest: f64 = whole
            .iter()
            .zip(&own)
            .map(|(w, o)| [w[0] - o[0], w[1] - o[1]])
            .map(|d| d[0] * d[0] + d[1] * d[1])
            .sum();
        (mine > 1e-9 * own.len() as f64).then(|| 10.0 * dmath::log10(mine / rest.max(1e-12)))
    };
    // a drummer's strike is a drum among the blow's drums: no ear tells the two apart, and it need not
    let drummer = [0, 1].map(|k| {
        idiom::sheet(&m.names[k])
            .and_then(|s| s.kit())
            .is_some_and(|kit| !kit.tuned)
    });
    let mut turns = Vec::new();
    // each attack's first strike, cut out
    let mut cut: Vec<(u32, bf_barfight::cues::Shown, &[[f64; 2]])> = Vec::new();
    for ((t, turn), call) in score.turns.iter().zip(&m.turns).zip(&sound.calls) {
        let Some(level) = t.level else { continue };
        let one = t.hit_bar() as f64 * score.bar;
        let side = usize::from(t.side);
        // (a ball's glass and a dome's falls a sixteenth after the blow; both sides strike the K.O.)
        let glass = t
            .blows
            .iter()
            .any(|b| (b.pops > 0 || b.dome) && (b.t - one).abs() < 1e-6);
        let long = if glass { eighth / 2.0 } else { eighth };
        let struck = [0, 1].map(|k| k == side || score.is_ko(one));
        turns.push(TurnHeard {
            n: turn.n,
            special: level > 0,
            ko: score
                .ko
                .is_some_and(|(at, _)| at > one - eighth && at < one + score.bar - eighth / 2.0),
            through: t.through,
            breath: loud.lufs(one - eighth, one),
            blow: loud.lufs(one, one + eighth),
            lead: if drummer[side] { None } else { lead(struck, one, long) },
        });
        if let Some(call) = call
            && !cut.iter().any(|(_, shown, _)| *shown == call.shown)
            && let Some(x) = st.stems.get(STRIKES[usize::from(t.side)])
        {
            let x = heard::span(x, one, one + ALIKE);
            if inner(x, x) > 0.0 {
                cut.push((turn.n, call.shown, x));
            }
        }
    }
    let mut alike: Option<Alike> = None;
    for (i, (n, _, x)) in cut.iter().enumerate() {
        for (o, _, y) in &cut[i + 1..] {
            let by = same(x, y);
            if alike.as_ref().is_none_or(|a| by > a.by) {
                alike = Some(Alike { turns: [*n, *o], by });
            }
        }
    }
    let len = st.master.len() as f64 / SRF;
    let steps = |step: f64, long: f64| (0..((len - long) / step).max(0.0) as usize).map(move |i| i as f64 * step);
    let moment = |t: f64| loud.lufs(t, t + MOMENT);
    let loudest = |all: &mut dyn Iterator<Item = f64>| all.map(moment).fold(f64::NEG_INFINITY, f64::max);
    let other = loudest(&mut steps(0.05, MOMENT).filter(|t| (t - ko).abs() > APART));
    let own = loudest(&mut [-0.01, 0.0, 0.01, 0.02, 0.05].iter().map(|d| ko + d));
    let mut run = 0.0;
    let mut silence: f64 = 0.0;
    for t in steps(0.01, 0.05) {
        run = if loud.lufs(t, t + 0.05) < SILENT {
            run + 0.01
        } else {
            0.0
        };
        silence = silence.max(run);
    }
    let from = sound.show.grid.t_fight;
    let mut band = vec![[0.0; 2]; st.master.len()];
    for (name, x) in &st.stems {
        let laid_on = name == KIT || STRIKES.contains(&name.as_str());
        if name != "solo" && !laid_on && !buses.contains(name) {
            for (b, f) in band.iter_mut().zip(x) {
                b[0] += f[0];
                b[1] += f[1];
            }
        }
    }
    let grooves = score.grooves();
    let groove = |x: &[[f64; 2]]| -> Vec<[f64; 2]> {
        let of = grooves.iter().flat_map(|&(a, b)| heard::span(x, a, b));
        of.copied().collect()
    };
    let band = groove(&band);
    let over_band = [0, 1].map(|k| {
        let own = groove(st.stems.get(&buses[k])?);
        let lows = heard::low_lift(&own, 0.0, f64::INFINITY)?.max(0.0);
        Some(heard::over_band(&own, &band, 0.0, f64::INFINITY)? + MEET * lows)
    });
    Ok(BarHeard {
        lufs: heard::integrated(&st.master),
        peak: heard::db(heard::true_peak(&st.master)),
        over_band,
        turns,
        first_second: loud.lufs(0.0, 1.0),
        ko_over: own - other,
        silence,
        rise: (ko - from >= 2.0 * STRETCH).then(|| loud.lufs(ko - STRETCH, ko) - loud.lufs(from, from + STRETCH)),
        alike,
    })
}
