//! The mix and the polish of the Composed arrangement (sound upgrade, 2026-11-25; design
//! `docs/studio/2026-11-25-sound-upgrade-design.md`, stage 1). The Classic arrangement keeps [`crate::master`],
//! sample for sample; a fight under Composed is mastered here instead, in this order:
//!
//! 1. every bus times its gain: a fighter's is its saved level where the level table has one (M1, first layer);
//!    a Voice Engine 2 fighter's bus then gets its own room and its width ([`Part::space`]);
//! 2. a low fighter's bus gets overtones a phone can play ([`lows`], M2), a piercing fighter's loses its sting
//!    ([`highs`], M3); the winner's solo bus is treated as the winner's;
//! 3. each fighter is trimmed to stand [`OVER_BAND`] dB over this fight's band to the ear, less the Band slider's
//!    [`Plan::band_level`], more its own Volume slider's [`Plan::fighter_levels`] and less half of what its lows
//!    add on full-range speakers ([`MEET`]), by at most [`TRIM`] dB up and [`TRIM_DOWN`] down (M1, second layer);
//!    the solo bus takes the winner's trim; then come the silences a fighter's part has asked for ([`Mix::ride`]);
//! 4. the room ([`room`], F3): each bus sends by the kind of instrument, and the room lies [`room::UNDER`] LU
//!    under the dry mix;
//! 5. the fold onto the loop;
//! 6. each of three ranges evened out by itself ([`bands`], F2), and each fighter brought back to where step 3
//!    left it against the band, by at most [`HOLD`] dB ([`hold_balance`]);
//! 7. one loudness and a clean limiter ([`loud`], [`limit`], F1).
//!
//! The stems are the folded buses under the same gains, without the room, as the Classic master gives them.

use std::collections::BTreeMap;

use crate::master::{Levels, Soundtrack};
use crate::mix::{Mix, Ride};
use crate::music::style::FIGHTER;
use crate::voice::engine2::amp;
use crate::voice::engine2::space::{self, Space};
use crate::{NA, SRF, heard};

pub mod bands;
pub mod blows;
pub mod highs;
pub mod limit;
pub mod loud;
pub mod lows;
pub mod room;

pub use blows::Late;

/// How far over the band a fighter stands to the ear by default, in dB, and the most a render moves it to get there.
/// It was 5 dB at first; with every theme playing its own band (stage 2) the owner found the bands "way too quiet"
/// (2026-11-26). 1 dB was better on some fights and worse on others, so the default is halfway and the Music
/// screen's Band slider moves it by ear for a fight ([`Plan::band_level`], `music.band_level`).
pub const OVER_BAND: f64 = 3.0;
/// How much of a fighter's [`heard::low_lift`] its target gives back. The balance is measured as small speakers
/// play it, so a low fighter (a tuba) came out 2 to 3 dB over its opponent on headphones; the owner heard the
/// opponent as "pretty quiet by comparison" and chose to meet in the middle (2026-12-03): half the lift comes off
/// the low fighter's target, so it stands as far over its opponent on full-range speakers as under it on a phone's.
pub const MEET: f64 = 0.5;
pub const TRIM: f64 = 9.0;
/// The most a render turns a fighter down to reach its place over the band. Turning down brings up no noise, so it
/// reaches further than [`TRIM`]: a written OCTOBASS stood 14 dB over its band and was left 5 dB over its place by
/// a 9 dB limit, far over its opponent on full-range speakers (2026-12-03).
pub const TRIM_DOWN: f64 = 18.0;

/// The most the title card moves the fighters up, and its band down by as much, so that the fighters stand over the
/// band before FIGHT! as they do after it ([`intro`]), in dB. The band opens louder than it plays under the fight
/// and a fighter has only its title hit to answer with: a cello and a contrabass sat 6 dB under their band there
/// and 2 to 3 dB over it in the fight, and the owner heard them as "pretty much inaudible" in the intro (2026-12-03).
pub const INTRO: f64 = 4.0;
/// How long before FIGHT! the title card's balance eases back to the fight's, in seconds.
const INTRO_EASE: f64 = 0.5;
/// The bus of the fight's effects (whooshes, thuds, the card's own hits): not the band's music, so [`intro`] leaves
/// it alone.
const FX: &str = "fx";

/// The shared bus the winner's solo plays on.
pub const SOLO: &str = "solo";

/// A bus or a mix: its frames, left and right.
type Stereo = Vec<[f64; 2]>;

/// A fighter in the mix.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Its bus.
    pub bus: String,
    /// Its saved level (the gain that puts it [`OVER_BAND`] over the reference band), if the table has one.
    pub saved: Option<f64>,
    /// Most of its energy is rumble: it gets [`lows::treat`] and sends little to the room.
    pub low: bool,
    /// It stings: it gets [`highs::treat`] and sends less to the room.
    pub piercing: bool,
    /// A Voice Engine 2 voice's amp, its own room and its place in the stereo picture ([`amp::on_bus`],
    /// [`space::home`], then [`space::widen`], after its gain and before the treatments; the solo too when it
    /// wins). `None` for every other voice.
    pub space: Option<Space>,
}

/// The bus a band's own room plays on ([`BandRoom`]).
pub const BAND_ROOM: &str = "band_room";

/// A band's own light room under Composed (Voice Engine 2, stage 7: a club, a dance hall, a concert hall, a stadium,
/// a street, a church): `home` over the sum of the band buses `buses` (never the drums', never a fighter's), mixed
/// once as its own bus, [`BAND_ROOM`], `home.under` LU under them and high-passed at `home.hp`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandRoom {
    pub home: space::Home,
    pub buses: &'static [&'static str],
}

/// What the master is told about the fight.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// The two fighters, left corner first.
    pub parts: [Part; 2],
    /// From FIGHT! to the K.O., in seconds: where the fighters are measured.
    pub window: (f64, f64),
    /// The winner's corner (its solo bus follows its bus).
    pub winner: usize,
    /// A bass fighter holds the bottom in the fight (C6, `Polish::hand_bass`): the band's and the hits' buses make
    /// room for it there ([`lows::room_for_bass`]).
    pub bass_room: bool,
    /// The band's buses that get M2's overtones (M6, sound upgrade stage 2: a theme's deep bass or drums that a
    /// phone would otherwise lose; the theme's groove names them, [`crate::music::groove::Groove::lows`]).
    pub band_lows: Vec<String>,
    /// How much louder than the default the band plays against the fighters, in dB (the Music screen's Band slider,
    /// `music.band_level`; 0 by default): each fighter stands [`OVER_BAND`] less this over the band.
    pub band_level: f64,
    /// How much louder than usual each fighter stands in the mix, in dB (the Music screen's Volume sliders,
    /// `music.tuning`; 0 by default), left corner first: a fighter stands this much further over the band.
    pub fighter_levels: [f64; 2],
    /// The band's own room (Voice Engine 2, stage 7; the theme's groove holds it), if any.
    pub band_room: Option<BandRoom>,
    /// The band buses' rigs: each bus's amp, own room and width, as a Voice Engine 2 fighter's (stage 7).
    pub band_rigs: Vec<(String, Space)>,
    /// A Stage Dive's instruments beyond the two fighters (design `docs/studio/2026-12-17-stage-dive-design.md`
    /// section 7: a mixed pair's second instruments, a Free For All's third to sixth), each on a bus of its own:
    /// treated, trimmed over the band and held as the two fighters are, never part of the band, at no Volume slider
    /// of their own. Empty in boxing and Bar Fight.
    pub others: Vec<Part>,
    /// Where a Stage Dive's band stands still while a fighter walks to a special, each from when to when in seconds:
    /// there a fighter is measured against the band's usual level, not against silence ([`heard::over_still_band`]).
    /// Empty in boxing and Bar Fight.
    pub still: Vec<(f64, f64)>,
    /// Whether the peaks are held where they stand, between the samples too, before the mix gets its loudness
    /// ([`loud::hold_between`]), as a Bar Fight's always are. In a Stage Dive everybody hits on the same beats, and
    /// [`loud::to_target`] alone may squeeze all of it for the highest of them: it came out too quiet then, and its drums
    /// far under their place. Not in boxing, whose sound stays as it is.
    pub hold_peaks: bool,
}

impl Plan {
    /// How far over the band each fighter is trimmed to stand, in dB.
    pub fn over_band(&self) -> f64 {
        OVER_BAND - self.band_level
    }

    /// Every fighter in the mix: the two, then [`Plan::others`].
    pub fn fighters(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().chain(&self.others)
    }

    /// Whether `bus` is a fighter's ([`Plan::fighters`]).
    fn is_fighter(&self, bus: &str) -> bool {
        self.fighters().any(|p| p.bus == bus)
    }
}

/// What the master did and reached.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// Each fighter's trim, in dB (0 for a fighter that never sounds in the fight).
    pub trims: [f64; 2],
    /// How far each fighter's target was lowered to meet full-range listeners halfway ([`MEET`]), in dB.
    pub meets: [f64; 2],
    /// How far each fighter stood over the band before its trim, in dB.
    pub over_band: [Option<f64>; 2],
    /// How far each fighter was moved after F2 to hold the balance M1 set ([`hold_balance`]), in dB.
    pub held: [f64; 2],
    /// The loudness and the true peak reached.
    pub reached: loud::Reached,
    /// How far F2 pulls each fighter down while the other is loud ([`pull`]), in dB, where it was asked for.
    pub pulls: Option<[f64; 2]>,
    /// The part of the room's energy under 200 Hz during the fight, where it was asked for ([`master_detail`]).
    pub room_rumble: Option<f64>,
    /// How far the title card's fighters were moved up and its band down ([`intro`]), in dB.
    pub intro: f64,
}

/// `x` times `g`.
fn scaled(x: &[[f64; 2]], g: f64) -> Vec<[f64; 2]> {
    x.iter().map(|f| [f[0] * g, f[1] * g]).collect()
}

fn add(to: &mut [[f64; 2]], x: &[[f64; 2]], g: f64) {
    for (o, f) in to.iter_mut().zip(x) {
        o[0] += f[0] * g;
        o[1] += f[1] * g;
    }
}

/// The first [`NA`] frames, with what lies past them added onto the start.
fn fold(x: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut y = x[..x.len().min(NA)].to_vec();
    if x.len() > NA {
        add(&mut y, &x[NA..], 1.0);
    }
    y
}

/// The buses of `mix` with their gains and the fighters' treatments, before any trim (steps 1 and 2), by name.
/// Split from [`master`] so the level table is measured on exactly what the master trims.
pub fn treated(mix: &Mix, levels: &Levels, plan: &Plan) -> BTreeMap<String, Vec<[f64; 2]>> {
    let (from, to) = plan.window;
    let mut buses = BTreeMap::new();
    for name in mix.bus_names() {
        let x = mix.bus(name).expect("a bus the mix lists");
        let hand = levels.get(name).map_or(1.0, |(gain, _)| gain);
        let part = plan.fighters().find(|p| p.bus == name);
        // the solo is the winner's voice: it follows the winner's level and treatment, and a side's strikes in a Bar
        // Fight are that side's
        let solo = (name == SOLO).then_some(&plan.parts[plan.winner]);
        let strike = blows::STRIKES.iter().position(|b| *b == name).map(|k| &plan.parts[k]);
        let like = part.or(solo).or(strike);
        let mut gain = hand;
        if let Some(p) = like {
            let own = levels.get(&p.bus).map_or(1.0, |(g, _)| g);
            if let (Some(saved), true) = (p.saved, own > 0.0) {
                gain = hand * saved / own;
            }
        }
        let mut y = scaled(x, gain);
        // a band bus's rig (stage 7) is played as a fighter's space is
        let rig = if like.is_none() {
            plan.band_rigs.iter().find(|(b, _)| b == name).map(|(_, sp)| *sp)
        } else {
            None
        };
        if let Some(sp) = like.and_then(|p| p.space).or(rig) {
            // the noise of its room and its width: a fighter's is its own, whichever bus it plays on
            let seed = name.strip_suffix(FIGHTER).unwrap_or(name).bytes().map(u64::from).sum();
            // the amp first, as the player's rig: it sets its own drive from the bus's loudness, so the gain
            // above makes no difference to how it distorts
            if let Some(a) = &sp.amp {
                y = amp::on_bus(&y, a, SRF);
            }
            if let Some(h) = &sp.home {
                y = space::home(&y, h, seed);
            }
            y = space::widen(&y, sp.width, sp.tilt, seed);
        }
        if let Some(p) = like {
            if p.low {
                y = if part.or(strike).is_some() {
                    lows::treat(&y, from, to)
                } else {
                    // the solo sounds after the K.O.: it is measured where it plays
                    lows::treat(&y, to, f64::INFINITY)
                };
            }
            if p.piercing {
                y = highs::treat(&y);
            }
        } else {
            // M6 (stage 2): a band bus the theme names gets the overtones a phone can play
            if plan.band_lows.iter().any(|b| b == name) {
                y = lows::treat(&y, from, to);
            }
            if plan.bass_room {
                y = lows::room_for_bass(&y, from, to);
            }
        }
        buses.insert(name.to_string(), y);
    }
    if let Some(r) = &plan.band_room {
        let len = buses.values().map(Vec::len).max().unwrap_or(0);
        let mut send = vec![[0.0; 2]; len];
        let mut any = false;
        for (name, x) in &buses {
            let fighter = name == SOLO || plan.is_fighter(name);
            if !fighter && r.buses.contains(&name.as_str()) {
                add(&mut send, x, 1.0);
                any = true;
            }
        }
        if any && let Some(wet) = space::home_wet(&send, &r.home, room::SEED) {
            buses.insert(BAND_ROOM.to_string(), wet);
        }
    }
    buses
}

/// The band of a fight: every bus but the fighters' and the solo, summed.
pub fn band(buses: &BTreeMap<String, Vec<[f64; 2]>>, plan: &Plan) -> Vec<[f64; 2]> {
    let len = buses.values().map(Vec::len).max().unwrap_or(0);
    let mut sum = vec![[0.0; 2]; len];
    for (name, x) in buses {
        if name != SOLO && !plan.is_fighter(name) {
            add(&mut sum, x, 1.0);
        }
    }
    sum
}

/// How far the fighter `x` stands over `band` in the fight, dB: where the band sounds when it falls silent for a fighter
/// (`rides`), and in a Bar Fight (`late`) where its turns play plain groove, since everywhere else one of the two gives way
/// to the other on purpose; in a Stage Dive against the band as it usually is where it stands still ([`Plan::still`]).
fn stands(x: &[[f64; 2]], band: &[[f64; 2]], plan: &Plan, late: Option<&Late>, rides: bool) -> Option<f64> {
    let (from, to) = plan.window;
    match late {
        Some(late) => {
            let (x, band) = (late.groove_of(x, plan.window), late.groove_of(band, plan.window));
            heard::over_band(&x, &band, 0.0, f64::INFINITY)
        }
        None if rides => heard::over_a_band_that_rests(x, band, from, to),
        None => heard::over_still_band(x, band, plan.window, &plan.still),
    }
}

/// The mix of a Composed score mastered: see the module notes. `levels` are the bus gains and sends
/// ([`Levels::of`]).
pub fn master(mix: &Mix, levels: &Levels, plan: &Plan) -> (Soundtrack, Report) {
    master_detail(mix, levels, plan, false)
}

/// [`master`]; with `detail` the report also holds what takes time to measure and no render needs.
pub fn master_detail(mix: &Mix, levels: &Levels, plan: &Plan, detail: bool) -> (Soundtrack, Report) {
    mastered(mix, levels, plan, detail, None)
}

/// [`master`] of a Bar Fight: its `late` sounds (the blows, the breaths before them) are laid on after the mix is
/// evened out, so they stay as sharp and as loud as they are written ([`blows`]).
pub fn master_late(mix: &Mix, levels: &Levels, plan: &Plan, late: &Late) -> (Soundtrack, Report) {
    mastered(mix, levels, plan, false, Some(late))
}

/// [`master_detail`], with what a Bar Fight lays on late, if this is one.
fn mastered(mix: &Mix, levels: &Levels, plan: &Plan, detail: bool, late: Option<&Late>) -> (Soundtrack, Report) {
    let (from, to) = plan.window;
    let mut buses = treated(mix, levels, plan);
    // (a match's strikes are no part of what is evened out)
    let strikes = late.map(|_| blows::STRIKES.map(|bus| buses.remove(bus).unwrap_or_default()));
    let len = buses.values().map(Vec::len).max().unwrap_or(0);

    // M1: each fighter to OVER_BAND (less the Band slider) over this fight's band, by at most TRIM up, TRIM_DOWN down.
    let band = band(&buses, plan);
    let over_band = [0, 1].map(|k| stands(buses.get(&plan.parts[k].bus)?, &band, plan, late, false));
    let target = plan.over_band();
    let meets = [0, 1].map(|k| {
        buses
            .get(&plan.parts[k].bus)
            .and_then(|x| heard::low_lift(x, from, to))
            .map_or(0.0, |lift| MEET * lift.max(0.0))
    });
    let trims = [0, 1].map(|k| {
        over_band[k].map_or(0.0, |o| {
            (target + plan.fighter_levels[k] - meets[k] - o).clamp(-TRIM_DOWN, TRIM)
        })
    });
    for (k, &trim) in trims.iter().enumerate() {
        let g = heard::gain(trim);
        let solo = (k == plan.winner).then_some(SOLO);
        for name in [Some(plan.parts[k].bus.as_str()), solo].into_iter().flatten() {
            if let Some(x) = buses.get_mut(name) {
                for f in x.iter_mut() {
                    f[0] *= g;
                    f[1] *= g;
                }
            }
        }
    }
    // a Stage Dive's other instruments: each to its place over the band as the two fighters are
    let others: Vec<(Option<f64>, f64)> = plan
        .others
        .iter()
        .map(|p| {
            let x = buses.get(&p.bus);
            let over = x.and_then(|x| heard::over_still_band(x, &band, (from, to), &plan.still));
            let meet = x
                .and_then(|x| heard::low_lift(x, from, to))
                .map_or(0.0, |lift| MEET * lift.max(0.0));
            (over, over.map_or(0.0, |o| (target - meet - o).clamp(-TRIM_DOWN, TRIM)))
        })
        .collect();
    for (p, &(_, trim)) in plan.others.iter().zip(&others) {
        let g = heard::gain(trim);
        if let Some(x) = buses.get_mut(&p.bus) {
            for f in x.iter_mut() {
                f[0] *= g;
                f[1] *= g;
            }
        }
    }
    drop(band);
    let mut places: Vec<Option<f64>> = (0..2)
        .map(|k| over_band[k].map(|o| o + trims[k]))
        .chain(others.iter().map(|&(o, trim)| o.map(|o| o + trim)))
        .collect();
    let intro = intro(&mut buses, plan, &places);
    // the silences, now that everybody has their place: what they leave is what the next step has to hold
    let rides = !mix.rides().is_empty();
    if rides {
        ride(&mut buses, mix, plan);
        let band = self::band(&buses, plan);
        places = (plan.fighters())
            .map(|p| stands(buses.get(&p.bus)?, &band, plan, late, true))
            .collect();
    }

    // F3: what each bus sends to the room. A fighter sends by its kind; the band's buses keep their own sends.
    let mut send = vec![[0.0; 2]; len];
    let mut dry = vec![[0.0; 2]; len];
    for (name, x) in &buses {
        let part = plan.fighters().find(|p| &p.bus == name);
        let amount = match part {
            Some(p) => room::send(p.low, p.piercing),
            None => levels.get(name).map_or(0.0, |(_, send)| send),
        };
        add(&mut send, x, amount);
        add(&mut dry, x, 1.0);
    }
    let mut wet = room::wet(&send, room::SEED);
    drop(send);
    let (dry_level, wet_level) = (
        heard::integrated(heard::span(&dry, from, to)),
        heard::integrated(heard::span(&wet, from, to)),
    );
    let room_gain = if dry_level > -70.0 && wet_level > -70.0 {
        heard::gain(dry_level - room::UNDER - wet_level)
    } else {
        0.0
    };
    for f in &mut wet {
        f[0] *= room_gain;
        f[1] *= room_gain;
    }
    add(&mut dry, &wet, 1.0);
    let room_rumble = detail.then(|| heard::share(heard::span(&wet, from, to), heard::RUMBLE));
    drop(wet);

    // The fold, then F2 and F1 on the mix and, with the same gains, on the stems.
    let mut m = fold(&dry);
    drop(dry);
    let mut stems: BTreeMap<String, Vec<[f64; 2]>> = buses.iter().map(|(name, x)| (name.clone(), fold(x))).collect();
    drop(buses);
    let before: Option<[Vec<[f64; 2]>; 2]> =
        detail.then(|| [0, 1].map(|k| stems.get(&plan.parts[k].bus).cloned().unwrap_or_default()));
    bands::compress(&mut m, stems.values_mut());
    let all_held = hold_balance(&mut m, &mut stems, plan, late, &places, rides);
    let held = [all_held[0], all_held[1]];
    // how far F2 pulls each fighter down while the other is loud (F2's "done when"), from the stems either side
    let pulls = before.map(|before| {
        [0, 1].map(|k| {
            let after = stems.get(&plan.parts[k].bus).map_or(&[][..], Vec::as_slice);
            let other = &before[1 - k];
            let g = heard::gain(-held[k]);
            let after: Vec<[f64; 2]> = after.iter().map(|f| [f[0] * g, f[1] * g]).collect();
            pull(
                heard::span(&before[k], from, to),
                heard::span(&after, from, to),
                heard::span(other, from, to),
            )
        })
    });
    if let (Some(late), Some(strikes)) = (late, strikes) {
        let place = [0, 1].map(|k| over_band[k].map(|o| o + trims[k]));
        blows::lay_on(&mut m, &mut stems, strikes, plan, late, place, room_gain);
    }
    let mut each: Vec<&mut Vec<[f64; 2]>> = stems.values_mut().collect();
    if late.is_some() || plan.hold_peaks {
        loud::hold_between(&mut m, &mut each, loud::TARGET, loud::PEAK);
    }
    let mut reached = loud::to_target(&mut m, &mut each, loud::TARGET, loud::PEAK);
    if plan.hold_peaks {
        // (whoever is nothing but hits loses the most by that: once more, with everybody back in their places)
        hold_balance(&mut m, &mut stems, plan, late, &places, rides);
        let mut each: Vec<&mut Vec<[f64; 2]>> = stems.values_mut().collect();
        loud::hold_between(&mut m, &mut each, loud::TARGET, loud::PEAK);
        reached = loud::to_target(&mut m, &mut each, loud::TARGET, loud::PEAK);
    }
    (
        Soundtrack { master: m, stems },
        Report {
            trims,
            meets,
            over_band,
            held,
            reached,
            room_rumble,
            pulls,
            intro,
        },
    )
}

/// Turns the buses down where a fighter's part has asked for it ([`Mix::ride`]). The band's room is made of the band's buses
/// and goes down with them.
fn ride(buses: &mut BTreeMap<String, Vec<[f64; 2]>>, mix: &Mix, plan: &Plan) {
    let rides = mix.rides();
    let room = plan.band_room.iter().flat_map(|r| r.buses).find_map(|b| rides.get(*b));
    for (name, x) in buses.iter_mut() {
        if let Some(r) = if name == BAND_ROOM { room } else { rides.get(name) } {
            Ride::over(r, x);
        }
    }
}

/// The title card's balance: where the fighters stand lower over the band before FIGHT! than in the fight (`stands`,
/// each fighter's place over the band after its trim), half the difference goes onto the fighters and half comes
/// off the band's music, by at most [`INTRO`] dB each, easing back over the last [`INTRO_EASE`] seconds before
/// FIGHT!. One move for both fighters, so they stay as they are to each other. Returns the move, in dB (0 where the
/// fighters are heard as well as in the fight, or play nothing before it).
fn intro(buses: &mut BTreeMap<String, Vec<[f64; 2]>>, plan: &Plan, stands: &[Option<f64>]) -> f64 {
    let fight = plan.window.0;
    let band = band(buses, plan);
    let short: Vec<f64> = plan
        .fighters()
        .zip(stands)
        .filter_map(|(p, stand)| {
            let now = heard::over_band(buses.get(&p.bus)?, &band, 0.0, fight)?;
            Some((*stand)? - now)
        })
        .collect();
    drop(band);
    if short.is_empty() {
        return 0.0;
    }
    let by = (short.iter().sum::<f64>() / short.len() as f64 / 2.0).clamp(0.0, INTRO);
    if by < 0.05 {
        return 0.0;
    }
    let (end, ease) = ((fight * SRF) as usize, (INTRO_EASE.min(fight) * SRF) as usize);
    for (name, x) in buses.iter_mut() {
        let db = if plan.is_fighter(name) {
            by
        } else if name == SOLO || name == FX {
            continue;
        } else {
            -by
        };
        for (i, f) in x.iter_mut().take(end).enumerate() {
            let left = (end - i).min(ease) as f64 / ease.max(1) as f64;
            let g = heard::gain(db * left);
            f[0] *= g;
            f[1] *= g;
        }
    }
    by
}

/// The most [`hold_balance`] moves a fighter by, in dB.
pub const HOLD: f64 = 3.0;

/// After F2 each fighter is brought back to where M1 left it against the band, by at most [`HOLD`] dB: the three
/// ranges are compressed by the mix's level, which the band leads, so a fighter in other ranges than the band's
/// can come out a little louder or softer against it. `places` is where that was, measured as [`stands`] does with `late` and
/// `rides`. The stem moves and the mix by the same sound (the mix
/// after F2 is the sum of its stems and the room, so this is exact). Returns each fighter's move, in dB.
fn hold_balance(
    m: &mut [[f64; 2]],
    stems: &mut BTreeMap<String, Vec<[f64; 2]>>,
    plan: &Plan,
    late: Option<&Late>,
    places: &[Option<f64>],
    rides: bool,
) -> Vec<f64> {
    let band = band(stems, plan);
    let mut held = vec![0.0; places.len()];
    for (k, p) in plan.fighters().enumerate().take(held.len()) {
        let (Some(before), Some(x)) = (places[k], stems.get(&p.bus)) else {
            continue;
        };
        let Some(now) = stands(x, &band, plan, late, rides) else {
            continue;
        };
        held[k] = (before - now).clamp(-HOLD, HOLD);
    }
    drop(band);
    for ((k, p), &d) in plan.fighters().enumerate().zip(&held) {
        if d == 0.0 {
            continue;
        }
        let g = heard::gain(d);
        let solo = (k == plan.winner).then_some(SOLO);
        for name in [Some(p.bus.as_str()), solo].into_iter().flatten() {
            if let Some(x) = stems.get_mut(name) {
                for (o, f) in m.iter_mut().zip(x.iter_mut()) {
                    let (l, r) = (f[0] * g, f[1] * g);
                    o[0] += l - f[0];
                    o[1] += r - f[1];
                    *f = [l, r];
                }
            }
        }
    }
    held
}

/// How far a gain pulls a sound down while another one is loud, in dB: `after / before` of the sound in 50 ms
/// blocks where it sounds (within 20 dB of its loudest), its mean over the blocks where `other` is quiet (under its
/// median) less its mean where `other` is loud (its top quarter). 0 when either set is empty.
pub fn pull(before: &[[f64; 2]], after: &[[f64; 2]], other: &[[f64; 2]]) -> f64 {
    let block = 2_400;
    let n = before.len().min(after.len()).min(other.len()) / block;
    let rms = |x: &[[f64; 2]], i: usize| {
        let b = &x[i * block..(i + 1) * block];
        (b.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum::<f64>() / (2 * block) as f64).sqrt()
    };
    let mine: Vec<f64> = (0..n).map(|i| rms(before, i)).collect();
    let top = mine.iter().copied().fold(0.0, f64::max);
    let on: Vec<usize> = (0..n).filter(|&i| mine[i] > top * 0.1 && mine[i] > 0.0).collect();
    let theirs: Vec<f64> = on.iter().map(|&i| rms(other, i)).collect();
    if on.is_empty() {
        return 0.0;
    }
    let median = crate::dsp::percentile(&theirs, 50.0);
    let loud = crate::dsp::percentile(&theirs, 75.0);
    let gain = |i: usize| heard::db(rms(after, i) / mine[i]);
    let mean = |pick: &dyn Fn(f64) -> bool| {
        let g: Vec<f64> = on
            .iter()
            .zip(&theirs)
            .filter(|(_, t)| pick(**t))
            .map(|(&i, _)| gain(i))
            .collect();
        (!g.is_empty()).then(|| g.iter().sum::<f64>() / g.len() as f64)
    };
    match (mean(&|t| t < median), mean(&|t| t >= loud)) {
        (Some(q), Some(l)) => q - l,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Band slider moves the fighters' target against the band, dB for dB.
    #[test]
    fn the_band_level_lowers_the_fighters_against_the_band() {
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        let mut plan = Plan {
            parts: [part("flute"), part("tuba")],
            window: (5.0, 50.0),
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
        };
        assert_eq!(plan.over_band(), OVER_BAND);
        plan.band_level = 4.0;
        assert_eq!(plan.over_band(), OVER_BAND - 4.0);
        plan.band_level = -2.5;
        assert_eq!(plan.over_band(), OVER_BAND + 2.5);
    }

    /// The title card: fighters that stand lower over the band before FIGHT! than in the fight come up and the
    /// band's music comes down by as much, half the difference each and [`INTRO`] dB at most, back to the fight's
    /// balance at FIGHT!; the effects stay, and fighters that are heard as well as in the fight are left alone.
    #[test]
    fn the_title_card_brings_quiet_fighters_up_to_their_place_over_the_band() {
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        let plan = Plan {
            parts: [part("cello"), part("bass")],
            window: (3.0, 8.0),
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
        };
        let mut r = bf_core::rng::Generator::new(5);
        let mut noise = |level: f64| -> Vec<[f64; 2]> {
            let mut z = vec![0.0; 8 * 48_000];
            r.fill_normal(0.0, level, &mut z);
            z.iter().map(|v| [*v, *v]).collect()
        };
        let made: BTreeMap<String, Vec<[f64; 2]>> = [("cello", 0.05), ("bass", 0.05), ("drums", 0.1), (FX, 0.1)]
            .into_iter()
            .map(|(bus, level)| (bus.to_string(), noise(level)))
            .collect();
        // the fighters stand 6 dB lower before FIGHT! than their place: 3 dB onto them, 3 dB off the band
        let now = heard::over_band(&made["cello"], &band(&made, &plan), 0.0, 3.0).unwrap();
        let mut buses = made.clone();
        let by = intro(&mut buses, &plan, &[Some(now + 6.0), Some(now + 6.0)]);
        assert!((by - 3.0).abs() < 0.3, "{by}");
        let g = heard::gain(by);
        for (bus, g) in [("cello", g), ("bass", g), ("drums", 1.0 / g), (FX, 1.0)] {
            assert!(
                (buses[bus][48_000][0] - made[bus][48_000][0] * g).abs() < 1e-12,
                "{bus}"
            );
            // back to the fight's balance at FIGHT!, and nothing after it is touched
            let at = 3 * 48_000 - 1;
            assert!((buses[bus][at][0] / made[bus][at][0] - 1.0).abs() < 1e-3, "{bus}");
            assert_eq!(buses[bus][3 * 48_000..], made[bus][3 * 48_000..], "{bus}");
        }
        // far under their place: the most it moves
        let mut buses = made.clone();
        assert_eq!(intro(&mut buses, &plan, &[Some(now + 30.0), None]), INTRO);
        // heard as well as in the fight, or better: left alone
        let mut buses = made.clone();
        assert_eq!(intro(&mut buses, &plan, &[Some(now - 2.0), Some(now)]), 0.0);
        assert_eq!(buses, made);
        // a fighter that plays nothing before FIGHT! has no place there to hold
        let mut buses = made.clone();
        for f in buses.get_mut("cello").unwrap().iter_mut().take(3 * 48_000) {
            *f = [0.0; 2];
        }
        assert_eq!(intro(&mut buses, &plan, &[Some(now + 6.0), None]), 0.0);
    }

    /// A fighter's Volume slider moves its own trim, dB for dB, and leaves the other fighter's where it was.
    #[test]
    fn a_fighters_level_moves_its_own_trim() {
        use crate::mix::Sig;
        let mut mix = Mix::new(4.0);
        let mut r = bf_core::rng::Generator::new(11);
        for (bus, pan) in [("flute", -0.3), ("tuba", 0.3), ("drums", 0.0)] {
            let mut z = vec![0.0; 3 * 48_000];
            r.fill_normal(0.0, 0.1, &mut z);
            mix.place(bus, &Sig::Mono(z), 0.5, 1.0, pan);
        }
        let levels = Levels::new();
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        let mut plan = Plan {
            parts: [part("flute"), part("tuba")],
            window: (0.6, 3.4),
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
        };
        let usual = master(&mix, &levels, &plan).1.trims;
        plan.fighter_levels = [1.5, -2.5];
        let tuned = master(&mix, &levels, &plan).1.trims;
        assert!((tuned[0] - usual[0] - 1.5).abs() < 1e-9, "{usual:?} then {tuned:?}");
        assert!((tuned[1] - usual[1] + 2.5).abs() < 1e-9, "{usual:?} then {tuned:?}");
        plan.fighter_levels = [0.0, -2.5];
        assert_eq!(
            master(&mix, &levels, &plan).1.trims[0],
            usual[0],
            "the other fighter stays"
        );
    }

    /// A low fighter's target gives back half of what its lows add on full-range speakers; a fighter with no lows
    /// keeps its target.
    #[test]
    fn a_low_fighter_meets_full_range_listeners_halfway() {
        use crate::mix::Sig;
        let mut mix = Mix::new(4.0);
        let tone = |hz: f64, g: f64| -> Vec<f64> {
            (0..3 * 48_000)
                .map(|i| g * bf_core::dmath::sin(std::f64::consts::TAU * hz * i as f64 / 48_000.0))
                .collect()
        };
        // a "tuba": a low note with an overtone a small speaker plays; a "flute": the overtone's range alone
        let low: Vec<f64> = tone(90.0, 0.3)
            .iter()
            .zip(tone(450.0, 0.1))
            .map(|(a, b)| a + b)
            .collect();
        mix.place("tuba", &Sig::Mono(low), 0.5, 1.0, 0.0);
        mix.place("flute", &Sig::Mono(tone(900.0, 0.1)), 0.5, 1.0, 0.0);
        let mut r = bf_core::rng::Generator::new(3);
        let mut z = vec![0.0; 3 * 48_000];
        r.fill_normal(0.0, 0.05, &mut z);
        mix.place("drums", &Sig::Mono(z), 0.5, 1.0, 0.0);
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        let plan = Plan {
            parts: [part("flute"), part("tuba")],
            window: (0.6, 3.4),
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
        };
        let report = master(&mix, &Levels::new(), &plan).1;
        assert!(report.meets[0].abs() < 0.1, "the flute: {:?}", report.meets);
        assert!(report.meets[1] > 1.0, "the tuba: {:?}", report.meets);
        for k in 0..2 {
            let stands = report.over_band[k].unwrap() + report.trims[k];
            assert!(report.trims[k].abs() < TRIM, "{report:?}");
            assert!((stands - (OVER_BAND - report.meets[k])).abs() < 1e-9, "{report:?}");
        }
    }

    /// A fighter far over its band is turned all the way down to its place; one far under it comes up by [`TRIM`]
    /// at the most.
    #[test]
    fn a_fighter_is_turned_down_further_than_it_is_turned_up() {
        use crate::mix::Sig;
        let mut mix = Mix::new(4.0);
        let tone = |hz: f64, g: f64| -> Vec<f64> {
            (0..3 * 48_000)
                .map(|i| g * bf_core::dmath::sin(std::f64::consts::TAU * hz * i as f64 / 48_000.0))
                .collect()
        };
        mix.place("loud", &Sig::Mono(tone(900.0, 0.5)), 0.5, 1.0, 0.0);
        mix.place("faint", &Sig::Mono(tone(700.0, 0.004)), 0.5, 1.0, 0.0);
        let mut r = bf_core::rng::Generator::new(3);
        let mut z = vec![0.0; 3 * 48_000];
        r.fill_normal(0.0, 0.05, &mut z);
        mix.place("drums", &Sig::Mono(z), 0.5, 1.0, 0.0);
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        let plan = Plan {
            parts: [part("loud"), part("faint")],
            window: (0.6, 3.4),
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
        };
        let report = master(&mix, &Levels::new(), &plan).1;
        assert!(report.trims[0] < -TRIM && report.trims[0] > -TRIM_DOWN, "{report:?}");
        let stands = report.over_band[0].unwrap() + report.trims[0];
        assert!((stands - (OVER_BAND - report.meets[0])).abs() < 1e-9, "{report:?}");
        assert_eq!(report.trims[1], TRIM, "{report:?}");
    }

    /// A fighter with no space comes out of `treated` as before (its gain only); one with a space is widened, its
    /// mono sum kept, and so is its solo when it wins; one with an amp plays through it, the solo too.
    #[test]
    fn a_part_without_space_is_untouched() {
        use crate::mix::Sig;
        let mut mix = Mix::new(2.0);
        let mut r = bf_core::rng::Generator::new(5);
        for (bus, pan) in [("flute", -0.3), ("tuba", 0.3), (SOLO, 0.0), ("drums", 0.0)] {
            let mut z = vec![0.0; 48_000];
            r.fill_normal(0.0, 0.2, &mut z);
            mix.place(bus, &Sig::Mono(z), 0.1, 1.0, pan);
        }
        let mut levels = Levels::new();
        for (bus, gain) in [("flute", 0.8), ("tuba", 0.6), (SOLO, 0.7), ("drums", 0.5)] {
            levels.set(bus, gain, 0.1);
        }
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        let mut plan = Plan {
            parts: [part("flute"), part("tuba")],
            window: (0.2, 1.8),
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
        };
        let plain = treated(&mix, &levels, &plan);
        for bus in ["flute", "tuba", SOLO, "drums"] {
            let g = levels.get(bus).map_or(1.0, |(g, _)| g);
            assert_eq!(plain[bus], scaled(mix.bus(bus).expect("a bus"), g), "{bus}");
        }
        plan.parts[0].space = Some(Space {
            width: 0.35,
            tilt: 0.12,
            home: None,
            amp: None,
        });
        let wide = treated(&mix, &levels, &plan);
        for bus in ["flute", SOLO] {
            assert_ne!(wide[bus], plain[bus], "{bus}");
            for (a, b) in wide[bus].iter().zip(&plain[bus]) {
                assert!(((a[0] + a[1]) - (b[0] + b[1])).abs() < 1e-12, "{bus}");
            }
        }
        assert_eq!(wide["tuba"], plain["tuba"]);
        assert_eq!(wide["drums"], plain["drums"]);
        // an amp: on the fighter's bus and its solo, each through its own, each as loud as it was; the others
        // untouched
        plan.parts[0].space = Some(Space {
            width: 0.0,
            tilt: 0.0,
            home: None,
            amp: Some(amp::Amp::HIGH_GAIN),
        });
        let amped = treated(&mix, &levels, &plan);
        for bus in ["flute", SOLO] {
            assert_ne!(amped[bus], plain[bus], "{bus}");
            assert_eq!(amped[bus], amp::on_bus(&plain[bus], &amp::Amp::HIGH_GAIN, SRF), "{bus}");
            assert!(
                (heard::integrated(&amped[bus]) - heard::integrated(&plain[bus])).abs() < 0.5,
                "{bus}"
            );
        }
        assert_eq!(amped["tuba"], plain["tuba"]);
        assert_eq!(amped["drums"], plain["drums"]);
    }

    /// A fighter sounds the same on whichever bus it plays: beside a band with a flute the FLUTE's bus has another
    /// name ([`crate::music::fighter_bus`]), and its room and its width are still its own.
    #[test]
    fn a_fighters_room_is_the_same_on_any_bus() {
        use crate::mix::Sig;
        let heard_on = |bus: &str| {
            let mut mix = Mix::new(2.0);
            let mut z = vec![0.0; 48_000];
            bf_core::rng::Generator::new(5).fill_normal(0.0, 0.2, &mut z);
            mix.place(bus, &Sig::Mono(z), 0.1, 1.0, 0.0);
            let part = |bus: &str, space| Part {
                bus: bus.to_string(),
                saved: None,
                low: false,
                piercing: false,
                space,
            };
            let home = Some(space::Home {
                length: 0.4,
                under: 12.0,
                hp: 200.0,
            });
            let space = Space {
                width: 0.35,
                tilt: 0.12,
                home,
                amp: None,
            };
            let plan = Plan {
                parts: [part(bus, Some(space)), part("tuba", None)],
                window: (0.2, 1.8),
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
            };
            treated(&mix, &Levels::new(), &plan).remove(bus).expect("the bus")
        };
        assert!(
            heard_on("flute") == heard_on("flute fighter"),
            "the bus's name changed the sound"
        );
    }

    /// Stage 7: a band bus's rig plays it through its amp (the others untouched), and the band's room is one bus of
    /// its own made from the buses it names only (never a fighter's, even when named), `under` LU under them and
    /// holding nothing under its high-pass; with no room there is no such bus.
    #[test]
    fn the_band_has_its_rigs_and_its_own_room() {
        use crate::mix::Sig;
        let mut mix = Mix::new(3.0);
        let mut r = bf_core::rng::Generator::new(9);
        for (bus, pan) in [
            ("flute", -0.3),
            ("tuba", 0.3),
            ("guitar", 0.2),
            ("piano", -0.2),
            ("drums", 0.0),
        ] {
            let mut z = vec![0.0; 96_000];
            r.fill_normal(0.0, 0.2, &mut z);
            mix.place(bus, &Sig::Mono(z), 0.1, 1.0, pan);
        }
        let levels = Levels::new();
        let part = |bus: &str| Part {
            bus: bus.to_string(),
            saved: None,
            low: false,
            piercing: false,
            space: None,
        };
        let mut plan = Plan {
            parts: [part("flute"), part("tuba")],
            window: (0.2, 2.8),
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
        };
        let plain = treated(&mix, &levels, &plan);
        assert!(!plain.contains_key(BAND_ROOM));
        plan.band_rigs = vec![(
            "guitar".to_string(),
            Space {
                width: 0.0,
                tilt: 0.0,
                home: None,
                amp: Some(amp::Amp::HIGH_GAIN),
            },
        )];
        let home = space::Home {
            length: 0.8,
            under: 16.0,
            hp: 250.0,
        };
        plan.band_room = Some(BandRoom {
            home,
            buses: &["guitar", "piano", "flute"],
        });
        let band = treated(&mix, &levels, &plan);
        assert_eq!(band["guitar"], amp::on_bus(&plain["guitar"], &amp::Amp::HIGH_GAIN, SRF));
        for bus in ["flute", "tuba", "piano", "drums"] {
            assert_eq!(band[bus], plain[bus], "{bus}");
        }
        // the room is the named band buses' (the fighter's flute left out), at its level under them
        let mut send = band["guitar"].clone();
        add(&mut send, &band["piano"], 1.0);
        let room = &band[BAND_ROOM];
        assert_eq!(room, &space::home_wet(&send, &home, room::SEED).expect("a room"));
        let under = heard::integrated(&send) - heard::integrated(room);
        assert!((under - 16.0).abs() < 0.5, "{under}");
        assert!(
            heard::share(room, (20.0, 200.0)) < 0.05,
            "{}",
            heard::share(room, (20.0, 200.0))
        );
    }
}
