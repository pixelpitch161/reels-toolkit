//! What the fight says happened, sorted by move: the Ukulele's own events, read once. Everything the picture (and the sound)
//! of its second form shows comes from here, so no frame needs the one before it.

use bf_core::event::Event;
use bf_core::recording::Recording;
use bf_core::surfing::{Kind, Wave};

use super::ink::{W2, lerp};

/// What the engine says at one moment (`uk_pose`, 30 a second; heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pose {
    pub(crate) t: f64,
    /// 0 between two waves, 1 on one, 2 a wipeout, 3 lost, 4 the palm, 5 the lava, 6 the big one.
    pub(crate) mode: i64,
    pub(crate) me_z: f64,
    /// What the enemy does (`brain::ukulele::Does`), how high it is, how far it has turned over (degrees).
    pub(crate) does: i64,
    pub(crate) foe_z: f64,
    pub(crate) turn: f64,
    /// The palm's shadow.
    pub(crate) spot: W2,
}

/// What the enemy does, by its number in [`Pose::does`].
pub(crate) mod does {
    pub(crate) const OWN: i64 = 0;
    pub(crate) const WET: i64 = 1;
    pub(crate) const FALLS: i64 = 2;
    pub(crate) const THROWN: i64 = 3;
    pub(crate) const FLAT: i64 = 4;
    pub(crate) const RIDDEN: i64 = 7;
    pub(crate) const DECK: i64 = 8;
    pub(crate) const UNDER: i64 = 9;
    pub(crate) const GONE: i64 = 10;
    pub(crate) const DROPS: i64 = 11;
    pub(crate) const SOAKED: i64 = 12;
}

/// A blow of a wave: how it had the enemy, where, which way it goes, when it is there, where.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blow {
    pub(crate) t: f64,
    pub(crate) how: i64,
    pub(crate) at: W2,
    pub(crate) u: W2,
    pub(crate) t1: f64,
    pub(crate) to: W2,
    pub(crate) kind: i64,
}

/// A wave.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Surf {
    pub(crate) w: Wave,
    /// Which wave of the fight it is, from 1.
    pub(crate) n: i64,
    /// Nobody is on it.
    pub(crate) empty: bool,
    /// When it was there, how it had the enemy (0 full, 1 foam, 2 over, 3 gone), where.
    pub(crate) catch: Option<(f64, i64, W2)>,
    pub(crate) blow: Option<Blow>,
    /// The enemy at the ropes.
    pub(crate) slam: Option<(f64, W2)>,
    /// What it still carries of the last special: 0 nothing, 1 a coconut, 2 the crab on the stump, 3 a seedling.
    pub(crate) carries: i64,
}

impl Surf {
    /// When its rider gets on it, and when it leaves it (seconds).
    pub(crate) fn on(&self) -> (f64, f64) {
        let beat = self.w.beat;
        (self.w.ta - beat, self.w.ta + self.w.kind.over() * beat)
    }
}

/// A wipeout.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wipe {
    pub(crate) t: f64,
    pub(crate) at: W2,
    pub(crate) land: f64,
    pub(crate) u: W2,
    /// The board has made up its mind: when, where, on whom.
    pub(crate) drop: Option<(f64, W2, usize)>,
    pub(crate) bonk: Option<(f64, W2, usize, bool)>,
    pub(crate) end: f64,
}

/// A coconut: when it is let go, where it falls, when, on whom, whether it hit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Nut {
    pub(crate) t: f64,
    pub(crate) at: W2,
    pub(crate) land: f64,
    pub(crate) who: usize,
    pub(crate) hit: bool,
}

/// A FACEPALM.
#[derive(Clone, Debug, Default)]
pub(crate) struct Palm {
    pub(crate) t0: f64,
    pub(crate) end: f64,
    pub(crate) beat: f64,
    pub(crate) root: W2,
    pub(crate) notches: Vec<f64>,
    /// The hand stands still: when, where, when it comes down, whether the leash slipped.
    pub(crate) lock: Option<(f64, W2, f64, bool)>,
    pub(crate) smack: Option<(f64, W2, bool)>,
    pub(crate) nuts: Vec<Nut>,
}

/// A hop from rock to rock.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pop {
    pub(crate) t: f64,
    pub(crate) from: W2,
    pub(crate) to: W2,
    pub(crate) t1: f64,
}

/// A FLOOR IS LAVA.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lava {
    pub(crate) t0: f64,
    pub(crate) end: f64,
    pub(crate) beat: f64,
    pub(crate) rocks: [usize; 3],
    pub(crate) pops: Vec<Pop>,
    /// The rocks that sank: when, which.
    pub(crate) sinks: Vec<(f64, usize)>,
    pub(crate) mount: Option<(f64, f64)>,
    /// The enemy is surfed: from when to when, from where to where.
    pub(crate) ride: Option<(f64, f64, W2, W2)>,
    pub(crate) carves: Vec<(f64, W2)>,
    pub(crate) hiss: Option<(f64, W2, W2)>,
    holds: Vec<(f64, f64, f64)>,
}

/// The HANG TEN.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tube {
    pub(crate) t0: f64,
    pub(crate) end: Option<f64>,
    pub(crate) beat: f64,
    /// The ripples: let go, there, where.
    pub(crate) ripples: Vec<(f64, f64, W2)>,
    /// Its hits: when, which, where.
    pub(crate) hits: Vec<(f64, i64, W2)>,
    /// The enemy slides: from when to when, from where to where.
    pub(crate) slides: Vec<(f64, f64, W2, W2)>,
    /// When a K.O. shut it before its time.
    pub(crate) shut: Option<f64>,
    holds: Vec<(f64, f64, f64)>,
}

/// The beat at which the tube shuts and the arena is there again.
const SHUTS: f64 = 18.0;

/// Beats since `t0`, with the times it stood still taken out.
fn since(t0: f64, beat: f64, holds: &[(f64, f64, f64)], t: f64) -> f64 {
    let mut late = 0.0;
    for &(from, until, at) in holds {
        if t >= from && t < until {
            return at;
        }
        if t >= until {
            late += until - from;
        }
    }
    (t - t0 - late) / beat
}

impl Lava {
    pub(crate) fn since(&self, t: f64) -> f64 {
        since(self.t0, self.beat, &self.holds, t)
    }

    /// The time at which it is `b` beats old, for `b` after the last standstill.
    pub(crate) fn at(&self, b: f64) -> f64 {
        self.t0 + b * self.beat + self.holds.iter().map(|h| h.1 - h.0).sum::<f64>()
    }
}

impl Tube {
    pub(crate) fn since(&self, t: f64) -> f64 {
        if let Some(shut) = self.shut.filter(|&x| t >= x) {
            return SHUTS + (t - shut) / self.beat;
        }
        since(self.t0, self.beat, &self.holds, t)
    }

    pub(crate) fn at(&self, b: f64) -> f64 {
        self.t0 + b * self.beat + self.holds.iter().map(|h| h.1 - h.0).sum::<f64>()
    }
}

/// Everything of the Ukulele's in one fight.
#[derive(Clone, Debug, Default)]
pub(crate) struct Story {
    pub(crate) poses: Vec<Pose>,
    pub(crate) surfs: Vec<Surf>,
    pub(crate) wipes: Vec<Wipe>,
    pub(crate) tails: Vec<(f64, W2)>,
    pub(crate) palms: Vec<Palm>,
    pub(crate) lavas: Vec<Lava>,
    pub(crate) tube: Option<Tube>,
}

fn w2(e: &Event, i: usize) -> W2 {
    [e.f(i), e.f(i + 1)]
}

/// The last of `all` that began by `t`.
pub(crate) fn last<T>(all: &[T], t: f64, when: impl Fn(&T) -> f64) -> Option<&T> {
    all.iter().rev().find(|a| when(a) <= t + 1e-9)
}

impl Story {
    /// The fight ends at `ko`, in the middle of whatever is going on: the water runs out, the lava is cold, the ring lies on its
    /// frame again.
    pub(crate) fn closed(mut self, ko: f64) -> Story {
        if !ko.is_finite() {
            return self;
        }
        self.surfs.retain(|w| w.w.crest(ko) > -bf_core::surfing::A - 1.0);
        if let Some(w) = self.surfs.last_mut().filter(|w| ko < w.w.ta + w.w.kind.blow() * w.w.beat - 0.01) {
            w.w.fell.get_or_insert(ko);
        }
        if let Some(d) = self.palms.last_mut() {
            d.end = d.end.min(ko);
        }
        if let Some(d) = self.lavas.last_mut() {
            d.end = d.end.min(ko);
        }
        if let Some(d) = self.tube.as_mut().filter(|d| d.end.is_none()) {
            match d.since(ko) {
                b if b < 4.0 => d.end = Some(ko),
                b if b < SHUTS => d.shut = Some(ko),
                _ => d.end = Some(d.at(25.0)),
            }
        }
        self
    }

    /// Reads fighter `k`'s events (an event's own numbers start at index 3).
    #[allow(clippy::too_many_lines)]
    pub(crate) fn of(rec: &Recording, k: usize) -> Story {
        let mut s = Story::default();
        for e in rec.events.iter().filter(|e| e.who() == Some(k)) {
            let (t, kind) = (e.t, e.kind.as_str());
            if !kind.starts_with("uk") {
                continue;
            }
            match kind {
                "uk_pose" => s.poses.push(Pose {
                    t,
                    mode: e.i(3),
                    me_z: e.f(4),
                    does: e.i(5),
                    foe_z: e.f(6),
                    turn: e.f(7),
                    spot: w2(e, 8),
                }),
                "uk_wave" => s.surfs.push(Surf {
                    w: Wave {
                        kind: Kind::of(e.i(3)),
                        side: e.i(4),
                        ta: e.f(5),
                        beat: e.f(6),
                        aim: w2(e, 7),
                        ram: e.i(10) == 1,
                        fell: None,
                        calm: None,
                    },
                    n: e.i(9),
                    empty: e.i(11) == 1,
                    catch: None,
                    blow: None,
                    slam: None,
                    carries: 0,
                }),
                "uk_tail" => s.tails.push((t, w2(e, 3))),
                "uk_catch" => {
                    if let Some(w) = s.surfs.last_mut() {
                        w.catch = Some((t, e.i(3), w2(e, 4)));
                    }
                }
                "uk_blow" => {
                    if let Some(w) = s.surfs.last_mut() {
                        w.blow = Some(Blow {
                            t,
                            how: e.i(3),
                            at: w2(e, 4),
                            u: w2(e, 6),
                            t1: e.f(8),
                            to: w2(e, 9),
                            kind: e.i(11),
                        });
                    }
                }
                "uk_slam" => {
                    if let Some(w) = s.surfs.last_mut() {
                        w.slam = Some((t, w2(e, 3)));
                    }
                }
                "uk_wipe" => {
                    if let Some(w) = s.surfs.last_mut() {
                        w.w.fell = Some(t);
                    }
                    s.wipes.push(Wipe {
                        t,
                        at: w2(e, 3),
                        land: e.f(5),
                        u: w2(e, 6),
                        drop: None,
                        bonk: None,
                        end: e.f(5) + 0.3,
                    });
                }
                "uk_drop" => {
                    if let Some(w) = s.wipes.last_mut() {
                        w.drop = Some((t, w2(e, 3), e.i(6) as usize));
                    }
                }
                "uk_bonk" => {
                    if let Some(w) = s.wipes.last_mut() {
                        w.bonk = Some((t, w2(e, 3), e.i(5) as usize, e.i(6) == 1));
                    }
                }
                "uk_off" => {
                    if let Some(w) = s.surfs.last_mut().filter(|w| t < w.on().1) {
                        w.w.fell.get_or_insert(t);
                    }
                }
                "uk_hold" => {
                    let h = (t, e.f(5), e.f(4));
                    if e.i(3) == 1 {
                        if let Some(d) = s.lavas.last_mut() {
                            d.holds.push(h);
                        }
                    } else if let Some(d) = s.tube.as_mut() {
                        d.holds.push(h);
                    }
                }
                "ukp_start" => s.palms.push(Palm {
                    t0: e.f(3),
                    end: f64::MAX,
                    beat: e.f(6),
                    root: w2(e, 4),
                    ..Palm::default()
                }),
                "ukl_start" => s.lavas.push(Lava {
                    t0: e.f(3),
                    end: f64::MAX,
                    beat: e.f(4),
                    rocks: std::array::from_fn(|i| e.i(5 + i) as usize),
                    ..Lava::default()
                }),
                "ukt_start" => {
                    s.tube = Some(Tube {
                        t0: e.f(3),
                        beat: e.f(4),
                        ..Tube::default()
                    });
                }
                _ => {
                    if let (true, Some(d)) = (kind.starts_with("ukp_"), s.palms.last_mut()) {
                        d.read(kind, e);
                    } else if let (true, Some(d)) = (kind.starts_with("ukl_"), s.lavas.last_mut()) {
                        d.read(kind, e);
                    } else if let (true, Some(d)) = (kind.starts_with("ukt_"), s.tube.as_mut()) {
                        d.read(kind, e);
                    }
                }
            }
        }
        // the first two waves after a special still carry something of it
        for (d, carries) in s
            .palms
            .iter()
            .map(|d| (d.end, 1))
            .chain(s.lavas.iter().map(|d| (d.end, 2)))
        {
            if let Some(w) = s.surfs.iter_mut().find(|w| w.w.ta > d) {
                w.carries = carries;
            }
        }
        s
    }

    /// The pose at `t`: the heights glide from one to the next, what they do is the last one's.
    pub(crate) fn pose(&self, t: f64) -> Pose {
        let i = self.poses.partition_point(|p| p.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).and_then(|i| self.poses.get(i)).copied() else {
            return Pose::default();
        };
        let Some(b) = self.poses.get(i).copied().filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Pose {
            t,
            foe_z: lerp(a.foe_z, b.foe_z, u),
            me_z: lerp(a.me_z, b.me_z, u),
            turn: if (b.turn - a.turn).abs() < 90.0 { lerp(a.turn, b.turn, u) } else { a.turn },
            spot: [lerp(a.spot[0], b.spot[0], u), lerp(a.spot[1], b.spot[1], u)],
            ..a
        }
    }

    /// The waves that can be seen at `t`.
    pub(crate) fn waves(&self, t: f64) -> impl Iterator<Item = &Surf> {
        self.surfs.iter().filter(move |s| t >= s.w.from() && t <= s.w.until())
    }

    /// The wave it is on at `t`.
    pub(crate) fn riding(&self, t: f64) -> Option<&Surf> {
        self.surfs.iter().find(|s| {
            let (a, b) = s.on();
            t >= a && t < b && !s.empty && s.w.fell.is_none_or(|f| t < f)
        })
    }

    pub(crate) fn wipe(&self, t: f64) -> Option<&Wipe> {
        last(&self.wipes, t, |w| w.t).filter(|w| t < w.end)
    }

    pub(crate) fn palm(&self, t: f64) -> Option<&Palm> {
        last(&self.palms, t, |d| d.t0)
    }

    pub(crate) fn lava(&self, t: f64) -> Option<&Lava> {
        last(&self.lavas, t, |d| d.t0)
    }
}

impl Palm {
    fn read(&mut self, kind: &str, e: &Event) {
        let t = e.t;
        match kind {
            "ukp_notch" => self.notches.push(t),
            "ukp_lock" => self.lock = Some((t, w2(e, 3), e.f(5), e.i(6) == 1)),
            "ukp_smack" => self.smack = Some((t, w2(e, 3), e.i(5) == 1)),
            "ukp_nut" => self.nuts.push(Nut {
                t,
                at: w2(e, 3),
                land: e.f(5),
                who: e.i(6) as usize,
                hit: true,
            }),
            "ukp_tok" => {
                if let Some(n) = self.nuts.last_mut() {
                    n.hit = e.i(6) == 1;
                }
            }
            "ukp_end" => self.end = t,
            _ => {}
        }
    }
}

impl Lava {
    fn read(&mut self, kind: &str, e: &Event) {
        let t = e.t;
        match kind {
            "ukl_pop" => self.pops.push(Pop {
                t,
                from: w2(e, 5),
                to: w2(e, 7),
                t1: e.f(9),
            }),
            "ukl_sink" => self.sinks.push((t, e.i(3) as usize)),
            "ukl_mount" => self.mount = Some((t, e.f(5))),
            "ukl_ride" => self.ride = Some((t, e.f(7), w2(e, 3), w2(e, 5))),
            "ukl_carve" => self.carves.push((t, w2(e, 4))),
            "ukl_hiss" => self.hiss = Some((t, w2(e, 3), w2(e, 5))),
            "ukl_end" => self.end = t,
            _ => {}
        }
    }
}

impl Tube {
    fn read(&mut self, kind: &str, e: &Event) {
        let t = e.t;
        match kind {
            "ukt_ripple" => self.ripples.push((e.f(6), e.f(7), w2(e, 3))),
            "ukt_hit" => self.hits.push((t, e.i(3), w2(e, 4))),
            "ukt_slide" => self.slides.push((t, e.f(8), w2(e, 4), w2(e, 6))),
            "ukt_end" => self.end = Some(t),
            _ => {}
        }
    }
}
