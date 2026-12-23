//! What the seal does in this fight, worked out once from what the fight tells the picture (`hp_*`; the table is in
//! `docs/studio/2026-12-23-harp-rework-design.md`): a row of scenes, each an act of `acts.rs` from its own beat on, and
//! what the two big specials need (`letter.rs`, `orca.rs`). [`Show::act`] is the seal at any moment, [`Show::place`] the
//! point of the floor under its nose.

use bf_core::dmath::{self as dm, PI};
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::acts::{self, Act, Air, Bribe, fat_of, wound, yaw_along, yaw_near};
use super::canvas::P2;

/// A place on the floor (ring units).
pub(super) type W2 = [f64; 2];

const S: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// How much shorter a way down the picture is than the same way across it, on the floor.
const FLAT: f64 = 0.82;
/// Pixels to a ring unit, as the camera stands (only to plan with: what is drawn asks the camera).
const UNIT: f64 = 36.3;
/// How high the ball is tossed: from the slide, and off the nose in a rally.
const HIGH: [f64; 2] = [70.0, 78.0];
/// Beats a new act takes over from one it breaks off.
const JOIN: f64 = 0.3;
/// Where the seal sits while the ring is an envelope: this far left of the middle (its corner folds in under it).
const ASIDE: f64 = 2.3;
/// Beats from the first throw of a fish to the mouth.
const THROW: f64 = 0.75;
/// Beats the ice, the letter and the orca need to clear away when they are broken off.
pub(super) const CLEARS: f64 = 0.9;

/// How far right and how far down the picture `v` goes (ring units).
pub(super) fn across(v: W2) -> P2 {
    ((v[0] - v[1]) * S, (v[0] + v[1]) * S)
}

/// The place `x` right and `d` down the picture from `p`.
pub(super) fn aside(p: W2, x: f64, d: f64) -> W2 {
    [p[0] + (x + d) * S, p[1] + (d - x) * S]
}

fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn dist(a: W2, b: W2) -> f64 {
    dm::hypot(a[0] - b[0], a[1] - b[1])
}

pub(super) fn between(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// 0 before `a`, 1 after `b`, smooth between.
pub(super) fn go(u: f64, a: f64, b: f64) -> f64 {
    let v = ((u - a) / (b - a)).clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

/// The yaw that looks along `v`.
fn yaw_of(v: W2) -> f64 {
    let (x, y) = across(v);
    yaw_along((x, FLAT * y))
}

/// Pixels a place on the picture, given from the seal's at `at`, is off the canvas.
fn off(at: W2, q: P2) -> f64 {
    let (x, y) = across(at);
    let (x, y) = (x * UNIT + q.0, y * UNIT * FLAT + q.1);
    let over = (x.abs() / 156.0 + y.abs() / 128.0 - 1.0) * 110.0;
    over.max(2.0 * (x.abs() - 172.0))
}

/// What the fight says at one moment (`hp_pose`).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pose {
    t: f64,
    mode: i64,
    fish: i64,
    /// What it does with the enemy (0 nothing, 1 flying off a slap, 2 in the strings, 3 shot off them, 4 under the flaps, 5 in
    /// the envelope, 6 away in the letter, 7 on the bulge, 8 on the orca's nose, 9 tossed), and how high that is.
    pub foe: i64,
    pub foe_z: f64,
}

/// Its ball in the air: from when to when, whether it left off the nose.
#[derive(Clone, Copy, Debug)]
struct Up {
    t0: f64,
    t1: f64,
    again: bool,
}

#[derive(Clone, Copy, Debug)]
enum What {
    Rest,
    /// Beats until the toss.
    Slide(f64),
    Toss(Up),
    /// When the tail hits, the yaw towards the enemy, the way round.
    Whip(Up, f64, f64, f64),
    /// How it catches it, the way round.
    Catch(Up, usize, f64),
    /// The slap hit nothing; since the *tink*.
    Miss,
    Bow(f64),
    /// Beats until the ball is down, where it was hit.
    Hic(f64, P2),
    /// Which side the strings look to, and the beat of the catch.
    Harp(f64, Option<f64>),
    Sealed,
    Orca(usize),
    /// Somebody else has its ball: it waits here.
    Bereft,
    Win,
    /// The way out.
    Loss(P2),
    Gone,
    /// It comes back in from there.
    Back(P2, f64),
}

#[derive(Clone, Copy, Debug)]
struct Scene {
    t0: f64,
    /// The yaw it had, and the one of this scene.
    was: f64,
    yaw: f64,
    what: What,
}

/// A fish from the stands: when it is thrown, when it is in the mouth.
#[derive(Clone, Copy, Debug)]
pub(super) struct Meal {
    pub t0: f64,
    pub t1: f64,
    /// Whether the act eats it by itself.
    own: bool,
}

/// One SEALED.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sealed {
    pub t0: f64,
    pub end: f64,
    /// Whether it ran to its end with the enemy in it.
    whole: bool,
    /// Where the seal sat, where the enemy was when it shut, where the wax is.
    spot: W2,
    pub shut: Option<(f64, W2)>,
    wax: W2,
}

/// One ORCA-STRA.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stand {
    pub t0: f64,
    pub end: f64,
    whole: bool,
    pub spot: W2,
    pub side: f64,
    pub fish: usize,
    /// Where the ice breaks, and when the fight said so.
    pub hole: Option<(W2, f64)>,
    pub has: bool,
    pub look: f64,
    /// The tail's flight: from, to, from when to when.
    pub tail: Option<(W2, W2, f64, f64)>,
    was: f64,
    enemy: f64,
    fat: f64,
    /// Where the heap is, from its place, at scale 1.
    heap: P2,
}

/// A word in the ring: when, where, which.
#[derive(Clone, Copy, Debug)]
pub(super) struct Say {
    pub t: f64,
    pub at: W2,
    pub what: Word,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Word {
    Arf,
    Hic,
    Twang,
    Splat,
}

/// The whole performance.
#[derive(Clone, Debug, Default)]
pub(super) struct Show {
    k: usize,
    won: bool,
    pub beat: f64,
    dur: f64,
    t_ko: f64,
    t_hs: f64,
    t_glide: f64,
    corner: W2,
    poses: Vec<Pose>,
    scenes: Vec<Scene>,
    /// When how many fish are in it.
    fat: Vec<(f64, f64)>,
    pub meals: Vec<Meal>,
    /// Hits it takes: when, how hard (0 to 1).
    hurts: Vec<(f64, f64)>,
    pub slides: Vec<(f64, f64)>,
    /// Slaps that landed: when, where.
    pub stars: Vec<(f64, W2)>,
    pub letters: Vec<Sealed>,
    pub stands: Vec<Stand>,
    pub says: Vec<Say>,
    /// When its wax stamp comes down (it has won).
    pub approved: f64,
    /// Where the last blow has sent it (it has lost).
    thrown: W2,
}

impl Show {
    /// Reads the fight for the seal on side `k`; `None` if it was not fought in this form.
    pub fn read(p: &PictureCtx, k: usize) -> Option<Show> {
        let ev: Vec<&Event> = p.rec.events.iter().filter(|e| e.who() == Some(k)).collect();
        if !ev.iter().any(|e| e.kind == "hp_pose") {
            return None;
        }
        let g = &p.show.grid;
        let mut s = Show {
            k,
            won: p.win == k,
            beat: g.beat,
            dur: g.dur,
            t_ko: p.t_ko,
            t_hs: p.t_hs,
            t_glide: g.t_glide,
            corner: p.corner0[k],
            approved: f64::INFINITY,
            ..Show::default()
        };
        s.poses = ev
            .iter()
            .filter(|e| e.kind == "hp_pose")
            .map(|e| Pose {
                t: e.t,
                mode: e.i(3),
                fish: e.i(5),
                foe: e.i(6),
                foe_z: e.f(7),
            })
            .collect();
        s.fat = vec![(-1e3, 0.0)];
        for q in &s.poses {
            if s.fat.last().is_none_or(|l| l.1 != q.fish as f64) {
                s.fat.push((q.t, q.fish as f64));
            }
        }
        s.hurts = p
            .rec
            .events
            .iter()
            .filter(|e| e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) as usize == k)
            .map(|e| (e.t, (e.f(4) / 6.0).clamp(0.0, 1.0)))
            .collect();
        s.meals = Vec::new();
        s.plan(p, &ev);
        s.waits();
        s.ends(p);
        Some(s)
    }

    /// The scenes of the fight, in the order the events come.
    fn plan(&mut self, p: &PictureCtx, ev: &[&Event]) {
        let beat = self.beat;
        let pos = |t: f64, k: usize| p.run.p(p.sim_i(t.min(p.t_ko)), k);
        let me = self.k;
        // it sits in its corner, looking at the enemy's
        let mut yaw = if across(self.corner).0 > 0.0 { PI } else { 0.0 };
        self.add(f64::NEG_INFINITY, yaw, yaw, What::Rest);
        let mut slid = false;
        let mut hic_until = f64::NEG_INFINITY;
        let mut up: Option<Up> = None;
        let mut round = 1.0;
        let mut missed = false;
        for (i, e) in ev.iter().enumerate() {
            let t = e.t;
            let later = |kind: &str, by: f64| ev[i..].iter().find(|q| q.kind == kind && q.t < t + by * beat).copied();
            match e.kind.as_str() {
                "hp_slide" => {
                    let (t0, t1) = (e.f(3), e.f(4));
                    let (a, b) = ([e.f(5), e.f(6)], [e.f(7), e.f(8)]);
                    let foe = pos(t1, 1 - me);
                    let want = if dist(a, b) > 0.5 { sub(b, a) } else { sub(foe, a) };
                    let was = yaw;
                    let y = yaw_near(wound(yaw_of(want), yaw), (0.0, 0.0), 0.5, 1.0, |q| off(b, q));
                    yaw = y;
                    self.add(t0, was, y, What::Slide(((t1 - t0) / beat - 0.9).max(0.12)));
                    self.slides.push((t0, t1));
                    slid = true;
                }
                "hp_toss" => {
                    let u = Up {
                        t0: e.f(3),
                        t1: e.f(4),
                        again: e.i(5) != 0 || !slid,
                    };
                    slid = false;
                    missed = false;
                    up = Some(u);
                    self.add(u.t0, yaw, yaw, What::Toss(u));
                    // the slap it is tossed for, if that ever comes
                    if let Some(h) = later("hp_slap", 1.4)
                        && later("hp_hic", 1.4).is_none_or(|q| q.t > h.t)
                    {
                        let from = sub([h.f(3), h.f(4)], pos(h.t, me));
                        let way = yaw_of(from);
                        round = acts::round_to(yaw, way);
                        self.add(h.t - 0.5 * beat, yaw, yaw, What::Whip(u, h.t, way, round));
                    }
                }
                "hp_slap" => {
                    missed = e.i(7) == 0;
                    if !missed {
                        self.stars.push((t, [e.f(3), e.f(4)]));
                    }
                }
                "hp_tink" if t >= hic_until => {
                    let how = e.i(3) as usize;
                    let Some(u) = up else { continue };
                    self.add(t - 0.5 * beat, yaw, yaw, What::Catch(u, how, round));
                    if how == 4
                        && let Some(m) = self.meals.iter_mut().rev().find(|m| (m.t1 - t).abs() < beat)
                    {
                        // that one it takes with its back to the ball, just before
                        *m = Meal {
                            t0: t - 1.05 * beat,
                            t1: t - 0.3 * beat,
                            own: true,
                        };
                    }
                    if missed && later("hp_toss", 0.2).is_none() {
                        self.add(t, yaw, yaw, What::Miss);
                    }
                    if how == 1 {
                        self.says.push(Say {
                            t: t + 0.36 * beat,
                            at: pos(t, me),
                            what: Word::Arf,
                        });
                    }
                    self.add(t + if missed { 2.0 } else { 1.0 } * beat, yaw, yaw, What::Rest);
                }
                "hp_fish" => {
                    let t1 = e.f(4);
                    self.meals.push(Meal {
                        t0: e.f(3).min(t1 - THROW * beat).max(t1 - 1.2 * beat),
                        t1,
                        own: false,
                    });
                }
                "hp_hic" => {
                    let t1 = e.f(3);
                    let from = self.act(t - 1e-3).ball.unwrap_or((0.0, -150.0));
                    hic_until = t1 + 0.4 * beat;
                    // whatever was to come with this toss does not
                    self.add(t, yaw, yaw, What::Hic((t1 - t) / beat, from));
                    self.add(hic_until, yaw, yaw, What::Rest);
                    self.says.push(Say {
                        t: t + 0.2 * (t1 - t),
                        at: pos(t, me),
                        what: Word::Hic,
                    });
                }
                "hp_bow" => {
                    let (t0, t1) = (e.f(3), e.f(4));
                    self.add(t0, yaw, yaw, What::Bow((t1 - t0) / beat));
                    self.add(t1, yaw, yaw, What::Rest);
                }
                "hp_stop" => {
                    self.add(t, yaw, yaw, What::Rest);
                }
                "hpb_bend" => {
                    let (t0, side) = (e.f(3), e.i(4) as f64);
                    let got = later("hpb_catch", 5.0)
                        .filter(|c| c.i(3) != 0)
                        .map(|c| (c.t - t0) / beat);
                    let was = yaw;
                    yaw = if side < 0.0 { PI } else { 0.0 };
                    self.add(t0, was, yaw, What::Harp(side, got));
                    self.slides.push((t0 + 2.0 * beat, t0 + 2.5 * beat));
                    if got.is_some() {
                        self.slides.push((t0 + got.unwrap_or(3.0) * beat, t0 + 3.5 * beat));
                    }
                }
                "hpb_twang" => self.says.push(Say {
                    t,
                    at: pos(t, me),
                    what: Word::Twang,
                }),
                "hpb_end" | "hpc_end" | "hpd_end" => {
                    let end = t;
                    if let Some(q) = self.scenes.last().copied() {
                        yaw = q.yaw;
                        if let What::Orca(n) = q.what
                            && self.stands.get(n).is_some_and(|b| b.hole.is_some())
                        {
                            yaw = if self.stands[n].look < 0.0 { PI } else { 0.0 };
                        }
                    }
                    // (what it eats in the special it eats by itself)
                    self.add(end, yaw, yaw, What::Rest);
                }
                "hpc_start" => {
                    let t0 = e.f(3);
                    let over = later("hpc_end", 14.0);
                    let end = over.map_or(self.t_ko, |q| q.t).min(self.t_ko);
                    let shut = later("hpc_in", 9.0)
                        .filter(|q| q.i(3) != 0)
                        .map(|q| (q.t, pos(q.t, 1 - me)));
                    let wax = later("hpc_splat", 9.0).map_or([0.0, 0.0], |q| [q.f(3), q.f(4)]);
                    self.letters.push(Sealed {
                        t0,
                        end,
                        whole: over.is_some_and(|q| q.i(3) != 0) && shut.is_some(),
                        spot: [e.f(4), e.f(5)],
                        shut,
                        wax,
                    });
                    let was = yaw;
                    yaw = 0.0;
                    self.add(t0, was, yaw, What::Sealed);
                    self.slides.push((t0, t0 + 0.6 * beat));
                    self.says.push(Say {
                        t: t0 + 7.0 * beat,
                        at: wax,
                        what: Word::Splat,
                    });
                }
                "hpd_start" => {
                    let b = self.stand(p, e, yaw, &later);
                    let n = self.stands.len();
                    let was = yaw;
                    yaw = if b.side < 0.0 { PI } else { 0.0 };
                    self.stands.push(b);
                    self.add(b.t0, was, yaw, What::Orca(n));
                }
                _ => {}
            }
        }
        // the fish a special's seal eats by itself, and what the stands throw at the end of the last one
        for q in &self.scenes {
            let (t0, x) = match q.what {
                What::Harp(..) => (q.t0, 6.95),
                What::Sealed => (q.t0, 9.2),
                _ => continue,
            };
            for m in self
                .meals
                .iter_mut()
                .filter(|m| (m.t1 - t0 - x * beat).abs() < 1.2 * beat)
            {
                let t1 = t0 + x * beat;
                *m = Meal {
                    t0: t1 - THROW * beat,
                    t1,
                    own: true,
                };
            }
        }
        for b in &self.stands {
            self.meals.retain(|m| !(b.t0..b.t0 + 17.0 * beat).contains(&m.t1));
            if b.whole {
                let first = b.end - 0.85 * beat;
                for i in 0..4 {
                    let t1 = first + 0.27 * f64::from(i) * beat;
                    self.meals.push(Meal {
                        t0: t1 - 0.6 * beat,
                        t1,
                        own: true,
                    });
                }
            }
        }
        let ko = self.t_ko;
        self.scenes.retain(|q| q.t0 < ko);
        self.meals.retain(|m| m.t1 < ko);
        self.says.retain(|q| q.t < ko);
        for q in self.letters.clone() {
            // no wax, no word
            if q.end < q.t0 + 7.0 * beat {
                self.says
                    .retain(|w| w.what != Word::Splat || (w.t - q.t0 - 7.0 * beat).abs() > 1e-6);
            }
        }
    }

    fn stand<'a>(&self, p: &PictureCtx, e: &Event, was: f64, later: &dyn Fn(&str, f64) -> Option<&'a Event>) -> Stand {
        let beat = self.beat;
        let (t0, spot) = (e.f(3), [e.f(4), e.f(5)]);
        let over = later("hpd_end", 18.0);
        let end = over.map_or(self.t_ko, |q| q.t).min(self.t_ko);
        let side = if across(spot).0 > 0.05 { -1.0 } else { 1.0 };
        let hole = later("hpd_hole", 18.0).map(|q| ([q.f(3), q.f(4)], q.t));
        let has = later("hpd_breach", 18.0)
            .map_or_else(|| later("hpd_hole", 18.0).is_some_and(|q| q.i(6) != 0), |q| q.i(5) != 0);
        let tail = later("hpd_tail", 18.0).map(|q| ([q.f(3), q.f(4)], [q.f(5), q.f(6)], q.t, q.f(7)));
        let mut look = side;
        if let Some((h, th)) = hole {
            // the orca looks away from the seal, which stands beside it
            let me = p.run.p(p.sim_i((th + 1.05 * beat).min(p.t_ko)), self.k);
            look = if across(sub(h, me)).0 < 0.0 { -1.0 } else { 1.0 };
        }
        let base = if side < 0.0 { PI } else { 0.0 };
        let foe = p.run.p(p.sim_i((t0 + 8.0 * beat).min(p.t_ko)), 1 - self.k);
        let to = hole.map_or(foe, |h| h.0);
        let enemy = yaw_near(wound(yaw_of(sub(to, spot)), base), (0.0, 0.0), 0.2, 1.0, |q| {
            off(spot, q)
        });
        let fish = e.i(6).max(0) as usize;
        Stand {
            t0,
            end,
            whole: over.is_some_and(|q| q.i(3) != 0),
            spot,
            side,
            fish,
            hole,
            has,
            look,
            tail,
            was,
            enemy,
            fat: fat_of(fish as f64),
            heap: super::heap(&p.camera(t0), spot, side),
        }
    }

    /// Somebody else has its ball in hands: until it has it back it waits where it lost it.
    fn waits(&mut self) {
        let mut on: Option<f64> = None;
        let mut out = Vec::new();
        for q in &self.poses {
            match (q.mode == 5, on) {
                (true, None) => on = Some(q.t),
                (false, Some(t0)) => {
                    out.push((t0, q.t));
                    on = None;
                }
                _ => {}
            }
        }
        out.extend(on.map(|t0| (t0, self.t_ko)));
        // (less than a sixth of a second is a hand-over)
        for (t0, t1) in out.into_iter().filter(|(a, b)| b - a > 0.16) {
            let yaw = if dm::cos(self.scenes[self.at(t0)].yaw) < 0.0 {
                PI
            } else {
                0.0
            };
            self.scenes.retain(|q| !(t0..t1).contains(&q.t0));
            for (t0, what) in [(t0, What::Bereft), (t1, What::Rest)] {
                self.scenes.push(Scene {
                    t0,
                    was: yaw,
                    yaw,
                    what,
                });
            }
            self.scenes.sort_by(|a, b| a.t0.total_cmp(&b.t0));
        }
    }

    /// Adds a scene: whatever was to begin later does not.
    fn add(&mut self, t0: f64, was: f64, yaw: f64, what: What) {
        self.scenes.retain(|q| q.t0 < t0);
        self.scenes.push(Scene { t0, was, yaw, what });
    }

    /// After the bell: it has won, or it has lost; and it is back in its corner when the video begins again.
    fn ends(&mut self, p: &PictureCtx) {
        let (beat, g) = (self.beat, &p.show.grid);
        let last = self.scenes[self.at(self.t_ko)];
        let flat = if dm::cos(last.yaw) < 0.0 { PI } else { 0.0 };
        let home = if across(self.corner).0 > 0.0 { PI } else { 0.0 };
        if self.won {
            self.add(self.t_hs, last.yaw, last.yaw, What::Rest);
            // (when its win tune starts)
            let t = {
                let s16 = g.s16;
                ((self.t_ko + 1.3) / s16).ceil() * s16
            };
            self.add(t - 0.4 * beat, last.yaw, flat, What::Slide(0.4));
            self.add(t, flat, flat, What::Win);
            self.add(t + 8.0 * beat, flat, flat, What::Rest);
            // the wax with its harp, and from then on fish after fish until it is time to go
            self.approved = t + 8.4 * beat;
            let mut fish = self.fat.last().map_or(0.0, |f| f.1);
            for i in 0.. {
                let t1 = self.approved + (2.0 + 1.5 * f64::from(i)) * beat;
                if t1 > self.t_glide - 1.5 * beat {
                    break;
                }
                self.meals.push(Meal {
                    t0: t1 - THROW * beat,
                    t1,
                    own: false,
                });
                fish = (fish + 1.0).min(9.0);
                self.fat.push((t1 + 0.6 * beat, fish));
            }
        } else {
            // out by the nearer side
            let (x, d) = across(p.p_ko[self.k]);
            let way = if x < 0.0 { -1.0 } else { 1.0 };
            // the winner comes to the middle: the last blow has sent the seal clear of that
            let (nx, nd) = (way * (way * x).max(1.7), d.clamp(-0.2, 1.4).max(0.6));
            let l = (nx.abs() + nd.abs()).max(3.2) / 3.2;
            self.thrown = aside([0.0, 0.0], nx / l, nd / l);
            let out = (way * (180.0 - nx.abs() / l * UNIT + 130.0), 14.0);
            self.add(self.t_hs, last.yaw, flat, What::Loss(out));
            self.add(self.t_hs + 7.0 * beat, flat, flat, What::Gone);
            let back = if way > 0.0 { PI } else { 0.0 };
            self.add(self.t_glide - 1.7 * beat, back, back, What::Back(out, 1.5));
        }
        // home
        let from = p.fighter(self.k, self.t_glide).p;
        let to = sub(self.corner, from);
        let yaw = if dist(self.corner, from) > 0.4 {
            yaw_near(yaw_of(to), (0.0, 0.0), 0.0, 1.0, |q| off(self.corner, q) * 0.3)
        } else {
            home
        };
        let len = (g.t_rev - self.t_glide) / beat;
        self.add(self.t_glide, flat, yaw, What::Slide(len));
        self.slides.push((self.t_glide, g.t_rev));
        self.add(g.t_rev, yaw, home, What::Rest);
    }

    fn at(&self, t: f64) -> usize {
        self.scenes.partition_point(|q| q.t0 <= t).max(1) - 1
    }

    /// How round it is at `t`.
    fn fat_at(&self, t: f64) -> f64 {
        if t >= self.t_glide {
            // it has slept it off by the time the video begins again
            let end = if self.won {
                self.fat.last().map_or(0.0, |f| fat_of(f.1))
            } else {
                0.0
            };
            return end * (1.0 - go(t, self.t_glide, self.t_glide + 1.0));
        }
        let i = self.fat.partition_point(|f| f.0 <= t).max(1) - 1;
        let was = self.fat[i.saturating_sub(1)].1;
        let now = self.fat[i];
        let u = go(t, now.0, now.0 + 0.5 * self.beat);
        fat_of(was + (now.1 - was) * u)
    }

    /// The pose at `t`: the last one's, its height gliding to the next.
    pub fn pose(&self, t: f64) -> Pose {
        let i = self.poses.partition_point(|q| q.t <= t + 1e-9);
        let Some(a) = i.checked_sub(1).map(|i| self.poses[i]) else {
            return Pose::default();
        };
        let Some(b) = self.poses.get(i).filter(|b| b.t - a.t < 0.08) else {
            return a;
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Pose {
            foe_z: a.foe_z + (b.foe_z - a.foe_z) * u,
            ..a
        }
    }

    /// The clock its acts run by: it stands still while the picture is frozen on the K.O.
    fn clock(&self, t: f64) -> f64 {
        if (self.t_ko..self.t_hs).contains(&t) {
            self.t_ko - 1e-6
        } else {
            t
        }
    }

    /// The seal at `t`, and where its scene has the enemy's ball ([`acts::harp`]).
    pub fn act(&self, t: f64) -> Act {
        let t = self.clock(t);
        let i = self.at(t);
        let q = self.scenes[i];
        let mut a = self.play(&q, t);
        let v = (t - q.t0) / self.beat;
        if v < JOIN && i > 0 && self.joins(i) {
            let from = self.play(&self.scenes[i - 1], q.t0.min(t));
            a = from.mix(&a, go(v, 0.0, JOIN));
        }
        for m in self.meals.iter().filter(|m| !m.own) {
            a = a.eating((t - m.t1) / self.beat, 18.0);
        }
        if let Some(h) = self.hurts.iter().rev().find(|h| h.0 <= t)
            && t < self.t_ko
        {
            a = a.shaken((t - h.0) / self.beat, h.1);
        }
        a
    }

    /// Whether scene `i` breaks into the one before (the others go on where that one stops).
    fn joins(&self, i: usize) -> bool {
        let (a, b) = (self.scenes[i - 1].what, self.scenes[i].what);
        match (a, b) {
            (What::Toss(_), What::Whip(..)) | (What::Whip(..), What::Catch(..)) => false,
            (What::Catch(_, how, _), What::Toss(_)) => matches!(how, 2..=4),
            (What::Gone | What::Loss(_), _) | (_, What::Gone) => false,
            (_, What::Win) => true,
            _ => true,
        }
    }

    fn play(&self, q: &Scene, t: f64) -> Act {
        let beat = self.beat;
        let u = (t - q.t0) / beat;
        let fat = self.fat_at(t);
        let air = |a: Up, t: f64| Air {
            u: (t - a.t0) / beat,
            len: (a.t1 - a.t0) / beat,
            high: HIGH[usize::from(a.again)],
            again: a.again,
        };
        match q.what {
            What::Rest => {
                // (the video's end goes on in its beginning)
                let u = if !u.is_finite() {
                    t / beat + 8.0
                } else if q.t0 > self.t_glide {
                    (t - self.dur) / beat + 8.0
                } else {
                    u
                };
                acts::rest(u, fat, q.yaw)
            }
            What::Slide(len) => acts::slide(u.min(len.max(0.1)), len, fat, q.was, q.yaw),
            What::Toss(a) => acts::toss(air(a, t), fat, q.yaw),
            What::Whip(a, hit, way, round) => acts::whip((t - hit) / beat, air(a, t), fat, q.yaw, way, round),
            What::Catch(a, how, round) => acts::catch(how, u - 0.5, air(a, t), fat, q.yaw, round),
            What::Miss => acts::miss(u, fat, q.yaw),
            What::Bow(len) => acts::bow(u, len, fat, q.yaw),
            What::Hic(len, from) => acts::hic(u, len, from, fat, q.yaw),
            What::Harp(side, got) => acts::harp(u, side, got, fat, q.was).0,
            What::Sealed => acts::sealed(u, fat, q.was, q.yaw),
            What::Orca(n) => match self.stands.get(n) {
                Some(b) => acts::orca(u, &self.bribe(b)),
                None => acts::rest(u, fat, q.yaw),
            },
            What::Bereft => acts::bereft(u, fat, q.yaw),
            What::Win => acts::win(u, fat, q.yaw),
            What::Loss(out) => acts::loss(u, fat, q.yaw, out),
            What::Gone => acts::loss(7.0, fat, q.yaw, (4000.0, 0.0)),
            What::Back(out, len) => {
                // on its belly, back in under the ropes
                let mut a = acts::slide((0.25 + u).min(len), len, 0.0, q.yaw, q.yaw);
                a.ball = None;
                let left = 1.0 - go(u, 0.0, len);
                a.moved((out.0 * left, out.1 * left))
            }
        }
    }

    fn bribe(&self, b: &Stand) -> Bribe {
        let base = if b.side < 0.0 { PI } else { 0.0 };
        Bribe {
            was: b.was,
            yaw: base,
            enemy: if b.hole.is_some() { b.enemy } else { base },
            orca: if b.look < 0.0 { PI } else { 0.0 },
            fat: b.fat,
            again: fat_of(4.0),
            fish: b.fish.max(1),
            heap: b.heap,
        }
    }

    /// How many fish lie on the heap at beat `u` of the last stand `b`.
    pub fn on_heap(&self, b: &Stand, u: f64) -> usize {
        self.bribe(b).on_heap(u)
    }

    /// Whether it is on screen at all.
    pub fn there(&self, t: f64) -> bool {
        !matches!(self.scene_now(t).what, What::Gone)
    }

    fn scene_now(&self, t: f64) -> Scene {
        self.scenes[self.at(self.clock(t))]
    }

    /// Where the enemy's ball is in the strings at `t`, from the seal's place at scale 1.
    pub fn strings(&self, t: f64) -> Option<P2> {
        let t = self.clock(t);
        let q = self.scenes[self.at(t)];
        match q.what {
            What::Harp(side, got) => Some(acts::harp((t - q.t0) / self.beat, side, got, 0.0, q.was).1),
            _ => None,
        }
    }

    /// The tail whip that is on at `t`: the yaw its nose has now, how far back the arcs reach, the way round.
    pub fn whips(&self, t: f64) -> Option<(f64, f64, f64)> {
        let t = self.clock(t);
        let q = self.scenes[self.at(t)];
        match q.what {
            What::Whip(_, hit, way, round) => {
                acts::whip_arcs((t - hit) / self.beat, q.yaw, way, round).map(|(y, l)| (y, l, round))
            }
            _ => None,
        }
    }

    /// Whether its ball is out of its hands at `t`.
    pub fn bereft_at(&self, t: f64) -> bool {
        matches!(self.scene_now(t).what, What::Bereft)
    }

    /// The yaw its body lies along at `t`, if it lies still enough to say.
    pub fn yaw(&self, t: f64) -> Option<f64> {
        let q = self.scene_now(t);
        (!matches!(q.what, What::Whip(..) | What::Harp(..))).then_some(q.yaw)
    }

    /// The point of the floor under its nose at `t`, where the fight has its ball at `p`; `fight` is where the fight had it at
    /// another time.
    pub fn place(&self, t: f64, p: W2, fight: impl Fn(f64) -> W2) -> W2 {
        let t = self.clock(t);
        let i = self.at(t);
        let q = self.scenes[i];
        if t >= self.t_hs {
            return if !self.won && t < self.t_glide {
                let v = ((t - self.t_hs) / (1.1 * self.beat)).clamp(0.0, 1.0);
                let last = go(t, self.t_glide - 1.7 * self.beat, self.t_glide);
                between(between(p, self.thrown, 1.0 - (1.0 - v) * (1.0 - v)), p, last)
            } else {
                p
            };
        }
        match q.what {
            What::Bereft => return fight(q.t0),
            What::Sealed => {
                if let Some(l) = self.letters.iter().find(|l| (l.t0 - q.t0).abs() < 1e-6) {
                    let u = (t - q.t0) / self.beat;
                    // its corner folds in under it: it is off it in time
                    let near = aside([0.0, 0.0], -ASIDE, 0.0);
                    let sits = between(l.spot, near, go(u, 1.55, 2.1));
                    if u < 1.0 {
                        return p;
                    }
                    return between(sits, l.wax, acts::leap(u));
                }
            }
            _ => {}
        }
        if let Some(b) = i.checked_sub(1).map(|j| self.scenes[j])
            && matches!(b.what, What::Bereft)
        {
            // it hurries over to its ball
            return between(fight(b.t0), p, go(t, q.t0, q.t0 + 0.6 * self.beat));
        }
        p
    }

    /// How far a big special that ran from `t0` to `end` is at `t`: its beat, and how much of it has cleared away.
    fn stage(&self, t: f64, t0: f64, end: f64, whole: bool) -> Option<(f64, f64)> {
        let now = if t < self.t_hs {
            t.min(self.t_ko)
        } else {
            t - (self.t_hs - self.t_ko)
        };
        if now < t0 {
            return None;
        }
        let u = (now.min(end) - t0) / self.beat;
        let gone = if whole { 0.0 } else { (now - end) / (CLEARS * self.beat) };
        let over = if whole { now >= end } else { gone >= 1.0 };
        (!over).then_some((u, gone.max(0.0)))
    }

    /// The SEALED that is on at `t`.
    pub fn letter(&self, t: f64) -> Option<(&Sealed, f64, f64)> {
        self.letters
            .iter()
            .find_map(|l| self.stage(t, l.t0, l.end, l.whole).map(|(u, g)| (l, u, g)))
    }

    /// The ORCA-STRA that is on at `t`.
    pub fn orca(&self, t: f64) -> Option<(&Stand, f64, f64)> {
        self.stands
            .iter()
            .find_map(|b| self.stage(t, b.t0, b.end, b.whole).map(|(u, g)| (b, u, g)))
    }
}
