//! What the saucer does, read off the fight's events (`bf_sim::brain::timpani`): the pose the engine writes thirty
//! times a second (how high everything hangs, the cow, the ring on the floor, the light), and every blow and special
//! with its time, so that a frame can ask what goes on at `t`.

use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::kit::{W2, lerp, lerp2};

/// The beats of the specials this draws by.
pub(super) use super::beats::{crop, holy, mother};

/// One pose.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pose {
    pub(super) t: f64,
    /// How high the saucer is, and the enemy.
    pub(super) h: f64,
    pub(super) foe_h: f64,
    pub(super) cow: W2,
    pub(super) cow_h: f64,
    /// `bf_sim::brain::timpani::cow::Doing::code`.
    pub(super) doing: i64,
    pub(super) cow_v: W2,
    pub(super) ring: W2,
    /// 0 no ring, 1 it follows, 2 it is fixed.
    pub(super) ring_on: i64,
    pub(super) gone: bool,
}

/// A blow on a beat: the drop, the swing or the flop (0, 1, 2), and the ram (3).
#[derive(Clone, Copy, Debug)]
pub(super) struct Bom {
    pub(super) t: f64,
    pub(super) at: W2,
    pub(super) how: i64,
    pub(super) hit: bool,
    /// The way the ram goes.
    pub(super) way: W2,
}

/// A dart.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dart {
    pub(super) t: f64,
    pub(super) from: W2,
    pub(super) to: W2,
    pub(super) secs: f64,
}

/// A lift.
#[derive(Clone, Copy, Debug)]
pub(super) struct Catch {
    pub(super) t: f64,
    pub(super) swing: bool,
    pub(super) secs: f64,
}

/// One HOLY COW.
#[derive(Clone, Debug)]
pub(super) struct Holy {
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) way: W2,
    /// When it was broken off.
    pub(super) broke: Option<f64>,
}

/// One CROP CIRCLE.
#[derive(Clone, Debug)]
pub(super) struct Crop {
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) park: bool,
    /// Where the pen was: when, where, 0 up, 1 the lap, 2 the rest.
    pub(super) pens: Vec<(f64, W2, i64)>,
    /// Where the enemy was flung to.
    pub(super) rope: Option<W2>,
    pub(super) broke: Option<f64>,
}

/// One MOTHERSHIP.
#[derive(Clone, Debug)]
pub(super) struct Mother {
    pub(super) t: f64,
    pub(super) beat: f64,
    pub(super) grab: Option<W2>,
    pub(super) crash: Option<(f64, W2)>,
    pub(super) broke: Option<f64>,
}

/// Everything.
#[derive(Clone, Debug, Default)]
pub(super) struct Track {
    pub(super) poses: Vec<Pose>,
    pub(super) boms: Vec<Bom>,
    pub(super) darts: Vec<Dart>,
    pub(super) catches: Vec<Catch>,
    /// The light: when, on or off.
    pub(super) lights: Vec<(f64, bool)>,
    /// The cow lands (when, where, on the enemy), slides into the enemy, is slung, moos.
    pub(super) thuds: Vec<(f64, W2, bool)>,
    pub(super) skids: Vec<(f64, W2)>,
    pub(super) slings: Vec<f64>,
    pub(super) moos: Vec<f64>,
    pub(super) holies: Vec<Holy>,
    pub(super) crops: Vec<Crop>,
    pub(super) mothers: Vec<Mother>,
}

/// The first numbers of an event's own data come after its time, its kind and its fighter.
const D: usize = 3;

fn w2(e: &Event, i: usize) -> W2 {
    [e.f(D + i), e.f(D + i + 1)]
}

impl Track {
    pub(super) fn read(p: &PictureCtx, k: usize) -> Track {
        let mut tr = Track::default();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let t = e.t;
            match e.kind.as_str() {
                "tk_pose" => tr.poses.push(Pose {
                    t,
                    h: e.f(D),
                    foe_h: e.f(D + 1),
                    cow: w2(e, 2),
                    cow_h: e.f(D + 4),
                    doing: e.i(D + 5),
                    cow_v: w2(e, 6),
                    ring: w2(e, 8),
                    ring_on: e.i(D + 10),
                    gone: e.i(D + 12) != 0,
                }),
                "tk_bom" => tr.boms.push(Bom {
                    t,
                    at: w2(e, 0),
                    how: e.i(D + 2),
                    hit: e.i(D + 3) != 0,
                    way: [0.0, 0.0],
                }),
                "tk_ram" => tr.boms.push(Bom {
                    t,
                    at: w2(e, 0),
                    how: 3,
                    hit: e.i(D + 4) != 0,
                    way: w2(e, 2),
                }),
                "tk_dart" => tr.darts.push(Dart {
                    t,
                    from: w2(e, 0),
                    to: w2(e, 2),
                    secs: e.f(D + 4),
                }),
                "tk_catch" => tr.catches.push(Catch {
                    t,
                    swing: e.i(D + 4) != 0,
                    secs: e.f(D + 5),
                }),
                "tk_light" => tr.lights.push((t, e.i(D) != 0)),
                "tk_thud" => tr.thuds.push((t, w2(e, 0), e.i(D + 2) != 0)),
                "tk_skid" => tr.skids.push((t, w2(e, 0))),
                "tk_sling" => tr.slings.push(t),
                "tk_moo" => tr.moos.push(t),
                "tk_slip" => {
                    // whatever special was under way is broken off
                    let open = |t0: f64, beat: f64, end: f64| t < t0 + end * beat - 1e-6;
                    if let Some(q) = tr.holies.last_mut().filter(|q| q.broke.is_none())
                        && open(q.t, q.beat, holy::BURST)
                    {
                        q.broke = Some(t);
                    }
                    if let Some(q) = tr.crops.last_mut().filter(|q| q.broke.is_none())
                        && open(q.t, q.beat, crop::END)
                    {
                        q.broke = Some(t);
                    }
                    if let Some(q) = tr.mothers.last_mut().filter(|q| q.broke.is_none())
                        && open(q.t, q.beat, mother::END)
                    {
                        q.broke = Some(t);
                    }
                }
                "tkb_start" => tr.holies.push(Holy {
                    t,
                    beat: e.f(D + 4),
                    way: w2(e, 2),
                    broke: None,
                }),
                "tkc_start" => tr.crops.push(Crop {
                    t,
                    beat: e.f(D + 1),
                    park: e.i(D) != 0,
                    pens: Vec::new(),
                    rope: None,
                    broke: None,
                }),
                "tkc_pen" => {
                    if let Some(q) = tr.crops.last_mut() {
                        q.pens.push((t, w2(e, 0), e.i(D + 2)));
                    }
                }
                "tkc_fling" => {
                    if let Some(q) = tr.crops.last_mut() {
                        q.rope = Some(w2(e, 2));
                    }
                }
                "tkd_start" => tr.mothers.push(Mother {
                    t,
                    beat: e.f(D),
                    grab: None,
                    crash: None,
                    broke: None,
                }),
                "tkd_grab" => {
                    if let Some(q) = tr.mothers.last_mut() {
                        q.grab = Some(w2(e, 0));
                    }
                }
                "tkd_crash" => {
                    if let Some(q) = tr.mothers.last_mut() {
                        q.crash = Some((t, w2(e, 0)));
                    }
                }
                _ => {}
            }
        }
        tr
    }

    /// The pose at `t`: between the two nearest, or the first or last one.
    pub(super) fn pose(&self, t: f64) -> Pose {
        let j = self.poses.partition_point(|q| q.t <= t);
        let Some(a) = j.checked_sub(1).map(|i| self.poses[i]) else {
            return self.poses.first().copied().unwrap_or(Pose {
                h: 1.0,
                doing: 4,
                ..Pose::default()
            });
        };
        let Some(b) = self.poses.get(j).filter(|b| b.t - a.t < 0.1) else {
            return a;
        };
        let u = (t - a.t) / (b.t - a.t).max(1e-9);
        Pose {
            t,
            h: lerp(a.h, b.h, u),
            foe_h: lerp(a.foe_h, b.foe_h, u),
            cow: lerp2(a.cow, b.cow, u),
            cow_h: lerp(a.cow_h, b.cow_h, u),
            cow_v: lerp2(a.cow_v, b.cow_v, u),
            ring: if a.ring_on > 0 && b.ring_on > 0 {
                lerp2(a.ring, b.ring, u)
            } else {
                a.ring
            },
            ..a
        }
    }

    /// Since when the light is on at `t`, or off.
    pub(super) fn light(&self, t: f64) -> (bool, f64) {
        let j = self.lights.partition_point(|q| q.0 <= t);
        j.checked_sub(1)
            .map_or((true, 99.0), |i| (self.lights[i].1, t - self.lights[i].0))
    }

    /// The last blow at or before `t`.
    pub(super) fn bom(&self, t: f64) -> Option<&Bom> {
        let j = self.boms.partition_point(|q| q.t <= t);
        j.checked_sub(1).map(|i| &self.boms[i])
    }

    /// The next blow after `t`.
    pub(super) fn next_bom(&self, t: f64) -> Option<&Bom> {
        self.boms.get(self.boms.partition_point(|q| q.t <= t))
    }

    pub(super) fn holy(&self, t: f64) -> Option<(&Holy, f64)> {
        let q = self.holies.iter().rev().find(|q| q.t <= t)?;
        (q.broke.is_none_or(|b| t < b)).then(|| (q, (t - q.t) / q.beat))
    }

    pub(super) fn crop(&self, t: f64) -> Option<(&Crop, f64)> {
        let q = self.crops.iter().rev().find(|q| q.t <= t)?;
        (q.broke.is_none_or(|b| t < b)).then(|| (q, (t - q.t) / q.beat))
    }

    pub(super) fn mother(&self, t: f64) -> Option<(&Mother, f64)> {
        let q = self.mothers.iter().rev().find(|q| q.t <= t)?;
        (q.broke.is_none_or(|b| t < b)).then(|| (q, (t - q.t) / q.beat))
    }
}
