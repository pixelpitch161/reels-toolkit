//! What the wind-up drummer does, read once off the fight's events (`bf_sim::brain::drumkit` says what each event carries). Times are the
//! effects' clock, places the ring's own (x, z).

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::ends::Ends;

/// A point or a way on the floor.
pub(super) type W2 = [f64; 2];

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub(super) const LATER: f64 = 1e9;

/// The point `u` across the screen and `d` toward the camera.
pub(super) fn ud(u: f64, d: f64) -> W2 {
    [S2 * (u + d), S2 * (d - u)]
}

/// How far a way on the floor goes across the screen, and toward the camera.
pub(super) fn on_screen(w: W2) -> W2 {
    [S2 * (w[0] - w[1]), S2 * (w[0] + w[1])]
}

/// What became of the enemy between the cymbals (`bf_sim::brain::drumkit::Out`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Out {
    #[default]
    Miss,
    Coin,
    Pancake,
    Soap,
    Hat,
    Round,
    Clang,
}

const OUTS: [Out; 7] = [
    Out::Miss,
    Out::Coin,
    Out::Pancake,
    Out::Soap,
    Out::Hat,
    Out::Round,
    Out::Clang,
];

/// A way somebody is taken, as far as its height goes: from `z0` to `z1` between `t0` and `t1`, with an arc `h` high.
#[derive(Clone, Copy, Debug)]
struct Leg {
    t: f64,
    t0: f64,
    t1: f64,
    z0: f64,
    z1: f64,
    h: f64,
    how: i64,
    /// Not a way at all: here it is let go.
    off: bool,
}

/// It is about to clap: since when, when, at which angle.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arm {
    pub t: f64,
    pub clap: f64,
    pub hoop: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Clap {
    pub t: f64,
    pub at: W2,
    pub angle: f64,
    pub out: Out,
    pub shut: f64,
}

/// The enemy is flat: from when to when, on its edge or on the floor.
#[derive(Clone, Copy, Debug)]
pub(super) struct Flat {
    pub t: f64,
    pub floor: bool,
    pub angle: f64,
    pub until: f64,
}

/// Something at a place at a time, with a number that says more.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mark {
    pub t: f64,
    pub at: W2,
    pub n: f64,
}

/// On its back.
#[derive(Clone, Copy, Debug)]
pub(super) struct Topple {
    pub t: f64,
    pub angle: f64,
    pub up: f64,
}

/// A cymbal rolled at the enemy.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hoop {
    pub from: W2,
    pub to: W2,
    pub leaves: f64,
    pub there: f64,
    pub back: f64,
}

/// HEAD EMPTY, as far as it came.
#[derive(Clone, Debug)]
pub(super) struct Empty {
    pub t: f64,
    pub runs: f64,
    pub leaps: f64,
    pub inn: f64,
    /// It is in: when they will snap.
    pub snaps: f64,
    /// Where the enemy marches: from when, which way.
    pub steps: Vec<(f64, f64, f64)>,
    pub claps: Vec<f64>,
    pub bump: Option<(f64, f64)>,
    /// The snap: when, where, the angle, whether it has them, when the little one is back.
    pub snap: Option<(f64, W2, f64, bool, f64)>,
    pub pop: Option<(f64, W2)>,
    pub end: f64,
}

/// A stroke of the giant sticks: aimed when, at what, struck when; which stick (0 left, 1 right, 2 both); how it came out once it has (0 on them, 1 near, 2 far).
#[derive(Clone, Copy, Debug)]
pub(super) struct Stroke {
    pub aimed: f64,
    pub at: W2,
    pub t: f64,
    pub stick: i64,
    pub how: Option<i64>,
}

/// HAT TRICK, as far as it came.
#[derive(Clone, Debug)]
pub(super) struct Trick {
    pub t: f64,
    pub off: f64,
    pub shut: f64,
    pub over: f64,
    /// The strokes, the BOOM the last of them.
    pub strokes: Vec<Stroke>,
    pub boom: Option<usize>,
    pub roll: Option<(f64, f64)>,
    pub taps: Vec<Mark>,
    pub wilds: Vec<f64>,
    pub lands: Vec<Mark>,
    pub end: f64,
}

/// ROUND OF APPLAUSE, as far as it came.
#[derive(Clone, Debug)]
pub(super) struct Round {
    pub t: f64,
    pub down: f64,
    /// The crowd's claps: when, whether on the right beat.
    pub crowd: Vec<(f64, bool)>,
    pub eye: (f64, f64),
    pub rise: (f64, f64),
    pub plates: (f64, f64),
    pub at: Vec<Mark>,
    pub lock: f64,
    /// When, where, whether full on.
    pub crash: Option<(f64, W2, bool)>,
    pub open: f64,
    pub finger: (f64, f64),
    pub wake: f64,
    pub round: f64,
    pub end: f64,
}

/// The whole fight's show.
#[derive(Clone, Debug, Default)]
pub(super) struct Show {
    pub k: usize,
    pub beat: f64,
    pub t_fight: f64,
    legs: [Vec<Leg>; 2],
    /// Its facing: when, the angle.
    faces: Vec<(f64, f64)>,
    /// The gears, and from when.
    pub gears: Vec<(f64, usize)>,
    /// Turns of its key by a click: when, how many quarter turns.
    pub clicks: Vec<(f64, f64)>,
    pub arms: Vec<Arm>,
    pub claps: Vec<Clap>,
    pub flats: Vec<Flat>,
    pub stamps: Vec<Mark>,
    pub toks: Vec<Mark>,
    pub bats: Vec<Mark>,
    pub shivers: Vec<(f64, f64)>,
    pub topples: Vec<Topple>,
    pub hoops: Vec<Hoop>,
    pub hoopeds: Vec<Mark>,
    pub slows: Vec<f64>,
    pub empties: Vec<Empty>,
    pub tricks: Vec<Trick>,
    pub rounds: Vec<Round>,
    pub ends: Ends,
    /// Where the enemy was last.
    pub foe_last: W2,
    /// How far each ball has gone by each frame of the recording, and the frames a second.
    miles: [Vec<f64>; 2],
    fps: f64,
}

impl Show {
    /// Reads fighter `k`'s show.
    pub fn read(p: &PictureCtx, k: usize) -> Show {
        let mut s = Show {
            k,
            beat: p.show.grid.beat,
            t_fight: p.show.grid.t_fight,
            fps: p.rec_fps(),
            foe_last: p.run.p(p.run.last(), 1 - k),
            ..Show::default()
        };
        for b in 0..2 {
            let mut sum = 0.0;
            let mut was = p.run.p(0, b);
            s.miles[b] = (0..p.run.nsim)
                .map(|i| {
                    let q = p.run.p(i, b);
                    let d = dmath::hypot(q[0] - was[0], q[1] - was[1]);
                    was = q;
                    // (a jump from here to there is no step)
                    sum += d.min(0.6);
                    sum
                })
                .collect();
        }
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            s.event(e);
        }
        super::ends::read(&mut s, p);
        s
    }

    #[allow(clippy::too_many_lines)]
    fn event(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        let mark = |i: usize, n: usize| Mark {
            t: e.t,
            at: at(i),
            n: e.f(n),
        };
        match e.kind.as_str() {
            "dk_face" => self.faces.push((e.t, e.f(3))),
            "dk_gear" => self.gears.push((e.f(4), (e.i(3).max(1) as usize - 1).min(3))),
            "dk_key" => {
                let quarters = match e.i(4) {
                    1 => 2.0,
                    0 | 3 => 1.0,
                    _ => return,
                };
                self.clicks.push((e.t, quarters));
            }
            "dk_arm" => self.arms.push(Arm {
                t: e.t,
                clap: e.f(4),
                hoop: e.i(8) == 1,
            }),
            "dk_clap" => self.claps.push(Clap {
                t: e.t,
                at: at(4),
                angle: e.f(6),
                out: OUTS.get(e.i(7).max(0) as usize).copied().unwrap_or_default(),
                shut: e.f(9),
            }),
            "dk_flat" => self.flats.push(Flat {
                t: e.t,
                floor: e.i(3) != 0,
                angle: e.f(4),
                until: e.f(5),
            }),
            "dk_stamp" => self.stamps.push(mark(3, 5)),
            "dk_tok" => self.toks.push(mark(3, 5)),
            "dk_bat" => self.bats.push(mark(3, 5)),
            "dk_shiver" => self.shivers.push((e.t, e.f(3))),
            "dk_topple" => self.topples.push(Topple {
                t: e.t,
                angle: e.f(3),
                up: e.f(4),
            }),
            "dk_up" => {
                if let Some(q) = self.topples.last_mut() {
                    q.up = q.up.min(e.t);
                }
            }
            "dk_hoop" => self.hoops.push(Hoop {
                from: at(3),
                to: at(5),
                leaves: e.f(7),
                there: e.f(8),
                back: e.f(9),
            }),
            "dk_hooped" => self.hoopeds.push(mark(3, 3)),
            "dk_slow" => self.slows.push(e.f(3)),
            "dk_leg" => self.legs[usize::from(e.i(3) != 0)].push(Leg {
                t: e.t,
                t0: e.f(8),
                t1: e.f(9),
                z0: e.f(10),
                z1: e.f(11),
                h: e.f(12),
                how: e.i(13),
                off: false,
            }),
            "dk_off" => self.legs[usize::from(e.i(3) != 0)].push(Leg {
                t: e.t,
                t0: e.t,
                t1: e.t,
                z0: 0.0,
                z1: 0.0,
                h: 0.0,
                how: 0,
                off: true,
            }),
            "dk_break" => {
                // whatever special was under way ends here
                if let Some(q) = self.empties.last_mut() {
                    q.end = q.end.min(e.t);
                }
                if let Some(q) = self.tricks.last_mut() {
                    q.end = q.end.min(e.t);
                }
                if let Some(q) = self.rounds.last_mut() {
                    q.end = q.end.min(e.t);
                }
            }
            kind if kind.starts_with("dka_") => self.empty(e),
            kind if kind.starts_with("dkb_") => self.trick(e),
            kind if kind.starts_with("dkc_") => self.round(e),
            _ => {}
        }
    }

    fn empty(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "dka_start" {
            self.empties.push(Empty {
                t: e.t,
                runs: e.f(3),
                leaps: e.f(4),
                inn: e.f(5),
                snaps: LATER,
                steps: Vec::new(),
                claps: Vec::new(),
                bump: None,
                snap: None,
                pop: None,
                end: LATER,
            });
            return;
        }
        let Some(q) = self.empties.last_mut() else { return };
        match e.kind.as_str() {
            "dka_in" => q.snaps = e.f(5),
            "dka_step" => q.steps.push((e.t, e.f(4), e.f(5))),
            "dka_clap" => q.claps.push(e.t),
            "dka_bump" => q.bump = Some((e.t, e.f(5))),
            "dka_snap" => q.snap = Some((e.t, at(3), e.f(5), e.i(6) != 0, e.f(7))),
            "dka_pop" => q.pop = Some((e.t, at(3))),
            "dka_end" => q.end = e.t,
            _ => {}
        }
    }

    fn trick(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "dkb_start" {
            self.tricks.push(Trick {
                t: e.t,
                off: e.f(5),
                shut: e.f(6),
                over: e.f(7),
                strokes: Vec::new(),
                boom: None,
                roll: None,
                taps: Vec::new(),
                wilds: Vec::new(),
                lands: Vec::new(),
                end: LATER,
            });
            return;
        }
        let Some(q) = self.tricks.last_mut() else { return };
        match e.kind.as_str() {
            "dkb_aim" => q.strokes.push(Stroke {
                aimed: e.t,
                at: at(4),
                t: e.f(6),
                stick: e.i(7),
                how: None,
            }),
            "dkb_hit" => {
                if let Some(s) = q.strokes.last_mut() {
                    (s.t, s.at, s.how) = (e.t, at(4), Some(e.i(6)));
                }
            }
            "dkb_boom" => {
                q.boom = q.strokes.len().checked_sub(1);
                if let Some(s) = q.strokes.last_mut() {
                    (s.t, s.at, s.how) = (e.t, at(3), Some(e.i(5)));
                }
            }
            "dkb_roll" => q.roll = Some((e.f(3), e.f(4))),
            "dkb_tap" => q.taps.push(Mark {
                t: e.t,
                at: at(4),
                n: e.f(3),
            }),
            "dkb_wild" => q.wilds.push(e.t),
            "dkb_land" => q.lands.push(Mark {
                t: e.t,
                at: at(3),
                n: 0.0,
            }),
            "dkb_end" => q.end = e.t,
            _ => {}
        }
    }

    fn round(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "dkc_start" {
            self.rounds.push(Round {
                t: e.t,
                down: e.f(5),
                crowd: Vec::new(),
                eye: (LATER, LATER),
                rise: (LATER, LATER),
                plates: (LATER, LATER),
                at: Vec::new(),
                lock: LATER,
                crash: None,
                open: LATER,
                finger: (LATER, LATER),
                wake: LATER,
                round: LATER,
                end: LATER,
            });
            return;
        }
        let Some(q) = self.rounds.last_mut() else { return };
        match e.kind.as_str() {
            "dkc_crowd" => q.crowd.push((e.f(5), e.i(4) != 0)),
            "dkc_eye" => q.eye = (e.t, e.f(4)),
            "dkc_rise" => q.rise = (e.t, e.f(3)),
            "dkc_plates" => q.plates = (e.t, e.f(3)),
            "dkc_at" => q.at.push(Mark {
                t: e.t,
                at: at(3),
                n: 0.0,
            }),
            "dkc_lock" => {
                q.lock = e.t;
                q.at.push(Mark {
                    t: e.t,
                    at: at(3),
                    n: 1.0,
                });
            }
            "dkc_crash" => q.crash = Some((e.t, at(3), e.i(5) != 0)),
            "dkc_open" => q.open = e.t,
            "dkc_finger" => q.finger = (e.t, e.f(3)),
            "dkc_wake" => q.wake = e.t,
            "dkc_round" => q.round = e.t,
            "dkc_end" => q.end = e.t,
            _ => {}
        }
    }

    // ------------------------------------------------------------ what is so at a time

    /// The last of `all` at or before `t`.
    pub fn last<T>(all: &[T], t: f64, when: impl Fn(&T) -> f64) -> Option<&T> {
        all[..all.partition_point(|q| when(q) <= t + 1e-6)].last()
    }

    /// Its facing at `t`, an angle in the ring; it turns between two of its reports.
    pub fn facing(&self, t: f64) -> f64 {
        let i = self.faces.partition_point(|f| f.0 <= t + 1e-6);
        let Some(&(ta, a)) = i.checked_sub(1).and_then(|i| self.faces.get(i)) else {
            return self
                .faces
                .first()
                .map_or(std::f64::consts::FRAC_PI_4, |f| f.1);
        };
        // (the report is of now: it is there an eighth of a beat later)
        let before = i.checked_sub(2).and_then(|i| self.faces.get(i)).map_or(a, |f| f.1);
        let u = ((t - ta) / (0.125 * self.beat)).clamp(0.0, 1.0);
        before + bf_core::py::wrap_pi(a - before) * u
    }

    /// How high a ball is that it has hold of: its own (0) or the enemy's (1); `None` when that one is on its own feet.
    pub fn height(&self, whose: usize, t: f64) -> Option<f64> {
        let l = Self::last(&self.legs[whose], t, |l| l.t)?;
        if l.off {
            return None;
        }
        let x = ((t - l.t0) / (l.t1 - l.t0).max(1e-6)).clamp(0.0, 1.0);
        let e = match l.how {
            1 => x * x * (3.0 - 2.0 * x),
            2 => 1.0 - (1.0 - x) * (1.0 - x),
            3 => x * x,
            _ => x,
        };
        Some(l.z0 + (l.z1 - l.z0) * e + l.h * 4.0 * x * (1.0 - x))
    }

    /// How far ball `b` has gone by `t`, in the ring's units.
    pub fn mile(&self, b: usize, t: f64) -> f64 {
        let x = ((t - self.t_fight) * self.fps).max(0.0);
        let m = &self.miles[b];
        let Some(last) = m.len().checked_sub(1) else { return 0.0 };
        let i = (x as usize).min(last);
        let j = (i + 1).min(last);
        m[i] + (m[j] - m[i]) * (x - i as f64).clamp(0.0, 1.0)
    }

    /// Its gear at `t` (0 to 3).
    pub fn gear(&self, t: f64) -> usize {
        Self::last(&self.gears, t, |g| g.0).map_or(0, |g| g.1)
    }

    /// Beats since the fight's first.
    pub fn beats(&self, t: f64) -> f64 {
        (t - self.t_fight) / self.beat
    }

    /// How far its key has turned by `t`, in turns: by itself (it runs down, faster the more it is wound), and a quarter for every click it is wound by.
    pub fn turned(&self, t: f64) -> f64 {
        const SPEED: [f64; 4] = [0.35, 0.8, 1.7, 4.0];
        let mut sum = 0.0;
        let (mut from, mut gear) = (0.0, 0);
        for &(at, g) in &self.gears {
            if at >= t {
                break;
            }
            sum += (at - from).max(0.0) * SPEED[gear];
            (from, gear) = (at.max(from), g);
        }
        sum += (t - from).max(0.0) * SPEED[gear];
        // (wound the other way round, with a jerk)
        let wound: f64 = self
            .clicks
            .iter()
            .take_while(|c| c.0 <= t)
            .map(|c| 0.25 * c.1 * ss(0.0, 0.12, t - c.0))
            .sum();
        sum - wound
    }

    /// The clap under way at `t`: the last one that is not over yet by `more` seconds.
    pub fn clap(&self, t: f64, more: f64) -> Option<&Clap> {
        Self::last(&self.claps, t, |c| c.t).filter(|c| t < c.t + c.shut + more)
    }

    /// It is about to clap: what it has said last, until that clap.
    pub fn arming(&self, t: f64) -> Option<&Arm> {
        Self::last(&self.arms, t, |a| a.t).filter(|a| t < a.clap)
    }

    pub fn toppled(&self, t: f64) -> Option<&Topple> {
        Self::last(&self.topples, t, |q| q.t).filter(|q| t < q.up)
    }

    /// The special under way at `t`.
    pub fn empty_at(&self, t: f64) -> Option<&Empty> {
        Self::last(&self.empties, t, |q| q.t).filter(|q| t < q.end)
    }

    pub fn trick_at(&self, t: f64) -> Option<&Trick> {
        Self::last(&self.tricks, t, |q| q.t).filter(|q| t < q.end)
    }

    pub fn round_at(&self, t: f64) -> Option<&Round> {
        Self::last(&self.rounds, t, |q| q.t).filter(|q| t < q.end)
    }
}

/// From 0 to 1 while `x` goes from `a` to `b`, softly.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The same, straight.
pub(super) fn ramp(a: f64, b: f64, x: f64) -> f64 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}
