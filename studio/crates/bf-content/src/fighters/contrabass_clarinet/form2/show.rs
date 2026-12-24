//! What the tug does in this fight, worked out once from what the fight tells the picture (`kc_*`, `kcm_*`, `kcf_*`, `kcs_*`; the
//! table is in `docs/studio/2026-12-23-contrabass-clarinet-rework-design.md`). Every question is asked for a moment of the fight's
//! own clock ([`Show::run`]), which stands still while the picture is frozen on the K.O.

use bf_core::dmath as dm;
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::fog::Lights;

/// A place on the floor (ring units).
pub(super) type W2 = [f64; 2];

const S: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// How many beats the fog takes to spread, and to draw in again.
const SPREADS: f64 = 1.6;
/// Beats the kraken needs to be gone after it has let go, and the ship to be back behind the post.
const SINKS: f64 = 1.4;
pub(super) const BACKS_OFF: f64 = 3.0;
/// When the kraken comes up behind its own eyes (beats), the first time and later.
const POPS: [f64; 2] = [3.62, 2.1];
/// When its two eyes come on: as they are heard.
const EYES: f64 = 2.45;
const SHUT: f64 = 3.0;
const BLINK: f64 = 0.25;

/// The place `across` (to the right on the picture) and `depth` (toward us).
pub(super) fn spot(across: f64, depth: f64) -> W2 {
    [(across + depth) * S, (depth - across) * S]
}

pub(super) fn between(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// 0 before `a`, 1 after `b`, smooth between.
pub(super) fn go(u: f64, a: f64, b: f64) -> f64 {
    let v = ((u - a) / (b - a)).clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

/// 0 until `a`, there at once, and gone again after about `len`.
pub(super) fn jolt(t: f64, a: f64, len: f64) -> f64 {
    let v = (t - a) / len;
    if (0.0..1.0).contains(&v) {
        (1.0 - v) * (1.0 - v)
    } else {
        0.0
    }
}

/// The way from the angle `a` to `b`, the short way round.
fn turn(a: f64, b: f64) -> f64 {
    bf_core::py::wrap_pi(b - a)
}

/// What the fight says at one moment (`kc_pose`; the modes and what the enemy does are in the design's table).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pose {
    t: f64,
    pub mode: i64,
    pub th: f64,
    pub v: f64,
    pub foe: i64,
    pub foe_z: f64,
    pub foe_turn: f64,
    pub slack: f64,
}

/// The slack rope laid round somebody's feet.
#[derive(Clone, Copy, Debug)]
pub(super) struct Loop {
    pub t0: f64,
    pub snap: f64,
    pub at: W2,
    pub lies: Option<(f64, W2)>,
    pub gone: f64,
}

/// A straight way of the mine's.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glide {
    from: W2,
    to: W2,
    t0: f64,
    t1: f64,
    who: i64,
}

/// A mine that goes up: when, where, whom it has (1 the tug, 2 the enemy, 3 both), and when they are down again.
pub(super) type Boom = (f64, W2, i64, f64);

/// One OH BUOY.
#[derive(Clone, Debug)]
pub(super) struct Mine {
    pub t0: f64,
    pub visit: i64,
    pub lit: i64,
    glides: Vec<Glide>,
    /// When, where, by whom, quarters lit after.
    pub touches: Vec<(f64, W2, i64, i64)>,
    pub boom: Option<Boom>,
    pub end: f64,
}

impl Mine {
    /// Where it is, how high its foot is over the floor, how far it has come; `None` before it is in the ring and after the BOOM.
    pub fn at(&self, r: f64) -> Option<(W2, f64, f64)> {
        if self.boom.is_some_and(|b| r >= b.0) || r >= self.end {
            return None;
        }
        let i = self.glides.iter().rposition(|g| g.t0 <= r)?;
        let g = self.glides[i];
        let u = ((r - g.t0) / (g.t1 - g.t0).max(1e-3)).clamp(0.0, 1.0);
        let far = dm::hypot(g.to[0] - g.from[0], g.to[1] - g.from[1]);
        let high = if g.who == 0 && self.visit >= 2 {
            // over the ring, straight at somebody
            1.5 * (1.0 - u) + 4.0 * 1.6 * u * (1.0 - u)
        } else if g.who == 0 {
            // off the end of the rope, and one hop on the water
            1.3 * (1.0 - u) * (1.0 - u) + 0.35 * dm::sin(std::f64::consts::PI * u).abs()
        } else if far < 0.35 {
            4.0 * 0.9 * u * (1.0 - u)
        } else {
            0.0
        };
        let way: f64 = self.glides[..i]
            .iter()
            .zip(&self.glides[1..=i])
            .map(|(a, b)| {
                let part = ((b.t0 - a.t0) / (a.t1 - a.t0).max(1e-3)).clamp(0.0, 1.0);
                part * dm::hypot(a.to[0] - a.from[0], a.to[1] - a.from[1])
            })
            .sum();
        Some((between(g.from, g.to, u), high, way + u * far))
    }

    /// When the first glide begins: until then it comes down the rope.
    pub fn enters(&self) -> f64 {
        self.glides.first().map_or(self.end, |g| g.t0)
    }

    /// Quarters lit at `r`, and when the last one was.
    pub fn lamp(&self, r: f64) -> (i64, f64) {
        self.touches
            .iter()
            .rev()
            .find(|q| q.0 <= r)
            .map_or((self.lit, self.t0), |q| (q.3, q.0))
    }

    /// When its painted shell flew off, and where: at the first touch.
    pub fn opens(&self) -> Option<(f64, W2)> {
        if self.visit > 0 {
            return Some((f64::NEG_INFINITY, [0.0; 2]));
        }
        self.touches.first().map(|q| (q.0, q.1))
    }
}

/// One SHIP AHOY.
#[derive(Clone, Debug)]
pub(super) struct Kraken {
    pub t0: f64,
    pub visit: usize,
    /// When, the tip, the side.
    pub slaps: Vec<(f64, W2, f64)>,
    /// When, where, whether it got anybody.
    pub grab: Option<(f64, W2, bool)>,
    pub slams: Vec<(f64, W2)>,
    pub horn: Option<f64>,
    /// When it throws what it holds, and from over which place.
    pub fling: Option<(f64, W2)>,
    pub end: f64,
}

impl Kraken {
    /// When its arms let go of everything.
    pub fn lets_go(&self, beat: f64) -> f64 {
        self.fling
            .map(|q| q.0)
            .or(self.horn)
            .unwrap_or(self.end - 1.5 * beat)
            .min(self.end)
    }
}

/// One BIGGER BOAT.
#[derive(Clone, Debug)]
pub(super) struct Liner {
    pub t0: f64,
    pub bow: Option<Stem>,
    pub tink: Option<(f64, W2)>,
    pub pull: Option<f64>,
    pub pushes: Vec<f64>,
    pub boop: Option<(f64, W2)>,
    /// When, where, on which side.
    pub anchor: Option<(f64, W2, f64)>,
    pub end: f64,
}

/// How the bow comes down the ring.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stem {
    pub t0: f64,
    pub across: f64,
    first: f64,
    t1: f64,
    last: f64,
}

impl Stem {
    /// How deep in the ring the foot of its stem is at `r`, by the engine's own sum, and how far it has come out of the fog (0 to 1).
    pub fn depth(&self, r: f64, beat: f64) -> (f64, f64) {
        let back = -3.0 / S - 0.4;
        let x = (r - self.t0) / beat + 4.0;
        let u = ((x - 4.0) / 4.0).clamp(0.0, 1.0);
        if r < self.t1 {
            let out = 1.0 - (1.0 - u) * (1.0 - u);
            let v = 0.3 * go(u, 0.0, 1.0) + 0.7 * out;
            (back + (self.first - back) * v, v)
        } else {
            let u = (x - 9.15) / 2.85;
            let v = 0.5 * go(u, 0.0, 1.0) + 0.5 * u.clamp(0.0, 1.0);
            (self.first + (self.last - self.first) * v, 1.0)
        }
    }
}

/// The whole performance.
#[derive(Clone, Debug, Default)]
pub(super) struct Show {
    pub won: bool,
    pub beat: f64,
    pub t_fight: f64,
    pub t_ko: f64,
    pub t_hs: f64,
    pub t_glide: f64,
    pub t_rev: f64,
    /// When the ship sounds its horn after a win, and the toots after the end (the video's time): its answer, or its three from
    /// further and further off.
    pub horn: f64,
    pub calls: Vec<f64>,
    poses: Vec<Pose>,
    /// Every toot: when it begins, how many before it in its call, when its puff is blown away.
    pub toots: Vec<(f64, usize, f64)>,
    /// When the lights take which step.
    steps: Vec<(f64, f64)>,
    /// When the tyre meets somebody, along which way.
    pub bomps: Vec<(f64, W2, bool)>,
    pub twangs: Vec<(f64, bool)>,
    pub snaps: Vec<(f64, W2, bool)>,
    pub loops: Vec<Loop>,
    spins: Vec<(f64, f64)>,
    /// The jerks on the rope: when, how hard.
    pub jerks: Vec<(f64, f64)>,
    pub mines: Vec<Mine>,
    pub krakens: Vec<Kraken>,
    pub liners: Vec<Liner>,
}

impl Show {
    /// Reads the fight for the tug on side `k`; `None` if it was not fought in this form.
    pub fn read(p: &PictureCtx, k: usize) -> Option<Show> {
        let ev: Vec<&Event> = p.rec.events.iter().filter(|e| e.who() == Some(k)).collect();
        let g = &p.show.grid;
        let mut s = Show {
            won: p.win == k,
            beat: g.beat,
            t_fight: g.t_fight,
            t_ko: p.t_ko,
            t_hs: p.t_hs,
            t_glide: g.t_glide,
            t_rev: g.t_rev,
            horn: ((p.t_ko + 1.3) / g.s16).ceil() * g.s16,
            ..Show::default()
        };
        s.poses = ev
            .iter()
            .filter(|e| e.kind == "kc_pose")
            .map(|e| Pose {
                t: e.t,
                mode: e.i(3),
                th: e.f(4),
                v: e.f(5),
                foe: e.i(7),
                foe_z: e.f(8),
                foe_turn: e.f(9),
                slack: e.f(10),
            })
            .collect();
        if s.poses.is_empty() {
            return None;
        }
        s.calls = if s.won {
            vec![s.horn + 5.0 * s.beat]
        } else {
            LOST.iter().map(|x| s.t_hs + x).collect()
        };
        s.steps.push((f64::NEG_INFINITY, 1.0));
        s.plan(&ev);
        Some(s)
    }

    fn plan(&mut self, ev: &[&Event]) {
        let (beat, ko) = (self.beat, self.t_ko);
        for (i, e) in ev.iter().enumerate() {
            let t = e.t;
            let later = |kinds: &[&str], by: f64| {
                ev[i + 1..]
                    .iter()
                    .find(|q| kinds.contains(&q.kind.as_str()) && q.t < t + by * beat)
                    .copied()
            };
            let at = |a: usize| [e.f(a), e.f(a + 1)];
            match e.kind.as_str() {
                "kc_toot" => {
                    let (n, t0) = (e.i(3), e.f(4));
                    let over = later(&["kc_stop", "kc_spin", "kc_bomp", "kc_snap", "kc_twang"], 3.4)
                        .map_or(t0 + 2.2 * beat, |q| q.t);
                    self.call(t0, n, over);
                }
                "kc_step" => {
                    let n = (e.i(3) as f64 + 1.0).min(6.0);
                    if self.steps.last().is_none_or(|l| l.1 < n) {
                        self.steps.push((e.f(4), n));
                    }
                }
                "kc_bomp" => self.bomps.push((t, at(3), e.i(7) != 0)),
                "kc_twang" => {
                    self.twangs.push((t, e.i(7) != 0));
                    self.jerks.push((t, 0.45));
                }
                "kc_snap" => {
                    self.snaps.push((t, at(3), e.i(7) != 0));
                    self.jerks.push((t, 0.45));
                }
                "kc_loop" => {
                    let (t0, snap, p) = (e.f(3), e.f(4), at(5));
                    match self.loops.last_mut().filter(|l| (l.snap - snap).abs() < 0.4 * beat) {
                        Some(l) => l.lies = Some((t, p)),
                        None => {
                            let gone = later(&["kc_snap", "kc_stop", "kc_spin"], 4.0).map_or(snap, |q| q.t);
                            self.loops.push(Loop {
                                t0,
                                snap,
                                at: p,
                                lies: None,
                                gone,
                            });
                        }
                    }
                }
                "kc_spin" => self.spins.push((e.f(3), e.f(4))),
                "kcm_start" => self.mine(e, &ev[i + 1..]),
                "kcf_start" => self.kraken(e, &ev[i + 1..]),
                "kcs_start" => self.liner(e, &ev[i + 1..]),
                _ => {}
            }
        }
        self.toots.retain(|q| q.0 < ko);
        self.steps.retain(|q| q.0 < ko);
    }

    /// The toots of a call of `n` that begins at `t0`; its puffs are blown away at `over`.
    fn call(&mut self, t0: f64, n: i64, over: f64) {
        let on: &[f64] = match n {
            ..=1 => &[0.0],
            2 => &[0.0, 0.5],
            3 => &[0.0, 0.5, 0.75],
            _ => &[0.0, 0.25, 0.5, 0.75, 1.0],
        };
        for (i, x) in on.iter().enumerate().filter(|q| t0 + q.1 * self.beat < over) {
            self.toots.push((t0 + x * self.beat, i, over));
        }
    }

    /// A tug's call in fog over its two heaves, and the heaves.
    fn heave(&mut self, t0: f64, call: bool) {
        for x in [0.5, 1.5] {
            self.jerks.push((t0 + x * self.beat, 1.0));
        }
        if call {
            for (i, x) in [0.0, 1.0, 1.5].into_iter().enumerate() {
                self.toots.push((t0 + x * self.beat, i, t0 + 2.4 * self.beat));
            }
        }
    }

    /// The events of one special: up to its end or the next one's start.
    fn scene<'a>(&self, rest: &[&'a Event], pre: &str) -> (Vec<&'a Event>, f64) {
        let over = format!("{pre}end");
        let mut own = vec![];
        for e in rest {
            if e.kind == over {
                return (own, e.t.min(self.t_ko));
            }
            if matches!(e.kind.as_str(), "kcm_start" | "kcf_start" | "kcs_start") {
                return (own, e.t.min(self.t_ko));
            }
            if e.kind.starts_with(pre) {
                own.push(*e);
            }
        }
        (own, self.t_ko)
    }

    fn mine(&mut self, e: &Event, rest: &[&Event]) {
        let (own, end) = self.scene(rest, "kcm_");
        let t0 = e.f(3);
        self.heave(t0, true);
        let mut m = Mine {
            t0,
            visit: e.i(4),
            lit: e.i(5),
            glides: vec![],
            touches: vec![],
            boom: None,
            end,
        };
        for q in own {
            match q.kind.as_str() {
                "kcm_glide" => m.glides.push(Glide {
                    from: [q.f(3), q.f(4)],
                    to: [q.f(5), q.f(6)],
                    t0: q.f(7),
                    t1: q.f(8),
                    who: q.i(9),
                }),
                "kcm_touch" => m.touches.push((q.t, [q.f(3), q.f(4)], q.i(5), q.i(6))),
                "kcm_boom" => m.boom = Some((q.t, [q.f(3), q.f(4)], q.i(5), q.f(6))),
                _ => {}
            }
        }
        self.mines.push(m);
    }

    fn kraken(&mut self, e: &Event, rest: &[&Event]) {
        let (own, end) = self.scene(rest, "kcf_");
        let t0 = e.f(3);
        self.heave(t0, true);
        self.jerks.push((t0 + 2.0 * self.beat, 1.0));
        let mut m = Kraken {
            t0,
            visit: e.i(4).clamp(0, 1) as usize,
            slaps: vec![],
            grab: None,
            slams: vec![],
            horn: None,
            fling: None,
            end,
        };
        for q in own {
            match q.kind.as_str() {
                "kcf_slap" => m
                    .slaps
                    .push((q.t, [q.f(3), q.f(4)], if q.f(5) < 0.0 { -1.0 } else { 1.0 })),
                "kcf_grab" => m.grab = Some((q.t, [q.f(3), q.f(4)], q.i(5) != 0)),
                "kcf_slam" => m.slams.push((q.t, [q.f(3), q.f(4)])),
                "kcf_horn" => {
                    m.horn = Some(q.t);
                    self.toots.push((q.t, 0, q.t + 2.0 * self.beat));
                }
                "kcf_fling" => m.fling = Some((q.f(7), [q.f(3), q.f(4)])),
                _ => {}
            }
        }
        self.krakens.push(m);
    }

    fn liner(&mut self, e: &Event, rest: &[&Event]) {
        let (own, end) = self.scene(rest, "kcs_");
        let t0 = e.f(3);
        self.heave(t0 + self.beat, false);
        let mut m = Liner {
            t0,
            bow: None,
            tink: None,
            pull: None,
            pushes: vec![],
            boop: None,
            anchor: None,
            end,
        };
        for q in own {
            match q.kind.as_str() {
                "kcs_bow" => {
                    m.bow = Some(Stem {
                        t0: q.f(3),
                        across: q.f(4),
                        first: q.f(5),
                        t1: q.f(6),
                        last: q.f(7),
                    });
                }
                "kcs_tink" => m.tink = Some((q.t, [q.f(3), q.f(4)])),
                "kcs_pull" => {
                    m.pull = Some(q.t);
                    self.jerks.push((q.t, 0.3));
                }
                "kcs_push" => m.pushes.push(q.t),
                "kcs_boop" => m.boop = Some((q.t, [q.f(3), q.f(4)])),
                "kcs_anchor" => m.anchor = Some((q.t, [q.f(3), q.f(4)], if q.f(5) < 0.0 { -1.0 } else { 1.0 })),
                _ => {}
            }
        }
        self.liners.push(m);
    }

    /// The fight's own clock: it stands still while the picture is frozen on the K.O., and goes on after it.
    pub fn run(&self, t: f64) -> f64 {
        if t < self.t_ko {
            t
        } else if t < self.t_hs {
            self.t_ko - 1e-6
        } else {
            self.t_ko + (t - self.t_hs)
        }
    }

    /// The pose at `r`: the last one's, its numbers gliding to the next.
    pub fn pose(&self, r: f64) -> Pose {
        let i = self.poses.partition_point(|q| q.t <= r + 1e-9);
        let Some(a) = i.checked_sub(1).map(|i| self.poses[i]) else {
            return self.poses[0];
        };
        let Some(b) = self.poses.get(i).filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((r - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        let mix = |x: f64, y: f64| x + (y - x) * u;
        Pose {
            th: a.th + turn(a.th, b.th) * u,
            v: mix(a.v, b.v),
            foe_z: mix(a.foe_z, b.foe_z),
            foe_turn: mix(a.foe_turn, b.foe_turn),
            slack: mix(a.slack, b.slack),
            ..a
        }
    }

    /// How fast it turns at `r` (radians a second).
    pub fn turns(&self, r: f64) -> f64 {
        turn(self.pose(r - 0.05).th, self.pose(r + 0.05).th) / 0.1
    }

    /// How near the lights are at `r` (`Lights::Steps`).
    fn near(&self, r: f64) -> f64 {
        let i = self.steps.partition_point(|q| q.0 <= r).max(1) - 1;
        let now = self.steps[i];
        let was = if i > 0 { self.steps[i - 1].1 } else { now.1 };
        was + (now.1 - was) * ((r - now.0) / 0.3).clamp(0.0, 1.0)
    }

    /// How hard the rope jerks at the fog.
    pub fn bulge(&self, r: f64) -> f64 {
        self.jerks.iter().map(|j| j.1 * jolt(r, j.0, 0.36)).fold(0.0, f64::max)
    }

    /// The kraken that is about at `r`, how many beats since it began, and how much of it has gone (0 to 1).
    pub fn kraken_at(&self, r: f64) -> Option<(&Kraken, f64, f64)> {
        self.krakens.iter().rev().find_map(|m| {
            let left = (r - m.lets_go(self.beat)) / (SINKS * self.beat);
            let there = r >= m.t0 && (r < m.end || left < 1.6);
            there.then_some((m, (r - m.t0) / self.beat, left.clamp(0.0, 1.0)))
        })
    }

    /// How far the kraken's head is up, if it is, and whether that is before its eyes are its own (then only lights are seen).
    pub fn head(&self, r: f64) -> Option<f64> {
        let (m, x, _) = self.kraken_at(r)?;
        let pops = POPS[m.visit];
        if x < pops {
            return None;
        }
        let up = {
            let v = ((x - pops) / 0.55).clamp(0.0, 1.0);
            // it comes up with a jump, and settles
            let out = 1.0 - (1.0 - v) * (1.0 - v);
            out + 0.09 * dm::sin(std::f64::consts::PI * v)
        };
        let down = (r - m.lets_go(self.beat) - 0.55 * self.beat) / (0.5 * self.beat);
        let down = down.clamp(0.0, 1.0);
        let rise = up * (1.0 - down * down);
        (rise > 0.0).then_some(rise)
    }

    /// The ship that has come out of the fog by `r`, if it has.
    pub fn liner_at(&self, r: f64) -> Option<(&Liner, Stem)> {
        self.liners
            .iter()
            .rev()
            .find_map(|m| m.bow.filter(|b| r >= b.t0).map(|b| (m, b)))
    }

    /// How far the fog has spread at the picture's time `t` (0 the small bank, 1 across the picture).
    pub fn wide(&self, t: f64) -> f64 {
        let (r, beat) = (self.run(t), self.beat);
        let mut w: f64 = 0.0;
        for m in &self.krakens {
            w = w.max(
                go(r, m.t0 + 0.3 * beat, m.t0 + SPREADS * beat) * (1.0 - go(r, m.end - 0.5 * beat, m.end + 1.3 * beat)),
            );
        }
        for m in &self.liners {
            let back = if m.bow.is_some() { BACKS_OFF } else { 0.0 };
            w = w.max(
                go(r, m.t0 + 2.4 * beat, m.t0 + 4.2 * beat)
                    * (1.0 - go(r, m.end + 0.4 * beat, m.end + (back + 0.6) * beat)),
            );
        }
        if self.won {
            w = w.max(0.85 * go(t, self.t_hs, self.horn));
        }
        w * (1.0 - go(t, self.t_glide, self.t_glide + 0.8 * (self.t_rev - self.t_glide)))
    }

    /// What is alight in the fog at `t`.
    pub fn lights(&self, t: f64) -> Lights {
        let r = self.run(t);
        if t >= self.t_glide {
            // the video begins again with one white light
            return if t < self.t_glide + 0.55 * (self.t_rev - self.t_glide) {
                Lights::Off
            } else {
                Lights::Steps(1.0)
            };
        }
        if !self.won && t > self.t_hs + LEFT_BEHIND {
            return if t < self.t_hs + LEFT_BEHIND + 0.3 {
                Lights::Off
            } else {
                Lights::Stern
            };
        }
        if self.liner_at(r).is_some() || self.won && t >= self.t_hs {
            return Lights::Off;
        }
        if let Some((m, x, _)) = self.kraken_at(r) {
            let beat = self.beat;
            if (EYES..POPS[m.visit]).contains(&x) || m.visit == 1 && (1.6..POPS[1]).contains(&x) {
                let since = (x - SHUT) * beat;
                let shut = m.visit == 0 && (0.0..BLINK).contains(&since);
                let ducks = x > POPS[m.visit] - 0.12;
                return if ducks {
                    Lights::Off
                } else {
                    Lights::Eyes(if shut { 0.0 } else { go(x, 1.6, EYES + 0.15) })
                };
            }
            if x > 2.0 && r < m.end - 0.4 * beat {
                return Lights::Off;
            }
        }
        Lights::Steps(self.near(r))
    }

    /// Whether the tug is spinning round, hit while it sailed.
    pub fn spins(&self, r: f64) -> bool {
        self.spins.iter().any(|s| (s.0..s.1).contains(&r))
    }

    /// The BOOM whose column of water stands at `r`, and how much of its life is over (0 to 1): who was on it is down again when
    /// it has fallen.
    pub fn column(&self, r: f64) -> Option<(&Boom, f64)> {
        self.mines.iter().rev().filter_map(|m| m.boom.as_ref()).find_map(|b| {
            let u = 0.92 * (r - b.0) / (b.3 - b.0).max(0.1);
            (0.0..1.0).contains(&u).then_some((b, u))
        })
    }
}

/// Seconds after the freeze of a K.O. it loses at which the tug has gone into the fog.
pub(super) const LEFT_BEHIND: f64 = 2.75;
/// Its three toots after a fight it has lost (seconds after the freeze; they are heard then too).
const LOST: [f64; 3] = [2.2, 2.85, 3.6];
