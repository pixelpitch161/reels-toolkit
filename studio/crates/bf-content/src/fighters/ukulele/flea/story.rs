//! What the fight says happened, sorted by move: the Ukulele's own events, read once. Everything the picture (and the sound)
//! of its second form shows comes from here, so no frame needs the one before it.

use bf_core::event::Event;
use bf_core::recording::Recording;

use super::ink::{W2, lerp};

/// What the engine says at one moment (`uk_pose`, 30 a second; heights in ring units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pose {
    pub(crate) t: f64,
    /// 0 stands, 1 leaps, 2 rides, 3 strums, 4 the stick, 5 the circus, 6 the sneeze.
    pub(crate) mode: i64,
    pub(crate) me_z: f64,
    /// The enemy: 0 its own thing, 1 ridden, 2 on its back, 3 kicked, 4 runs, 5 refuses, 6 covers its head, 7 lifted, 8 in the
    /// cannon, 9 shot, 10 drawn to the nose, 11 blown away.
    pub(crate) does: i64,
    pub(crate) foe_z: f64,
    /// Which side of the enemy the flea sits on (-1 the picture's left).
    pub(crate) side: f64,
    pub(crate) lumps: i64,
}

/// A leap (`uk_leap`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leap {
    pub(crate) t0: f64,
    pub(crate) t1: f64,
    pub(crate) from: W2,
    /// 0 at the enemy, 1 the free hop, 2 off it, 3 to the ropes.
    pub(crate) what: i64,
}

/// A bite and the scratch it leads to.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Itch {
    /// The bite; the leg is up; the paw lands (the last as announced; `landed` says whether it did).
    pub(crate) t: f64,
    pub(crate) cock: f64,
    pub(crate) paw: f64,
    pub(crate) at: W2,
    pub(crate) side: f64,
    /// 0 one leg, 1 two, 2 on its back.
    pub(crate) body: i64,
    pub(crate) half: bool,
    /// Which kick of the fight it is, from 1.
    pub(crate) n: i64,
    pub(crate) landed: bool,
    /// Something threw the flea off, when.
    pub(crate) off: Option<f64>,
    /// The enemy at the ropes, when.
    pub(crate) slam: f64,
    /// The lumps before this bite.
    pub(crate) lumps: i64,
}

/// A paw that landed (`uk_kick`): a two-legged scratch has two.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Kick {
    pub(crate) t: f64,
    pub(crate) at: W2,
    pub(crate) u: W2,
    pub(crate) body: i64,
    pub(crate) foot: i64,
    /// When the enemy is there, and where.
    pub(crate) t1: f64,
    pub(crate) to: W2,
    pub(crate) half: bool,
}

impl Kick {
    /// Which side of the enemy the leg is on: -1 the picture's left.
    pub(crate) fn from_side(&self) -> f64 {
        if self.u[0] > self.u[1] { -1.0 } else { 1.0 }
    }
}

/// A bar at the ropes (`uk_perch`), with its strokes: when, 0 down 1 up 2 a chunk 3 the hand stops, whether the enemy's leg
/// goes with it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Perch {
    pub(crate) t: f64,
    /// How it sits: 0 to 2, 3 it tunes a peg.
    pub(crate) how: i64,
    pub(crate) chord: i64,
    pub(crate) strokes: Vec<(f64, i64, bool)>,
}

/// A FETCH!.
#[derive(Clone, Debug, Default)]
pub(crate) struct Fetch {
    pub(crate) t0: f64,
    pub(crate) end: f64,
    pub(crate) visit: i64,
    pub(crate) beat: f64,
    /// Which way it throws: -1 the picture's left.
    pub(crate) way: f64,
    /// The fakes: when, from where to where, until when.
    pub(crate) fakes: Vec<(f64, W2, W2, f64)>,
    /// When it met the ropes (0) or the post (1), and where.
    pub(crate) crashes: Vec<(f64, i64, W2)>,
    pub(crate) refuse: Option<f64>,
    pub(crate) covers: bool,
    pub(crate) peek: Option<f64>,
    /// The stick flies: from when, until when, from where.
    pub(crate) throw: Option<(f64, f64, W2)>,
    pub(crate) bonk: Option<(f64, W2)>,
}

/// A FLEA CIRCUS.
#[derive(Clone, Debug, Default)]
pub(crate) struct Circus {
    pub(crate) t0: f64,
    pub(crate) end: f64,
    pub(crate) visit: i64,
    pub(crate) beat: f64,
    /// The cannon's side of the picture, its middle, its mouth.
    pub(crate) side: f64,
    pub(crate) gun: W2,
    pub(crate) mouth: W2,
    /// The speck: when it leaves, when it lands, where.
    pub(crate) boom: Option<(f64, f64)>,
    pub(crate) land: Option<(f64, W2)>,
    /// The enemy goes up, there, by then.
    pub(crate) rise: Option<(f64, W2, f64)>,
    pub(crate) lens: Option<f64>,
    pub(crate) hup: Option<f64>,
    /// Tossed, or running in by itself: when, until when.
    pub(crate) toss: Option<(f64, f64)>,
    pub(crate) panic: Option<(f64, f64)>,
    pub(crate) load: Option<f64>,
    pub(crate) look: Option<f64>,
    pub(crate) fuse: Option<f64>,
    /// The shot: when, when it arrives, where.
    pub(crate) fire: Option<(f64, f64, W2)>,
    pub(crate) slam: Option<(f64, W2)>,
}

/// The BLESS YOU.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sneeze {
    pub(crate) t0: f64,
    pub(crate) end: Option<f64>,
    pub(crate) beat: f64,
    pub(crate) nose: W2,
    pub(crate) rise: Option<f64>,
    pub(crate) land: Option<f64>,
    pub(crate) ah: Option<f64>,
    pub(crate) aah: Option<f64>,
    pub(crate) lull: Option<f64>,
    pub(crate) toot: Option<(f64, W2)>,
    /// CHOO: when, from where to where, until when, and whether it blew it all the way.
    pub(crate) choo: Option<(f64, W2, W2, f64, bool)>,
    pub(crate) bless: Option<f64>,
    pub(crate) leave: Option<(f64, f64)>,
}

/// Everything.
#[derive(Clone, Debug, Default)]
pub(crate) struct Story {
    pub(crate) poses: Vec<Pose>,
    pub(crate) leaps: Vec<Leap>,
    pub(crate) itches: Vec<Itch>,
    pub(crate) kicks: Vec<Kick>,
    /// The strokes on its back: when, which.
    pub(crate) pedals: Vec<(f64, i64)>,
    /// Where it came down beside the enemy; where it shrugged; when it was thrown off (and by a heavy hit).
    pub(crate) misses: Vec<(f64, W2)>,
    pub(crate) offs: Vec<(f64, bool, W2)>,
    pub(crate) perches: Vec<Perch>,
    pub(crate) fetches: Vec<Fetch>,
    pub(crate) circuses: Vec<Circus>,
    pub(crate) sneeze: Option<Sneeze>,
}

fn w2(e: &Event, i: usize) -> W2 {
    [e.f(i), e.f(i + 1)]
}

/// The last of `all` that has begun by `t`.
pub(crate) fn last<T>(all: &[T], t: f64, when: impl Fn(&T) -> f64) -> Option<&T> {
    all[..all.partition_point(|x| when(x) <= t + 1e-9)].last()
}

impl Story {
    /// Reads fighter `k`'s events.
    #[allow(clippy::too_many_lines)] // one arm an event
    pub(crate) fn of(rec: &Recording, k: usize) -> Story {
        let mut s = Story::default();
        // (an event's own fields begin at 3: 0 to 2 are its time, its kind and whose it is)
        for e in rec.events.iter().filter(|e| e.who() == Some(k)) {
            let t = e.t;
            let kind = e.kind.as_str();
            match kind {
                "uk_pose" => s.poses.push(Pose {
                    t,
                    mode: e.i(3),
                    me_z: e.f(4),
                    does: e.i(5),
                    foe_z: e.f(6),
                    side: e.i(7) as f64,
                    lumps: e.i(8),
                }),
                "uk_leap" => s.leaps.push(Leap {
                    t0: t,
                    t1: e.f(8),
                    from: w2(e, 3),
                    what: e.i(10),
                }),
                "uk_bite" => s.itches.push(Itch {
                    t,
                    at: w2(e, 3),
                    side: e.i(5) as f64,
                    body: e.i(6),
                    half: e.i(7) == 1,
                    paw: e.f(8),
                    n: e.i(9),
                    cock: f64::MAX,
                    landed: false,
                    off: None,
                    slam: f64::MAX,
                    lumps: s.poses.last().map_or(0, |p| p.lumps),
                }),
                "uk_cock" => {
                    if let Some(i) = s.itches.last_mut() {
                        i.cock = t;
                    }
                }
                "uk_kick" => {
                    if let Some(i) = s.itches.last_mut() {
                        i.landed = true;
                    }
                    s.kicks.push(Kick {
                        t,
                        at: w2(e, 3),
                        u: w2(e, 5),
                        body: e.i(7),
                        foot: e.i(8),
                        t1: e.f(9),
                        to: w2(e, 10),
                        half: e.i(12) == 1,
                    });
                }
                "uk_pedal" => s.pedals.push((t, e.i(3))),
                "uk_slam" => {
                    if let Some(i) = s.itches.iter_mut().rev().find(|i| i.landed) {
                        i.slam = t;
                    }
                }
                "uk_miss" => s.misses.push((t, w2(e, 3))),
                "uk_off" => {
                    if let Some(i) = s.itches.last_mut().filter(|i| !i.landed && i.off.is_none()) {
                        i.off = Some(t);
                    }
                    s.offs.push((t, e.i(3) == 0, w2(e, 4)));
                }
                "uk_perch" => s.perches.push(Perch {
                    t,
                    how: e.i(6),
                    chord: e.i(7),
                    strokes: Vec::new(),
                }),
                "uk_strum" => {
                    if let Some(p) = s.perches.last_mut() {
                        p.strokes.push((t, e.i(4), e.i(5) == 1));
                    }
                }
                "ukf_start" => s.fetches.push(Fetch {
                    t0: t,
                    end: f64::MAX,
                    visit: e.i(4),
                    way: e.i(7) as f64,
                    beat: e.f(8),
                    ..Fetch::default()
                }),
                "ukc_start" => s.circuses.push(Circus {
                    t0: t,
                    end: f64::MAX,
                    visit: e.i(4),
                    side: e.i(5) as f64,
                    gun: w2(e, 6),
                    mouth: w2(e, 8),
                    beat: e.f(10),
                    ..Circus::default()
                }),
                "ukb_start" => {
                    s.sneeze = Some(Sneeze {
                        t0: t,
                        nose: w2(e, 4),
                        beat: e.f(6),
                        ..Sneeze::default()
                    });
                }
                _ => {
                    if let (true, Some(d)) = (kind.starts_with("ukf_"), s.fetches.last_mut()) {
                        d.read(kind, e);
                    } else if let (true, Some(d)) = (kind.starts_with("ukc_"), s.circuses.last_mut()) {
                        d.read(kind, e);
                    } else if let (true, Some(d)) = (kind.starts_with("ukb_"), s.sneeze.as_mut()) {
                        d.read(kind, e);
                    }
                }
            }
        }
        // (a paw may come from the other side than it was meant to: the enemy had walked too near the ropes)
        for i in s.itches.iter_mut().filter(|i| i.landed && i.body != 2) {
            let k = s.kicks.iter().filter(|k| k.t >= i.paw - 0.02 && k.t < i.paw + 0.4);
            if let Some(k) = k.last() {
                i.side = k.from_side();
            }
        }
        s
    }

    /// The pose at `t`: the heights glide from one to the next, what they do is the last one's.
    pub(crate) fn pose(&self, t: f64) -> Pose {
        let i = self.poses.partition_point(|p| p.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).and_then(|i| self.poses.get(i)).copied() else {
            return Pose {
                side: 1.0,
                ..Pose::default()
            };
        };
        let Some(b) = self.poses.get(i).copied().filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Pose {
            t,
            foe_z: lerp(a.foe_z, b.foe_z, u),
            me_z: lerp(a.me_z, b.me_z, u),
            ..a
        }
    }

    /// The bite whose itch it is at `t`, or was last.
    pub(crate) fn itch(&self, t: f64) -> Option<&Itch> {
        last(&self.itches, t, |i| i.t)
    }

    /// The paw that landed last.
    pub(crate) fn kick(&self, t: f64) -> Option<&Kick> {
        last(&self.kicks, t, |k| k.t)
    }

    /// The first of the paws that made the enemy a dog: when it bit, and how many paws had landed by `t`.
    pub(crate) fn born(&self) -> f64 {
        self.itches.first().map_or(f64::MAX, |i| i.t)
    }

    /// The special it is in at `t`, if it is in one (an index into its list).
    pub(crate) fn fetch(&self, t: f64) -> Option<&Fetch> {
        last(&self.fetches, t, |d| d.t0).filter(|d| t < d.end)
    }

    pub(crate) fn circus(&self, t: f64) -> Option<&Circus> {
        last(&self.circuses, t, |d| d.t0).filter(|d| t < d.end)
    }
}

impl Fetch {
    fn read(&mut self, kind: &str, e: &Event) {
        let t = e.t;
        match kind {
            "ukf_fake" => self.fakes.push((t, w2(e, 4), w2(e, 6), e.f(8))),
            "ukf_crash" => self.crashes.push((t, e.i(3), w2(e, 4))),
            "ukf_refuse" => {
                self.refuse.get_or_insert(t);
                self.covers = e.i(5) == 1;
            }
            "ukf_peek" => self.peek = Some(t),
            "ukf_throw" => self.throw = Some((t, e.f(6), w2(e, 3))),
            "ukf_bonk" => self.bonk = Some((t, w2(e, 3))),
            "ukf_end" => self.end = t,
            _ => {}
        }
    }
}

impl Circus {
    fn read(&mut self, kind: &str, e: &Event) {
        let t = e.t;
        match kind {
            "ukc_boom" => self.boom = Some((t, e.f(5))),
            "ukc_land" => self.land = Some((t, w2(e, 3))),
            "ukc_rise" => self.rise = Some((t, w2(e, 3), e.f(5))),
            "ukc_lens" => self.lens = Some(t),
            "ukc_hup" => self.hup = Some(t),
            "ukc_toss" => self.toss = Some((t, e.f(5))),
            "ukc_panic" => self.panic = Some((t, e.f(5))),
            "ukc_in" => self.load = Some(t),
            "ukc_look" => self.look = Some(t),
            "ukc_fuse" => self.fuse = Some(t),
            "ukc_fire" => self.fire = Some((t, e.f(7), w2(e, 5))),
            "ukc_slam" => self.slam = Some((t, w2(e, 3))),
            "ukc_end" => self.end = t,
            _ => {}
        }
    }
}

impl Sneeze {
    fn read(&mut self, kind: &str, e: &Event) {
        let t = e.t;
        match kind {
            "ukb_rise" => self.rise = Some(t),
            "ukb_nose" => self.land = Some(t),
            "ukb_ah" if e.i(3) == 1 => self.ah = Some(t),
            "ukb_ah" => self.aah = Some(t),
            "ukb_lull" => self.lull = Some(t),
            "ukb_toot" => self.toot = Some((t, w2(e, 3))),
            "ukb_choo" => self.choo = Some((t, w2(e, 3), w2(e, 5), e.f(7), e.i(8) == 1)),
            "ukb_bless" => self.bless = Some(t),
            "ukb_leave" => self.leave = Some((t, e.f(3))),
            "ukb_end" => self.end = Some(t),
            _ => {}
        }
    }
}
