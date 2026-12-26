//! Bar Fight's blows in the master (design `r09-sound.md` 3.2, 3.3 and 3.7 of the better version). In a turn-based
//! fight the blow is the event, and a mix that is evened out makes it as loud as the groove around it. So the blows
//! do not go through the evening-out at all: the band and the two sides' tunes are mastered as in boxing up to and
//! with [`super::hold_balance`] (the *bed*), and then, over it:
//!
//! 1. the bed is ridden by hand ([`Ride`]): the band leans into the blow, gives way under it, and the last turns are
//!    louder than the first;
//! 2. a breath is held where the score says so ([`Hush`]): nothing over a set loudness, room included;
//! 3. every blow is laid on ([`LateHit`]): its kit and its strike (the shooter's own instrument, on a bus of its own,
//!    [`STRIKES`]) at the gains that make the finished video's first [`FIRST`] seconds of the blow as loud as its
//!    weight asks, with the strike [`LEAD`] dB over everything else where the ear tells instruments apart
//!    ([`SPEAKS`]). A few rounds through the loudness and the limiter find what the limiter takes and give it back.
//!
//! Nothing here runs in Boxing or Stage Dive: they have no [`Late`].

use std::collections::BTreeMap;

use bf_core::dmath;

use super::{Plan, Stereo, add, fold, limit, loud, room};
use crate::dsp::{self, FilterKind, butter_sos};
use crate::music::blow;
use crate::{SRF, heard};

/// The bus of the band's side of a blow: kick, snare, boom, cymbal, glass.
pub const KIT: &str = "blow";
/// The buses of the two sides' strikes, side A's first: the shooter's own notes at the instant of the blow.
pub const STRIKES: [&str; 2] = ["strike_a", "strike_b"];

/// How much of a blow its loudness is measured over: the hit itself, before the groove is back.
pub const FIRST: f64 = 0.18;
/// How far the strike stands over everything else of the blow in [`SPEAKS`], dB.
pub const LEAD: f64 = 3.0;
/// The same in a blow that is held: drums die away, the instruments are what holds it.
const LEAD_HELD: f64 = 8.0;
/// Where the ear tells one instrument from another, Hz.
pub const SPEAKS: (f64, f64) = (300.0, 3000.0);
/// How long the strike has to stand out at the most: an eighth at a middling tempo.
const HOLD: f64 = 0.25;
/// The most of the blow the strike may be, and the least the kit may be, dB under the whole: the blow is a hit with
/// a voice, not a loud note.
const STRIKE_MOST: f64 = -2.5;
const KIT_LEAST: f64 = -6.0;
/// The longest stretch a sound that stands alone or a blow that is held is measured over, seconds.
const ALONE: f64 = 0.4;
/// The longest a sound of a second act is looked at for its loudest moment, seconds.
const ACTS: f64 = 2.0;
/// Where a sound alone has a kit part and a strike, the kit lies this far under the strike, dB.
const UNDER_ALONE: f64 = -3.0;
/// How much of a stretch its loudness is measured over, seconds: a note, not a click.
const BLOCK: f64 = 0.2;
/// How long a ride takes to move, seconds: a step of half a wave clicks, this does not.
const EASE: f64 = 0.008;
/// How long the notes before a [`Hush`] take to let go, seconds: so much of its start is not measured. A stroke that falls
/// on the start of one is under it only where the hush starts so much sooner.
pub const LETS_GO: f64 = 2.0 * EASE;
/// How often the sides are put in their place over the band and the bed is held down again.
const HOLDS: usize = 2;
/// How often the blows are laid on, mastered and measured before the last time.
const ROUNDS: usize = 4;
/// How much of what a round missed the next one gives back, and the most it may add up to, dB.
const GIVE: f64 = 0.85;
const MOST: f64 = 6.0;
/// How hard the instruments of a held blow are pressed together ([`blow::press`]): the peaks of brass would keep it from
/// being as loud as it is to be.
const PRESSED: f64 = 3.0;
/// What the blow bus sends to the room.
const KIT_SEND: f64 = 0.1;

/// What comes through a wall ([`Late::walls`]): the lows up to here, Hz; and how long the bed takes to go behind it, seconds
/// (it is back at once).
const WALL: f64 = 420.0;
const GOES: f64 = 0.12;

/// What a [`Ride`] moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// The band.
    Band,
    /// Both sides' tunes.
    Sides,
    /// Everything of the bed, the room with it.
    All,
}

/// A stretch the bed plays louder or softer in. Rides over each other add up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    /// From here to here, seconds.
    pub from: f64,
    pub to: f64,
    pub who: Who,
    /// By this much, dB.
    pub db: f64,
}

/// A stretch in which the bed is at most so loud: a held breath, or a call that must not outshout the blow it leads to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hush {
    /// From here to here, seconds.
    pub from: f64,
    pub to: f64,
    /// The loudest it may be, LUFS, in the bed at the loudness of the video (what is taken off here and the blows laid
    /// on later move that by a dB or two, in a slow match with its long holes by more).
    pub lufs: f64,
    /// The loudest it may be in the finished video, LUFS.
    pub top: f64,
    /// Whether it is the breath before a blow, which must stay under its `top` for the blow to step out of it. The other
    /// lids are nearly the whole match: what they take the whole is turned up by.
    pub breath: bool,
}

/// How loud a late sound is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    /// A blow: with everything that sounds then, its first [`FIRST`] seconds are this loud, LUFS.
    Blow(f64),
    /// A blow that is held: the same over its first [`ALONE`] seconds.
    Held(f64),
    /// A single sound: by itself, over its first [`ALONE`] seconds, this loud, LUFS.
    Alone(f64),
    /// A sound of a second act: by itself, this loud, LUFS, over the loudest [`FIRST`] seconds of it. It is measured as
    /// its blow is, so that it can be kept under it: a click by [`Aim::Alone`] is as loud as a held note for the whole of
    /// that stretch, and so much louder while it lasts.
    Act(f64),
}

impl Aim {
    /// The stretch its loudness is measured over, seconds.
    fn over(self) -> f64 {
        match self {
            Aim::Blow(_) | Aim::Act(_) => FIRST,
            Aim::Held(_) | Aim::Alone(_) => ALONE,
        }
    }

    /// Whether the sound is weighed by itself, whatever else sounds then.
    fn single(self) -> bool {
        self.whole().is_none()
    }

    /// How loud everything that sounds then is to be, LUFS; `None` for a sound that is weighed by itself.
    fn whole(self) -> Option<f64> {
        match self {
            Aim::Blow(want) | Aim::Held(want) => Some(want),
            Aim::Alone(_) | Aim::Act(_) => None,
        }
    }
}

/// A sound laid on after the bed is mastered.
#[derive(Clone, Debug, PartialEq)]
pub struct LateHit {
    /// When, seconds.
    pub t: f64,
    /// The band's part of it, from its first sample on, in stereo; its level does not matter ([`Aim`] sets it).
    pub kit: Vec<[f64; 2]>,
    /// The sides whose strike sounds in it: what lies on [`STRIKES`] from here to the side's next late sound.
    pub strikes: [bool; 2],
    /// How loud it is.
    pub aim: Aim,
}

/// What the score of a Bar Fight tells the master beside the mix.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Late {
    /// The blows and single sounds, in time order.
    pub hits: Vec<LateHit>,
    pub rides: Vec<Ride>,
    pub hushes: Vec<Hush>,
    /// The stretches of plain groove: where a side is heard over the band and nothing gives way, so where the two are
    /// weighed against each other.
    pub grooves: Vec<(f64, f64)>,
    /// The stretches in which the bed is heard as if through a wall, from when to when, seconds: only its lows come
    /// through. (How loud they are there is a [`Hush`]'s to say.)
    pub walls: Vec<(f64, f64)>,
}

impl Late {
    /// The stretches of `x` that are plain groove, one after another; all of `x` from `from` to `to` where the score
    /// names none.
    pub fn groove_of(&self, x: &[[f64; 2]], (from, to): (f64, f64)) -> Stereo {
        let gathered: Stereo = self
            .grooves
            .iter()
            .flat_map(|&(a, b)| heard::span(x, a, b).iter().copied())
            .collect();
        if gathered.is_empty() {
            heard::span(x, from, to).to_vec()
        } else {
            gathered
        }
    }
}

/// The mean square a loudness stands for, and back.
fn power(lufs: f64) -> f64 {
    dmath::pow(10.0, (lufs + 0.691) / 10.0)
}
fn lufs(power: f64) -> f64 {
    -0.691 + 10.0 * dmath::log10(power + 1e-12)
}

/// The mean of `x . y` over the first `n` frames.
fn inner(x: &[[f64; 2]], y: &[[f64; 2]], n: usize) -> f64 {
    let sum: f64 = x.iter().zip(y).take(n).map(|(a, b)| a[0] * b[0] + a[1] * b[1]).sum();
    sum / n.max(1) as f64
}

fn frames(seconds: f64) -> usize {
    (seconds.max(0.0) * SRF).round() as usize
}

/// `x` in [`SPEAKS`].
fn speech(x: &[[f64; 2]]) -> Stereo {
    if x.is_empty() {
        return Vec::new();
    }
    dsp::sosfilt_stereo(&butter_sos(FilterKind::Bp, &[SPEAKS.0, SPEAKS.1], 2, SRF), x)
}

/// `x` as the ear weighs it.
fn weigh(x: &[[f64; 2]]) -> Stereo {
    if x.is_empty() { Vec::new() } else { heard::k_weight(x) }
}

/// A gain curve of `n` samples out of stretches in dB (they add up), its steps eased over [`EASE`]; `None` where
/// nothing moves.
fn curve(n: usize, rides: &[(f64, f64, f64)]) -> Option<Vec<f64>> {
    if n == 0 || rides.is_empty() {
        return None;
    }
    let mut db = vec![0.0; n];
    for &(from, to, by) in rides {
        let (a, b) = (frames(from).min(n), frames(to).min(n));
        for v in &mut db[a..b.max(a)] {
            *v += by;
        }
    }
    // two running means after each other: a soft shoulder at both ends of a step
    let w = frames(EASE / 2.0).max(1);
    for _ in 0..2 {
        let mut run = 0.0;
        let before = db.clone();
        let at = |i: isize| before[i.clamp(0, n as isize - 1) as usize];
        let half = (w / 2) as isize;
        for i in -half..=half {
            run += at(i);
        }
        let count = (2 * half + 1) as f64;
        for i in 0..n as isize {
            db[i as usize] = run / count;
            run += at(i + half + 1) - at(i - half);
        }
    }
    let gain = |d: f64| if d.abs() < 1e-9 { 1.0 } else { heard::gain(d) };
    Some(db.into_iter().map(gain).collect())
}

/// `x` under the gain curve `g`, if there is one.
fn ride(x: &mut [[f64; 2]], g: Option<&Vec<f64>>) {
    for (f, g) in x.iter_mut().zip(g.into_iter().flatten()) {
        f[0] *= g;
        f[1] *= g;
    }
}

/// What a round needs to know of one late sound, measured once: every sound's own power and how it adds up with the
/// others, as the ear weighs it ([`heard::k_weight`]) over [`FIRST`] and in [`SPEAKS`] over [`HOLD`].
struct Known {
    /// The bed, the kit and the strike with themselves and with each other.
    bb: f64,
    kk: f64,
    ss: f64,
    bk: f64,
    bs: f64,
    ks: f64,
    /// In [`SPEAKS`].
    bed: f64,
    kit: f64,
    strike: f64,
    /// Where the strike of each side comes from, scaled so that two sides are as loud as each other.
    even: [f64; 2],
    /// How far the strike is to stand over the rest, dB.
    lead: f64,
}

/// The gains a round settles for one late sound: the kit's, the strike's, and what the bed under it keeps.
#[derive(Clone, Copy, Debug, Default)]
struct Gains {
    kit: f64,
    strike: f64,
    bed: f64,
}

impl Known {
    /// How loud the blow is under `g`.
    fn power(&self, g: Gains) -> f64 {
        let Gains { kit, strike, bed } = g;
        bed * bed * self.bb
            + kit * kit * self.kk
            + strike * strike * self.ss
            + 2.0 * (bed * kit * self.bk + bed * strike * self.bs + kit * strike * self.ks)
    }

    /// The strike's gain that keeps it in the lead over a bed at `bed` and a kit at `kit`, and under `most`.
    fn lead(&self, bed: f64, kit: f64, most: f64) -> f64 {
        if self.strike <= 0.0 {
            return 0.0;
        }
        let rest = bed * bed * self.bed + kit * kit * self.kit;
        (dmath::pow(10.0, self.lead / 10.0) * rest / self.strike)
            .sqrt()
            .min(most)
    }

    /// The gains that make the blow `want` loud (a mean square): as much kit as that takes, the strike leading; where
    /// that leaves next to no kit, the bed gives way instead.
    fn solve(&self, want: f64) -> Gains {
        let part = |db: f64, own: f64| {
            if own > 0.0 {
                (want * heard::gain(2.0 * db) / own).sqrt()
            } else {
                0.0
            }
        };
        let most = part(STRIKE_MOST, self.ss);
        let least = part(KIT_LEAST, self.kk);
        let with = |bed: f64, kit: f64| Gains {
            kit,
            strike: self.lead(bed, kit, most),
            bed,
        };
        let halve = |mut lo: f64, mut hi: f64, f: &dyn Fn(f64) -> Gains| {
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if self.power(f(mid)) < want {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            f(0.5 * (lo + hi))
        };
        if self.kk <= 0.0 {
            // no kit: the strike alone makes it
            let mut g = with(1.0, 0.0);
            g.strike = halve(0.0, most.max(1e-9) * 2.0, &|s| Gains {
                kit: 0.0,
                strike: s,
                bed: 1.0,
            })
            .strike;
            return g;
        }
        if self.power(with(1.0, least)) >= want {
            halve(0.02, 1.0, &|bed| with(bed, least))
        } else {
            halve(least, least * 12.0, &|kit| with(1.0, kit))
        }
    }
}

/// One late sound with its pieces cut out: the kit's audio, the strikes' from their buses.
struct Piece<'a> {
    hit: &'a LateHit,
    /// Its first frame.
    at: usize,
    /// Where each side's strike ends: the first frame of that side's next late sound.
    until: [usize; 2],
    known: Known,
}

/// The bed after its rides and breaths, `m` the whole of it with the room and `stems` its buses.
fn ridden(m: &mut Stereo, stems: &mut BTreeMap<String, Stereo>, plan: &Plan, late: &Late, more: &[(f64, f64, f64)]) {
    let n = m.len();
    let of = |who: Who| -> Vec<(f64, f64, f64)> {
        late.rides
            .iter()
            .filter(|r| r.who == who)
            .map(|r| (r.from, r.to, r.db))
            .collect()
    };
    let mut everyone = of(Who::All);
    everyone.extend_from_slice(more);
    let all = curve(n, &everyone);
    let band = curve(n, &of(Who::Band));
    let sides = curve(n, &of(Who::Sides));
    if all.is_none() && band.is_none() && sides.is_none() {
        return;
    }
    // what the mix has over its stems is the room
    for x in stems.values() {
        add(m, x, -1.0);
    }
    ride(m, all.as_ref());
    for (name, x) in stems.iter_mut() {
        let side = name == super::SOLO || plan.parts.iter().any(|p| &p.bus == name);
        ride(x, if side { sides.as_ref() } else { band.as_ref() });
        ride(x, all.as_ref());
        add(m, x, 1.0);
    }
}

/// The bed behind the walls of `late`: the whole of it, `m`, and each of its buses, all through the same filter, so that they
/// still add up.
fn behind(m: &mut Stereo, stems: &mut BTreeMap<String, Stereo>, late: &Late) {
    if late.walls.is_empty() {
        return;
    }
    let wall = butter_sos(FilterKind::Lp, &[WALL], 2, SRF);
    let (goes, back) = (frames(GOES) as f64, frames(EASE) as f64);
    for x in std::iter::once(m).chain(stems.values_mut()) {
        for &(from, to) in &late.walls {
            let (a, b) = (frames(from).min(x.len()), frames(to).min(x.len()));
            // (the filter settles before it is heard)
            let lead = a.saturating_sub(frames(GOES));
            if a >= b {
                continue;
            }
            let dull = dsp::sosfilt_stereo(&wall, &x[lead..b]);
            for (i, (f, d)) in x[a..b].iter_mut().zip(&dull[a - lead..]).enumerate() {
                let w = (i as f64 / goes).min((b - a - i) as f64 / back).min(1.0);
                f[0] += w * (d[0] - f[0]);
                f[1] += w * (d[1] - f[1]);
            }
        }
    }
}

/// The mean square of the loudest `block` frames in a row of `weighed`.
fn loudest(weighed: &[[f64; 2]], block: usize) -> f64 {
    let block = block.clamp(1, weighed.len().max(1));
    (0..=weighed.len().saturating_sub(block))
        .step_by((block / 4).max(1))
        .map(|i| inner(&weighed[i..], &weighed[i..], block))
        .fold(0.0, f64::max)
}

/// How far `x` is over `lid` LUFS in the stretch `hush`, dB, given that the master will turn it up by `g`: what comes
/// off. Its loudest [`BLOCK`] counts, not its mean.
fn over(weighed: &[[f64; 2]], hush: &Hush, lid: f64, g: f64) -> f64 {
    // the notes before it need a moment to let go, and the blow after it is not part of it
    let part = heard::span(weighed, hush.from + LETS_GO, hush.to - EASE);
    if part.is_empty() {
        return 0.0;
    }
    (lufs(loudest(part, frames(BLOCK)) * g * g) - lid).max(0.0)
}

/// The mix brought to the loudness of the video and held under its peak, in place; the plain gain that took, without
/// the limiter's own dips.
fn mastered(x: &mut Stereo) -> f64 {
    let ceiling = heard::gain(loud::PEAK - 0.3);
    let mut all = 1.0;
    for _ in 0..2 {
        let g = heard::gain(loud::TARGET - heard::integrated(x));
        all *= g;
        for f in x.iter_mut() {
            f[0] *= g;
            f[1] *= g;
        }
        if let Some(c) = limit::curve(x, ceiling) {
            limit::apply(x, &c);
        }
    }
    all
}

/// Lays the blows of `late` over the finished bed `m` (its buses `stems`): see the module notes. `strikes` are the two
/// sides' strike buses, treated as their sides are, `over_band` how far each side should stand over the band in the
/// groove, dB, and `room_gain` the room's. The kit and the strikes join `stems` under [`KIT`] and [`STRIKES`].
pub(super) fn lay_on(
    m: &mut Stereo,
    stems: &mut BTreeMap<String, Stereo>,
    strikes: [Stereo; 2],
    plan: &Plan,
    late: &Late,
    over_band: [Option<f64>; 2],
    room_gain: f64,
) {
    let n = m.len();
    ridden(m, stems, plan, late, &[]);
    behind(m, stems, late);
    // the breaths and lids, measured on what the rides left. A side whose turns are the loud ones comes out of the rides
    // and from under the lids in another place over the band: it is put back, and what that lifts is held again
    let nothing = Late::default();
    let hold = |m: &mut Stereo, stems: &mut BTreeMap<String, Stereo>, breaths: bool, lid: fn(&Hush) -> f64, g: f64| {
        let weighed = heard::k_weight(m);
        let held: Vec<(f64, f64, f64)> = late
            .hushes
            .iter()
            .filter(|h| h.breath || !breaths)
            .map(|h| (h.from, h.to, -over(&weighed, h, lid(h), g)))
            .filter(|&(_, _, db)| db < 0.0)
            .collect();
        ridden(m, stems, plan, &nothing, &held);
    };
    let mut up = None;
    for _ in 0..HOLDS {
        super::hold_balance(m, stems, plan, Some(late), &over_band, false);
        let g = *up.get_or_insert_with(|| heard::gain(loud::TARGET - heard::integrated(m)));
        hold(m, stems, false, |h| h.lufs, g);
    }

    let mut strikes = strikes.map(|x| if x.is_empty() { vec![[0.0; 2]; n] } else { fold(&x) });
    let mut hits: Vec<&LateHit> = late.hits.iter().filter(|h| frames(h.t) < n).collect();
    hits.sort_by(|a, b| a.t.total_cmp(&b.t));
    for hit in hits.iter().filter(|h| matches!(h.aim, Aim::Held(_))) {
        pressed_as_one(&mut strikes, hit);
    }
    // once the blows are laid on it is known how far the whole is turned up in the end: what of the bed then stands
    // over its top is held once more, and they are laid on what is left. That is a softer whole, which is turned up
    // further, and the breaths with it: they alone are held again (all the lids together would only chase the loudness)
    for breaths in [false, true] {
        let (_, g) = settled(m, &pieces(m, &hits, &strikes), &strikes, 1);
        hold(m, stems, breaths, |h| h.top, g);
    }
    let pieces = pieces(m, &hits, &strikes);
    let (gains, _) = settled(m, &pieces, &strikes, ROUNDS);
    ridden(m, stems, plan, &nothing, &ducks(&pieces, &gains));
    let [kit, a, b] = laid(&pieces, &gains, &strikes, n);
    let mut send = vec![[0.0; 2]; n];
    add(&mut send, &kit, KIT_SEND);
    for (k, x) in [&a, &b].into_iter().enumerate() {
        add(&mut send, x, room::send(plan.parts[k].low, plan.parts[k].piercing));
    }
    add(m, &room::wet(&send, room::SEED), room_gain);
    for (name, x) in [(KIT, kit), (STRIKES[0], a), (STRIKES[1], b)] {
        add(m, &x, 1.0);
        stems.insert(name.to_string(), x);
    }
}

/// How much a strike `x` is turned up to be as loud as the other side's over its first `first` frames; 0 where it is
/// silent.
fn evened(x: &[[f64; 2]], first: usize) -> f64 {
    let w = weigh(x);
    let own = inner(&w, &w, first.min(w.len()).max(1)).sqrt();
    if own > 0.0 { 1.0 / own } else { 0.0 }
}

/// The strikes of the held blow `hit`, pressed as the one sound they are laid on as: both under the gain that presses
/// their sum. Pressed each by itself, their peaks would still meet.
fn pressed_as_one(strikes: &mut [Stereo; 2], hit: &LateHit) {
    let (at, first) = (frames(hit.t), frames(hit.aim.over()));
    let even = [0, 1].map(|k| {
        let x = &strikes[k][at..];
        if hit.strikes[k] {
            evened(&x[..x.len().min(2 * first)], first)
        } else {
            0.0
        }
    });
    let of = |f: &[[f64; 2]; 2], c: usize| even[0] * f[0][c] + even[1] * f[1][c];
    let both = strikes[0][at..].iter().zip(&strikes[1][at..]).map(|(a, b)| [*a, *b]);
    let sum: Stereo = both.map(|f| [of(&f, 0), of(&f, 1)]).collect();
    let mut pressed = sum.clone();
    blow::press(&mut pressed, PRESSED);
    for (_, x) in strikes.iter_mut().enumerate().filter(|(k, _)| hit.strikes[*k]) {
        for (f, (s, p)) in x[at..].iter_mut().zip(sum.iter().zip(&pressed)) {
            for c in 0..2 {
                if s[c] != 0.0 {
                    f[c] *= p[c] / s[c];
                }
            }
        }
    }
}

/// The late sounds `hits`, in time order, over the bed `m`, each with what a round needs to know of it.
fn pieces<'a>(m: &Stereo, hits: &[&'a LateHit], strikes: &[Stereo; 2]) -> Vec<Piece<'a>> {
    let n = m.len();
    let weighed = heard::k_weight(m);
    let speaks = speech(m);
    let piece = |(i, hit): (usize, &&'a LateHit)| {
        let at = frames(hit.t);
        let until = [0, 1].map(|k| {
            let next = hits[i + 1..].iter().find(|h| h.strikes[k] && frames(h.t) > at);
            next.map_or(n, |h| frames(h.t))
        });
        // the strike stands out until the next sound falls: a pop's glass is a sound of its own
        let next = hits[i + 1..].iter().map(|h| frames(h.t)).find(|&t| t > at);
        let hold = frames(HOLD).min(next.map_or(n, |t| t - at)).max(frames(HOLD / 2.5));
        let known = known(hit, at, until, hold, strikes, [&weighed, &speaks]);
        Piece { hit, at, until, known }
    };
    hits.iter().enumerate().map(piece).collect()
}

/// The gains of `pieces` after `rounds` rounds over the bed `m`, and how far the whole is turned up under them: round
/// after round they are laid on, mastered and measured, and what the limiter took is given back.
fn settled(m: &Stereo, pieces: &[Piece], strikes: &[Stereo; 2], rounds: usize) -> (Vec<Gains>, f64) {
    let n = m.len();
    let mut off = vec![0.0; pieces.len()];
    let mut g = heard::gain(loud::TARGET - heard::integrated(m));
    let of = |off: &[f64], g: f64| -> Vec<Gains> { pieces.iter().zip(off).map(|(p, &off)| p.gains(off, g)).collect() };
    for _ in 0..rounds {
        let gains = of(&off, g);
        let mut x = m.clone();
        ride(&mut x, curve(n, &ducks(pieces, &gains)).as_ref());
        for s in laid(pieces, &gains, strikes, n) {
            add(&mut x, &s, 1.0);
        }
        g = mastered(&mut x);
        let weighed = heard::k_weight(&x);
        for (p, off) in pieces.iter().zip(&mut off) {
            if let Some(want) = p.hit.aim.whole() {
                let first = &weighed[p.at.min(n)..(p.at + frames(p.hit.aim.over())).min(n)];
                let got = lufs(inner(first, first, first.len()));
                *off = (*off + GIVE * (want - got)).clamp(-MOST, MOST);
            }
        }
    }
    (of(&off, g), g)
}

/// What there is to know of `hit` before any round: see [`Known`]. Its strike has `hold` frames to stand out in; `bed` is
/// the bed as the ear weighs it and in [`SPEAKS`].
fn known(hit: &LateHit, at: usize, until: [usize; 2], hold: usize, strikes: &[Stereo; 2], bed: [&Stereo; 2]) -> Known {
    let first = frames(hit.aim.over());
    // a sound that swells is weighed where it is loudest: the whole of it is looked at
    let act = matches!(hit.aim, Aim::Act(_));
    // the filters settle over what follows the stretch measured: a piece is cut a little longer
    let long = first.max(frames(if act { ACTS } else { HOLD })) + frames(0.05);
    let cut = |x: &[[f64; 2]], from: usize, to: usize| -> Stereo {
        let to = to.min(x.len()).min(from + long);
        x[from.min(to)..to].to_vec()
    };
    let sides: Vec<(usize, Stereo)> = (0..2)
        .filter(|&k| hit.strikes[k])
        .map(|k| (k, cut(&strikes[k], at, until[k])))
        .collect();
    let mut even = [0.0; 2];
    let mut strike = vec![[0.0; 2]; long];
    for (k, x) in &sides {
        even[*k] = if act { 1.0 } else { evened(x, first) };
        add(&mut strike, x, even[*k]);
    }
    let kit = cut(&hit.kit, 0, hit.kit.len());
    let (kw, sw) = (weigh(&kit), weigh(&strike));
    let (ks, ss) = (speech(&kit), speech(&strike));
    let bed = bed.map(|x| cut(x, at, x.len()));
    // a stretch shorter than asked for is measured whole
    let own = |x: &[[f64; 2]], n: usize| inner(x, x, n.min(x.len()).max(1));
    // (a kit shorter than the stretch is silent for the rest of it)
    let kk = inner(&kw, &kw, first);
    let alone = hit.aim.single();
    Known {
        bb: own(&bed[0], first),
        kk: if alone { own(&kw, first) } else { kk },
        ss: if act { loudest(&sw, first) } else { own(&sw, first) },
        bk: inner(&bed[0], &kw, first),
        bs: inner(&bed[0], &sw, first),
        ks: inner(&kw, &sw, first),
        bed: own(&bed[1], hold),
        kit: inner(&ks, &ks, hold),
        strike: own(&ss, hold),
        even,
        lead: if matches!(hit.aim, Aim::Held(_)) {
            LEAD_HELD
        } else {
            LEAD
        },
    }
}

impl Piece<'_> {
    /// The gains of this sound, when the master turns everything here up by `g` and the rounds before say to aim `off`
    /// dB higher.
    fn gains(&self, off: f64, g: f64) -> Gains {
        match self.hit.aim {
            Aim::Blow(want) | Aim::Held(want) => self.known.solve(power(want + off) / (g * g).max(1e-12)),
            Aim::Alone(want) | Aim::Act(want) => {
                let to = |own: f64, db: f64| {
                    if own > 0.0 {
                        (power(want + db) / own).sqrt() / g.max(1e-6)
                    } else {
                        0.0
                    }
                };
                let both = self.known.ss > 0.0;
                Gains {
                    kit: to(self.known.kk, if both { UNDER_ALONE } else { 0.0 }),
                    strike: to(self.known.ss, 0.0),
                    bed: 1.0,
                }
            }
        }
    }
}

/// Where the bed gives way under a blow: for the stretch the strike has to stand out in.
fn ducks(pieces: &[Piece], gains: &[Gains]) -> Vec<(f64, f64, f64)> {
    pieces
        .iter()
        .zip(gains)
        .filter(|(_, g)| g.bed < 1.0)
        .map(|(p, g)| {
            let t = p.at as f64 / SRF;
            (t, t + HOLD, heard::db(g.bed))
        })
        .collect()
}

/// The late sounds under their gains, `n` frames each: the kit, then each side's strikes.
fn laid(pieces: &[Piece], gains: &[Gains], strikes: &[Stereo; 2], n: usize) -> [Stereo; 3] {
    let mut kit = vec![[0.0; 2]; n];
    let mut out = [0, 1].map(|_| vec![[0.0; 2]; n]);
    // a side's own strike before the blow that follows fades out just ahead of it
    let fade = frames(EASE);
    for (p, g) in pieces.iter().zip(gains) {
        add(&mut kit[p.at..], &p.hit.kit, g.kit);
        for k in 0..2 {
            let by = g.strike * p.known.even[k];
            if !p.hit.strikes[k] || by == 0.0 {
                continue;
            }
            let end = p.until[k].min(n);
            for i in p.at..end {
                let left = if end < n {
                    (end - i).min(fade) as f64 / fade as f64
                } else {
                    1.0
                };
                out[k][i][0] = strikes[k][i][0] * by * left;
                out[k][i][1] = strikes[k][i][1] * by * left;
            }
        }
    }
    let [a, b] = out;
    [kit, a, b]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polish::Part;

    /// A tone of `hz` for `dur` seconds from `at`, in `n` frames, dying away.
    fn tone(n: usize, at: f64, dur: f64, hz: f64, level: f64) -> Stereo {
        let mut x = vec![[0.0; 2]; n];
        for (i, f) in x.iter_mut().enumerate().take(frames(at + dur)).skip(frames(at)) {
            let t = i as f64 / SRF - at;
            *f = [level * dmath::sin(std::f64::consts::TAU * hz * t) * dmath::exp(-3.0 * t); 2];
        }
        x
    }

    fn noise(n: usize, level: f64, seed: u64) -> Stereo {
        let mut z = vec![0.0; n];
        bf_core::rng::Generator::new(seed).fill_normal(0.0, level, &mut z);
        z.into_iter().map(|v| [v, v]).collect()
    }

    fn plan() -> Plan {
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        Plan {
            parts: [part("flute"), part("tuba")],
            window: (0.0, 8.0),
            winner: 0,
            bass_room: false,
            band_lows: Vec::new(),
            band_level: 0.0,
            fighter_levels: [0.0; 2],
            band_room: None,
            band_rigs: Vec::new(),
            others: Vec::new(),
            still: Vec::new(),
            hold_peaks: false,
        }
    }

    /// The loudness of `x` from `a` to `b` seconds.
    fn level(x: &[[f64; 2]], a: f64, b: f64) -> f64 {
        let w = heard::k_weight(x);
        let part = heard::span(&w, a, b);
        lufs(inner(part, part, part.len()))
    }

    /// In the finished sound a blow is as loud as it was asked for, whatever plays under it, and one that is held stays so
    /// loud; the shooter's strike leads it where instruments are told apart; and the breath before it is held.
    #[test]
    fn a_blow_steps_out_of_its_breath() {
        let n = frames(8.0);
        let band = noise(n, 0.08, 3);
        let mut stems: BTreeMap<String, Stereo> = [("drums".to_string(), band.clone())].into();
        let mut m = band;
        let kit = noise(frames(0.4), 0.3, 5);
        let late = Late {
            hits: vec![
                LateHit {
                    t: 3.0,
                    kit: kit.clone(),
                    strikes: [true, false],
                    aim: Aim::Blow(-10.0),
                },
                LateHit {
                    t: 6.0,
                    kit,
                    strikes: [false, true],
                    aim: Aim::Held(-9.0),
                },
            ],
            rides: vec![Ride {
                from: 3.0,
                to: 3.25,
                who: Who::Band,
                db: -3.5,
            }],
            hushes: [(2.75, 3.0), (5.75, 6.0)]
                .map(|(from, to)| Hush {
                    from,
                    to,
                    lufs: -40.0,
                    top: -38.0,
                    breath: true,
                })
                .to_vec(),
            ..Late::default()
        };
        let strikes = [tone(n, 3.0, 0.5, 700.0, 0.01), tone(n, 6.0, 0.5, 400.0, 0.4)];
        lay_on(&mut m, &mut stems, strikes, &plan(), &late, [None; 2], 0.0);
        let mut each: Vec<&mut Stereo> = stems.values_mut().collect();
        loud::to_target(&mut m, &mut each, loud::TARGET, loud::PEAK);
        for (k, t, long, want) in [(0, 3.0, FIRST, -10.0), (1, 6.0, ALONE, -9.0)] {
            let got = level(&m, t, t + long);
            assert!((got - want).abs() < 0.8, "the blow at {t} s: {got:.1}, not {want}");
            let breath = level(&m, t - 0.2, t - 0.02);
            assert!(breath < -38.0, "the breath before {t} s: {breath:.1}");
            let own = speech(&stems[STRIKES[k]]);
            let mut rest = m.clone();
            add(&mut rest, &stems[STRIKES[k]], -1.0);
            let rest = speech(&rest);
            let [own, rest] = [own, rest].map(|x| {
                let x = heard::span(&x, t, t + HOLD).to_vec();
                10.0 * dmath::log10(inner(&x, &x, x.len()))
            });
            assert!(
                own - rest > LEAD - 1.0,
                "the strike at {t} s leads by {:.1} dB",
                own - rest
            );
        }
    }

    /// What the lids over the rest of the match take, the whole is turned up by: the breath before a blow is under its top in
    /// the finished sound all the same.
    #[test]
    fn a_breath_is_under_its_top_in_the_finished_sound() {
        let n = frames(8.0);
        let band = noise(n, 0.08, 3);
        let mut stems: BTreeMap<String, Stereo> = [("drums".to_string(), band.clone())].into();
        let mut m = band;
        let lid = |from: f64, to: f64, lufs: f64, top: f64, breath: bool| Hush {
            from,
            to,
            lufs,
            top,
            breath,
        };
        let late = Late {
            hits: vec![LateHit {
                t: 4.0,
                kit: noise(frames(0.4), 0.3, 5),
                strikes: [false; 2],
                aim: Aim::Blow(-10.0),
            }],
            hushes: vec![
                lid(0.0, 3.75, -16.0, -15.5, false),
                lid(3.75, 4.0, -19.0, -18.0, true),
                lid(4.0, 8.0, -16.0, -15.5, false),
            ],
            ..Late::default()
        };
        let silent = [0, 1].map(|_| vec![[0.0; 2]; n]);
        lay_on(&mut m, &mut stems, silent, &plan(), &late, [None; 2], 0.0);
        let mut each: Vec<&mut Stereo> = stems.values_mut().collect();
        loud::to_target(&mut m, &mut each, loud::TARGET, loud::PEAK);
        let breath = level(&m, 3.75 + LETS_GO, 4.0 - EASE);
        assert!((-18.5..-17.8).contains(&breath), "{breath:.2}");
    }

    /// Behind a wall the bed has only its lows, before and after it nothing changes, and the buses still add up to it.
    #[test]
    fn behind_a_wall_the_bed_is_dull() {
        let n = frames(6.0);
        let drums = noise(n, 0.2, 3);
        let side = tone(n, 0.0, 6.0, 1500.0, 0.2);
        let mut m = drums.clone();
        add(&mut m, &side, 1.0);
        let before = m.clone();
        let mut stems: BTreeMap<String, Stereo> = [("drums".to_string(), drums), ("a".to_string(), side)].into();
        let late = Late {
            walls: vec![(2.0, 4.0)],
            ..Late::default()
        };
        behind(&mut m, &mut stems, &late);
        for (from, to) in [(0.0, 2.0), (4.0, 6.0)] {
            assert_eq!(heard::span(&m, from, to), heard::span(&before, from, to));
        }
        let high = (1200.0, 8000.0);
        let share = |x: &[[f64; 2]]| heard::share(heard::span(x, 2.2, 3.9), high);
        assert!(share(&m) < 0.3 * share(&before), "{} of {}", share(&m), share(&before));
        for x in stems.values() {
            add(&mut m, x, -1.0);
        }
        assert!(m.iter().flatten().all(|v| v.abs() < 1e-9));
    }
}
