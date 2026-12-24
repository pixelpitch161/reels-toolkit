//! The bold hit effects (the owner's picks of 2026-12-05 from the hit impact idea sheets, design
//! `docs/studio/2026-12-05-hit-impact-design.md`). With the bold effects and `picture.hit_fx` not false
//! ([`bf_core::fightfile::FightFile::hit_fx`]):
//!
//! - D1 pop-up numbers: every hit's damage jumps off the ball that was hit, sized by the hit.
//! - D2 combo totals: one fighter's hits on the other less than [`RUN_GAP`] apart add up into one number that
//!   swells with each hit, with the hit count under it.
//! - D8 the HP ring: a ring round each ball shows its HP; a hit tears its piece off and flings it away.
//! - D9 CRIT!: a hit of [`CRIT_TIMES`] the hitter's usual hit (its median of this fight) and at least the
//!   fight's crit cut ([`Scale::crit`]).
//! - I2 the white flash: the ball that was hit turns white for a moment, then flickers in the hitter's colour.
//! - B2 the HUD jolt: the hit fighter's half of the HUD jolts, and a heavy hit cracks its bar.
//! - A1 camera flashes in the crowd on a heavy hit.
//! - K2 the K.O. blow: the finishing hit's number slams in big and red and the loser's HP bar shatters.
//!
//! Round 3 (the picks of 2026-12-09, design `docs/studio/2026-12-09-hit-impact-round3-design.md`):
//!
//! - HF1 the finishing hit is found by the order of the events ([`fight_events`]).
//! - HF2 one scale: [`Scale`] measures each fight's blows, and the numbers, CRIT! and the shared pops all take
//!   their size from it. A heavy blow comes at most once every [`HEAVY_GAP`].
//! - HF3 the white flash is a wash and a rim, so the fighter stays in view.
//! - HC2 white digits with an edge in the hitter's colour; gold only for a heavy number (so a finished run is
//!   gold only when its total is heavy).
//! - HN2 `ROPE SLAM` over a rope slam's number, HN3 the `N HITS` line steps up at 5 and at 10 hits.
//! - HR1 a bolder ring that keeps the piece just lost for a moment, white then red.
//! - HA1 a few camera flashes on a solid blow and a storm of them at the K.O.; HA2 a heavy blow shakes the ropes
//!   (set up in `ring/mod.rs`).
//! - HK1 the K.O. number counts the finishing run, HK2 the loser's ring bursts and the winner's turns gold.
//! - HX1 and HX2 `DODGE` and `BLOCK` over a fighter, each at most once every [`TAG_GAP`].
//!
//! Easier-to-follow fights (the picks of 2026-12-10, design `docs/studio/2026-12-10-readable-fights-design.md`):
//!
//! - WH3 each number on its own side of the ball that was hit, away from the hitter. It keeps that side while it
//!   shows, and goes over to the other one only when it has come to stand over the hitter's ball ([`side_at`]); one
//!   that has to make room glides ([`glide`]). (Until the review of 2026-12-16 it was placed afresh for every frame,
//!   and one number in three jumped when the two balls passed each other.) It makes room above the numbers that were
//!   there before it, or below them where there is none above ([`clear_of`]), and the K.O. number stands under the word
//!   "K.O.".
//! - WH4 a newer number on the same fighter sends an older plain or combo number away ([`newer_on`]), which holds no
//!   place from then on.
//!
//! Every hit shows at most one number: the K.O. blow, else a crit, else a run of two or more, else the plain
//! pop-up. All times are in seconds, so 60 fps shows the same effects. Picture only: nothing here touches the
//! fight.

use std::sync::OnceLock;

use bf_core::dmath;
use bf_core::event::Event;

use super::px;
use super::{GOLD, INK, WHITE, ease_out, pale};
use crate::camera::{Cam, V3};
use crate::config::{SAFE, W};
use crate::font;
use crate::img::Rgb8;
use crate::look::{DrawnBall, Pic};
use crate::ring::state::BallState;
use crate::ring::{PictureCtx, owner};
use crate::scene::{self, R_BALL as R};
use crate::ui::hud::Hud;
use crate::ui::{DrawLog, Kind};

use super::shared::HitSize;

/// Hits by one fighter on the other less than this many seconds apart add up into one number (D2).
pub const RUN_GAP: f64 = 0.4;
/// A crit is at least this many times the hitter's median hit (D9)...
pub const CRIT_TIMES: f64 = 3.0;
/// A fighter's engine that adds up its own losses may start a number a few steps later than the one on the screen, or at
/// the next hit: they are the same number if they start no further apart than this (seconds).
pub const NUMBER_SAME: f64 = 0.2;
/// ...and at least this much damage.
pub const CRIT_MIN: f64 = 4.0;
/// A run closes once it has gone on this long, so a steady drain (the Oboe's sting lands every 0.2 s for
/// seconds) shows a total every so often instead of one number that grows and grows.
pub const RUN_MAX: f64 = 1.5;
/// At most one white flash per ball in this many seconds (I2), so a fast run flickers instead of strobing.
pub const FLASH_GAP: f64 = 0.1;
/// Hits closer together than this count as one when the hits of a run are counted (shells landing together).
const SAME: f64 = 1.0 / 60.0;

/// One frame of the series' 30 fps, the unit the timings below were drawn in.
const F: f64 = 1.0 / 30.0;
/// How long a plain number shows.
const PLAIN_S: f64 = 20.0 * F;
/// How long a run's number shows after its last hit.
const RUN_S: f64 = 26.0 * F;
/// How long a crit shows.
const CRIT_S: f64 = 32.0 * F;
/// How long the K.O. blow's number shows.
const KO_S: f64 = 40.0 * F;
/// How long a torn piece of the HP ring flies.
const TEAR_S: f64 = 20.0 * F;
/// How long the HUD jolts.
const JOLT_S: f64 = 8.0 * F;
/// How long a heavy hit's crack stays on the bar.
const CRACK_S: f64 = 1.0;
/// How long the crowd's camera flashes go on.
const CROWD_S: f64 = 16.0 * F;
/// How long the loser's bar takes to fall apart.
const SHATTER_S: f64 = 36.0 * F;
/// The top of the HUD's backing in the bold fight (the numbers stay above it).
const HUD_TOP: f64 = 446.0;

/// The events of the fight itself: everything up to the `ko` event, with whatever else is recorded at that same
/// moment. The finishing hit is found by the order of the events and never by comparing its time with
/// [`PictureCtx::t_ko`]: an event's time is rounded to five places and the K.O.'s is not, so the hit that ends the
/// fight can read as a hair later than the end. A recording without a `ko` event goes by the time.
pub fn fight_events(p: &PictureCtx) -> &[Event] {
    &p.rec.events[..fight_len(&p.rec.events, p.t_ko)]
}

/// How many of `ev` (in time order) are [`fight_events`], with the K.O. at `t_ko`.
pub fn fight_len(ev: &[Event], t_ko: f64) -> usize {
    match ev.iter().position(|e| e.kind == "ko") {
        Some(i) => i + ev[i..].iter().take_while(|e| e.t <= ev[i].t).count(),
        None => ev.iter().take_while(|e| e.t <= t_ko + 1e-6).count(),
    }
}

/// One scale for this fight's blows. A blow is the hits of one fighter landing together. Heavy blows are
/// kept rare: the blows the fighter's own look calls heavy and the fight's biggest by damage stand for it, the
/// biggest first, and one is heavy only when no other heavy blow is within [`HEAVY_GAP`] seconds; the others
/// are solid.
#[derive(Clone, Debug, Default)]
pub struct Scale {
    /// `(time, hitter, damage, size)` of every blow.
    pub blows: Vec<(f64, usize, f64, HitSize)>,
    pub solid: f64,
    pub heavy: f64,
    pub crit: f64,
}

/// The least time between two heavy blows of a fight (HF2).
pub const HEAVY_GAP: f64 = 2.5;

impl Scale {
    /// From the recording, asking each fighter's look what it calls its hits.
    pub fn new(p: &PictureCtx, looks: &[Box<dyn crate::look::Look>]) -> Scale {
        // (time, hitter, damage, what the look calls it)
        let mut blows: Vec<(f64, usize, f64, HitSize)> = Vec::new();
        let mut last: [Option<usize>; 2] = [None, None];
        for e in fight_events(p) {
            if e.kind != "hit" {
                continue;
            }
            let Some(att) = owner(e) else { continue };
            let dmg = e.f(4);
            if dmg <= 0.0 {
                continue;
            }
            let quiet = looks[att].quiet_hits().contains(&e.s(7));
            let nom = if quiet {
                HitSize::Tap
            } else {
                looks[att].bold_hit_size(p, e, HitSize::Tap).unwrap_or(HitSize::Tap)
            };
            match last[att] {
                Some(i) if e.t - blows[i].0 <= SAME => {
                    blows[i].2 += dmg;
                    blows[i].3 = blows[i].3.max(nom);
                }
                _ => {
                    last[att] = Some(blows.len());
                    blows.push((e.t, att, dmg, nom));
                }
            }
        }
        Scale::of(blows)
    }

    /// From the fight's blows in time order, each `(time, hitter, damage, what its fighter's look calls it)`.
    pub fn of(mut blows: Vec<(f64, usize, f64, HitSize)>) -> Scale {
        let mut d: Vec<f64> = blows.iter().map(|b| b.2).collect();
        d.sort_by(f64::total_cmp);
        let q = |f: f64| {
            if d.is_empty() {
                f64::INFINITY
            } else {
                d[((d.len() as f64 * f) as usize).min(d.len() - 1)]
            }
        };
        let floor = (q(0.5) * 1.5).max(0.5);
        let (solid, heavy, crit) = (q(0.65).max(0.6), q(0.96).max(floor), q(0.985).max(floor * 1.25));
        // who stands for heavy, the biggest first
        let mut cand: Vec<usize> = (0..blows.len())
            .filter(|&i| blows[i].3 == HitSize::Heavy || blows[i].2 >= heavy)
            .collect();
        cand.sort_by(|&a, &b| {
            blows[b]
                .2
                .total_cmp(&blows[a].2)
                .then(blows[a].0.total_cmp(&blows[b].0))
        });
        let mut taken: Vec<f64> = Vec::new();
        let mut size: Vec<HitSize> = blows
            .iter()
            .map(|b| {
                if b.3 >= HitSize::Solid || b.2 >= solid {
                    HitSize::Solid
                } else {
                    HitSize::Tap
                }
            })
            .collect();
        for i in cand {
            let t = blows[i].0;
            if taken.iter().all(|&x| (x - t).abs() >= HEAVY_GAP) {
                taken.push(t);
                size[i] = HitSize::Heavy;
            } else {
                size[i] = HitSize::Solid;
            }
        }
        for (b, s) in blows.iter_mut().zip(size) {
            b.3 = s;
        }
        Scale {
            solid,
            heavy,
            crit,
            blows,
        }
    }
    /// The size of the blow of `att` that the hit at `t` is part of.
    pub fn size_at(&self, att: usize, t: f64) -> HitSize {
        self.blows
            .iter()
            .rev()
            .find(|b| b.1 == att && b.0 <= t + 1e-9 && t - b.0 <= SAME + 1e-9)
            .map_or(HitSize::Tap, |b| b.3)
    }
}

const RED: V3 = [255.0, 59.0, 48.0];
/// HN3: the colour of a combo's count from ten hits.
const TIER_10: V3 = [255.0, 96.0, 48.0];
/// HA1: how long the crowd's cameras go off after the K.O., and how many flashes that is.
const KO_STORM_S: f64 = 1.6;
const KO_STORM_N: u64 = 190;
/// HX1 and HX2: a fighter shows a tag of one kind at most this often.
pub const TAG_GAP: f64 = 1.5;
const ICE: V3 = [200.0, 232.0, 255.0];
const DARK_RED: V3 = [122.0, 10.0, 6.0];
/// WH3: the gap between a hit ball's centre and the near edge of its number.
const SIDE_GAP: f64 = 18.0;
/// The same for a number that stands at its ball's own height ([`Look::numbers_low`]): clear of the glass.
const LOW_GAP: f64 = 31.0;
/// And how high over the ball the K.O. number stands then.
const KO_LOW_GAP: f64 = 96.0;
/// WH4: how long an older number takes to fade once a newer one starts on the same fighter.
const GIVE_WAY_S: f64 = 3.0 * F;
/// How long a number takes to glide to a new place: to the other side of its ball, or when something comes into its
/// way or leaves it.
const GLIDE_S: f64 = 6.0 * F;
/// The steps a glide looks back over: two for each frame of the series' 30 fps, so 60 fps show the same glide.
const GLIDE_N: usize = 12;
/// A number that goes more than this many pixels within one of those steps, on the screen and beside its ball, has
/// jumped, and glides there; less is the movement of the balls, which it follows as it is.
const JUMP: f64 = 6.0;
/// WH3: a number goes to the other side of its ball once it has stood over the hitter's ball for this long...
const OVER_S: f64 = 3.0 * F;
/// ...which is when its box reaches this many pixels from that ball's centre.
const OVER: f64 = 14.0;
/// The rounds that settle which numbers go below the ones in their way ([`Way`]); most fights need two.
const BELOW_ROUNDS: usize = 4;

/// How far a number still is from the place it has to go to, along one side of the screen. `was` holds how far it had
/// to step aside and the place that took it to: now, then [`GLIDE_S`] / [`GLIDE_N`] before, and so on back to
/// [`GLIDE_S`] or the moment it came up. A jump is taken back at first and then less and less, so the number glides.
/// (One that its ball carries against a banner steps further and further aside and stays where it is: no jump.)
pub fn glide(was: &[(f64, f64)]) -> f64 {
    was.windows(2)
        .enumerate()
        .map(|(i, w)| {
            let (aside, place) = (w[0].0 - w[1].0, w[0].1 - w[1].1);
            if aside * place <= 0.0 || aside.abs().min(place.abs()) <= JUMP {
                return 0.0;
            }
            let jump = if aside.abs() < place.abs() { aside } else { place };
            -jump * (1.0 - i as f64 / GLIDE_N as f64).max(0.0)
        })
        .sum()
}

/// WH3: the side of its ball a number stands on at `now` (+1 right, -1 left, between them while it goes from one to
/// the other) and the side it goes to, from the sides it takes, each `(from when, side)`.
pub fn side_at(sides: &[(f64, f64)], now: f64) -> (f64, f64) {
    let i = sides.partition_point(|s| s.0 <= now + 1e-9).max(1) - 1;
    let Some(&(since, to)) = sides.get(i) else {
        return (1.0, 1.0);
    };
    if i == 0 {
        return (to, to);
    }
    let from = sides[i - 1].1;
    (from + (to - from) * ((now - since) / GLIDE_S).clamp(0.0, 1.0), to)
}

/// WH4: when the first number after `nums[j]` on the same fighter started, if one has by `now`.
pub fn newer_on(nums: &[Num], j: usize, now: f64) -> Option<f64> {
    let n = &nums[j];
    nums[j + 1..]
        .iter()
        .take_while(|m| m.t0() <= now + 1e-9)
        .find(|m| m.vic == n.vic && m.t0() > n.t0())
        .map(Num::t0)
}

/// WH3: a number's centre `cx`, moved sideways toward `side` (+1 right, -1 left) past each of the other fighter's
/// numbers (`theirs`, boxes left, top, right, bottom) that its box (`bw` wide, from `top`, `bh` high) would cover.
pub fn step_aside(mut cx: f64, side: f64, (bw, top, bh): (f64, f64, f64), theirs: &[(f64, f64, f64, f64)]) -> f64 {
    for _ in 0..4 {
        let bx = (cx - bw / 2.0, top, cx + bw / 2.0, top + bh);
        let Some(b) = theirs.iter().find(|b| overlaps(bx, **b)) else {
            break;
        };
        cx = if side > 0.0 {
            b.2 + 3.0 + bw / 2.0
        } else {
            b.0 - 3.0 - bw / 2.0
        };
    }
    cx
}

/// Where the top of a number's box `bx` (left, top, right, bottom) goes, between `lo` and `hi`, so that it is clear of
/// the `banners` and of the `placed` numbers: under a banner and above a number, or `below` it. One that finds no room
/// above goes below too, and the answer says so (`true`). With no room there either it stays where it is.
pub fn clear_of(
    bx: (f64, f64, f64, f64),
    banners: &[(f64, f64, f64, f64)],
    placed: &[(f64, f64, f64, f64)],
    (lo, hi): (f64, f64),
    below: bool,
) -> (f64, bool) {
    let h = bx.3 - bx.1;
    let past = |below: bool| -> Option<f64> {
        let mut top = bx.1;
        for _ in 0..8 {
            let on = |b: &&(f64, f64, f64, f64)| overlaps((bx.0, top, bx.2, top + h), **b);
            if let Some(b) = banners.iter().find(on) {
                top = b.3 + 2.0;
            } else if let Some(b) = placed.iter().find(on) {
                top = if below { b.3 + 3.0 } else { b.1 - h - 3.0 };
            } else {
                return (lo..=hi).contains(&top).then_some(top);
            }
        }
        None
    };
    match (!below).then(|| past(false)).flatten() {
        Some(top) => (top, false),
        None => (past(true).unwrap_or(bx.1.clamp(lo, hi)), true),
    }
}

/// The number size slider: a line's font size `sc` (pixels to a font pixel) times `k`, in whole font pixels and
/// never below the smallest text (1).
pub fn sized(sc: u32, k: f64) -> u32 {
    if (k - 1.0).abs() < 1e-9 {
        return sc;
    }
    ((f64::from(sc) * k).round() as u32).max(1)
}

/// WW1: how much of a fighter's colour the lost part of its HP ring keeps.
pub const LOST_KEEP: f64 = 0.42;
/// WW1: the dark the lost part of the ring is mixed toward (the old well's colour, by its share).
const LOST_TINT: V3 = [18.0, 14.0, 24.0];

/// WW1: the colour of the lost part of a fighter's HP ring: a dim shade of its own colour, never black.
pub fn lost_colour(col: V3) -> V3 {
    [0, 1, 2].map(|i| col[i] * LOST_KEEP + LOST_TINT[i])
}

/// One hit as the numbers see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub t: f64,
    pub att: usize,
    pub vic: usize,
    pub dmg: f64,
    /// It is, or holds, a rope slam (HN2).
    pub slam: bool,
    /// The name its hitter's look gives it ([`crate::look::Look::hit_name`]), shown over its number in place of
    /// ROPE SLAM.
    pub name: Option<&'static str>,
}

/// What a number is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumKind {
    /// One hit (or a few landing together): D1.
    Plain,
    /// Two or more hits, each less than [`RUN_GAP`] after the one before: D2.
    Run,
    /// A crit, with how many times the hitter's usual hit it is: D9.
    Crit(f64),
    /// The finishing hit: K2.
    Ko,
}

/// One number on the screen: one hit, or a run of hits added up.
#[derive(Clone, Debug, PartialEq)]
pub struct Num {
    pub kind: NumKind,
    pub att: usize,
    pub vic: usize,
    /// Each hit's time and damage, in time order.
    pub parts: Vec<(f64, f64)>,
    /// HK1: the hits of the finishing run that the K.O. number counts in, besides the K.O. hit.
    pub more: usize,
}

impl Num {
    /// The first hit's time.
    pub fn t0(&self) -> f64 {
        self.parts.first().map_or(0.0, |p| p.0)
    }
    /// The last hit's time.
    pub fn t1(&self) -> f64 {
        self.parts.last().map_or(0.0, |p| p.0)
    }
    /// The damage of the hits up to `t`.
    pub fn sum_at(&self, t: f64) -> f64 {
        self.parts.iter().filter(|p| p.0 <= t + 1e-9).map(|p| p.1).sum()
    }
    /// The whole damage.
    pub fn sum(&self) -> f64 {
        self.parts.iter().map(|p| p.1).sum()
    }
    /// The hits up to `t`, counting hits that land together as one.
    pub fn hits_at(&self, t: f64) -> usize {
        let mut n = 0;
        let mut last = f64::NEG_INFINITY;
        for p in self.parts.iter().filter(|p| p.0 <= t + 1e-9) {
            if p.0 - last > SAME {
                n += 1;
            }
            last = p.0;
        }
        n
    }
    /// The time after which it is gone.
    pub fn end(&self) -> f64 {
        self.t1()
            + match self.kind {
                NumKind::Plain => PLAIN_S,
                NumKind::Run => RUN_S,
                NumKind::Crit(_) => CRIT_S,
                NumKind::Ko => KO_S,
            }
    }
}

/// The number a damage is shown as: times `x` (1, or 10 in a fight of the rework), rounded, never under 1.
pub fn shown(dmg: f64, x: f64) -> i64 {
    ((dmg * x).round() as i64).max(1)
}

/// The median of each fighter's hits (D9's "usual hit"); 0 for a fighter without hits.
pub fn medians(hits: &[Hit]) -> [f64; 2] {
    [0, 1].map(|k| {
        let mut d: Vec<f64> = hits.iter().filter(|h| h.att == k).map(|h| h.dmg).collect();
        if d.is_empty() {
            return 0.0;
        }
        d.sort_by(f64::total_cmp);
        let n = d.len();
        if n % 2 == 1 {
            d[n / 2]
        } else {
            (d[n / 2 - 1] + d[n / 2]) / 2.0
        }
    })
}

/// Every hit's number: `hits` in time order, `ko` the index of the finishing hit. A crit or the K.O. blow ends the
/// hitter's open run and stands alone; a run of hits that land together is one plain number.
pub fn numbers(hits: &[Hit], ko: Option<usize>) -> Vec<Num> {
    numbers_with(hits, ko, CRIT_MIN)
}

/// [`numbers`] with the least damage of a crit given.
pub fn numbers_with(hits: &[Hit], ko: Option<usize>, crit_min: f64) -> Vec<Num> {
    let med = medians(hits);
    let mut out: Vec<Num> = Vec::new();
    let mut open: [Option<Num>; 2] = [None, None];
    let close = |n: Num, out: &mut Vec<Num>| {
        let mut n = n;
        if n.hits_at(f64::INFINITY) >= 2 {
            n.kind = NumKind::Run;
        }
        out.push(n);
    };
    for (i, h) in hits.iter().enumerate() {
        if h.dmg <= 0.0 {
            continue;
        }
        // hits landing with the finishing hit are part of it
        if let Some(last) = out.last_mut()
            && last.kind == NumKind::Ko
            && last.att == h.att
            && last.vic == h.vic
            && h.t - last.t1() <= SAME
        {
            last.parts.push((h.t, h.dmg));
            continue;
        }
        let solo = if ko == Some(i) {
            Some(NumKind::Ko)
        } else if h.dmg >= crit_min && med[h.att] > 0.0 && h.dmg >= CRIT_TIMES * med[h.att] {
            Some(NumKind::Crit(h.dmg / med[h.att]))
        } else {
            None
        };
        if let Some(kind) = solo {
            let (mut dmg, mut more) = (h.dmg, 0);
            if let Some(n) = open[h.att].take() {
                // HK1: the K.O. number counts the whole finishing run
                if kind == NumKind::Ko && n.vic == h.vic && h.t - n.t1() < RUN_GAP {
                    dmg += n.sum();
                    more = n.hits_at(f64::INFINITY);
                }
                close(n, &mut out);
            }
            out.push(Num {
                kind,
                att: h.att,
                vic: h.vic,
                parts: vec![(h.t, dmg)],
                more,
            });
            continue;
        }
        match &mut open[h.att] {
            Some(n) if n.vic == h.vic && h.t - n.t1() < RUN_GAP && h.t - n.t0() < RUN_MAX => n.parts.push((h.t, h.dmg)),
            slot => {
                if let Some(n) = slot.take() {
                    close(n, &mut out);
                }
                *slot = Some(Num {
                    kind: NumKind::Plain,
                    att: h.att,
                    vic: h.vic,
                    parts: vec![(h.t, h.dmg)],
                    more: 0,
                });
            }
        }
    }
    for n in open.into_iter().flatten() {
        close(n, &mut out);
    }
    out.sort_by(|a, b| a.t0().total_cmp(&b.t0()));
    out
}

/// The times the white flash starts on each ball (I2), from the hits that pop: at most one per [`FLASH_GAP`],
/// with whether it is a heavy hit's (a heavy hit flashes twice as long).
pub fn flashes(pops: &[(f64, usize, HitSize)]) -> [Vec<(f64, bool)>; 2] {
    let mut out: [Vec<(f64, bool)>; 2] = [Vec::new(), Vec::new()];
    for &(t, vic, size) in pops {
        let heavy = size == HitSize::Heavy;
        let list = &mut out[vic.min(1)];
        match list.last_mut() {
            Some(last) if t - last.0 < FLASH_GAP - 1e-9 => last.1 |= heavy,
            _ => list.push((t, heavy)),
        }
    }
    out
}

/// The DODGE and BLOCK tags that show (HX1, HX2), from every dodge and block in time order as `(time, fighter,
/// whether it is a block)`: a fighter shows a tag of one kind at most once every [`TAG_GAP`], so a shield that
/// stops ten hits in a second is one BLOCK and not ten.
pub fn tags(events: impl Iterator<Item = (f64, usize, bool)>) -> Vec<(f64, usize, bool)> {
    let mut last = [[f64::NEG_INFINITY; 2]; 2];
    let mut out = Vec::new();
    for (t, k, block) in events {
        let slot = &mut last[k.min(1)][usize::from(block)];
        if t - *slot >= TAG_GAP {
            *slot = t;
            out.push((t, k.min(1), block));
        }
    }
    out
}

/// The hit effects of one picture, worked out once.
#[derive(Clone, Debug, Default)]
pub struct HitFx {
    /// Whether they are drawn (bold and `hit_fx`).
    pub on: bool,
    /// Every blow (one fighter's hits that land together), in time order.
    pub hits: Vec<Hit>,
    /// The numbers, by their first hit.
    pub nums: Vec<Num>,
    /// The white flashes of each ball.
    pub flashes: [Vec<(f64, bool)>; 2],
    /// The hits that pop (the shared S4 list): `(time, hitter, victim, size)`.
    pub pops: Vec<(f64, usize, usize, HitSize)>,
    /// The finishing hit, if the recording has one.
    pub ko: Option<Hit>,
    /// From which total a number is solid and heavy (HF2).
    pub num_cuts: (f64, f64),
    /// HX1 and HX2: the DODGE and BLOCK tags that show: `(time, fighter, whether it is a block)`.
    pub tags: Vec<(f64, usize, bool)>,
    /// Whose numbers stand beside the ball they hit and not over it (opt-in [`Look::numbers_low`]).
    low: [bool; 2],
    /// WH3: the way each number goes ([`PictureCtx::number_ways`]).
    ways: OnceLock<Vec<Way>>,
}

/// WH3: where a number goes while it shows, worked out once for the whole fight so that it goes there steadily.
#[derive(Clone, Debug)]
struct Way {
    /// The sides of its ball it takes: `(from when, side)`, +1 right and -1 left ([`side_at`]).
    sides: Vec<(f64, f64)>,
    /// Whether it goes below the numbers in its way and not above them: there is no room above at some moment while it
    /// shows ([`clear_of`]).
    below: bool,
}

/// One number of the hits at one moment: what it says and where it stands.
struct Stand {
    /// Which of [`HitFx::nums`] it is.
    j: usize,
    /// Its lines from the top: `(text, scale, colour, outline, outer edge)`, and each one's size.
    lines: Vec<(String, u32, V3, V3, Option<V3>)>,
    sizes: Vec<(f64, f64)>,
    /// HN3: the line that flares, since when, and in which colour.
    flare: Option<(usize, f64, V3)>,
    /// How far its lines shake sideways.
    jx: f64,
    /// Seconds since its last hit, and how strong it shows (0 to 1).
    u: f64,
    a: f64,
    /// The ball it belongs to, on the screen, and the side of it the number stands on and goes to ([`side_at`]).
    ball: (f64, f64),
    side: (f64, f64),
    /// The rows the arena has for numbers.
    room: (f64, f64),
    /// How far above that ball's centre its box ends: a fixed gap, and how far it has risen.
    gap: f64,
    rise: f64,
    /// It stands beside its ball, not over it ([`Look::numbers_low`]).
    low: bool,
    /// Its box's width and height.
    bw: f64,
    bh: f64,
    /// WH4: it gives way to a newer number or to the K.O.'s, and holds no place any more.
    leaving: bool,
    /// Its box's centre and top.
    at: (f64, f64),
}

/// A number where it has made room ([`PictureCtx::stands`]).
struct Placed {
    stand: Stand,
    /// How far it had to step aside for that.
    aside: (f64, f64),
    /// Whether it went below the numbers in its way ([`clear_of`]).
    below: bool,
}

impl Stand {
    /// WH3: its place on `side` with nothing in its way: fully out beside its ball (the K.O. number, on side 0, over
    /// it).
    fn beside(&self, side: f64) -> (f64, f64) {
        if self.low && side != 0.0 {
            // clear of the glass, its middle at the ball's own height
            let cx = self.ball.0 + side * (LOW_GAP + self.bw / 2.0);
            return self.kept_in((cx, self.ball.1 + 8.0 - self.bh / 2.0 - self.rise));
        }
        let cx = self.ball.0 + side * (SIDE_GAP + self.bw / 2.0);
        self.kept_in((cx, self.ball.1 - self.gap - self.bh - self.rise))
    }
    /// `(cx, top)` inside the safe zone and clear of the HUD.
    fn kept_in(&self, (cx, top): (f64, f64)) -> (f64, f64) {
        let half = self.bw / 2.0;
        let (lo, hi) = (f64::from(SAFE.0) + 2.0 + half, f64::from(SAFE.2) - 2.0 - half);
        (cx.clamp(lo, hi.max(lo)), top.clamp(self.room.0, self.room.1 - self.bh))
    }
    /// Its box (left, top, right, bottom) with its centre and top at `(cx, top)`.
    fn box_at(&self, (cx, top): (f64, f64)) -> (f64, f64, f64, f64) {
        (cx - self.bw / 2.0, top, cx + self.bw / 2.0, top + self.bh)
    }
}

impl HitFx {
    /// From the recording and the shared bold effects (call after [`super::Shared::new`]).
    pub fn new(p: &PictureCtx, looks: &[Box<dyn crate::look::Look>]) -> HitFx {
        // the hits of one fighter landing together are one blow
        let scale = &p.bold_fx.scale;
        let mut hits: Vec<Hit> = Vec::new();
        let mut last: [Option<usize>; 2] = [None, None];
        for e in fight_events(p) {
            if e.kind != "hit" {
                continue;
            }
            let Some(att) = owner(e) else { continue };
            let vic = usize::try_from(e.i(3)).unwrap_or(1 - att).min(1);
            let (dmg, slam) = (e.f(4), e.s(7) == "rope_slam");
            if dmg <= 0.0 {
                continue;
            }
            let name = looks.get(att).and_then(|l| l.hit_name(p, e));
            match last[att] {
                Some(i) if e.t - hits[i].t <= SAME && hits[i].vic == vic => {
                    hits[i].dmg += dmg;
                    hits[i].slam |= slam;
                    hits[i].name = hits[i].name.or(name);
                }
                _ => {
                    last[att] = Some(hits.len());
                    hits.push(Hit {
                        t: e.t,
                        att,
                        vic,
                        dmg,
                        slam,
                        name,
                    });
                }
            }
        }
        // the finishing hit: the first of the hits that land together last on the loser
        let mut ko = hits.iter().rposition(|h| h.vic == p.lose && h.dmg > 0.0);
        if let Some(mut i) = ko {
            let last = hits[i];
            while i > 0 {
                let h = hits[i - 1];
                if h.att == last.att && h.vic == last.vic && h.dmg > 0.0 && last.t - h.t <= SAME {
                    i -= 1;
                } else {
                    break;
                }
            }
            ko = Some(i);
        }
        let nums = numbers_with(&hits, ko, scale.crit);
        let num_cuts = {
            let mut d: Vec<f64> = nums.iter().map(Num::sum).collect();
            d.sort_by(f64::total_cmp);
            let q = |f: f64| {
                if d.is_empty() {
                    f64::INFINITY
                } else {
                    d[((d.len() as f64 * f) as usize).min(d.len() - 1)]
                }
            };
            (q(0.55).max(scale.solid), q(0.92).max(scale.heavy))
        };
        let pops: Vec<(f64, usize, usize, HitSize)> =
            p.bold_fx.pops.iter().map(|h| (h.t, h.att, h.vic, h.size)).collect();
        let fl: Vec<(f64, usize, HitSize)> = pops.iter().map(|&(t, _, v, s)| (t, v, s)).collect();
        HitFx {
            on: true,
            ko: ko.map(|i| hits[i]),
            flashes: flashes(&fl),
            hits,
            nums,
            pops,
            num_cuts,
            tags: tags(
                fight_events(p)
                    .iter()
                    .filter(|e| e.kind == "dodge" || e.kind == "block")
                    .filter_map(|e| Some((e.t, owner(e)?, e.kind == "block"))),
            ),
            low: std::array::from_fn(|k| looks.get(k).is_some_and(|l| l.numbers_low(p))),
            ways: OnceLock::new(),
        }
    }
}

/// Text in the game's 5 x 7 font, `scale` pixels to a font pixel, centred on `cx` with its top at `top`, with a
/// dark outline `o` pixels wide; returns its box with the outline.
#[allow(clippy::too_many_arguments)]
pub(crate) fn text<S: px::Surface + ?Sized>(
    img: &mut S,
    s: &str,
    cx: f64,
    top: f64,
    scale: u32,
    col: V3,
    outline: V3,
    a: f64,
) -> (f64, f64, f64, f64) {
    text_ex(img, s, cx, top, scale, col, outline, None, a)
}

/// [`text`] with one more edge of `outer` round the outline (HC2).
#[allow(clippy::too_many_arguments)]
pub(crate) fn text_ex<S: px::Surface + ?Sized>(
    img: &mut S,
    s: &str,
    cx: f64,
    top: f64,
    scale: u32,
    col: V3,
    outline: V3,
    outer: Option<V3>,
    a: f64,
) -> (f64, f64, f64, f64) {
    if let Some(oc) = outer {
        let m = font::text_mask(s, scale);
        let o = (f64::from(scale) * 0.6).round().max(1.0) as u32 + 1;
        let big = font::dilate(&m, o);
        let x0 = (cx - m.w as f64 / 2.0).round() as i32 - o as i32;
        let y0 = top.round() as i32 - o as i32;
        for y in 0..big.h {
            for x in 0..big.w {
                if big.row(y)[x] != 0 {
                    img.mix(x0 + x as i32, y0 + y as i32, oc, a.min(1.0));
                }
            }
        }
    }
    let m = font::text_mask(s, scale);
    let o = (f64::from(scale) * 0.6).round().max(1.0) as u32;
    let big = font::dilate(&m, o);
    let x0 = (cx - m.w as f64 / 2.0).round() as i32 - o as i32;
    let y0 = top.round() as i32 - o as i32;
    if a > 0.0 {
        for y in 0..big.h {
            for x in 0..big.w {
                if big.row(y)[x] == 0 {
                    continue;
                }
                let (mx, my) = (x as i64 - i64::from(o), y as i64 - i64::from(o));
                let on = mx >= 0
                    && my >= 0
                    && (mx as usize) < m.w
                    && (my as usize) < m.h
                    && m.row(my as usize)[mx as usize] != 0;
                img.mix(x0 + x as i32, y0 + y as i32, if on { col } else { outline }, a.min(1.0));
            }
        }
    }
    (
        f64::from(x0),
        f64::from(y0),
        f64::from(x0) + big.w as f64,
        f64::from(y0) + big.h as f64,
    )
}

/// A text's width and height with its outline, without drawing it.
pub(crate) fn text_size(s: &str, scale: u32) -> (f64, f64) {
    let m = font::text_mask(s, scale);
    let o = (f64::from(scale) * 0.6).round().max(1.0);
    (m.w as f64 + 2.0 * o, m.h as f64 + 2.0 * o)
}

/// A Bar Fight damage number in the hit impact look (HC2): `-value` in white digits, red for friendly fire, with an
/// edge in the hitter's colour (a bright colour darkened so the digits stand off it) and a dark line outside it, at
/// three font pixels a pixel times `size_x` (the number size slider, in whole font pixels as [`sized`] makes them),
/// centred on `x` with its top at `y` (the top of its digits). Filed in `log` as a label, as the words on the page's
/// screen are; returns its box, edges and all.
#[allow(clippy::too_many_arguments)]
pub fn draw_number<S: px::Surface + ?Sized>(
    img: &mut S,
    log: &mut DrawLog,
    x: f64,
    y: f64,
    value: i64,
    hitter: [u8; 3],
    size_x: f64,
    friendly: bool,
) -> (f64, f64, f64, f64) {
    let digits = format!("-{value}");
    let c = hitter.map(f64::from);
    let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    let edge = if l > 150.0 { c.map(|v| v * 150.0 / l) } else { c };
    let fill = if friendly { RED } else { WHITE };
    let (x0, y0, x1, y1) = text_ex(img, &digits, x, y, sized(3, size_x), fill, edge, Some(INK), 1.0);
    // the dark line outside reaches a pixel past the edge
    let b = (x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0);
    log.note(b.0 as i32, b.1 as i32, b.2 as i32, b.3 as i32, Kind::Label, &digits);
    b
}

fn overlaps(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

/// A fade in the last `tail` seconds of `life`.
fn tail_fade(u: f64, life: f64, tail: f64) -> f64 {
    ((life - u) / tail).clamp(0.0, 1.0)
}

/// A whole number of 30 fps frames since `u`: the flicker and shake clock.
fn frames(u: f64) -> i64 {
    (u / F + 1e-6).floor() as i64
}

impl PictureCtx {
    /// The screen centre of ball `k` at time `t` (with the camera of this frame).
    fn ball_at(&self, cam: &Cam, k: usize, t: f64) -> (f64, f64) {
        let st: BallState = self.fighter(k, t);
        cam.wp(&[scene::to_world(st.p[0], st.p[1], R + st.lift)])[0]
    }

    /// The rows a number may stand in: between the top of the safe zone and the HUD, or under the Main Event's signs.
    fn number_room(&self) -> (f64, f64) {
        if self.hud_plan().tall.is_some() {
            return crate::ring::NUMBER_ROOM;
        }
        (f64::from(SAFE.1) + 2.0, HUD_TOP - 2.0)
    }

    /// The side banners' boxes at `t` (N4), which a number keeps clear of.
    fn banner_boxes(&self, t: f64) -> Vec<(f64, f64, f64, f64)> {
        if let Some(boxes) = self.entrance_cloths(t) {
            return boxes;
        }
        let mut out = Vec::new();
        for b in &self.bold_fx.banners {
            let u = t - b.t_in;
            let hold = b.t1.min(self.t_ko) - b.t_in;
            if !(0.0..hold).contains(&u) {
                continue;
            }
            let scale: u32 = if b.low && b.name.chars().count() <= 14 { 3 } else { 2 };
            let m = font::text_mask(&b.name, scale);
            let tw = m.w as f64;
            let hgt = m.h as f64 + 14.0;
            let wd = (tw + 68.0).max(150.0);
            let y = if b.who == 0 { 100.0 } else { 140.0 };
            let (x0, x1) = if b.who == 0 {
                (0.0, wd)
            } else {
                (W as f64 - wd, W as f64)
            };
            out.push((x0, y - 2.0, x1, y + hgt + 2.0));
        }
        out
    }

    /// D8, I2 and A1, before the other bold marks: the HP rings and their torn pieces, the white flash on a ball
    /// that was hit, and the crowd's camera flashes.
    pub(crate) fn bold_hits_under(&self, img: &mut Pic, cam: &Cam, t: f64, fs: &[BallState; 2], drawn: &[DrawnBall]) {
        let hx = &self.hit_fx;
        if !hx.on {
            return;
        }
        let g = &self.show.grid;
        let tc = self.fx_clock(t);
        // A1 and HA1: camera flashes over the crowd, a few on a solid blow and many on a heavy one
        let mut bursts: Vec<(u64, f64, u64, f64)> = Vec::new();
        for (n, &(th, _, _, size)) in hx.pops.iter().enumerate() {
            let u = tc - th;
            let count: u64 = match size {
                HitSize::Heavy => 56,
                HitSize::Solid => 7,
                _ => 0,
            };
            if count == 0 || !(0.0..CROWD_S).contains(&u) {
                continue;
            }
            bursts.push((n as u64 * 977 + 13, u, count, 10.0 * F));
        }
        // HA1: the crowd goes off at the K.O., through the freeze and after it
        if hx.ko.is_some() && (0.0..KO_STORM_S).contains(&(t - self.t_ko)) {
            bursts.push((777_013, t - self.t_ko, KO_STORM_N, KO_STORM_S - 0.2));
        }
        for (seed, u, count, spread) in bursts {
            for i in 0..count {
                let r = |j: u64| px::rnd(seed, i * 7 + j);
                let v = u - r(0) * spread;
                if !(0.0..4.0 * F).contains(&v) {
                    continue;
                }
                let ang = r(1) * dmath::TAU;
                let rows = r(2) * scene::N_ROWS as f64;
                let rad = scene::STAND_R0 + rows * scene::ROW_W;
                let y = scene::FLOOR_Y + rows * scene::ROW_H + 0.5;
                let s = cam.wp(&[scene::to_world(dmath::cos(ang) * rad, dmath::sin(ang) * rad, y)])[0];
                if !(0.0..W as f64).contains(&s.0) || !(0.0..640.0).contains(&s.1) {
                    continue;
                }
                let k = 1.0 - v / (4.0 * F);
                px::disc(img, s, 12.0 * k, WHITE, 0.3 * k);
                px::disc(img, s, 4.0 * k, WHITE, k);
                px::ink_star(img, s, 9.0 * k + 2.0, 1.6, 4, 0.0, WHITE, k);
            }
        }
        // HK2: the loser's ring bursts with the ball, the winner's flares gold
        if hx.ko.is_some() {
            let u = t - self.t_ko;
            if (0.0..0.9).contains(&u) {
                let pk = self.p_ko[self.lose];
                let c = cam.wp(&[scene::to_world(pk[0], pk[1], R)])[0];
                let rp = drawn.iter().find(|d| d.k == self.lose).map_or(24.0, |d| d.rp);
                let r = rp + 4.0;
                let nseg = 14u64;
                let fr = (u / F - 2.0).max(0.0);
                for i in 0..nseg {
                    let mid = (i as f64 + 0.5) / nseg as f64 * dmath::TAU;
                    let rr = |j: u64| px::rnd(4242, i * 3 + j);
                    let sp = 2.0 + 2.8 * rr(0);
                    let cc = (
                        c.0 + dmath::cos(mid) * fr * sp,
                        c.1 + dmath::sin(mid) * fr * sp * 0.8 + 0.1 * fr * fr - fr * 0.9,
                    );
                    let col = if u < 3.0 * F {
                        WHITE
                    } else if i % 2 == 0 {
                        self.col[self.lose]
                    } else {
                        pale(self.col[self.lose])
                    };
                    let turn = fr * 0.06 * (rr(1) - 0.5);
                    px::ink_arc(
                        img,
                        cc,
                        r,
                        3.2,
                        mid - 0.19 + turn,
                        mid + 0.19 + turn,
                        col,
                        tail_fade(u, 0.9, 0.25),
                    );
                }
                if let Some(d) = drawn.iter().find(|d| d.k == self.win) {
                    for j in 0..2 {
                        let v = (u - 0.18 * f64::from(j)) / 0.5;
                        if (0.0..1.0).contains(&v) {
                            px::ring(
                                img,
                                d.s,
                                d.rp + 4.0 + 26.0 * ease_out(v),
                                2.5 * (1.0 - v) + 0.5,
                                GOLD,
                                1.0 - v,
                            );
                        }
                    }
                }
            }
        }
        if !(g.t_fight + 0.85 <= t && t < self.t_hs) {
            return;
        }
        for d in drawn {
            let (k, st) = (d.k, &fs[d.k]);
            if st.shattered || !st.vis || st.scale < 0.95 {
                continue;
            }
            // D8: the HP ring, clockwise from the top
            let hp = (self.hp_at(k, t) / 100.0).clamp(0.0, 1.0);
            let (r, w) = (d.rp + 5.0, 4.4);
            let a0 = -dmath::PI / 2.0;
            // HK2: at the K.O. the loser's ring is gone (it burst) and the winner's turns gold and pulses
            let ended = hx.ko.is_some() && t >= self.t_ko;
            if !(ended && k == self.lose) {
                px::ring(img, d.s, r, w + 2.0, INK, 0.85);
                // WW1: what is lost stays the fighter's colour, dimmed, with a thin pale line round it, so the
                // ring never goes dark
                px::ring(img, d.s, r, w, lost_colour(self.col[k]), 1.0);
                px::ring(img, d.s, r + w / 2.0 + 1.4, 1.2, pale(self.col[k]), 0.9);
                // HR1: what was just lost stays on the ring for a moment: white, then red, then it drains
                let lag = (self.hp_at(k, (t - 0.45).max(g.t_fight)) / 100.0).clamp(0.0, 1.0);
                let age = hx
                    .hits
                    .iter()
                    .rev()
                    .find(|h| h.vic == k && h.t <= tc + 1e-9)
                    .map_or(9.0, |h| tc - h.t);
                let end = hp + (lag - hp) * (1.0 - ((age - 0.3) / 0.15).clamp(0.0, 1.0));
                if end > hp + 1e-4 {
                    let c = if age < 2.0 * F { WHITE } else { [255.0, 84.0, 64.0] };
                    px::arc(img, d.s, r, w, a0 + dmath::TAU * hp, a0 + dmath::TAU * end, c, 1.0);
                }
                if hp > 0.0 {
                    let won = ended && k == self.win;
                    let beat = 0.5 + 0.5 * dmath::sin((t - self.t_ko) * dmath::TAU * 2.0);
                    let (col, a) = if won {
                        (GOLD, 0.7 + 0.3 * beat)
                    } else {
                        (self.col[k], 1.0)
                    };
                    px::arc(img, d.s, r, w, a0, a0 + dmath::TAU * hp, col, a);
                }
            }
            // D8: each hit tears its piece of the ring off and flings it along the blow
            for h in hx.hits.iter().filter(|h| h.vic == k && h.dmg > 0.0) {
                let u = tc - h.t;
                if !(0.0..TEAR_S).contains(&u) {
                    continue;
                }
                let after = (self.hp_at(k, h.t + 0.04) / 100.0).clamp(0.0, 1.0);
                let before = (after + h.dmg / 100.0).min(1.0);
                let (b0, b1) = (a0 + dmath::TAU * after, a0 + dmath::TAU * before);
                let from = self.ball_at(cam, h.att, h.t);
                let to = self.ball_at(cam, h.vic, h.t);
                let len = dmath::hypot(to.0 - from.0, to.1 - from.1).max(1.0);
                let dir = ((to.0 - from.0) / len, (to.1 - from.1) / len);
                let mid = (b0 + b1) / 2.0;
                let fr = u / F;
                let c = (
                    d.s.0 + dir.0 * fr * 2.2 + dmath::cos(mid) * fr * 1.3,
                    d.s.1 + dir.1 * fr * 2.2 + dmath::sin(mid) * fr * 1.3 + 0.15 * fr * fr,
                );
                let col = if u < 3.0 * F { WHITE } else { self.col[k] };
                px::ink_arc(
                    img,
                    c,
                    r,
                    w + 0.4,
                    b0,
                    b1.max(b0 + 0.08),
                    col,
                    tail_fade(u, TEAR_S, 6.0 * F),
                );
            }
            // I2: white for a frame (two for a heavy hit), then a flicker of the hitter's colour
            for &(tf, heavy) in &hx.flashes[k] {
                let u = tc - tf;
                let white = if heavy { 2.0 * F } else { F };
                if !(0.0..white + 3.0 * F).contains(&u) {
                    continue;
                }
                // HF3: the fighter stays in view: a white rim and a bright wash, then the hitter's colour on the rim
                if u < white {
                    px::disc(img, d.s, d.rp, WHITE, 0.5);
                    px::ring(img, d.s, d.rp - 1.0, 3.5, WHITE, 1.0);
                } else {
                    let v = (u - white) / F;
                    let a = (0.9 - 0.3 * v).max(0.0);
                    px::ring(img, d.s, d.rp - 1.0, 3.0, pale(self.col[1 - k]), a);
                    px::disc(img, d.s, d.rp, pale(self.col[1 - k]), a * 0.25);
                }
            }
        }
    }

    /// WH3: the way each number goes. It comes up on the side of its ball away from the hitter as its first hit lands,
    /// and keeps that side while it shows: only a number that comes to stand over the hitter's ball goes to the other
    /// one. (Worked out afresh for every frame, the side changed whenever the two balls passed each other, and one
    /// number in three jumped across its ball, some of them back and forth.) In the same way one that would find no
    /// room above the numbers in its way at some moment goes below them from the start.
    fn number_ways(&self) -> &[Way] {
        self.hit_fx.ways.get_or_init(|| {
            let nums = &self.hit_fx.nums;
            let mut ways: Vec<Way> = nums
                .iter()
                .map(|n| {
                    let cam = self.camera(n.t0());
                    let dx = self.ball_at(&cam, n.vic, n.t0()).0 - self.ball_at(&cam, n.att, n.t0()).0;
                    let side = match dx {
                        _ if dx >= 4.0 => 1.0,
                        _ if dx <= -4.0 => -1.0,
                        _ if n.vic == 0 => -1.0,
                        _ => 1.0,
                    };
                    Way {
                        sides: vec![(n.t0(), side)],
                        below: false,
                    }
                })
                .collect();
            let t_fight = self.show.grid.t_fight;
            let times = || (0..((self.t_ko - t_fight).max(0.0) / F) as usize).map(|i| t_fight + i as f64 * F);
            // since when each stands over the hitter's ball
            let mut over: Vec<Option<f64>> = vec![None; nums.len()];
            for t in times() {
                let cam = self.camera(t);
                for s in self.showing(&cam, t, &ways) {
                    let way = &mut ways[s.j];
                    let (from, side) = way.sides[way.sides.len() - 1];
                    let h = self.ball_at(&cam, nums[s.j].att, t);
                    let ball = (h.0 - OVER, h.1 - OVER, h.0 + OVER, h.1 + OVER);
                    let covers = |side: f64| overlaps(s.box_at(s.beside(side)), ball);
                    let gliding = way.sides.len() > 1 && t - from < GLIDE_S;
                    if nums[s.j].kind == NumKind::Ko || gliding || !covers(side) || covers(-side) {
                        over[s.j] = None;
                    } else if t - *over[s.j].get_or_insert(t) >= OVER_S - 1e-9 {
                        way.sides.push((t, -side));
                        over[s.j] = None;
                    }
                }
            }
            // one that goes below may leave the next one without room, so a few rounds
            for _ in 0..BELOW_ROUNDS {
                let mut more = false;
                for t in times() {
                    for p in self.stands(&self.camera(t), t, &ways) {
                        if p.below && !p.stand.leaving && !ways[p.stand.j].below {
                            ways[p.stand.j].below = true;
                            more = true;
                        }
                    }
                }
                if !more {
                    break;
                }
            }
            ways
        })
    }

    /// WH4 at the end: what is left at `t` of a number or a tag that gives way to the K.O. number, once that is up. It
    /// goes by the real clock, as the K.O. number does: the fight's stands still for the freeze, and what went by that
    /// one stayed up with the K.O. number.
    fn left_at_ko(&self, t: f64) -> Option<f64> {
        let t_ko = self.hit_fx.nums.iter().find(|n| n.kind == NumKind::Ko)?.t0();
        (t >= t_ko).then(|| (1.0 - (t - t_ko) / GIVE_WAY_S).clamp(0.0, 1.0))
    }

    /// The numbers that show at `t` (with the camera of that moment), in the order they came up, each on its side of
    /// its ball (`ways`: [`PictureCtx::number_ways`]) as if nothing were in its way.
    fn showing(&self, cam: &Cam, t: f64, ways: &[Way]) -> Vec<Stand> {
        let room = self.number_room();
        use HitSize::{Heavy, Solid, Tap};
        let hx = &self.hit_fx;
        let mut out: Vec<Stand> = Vec::new();
        if !hx.on || t < self.show.grid.t_fight {
            return out;
        }
        let tc = self.fx_clock(t);
        let scale = &self.bold_fx.scale;
        // HF2: a number's size by this fight's own numbers and by its biggest blow
        let size_of = |n: &Num, sum: f64, now: f64| -> HitSize {
            let (cs, ch) = hx.num_cuts;
            let by_sum = if sum >= ch {
                Heavy
            } else if sum >= cs {
                Solid
            } else {
                Tap
            };
            let by_blow = n
                .parts
                .iter()
                .filter(|p| p.0 <= now + 1e-9)
                .map(|p| scale.size_at(n.att, p.0))
                .max()
                .unwrap_or(Tap);
            by_sum.max(by_blow)
        };
        // HC2: white digits with an edge in the hitter's colour (a bright colour is darkened so the digits stand
        // off it) and a dark line outside; gold digits only for a heavy number
        let edge_col = |att: usize| {
            let c = self.col[att];
            let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
            if l > 150.0 { c.map(|v| v * 150.0 / l) } else { c }
        };
        let paint = |size: HitSize, att: usize| -> (V3, V3, Option<V3>) {
            (if size == Heavy { GOLD } else { WHITE }, edge_col(att), Some(INK))
        };
        // HK1: the run that the K.O. number counts in makes way for it
        let ko_num = hx.nums.iter().find(|n| n.kind == NumKind::Ko && n.more > 0);
        let i0 = hx.nums.partition_point(|n| n.t0() < tc - 3.0);
        for (j, n) in hx.nums.iter().enumerate().skip(i0) {
            // the K.O. blow runs on the real clock: it slams in while the picture is frozen
            let now = if n.kind == NumKind::Ko { t } else { tc };
            if n.t0() > now {
                continue;
            }
            // a number that its ball's own look takes away: at full strength until then
            let taken = self.looks.get(n.vic).and_then(|l| l.ends_number(self, n.t0()));
            if now >= taken.unwrap_or_else(|| n.end()) {
                continue;
            }
            if n.kind == NumKind::Ko && t >= self.t_ko + KO_S {
                continue;
            }
            if t >= self.t_ko
                && n.kind == NumKind::Run
                && ko_num
                    .is_some_and(|k| k.att == n.att && k.vic == n.vic && k.t0() - n.t1() < RUN_GAP && n.t1() <= k.t0())
            {
                continue;
            }
            let u = now - n.t1();
            let since0 = now - n.t0();
            let sum = n.sum_at(now);
            let size = size_of(n, sum, now);
            let base: u32 = match size {
                Tap => 2,
                Solid => 3,
                Heavy => 4,
            };
            let digits = format!("-{}", shown(sum, self.hp_x));
            // what to draw: (text, scale, colour, outline, outer edge), stacked from the top
            let mut lines: Vec<(String, u32, V3, V3, Option<V3>)> = Vec::new();
            let mut flare: Option<(usize, f64, V3)> = None;
            let (life, mut rise, jx);
            match n.kind {
                NumKind::Plain => {
                    life = PLAIN_S;
                    let sc = base + u32::from(u < 2.0 * F);
                    let (fill, ol, outer) = paint(size, n.att);
                    lines.push((digits, sc, fill, ol, outer));
                    rise = 14.0 * ease_out(u / (7.0 * F)) + 0.4 * u / F;
                    jx = if size == Heavy && u < 7.0 * F {
                        if frames(u) % 2 == 1 { 2.0 } else { -2.0 }
                    } else {
                        0.0
                    };
                }
                NumKind::Run => {
                    life = RUN_S;
                    let last_hit = n.parts.iter().rev().find(|p| p.0 <= now).map_or(n.t0(), |p| p.0);
                    // (Aedan, 2026-12-06: the text does not grow when the run ends. Since HC2 it is gold only
                    // when its total is a heavy one.)
                    let sc = base + u32::from(now - last_hit < 2.0 * F && u < 0.0 + 1e-9);
                    let (fill, ol, outer) = paint(size, n.att);
                    lines.push((digits, sc, fill, ol, outer));
                    let count = n.hits_at(now);
                    if count >= 2 {
                        // HN3: the count steps up at 5 and at 10 hits, and keeps its step when the run ends
                        let tier = if count >= 10 {
                            2
                        } else if count >= 5 {
                            1
                        } else {
                            0
                        };
                        let (hs, hc) = match tier {
                            2 => (2, TIER_10),
                            1 => (2, GOLD),
                            _ => (1, WHITE),
                        };
                        if tier > 0 {
                            // when it reached this step
                            let want = if tier == 2 { 10 } else { 5 };
                            let (mut c, mut last, mut tt) = (0, f64::NEG_INFINITY, n.t0());
                            for p in &n.parts {
                                if p.0 - last > SAME {
                                    c += 1;
                                    if c == want {
                                        tt = p.0;
                                    }
                                }
                                last = p.0;
                            }
                            if now - tt < 6.0 * F {
                                flare = Some((lines.len(), now - tt, hc));
                            }
                        }
                        lines.push((format!("{count} HITS"), hs, hc, INK, None));
                    }
                    rise = 8.0 * ease_out(since0 / (6.0 * F));
                    jx = 0.0;
                }
                NumKind::Crit(times) => {
                    life = CRIT_S;
                    let j = if u < 6.0 * F {
                        if frames(u) % 2 == 1 { 2.0 } else { -2.0 }
                    } else {
                        0.0
                    };
                    lines.push(("CRIT!".to_string(), 3, RED, INK, None));
                    lines.push((digits, base + 1 + u32::from(u < 2.0 * F), WHITE, DARK_RED, None));
                    if u > 5.0 * F {
                        lines.push((
                            format!("{}X USUAL", times.round() as i64),
                            1,
                            [255.0, 176.0, 168.0],
                            INK,
                            None,
                        ));
                    }
                    rise = 10.0 * (1.0 - ease_out(u / (3.0 * F)));
                    rise = -rise;
                    jx = j;
                }
                NumKind::Ko => {
                    life = KO_S;
                    let sc = if u < 3.0 * F {
                        9 - frames(u).clamp(0, 3) as u32
                    } else {
                        6
                    };
                    lines.push((digits, sc, RED, INK, None));
                    if n.more > 0 && u >= 3.0 * F {
                        lines.push((format!("{} HITS", n.more + 1), 2, WHITE, INK, None));
                    }
                    rise = 0.0;
                    jx = if u < 8.0 * F {
                        if frames(u) % 2 == 1 { 3.0 } else { -3.0 }
                    } else {
                        0.0
                    };
                }
            }
            // HN2: a rope slam is named, and a hit its look names takes that name instead
            let ours = |h: &&Hit| h.att == n.att && h.t >= n.t0() - SAME && h.t <= now + 1e-9 && h.t <= n.t1() + SAME;
            let named = hx.hits.iter().filter(ours).find_map(|h| h.name);
            if n.kind != NumKind::Ko && (named.is_some() || hx.hits.iter().filter(ours).any(|h| h.slam)) {
                lines.insert(0, (named.unwrap_or("ROPE SLAM").to_string(), 1, GOLD, INK, None));
                if let Some(f) = &mut flare {
                    f.0 += 1;
                }
            }
            let mut a = tail_fade(u, life, if n.kind == NumKind::Ko { 8.0 * F } else { 6.0 * F });
            // WH4: a newer number on the same fighter sends a plain number or a combo away at once (a CRIT! and the
            // K.O. keep their time)
            let mut leaving = false;
            if taken.is_some() {
                a = 1.0;
            } else if matches!(n.kind, NumKind::Plain | NumKind::Run)
                && let Some(t_new) = newer_on(&hx.nums, j, now)
            {
                a *= (1.0 - (now - t_new) / GIVE_WAY_S).clamp(0.0, 1.0);
                leaving = true;
            }
            // WH4 at the end: every other number gives way to the K.O. number the same way
            if n.kind != NumKind::Ko
                && let Some(left) = self.left_at_ko(t)
            {
                a *= left;
                leaving = true;
            }
            if a <= 0.0 {
                continue;
            }
            // the number size slider (`picture.number_size`): every line but the K.O. blow's, in whole font pixels
            if n.kind != NumKind::Ko {
                for l in &mut lines {
                    l.1 = sized(l.1, self.number_size);
                }
            }
            // the block of lines: beside the ball that was hit, away from the hitter, above it
            let sizes: Vec<(f64, f64)> = lines.iter().map(|l| text_size(&l.0, l.1)).collect();
            let bw = sizes.iter().map(|s| s.0).fold(0.0, f64::max);
            let bh: f64 = sizes.iter().map(|s| s.1 + 2.0).sum::<f64>() - 2.0;
            let low = hx.low[n.att] && n.vic != n.att;
            let (side, gap) = if n.kind == NumKind::Ko {
                // (over whatever its look has put on the enemy)
                ((0.0, 0.0), if low { KO_LOW_GAP } else { 40.0 })
            } else {
                (side_at(&ways[j].sides, now), 20.0)
            };
            let mut s = Stand {
                j,
                lines,
                sizes,
                flare,
                jx,
                u,
                a,
                ball: self.ball_at(cam, n.vic, now),
                side,
                room,
                gap,
                rise,
                low,
                bw,
                bh,
                leaving,
                at: (0.0, 0.0),
            };
            s.at = s.beside(side.0);
            out.push(s);
        }
        out
    }

    /// The numbers that show at `t`, each clear of the banners and of the numbers that came up before it (but for those
    /// that give way). The K.O. number keeps clear of the word "K.O." at the top of the picture.
    fn stands(&self, cam: &Cam, t: f64, ways: &[Way]) -> Vec<Placed> {
        let nums = &self.hit_fx.nums;
        let banners = self.banner_boxes(t);
        // (the Main Event's K.O. stands in the ring, and the number over it)
        let in_ring = self.entrance_ko();
        let word: Vec<(f64, f64, f64, f64)> = (self.show.cap_ko.iter())
            .filter(|c| in_ring.is_none() && c.t1 > c.t0)
            .filter_map(|c| crate::ui::settled_box(&c.lines))
            .map(|(x0, y0, x1, y1)| (f64::from(x0), f64::from(y0), f64::from(x1), f64::from(y1) + 1.0))
            .collect();
        let showing = self.showing(cam, t, ways);
        let mut out: Vec<Placed> = Vec::with_capacity(showing.len());
        for mut s in showing {
            let n = &nums[s.j];
            let free = s.at;
            let there = |theirs: bool| -> Vec<(f64, f64, f64, f64)> {
                (out.iter().map(|p| &p.stand))
                    .filter(|o| !o.leaving && !(theirs && nums[o.j].vic == n.vic))
                    .map(|o| o.box_at(o.at))
                    .collect()
            };
            let mut cx = free.0;
            // WH3: a number of the other fighter's in the way moves this one sideways, outward, never on top of it
            if n.kind != NumKind::Ko {
                let cleared = step_aside(cx, s.side.1, (s.bw, free.1, s.bh), &there(true));
                cx = s.kept_in((cleared, free.1)).0;
            }
            let above = if n.kind == NumKind::Ko { &word } else { &banners };
            let room = (s.room.0, s.room.1 - s.bh);
            let mut placed = there(false);
            placed.extend(in_ring.filter(|_| n.kind == NumKind::Ko));
            let (top, below) = clear_of(s.box_at((cx, free.1)), above, &placed, room, ways[s.j].below);
            s.at = s.kept_in((cx, top));
            out.push(Placed {
                aside: (s.at.0 - free.0, s.at.1 - free.1),
                stand: s,
                below,
            });
        }
        out
    }

    /// The numbers that show at `t`, each where it is drawn: one that has to step aside, or may step back, glides
    /// there within [`GLIDE_S`].
    fn numbers(&self, cam: &Cam, t: f64) -> Vec<Stand> {
        let ways = self.number_ways();
        let now = self.stands(cam, t, ways);
        if now.is_empty() {
            return Vec::new();
        }
        // how far each had to step aside over the time a glide takes
        let before: Vec<Vec<Placed>> = (1..=GLIDE_N)
            .map(|i| t - GLIDE_S * i as f64 / GLIDE_N as f64)
            .map(|ti| self.stands(&self.camera(ti), ti, ways))
            .collect();
        now.into_iter()
            .map(|p| {
                let (mut s, aside) = (p.stand, p.aside);
                let (mut x, mut y) = (vec![(aside.0, s.at.0)], vec![(aside.1, s.at.1)]);
                for w in (before.iter()).map_while(|was| was.iter().find(|w| w.stand.j == s.j)) {
                    x.push((w.aside.0, w.stand.at.0));
                    y.push((w.aside.1, w.stand.at.1));
                }
                s.at = s.kept_in((s.at.0 + glide(&x), s.at.1 + glide(&y)));
                s
            })
            .collect()
    }

    /// Which of [`HitFx::nums`] show at `t`, and the box each is drawn in (left, top, right, bottom).
    pub fn numbers_at(&self, t: f64) -> Vec<(usize, (f64, f64, f64, f64))> {
        self.numbers(&self.camera(t), t)
            .iter()
            .map(|s| (s.j, s.box_at(s.at)))
            .collect()
    }

    /// Where the number over ball `vic` whose first hit landed at `t0` (or nearest to it: [`NUMBER_SAME`]) stands at `t` (with that moment's camera): the
    /// middle of its digits, and how many pixels a font pixel of them has. `None` if it does not show.
    pub fn number_spot(&self, cam: &Cam, vic: usize, t0: f64, t: f64) -> Option<((f64, f64), f64)> {
        let nums = &self.hit_fx.nums;
        let far = |s: &Stand| (nums[s.j].t0() - t0).abs();
        let s = (self.numbers(cam, t).into_iter())
            .filter(|s| nums[s.j].vic == vic && nums[s.j].kind != NumKind::Ko && far(s) < NUMBER_SAME)
            .min_by(|a, b| far(a).total_cmp(&far(b)))?;
        let mut y = s.at.1;
        for (l, size) in s.lines.iter().zip(&s.sizes) {
            if l.0.starts_with('-') {
                return Some(((s.at.0, y + size.1 / 2.0), f64::from(l.1)));
            }
            y += size.1 + 2.0;
        }
        None
    }

    /// D1, D2, D9 and K2's number, over every other bold mark: the numbers of the hits.
    pub(crate) fn bold_hits_over(&self, img: &mut Pic, cam: &Cam, t: f64) {
        let hx = &self.hit_fx;
        if !hx.on || t < self.show.grid.t_fight {
            return;
        }
        let tc = self.fx_clock(t);
        for s in self.numbers(cam, t) {
            let n = &hx.nums[s.j];
            let now = if n.kind == NumKind::Ko { t } else { tc };
            let ((cx, top), bh, u, a, jx) = (s.at, s.bh, s.u, s.a, s.jx);
            // K2 and D9: a burst behind the first moments
            if let NumKind::Crit(_) = n.kind
                && u < 8.0 * F
            {
                let c = (cx, top + bh * 0.55);
                px::ink_star(
                    img,
                    c,
                    34.0 - u / F * 2.0,
                    14.0,
                    10,
                    u / F * 0.1,
                    RED,
                    (8.0 * F - u) / (8.0 * F),
                );
            }
            let mut y = top;
            for (i, (line, sc, col, ol, outer)) in s.lines.iter().enumerate() {
                let mut jj = if i % 2 == 0 { jx } else { -jx };
                if let Some((fi, age, fc)) = s.flare
                    && fi == i
                {
                    let k = 1.0 - age / (6.0 * F);
                    let c = (cx, y + s.sizes[i].1 / 2.0);
                    px::ink_star(img, c, 26.0 - 8.0 * k, 9.0, 8, age * 6.0, fc, k);
                    px::glint(img, c, 16.0 + 14.0 * (1.0 - k), WHITE, k);
                }
                if *col == TIER_10 && n.kind == NumKind::Run {
                    jj = if frames(now) % 2 == 1 { 1.0 } else { -1.0 };
                }
                text_ex(
                    img,
                    line,
                    cx + jj,
                    y + (s.sizes[i].1 - 7.0 * f64::from(*sc)) / 2.0,
                    *sc,
                    *col,
                    *ol,
                    *outer,
                    a,
                );
                y += s.sizes[i].1 + 2.0;
            }
        }
        // HX1 and HX2: a dodge and a block are named
        for (k, block, age, a) in self.tags_at(t) {
            let (word, col) = if block { ("BLOCK", ICE) } else { ("DODGE", WHITE) };
            let c = self.ball_at(cam, k, tc);
            let (w, _) = text_size(word, 2);
            let cx =
                c.0.clamp(f64::from(SAFE.0) + 2.0 + w / 2.0, f64::from(SAFE.2) - 2.0 - w / 2.0);
            let sc = 2 + u32::from(age < 2.0 * F);
            text(img, word, cx, c.1 - 48.0 - 10.0 * ease_out(age / 0.2), sc, col, INK, a);
        }
    }

    /// HX1 and HX2: the tags that show at `t`: `(fighter, whether it is a block, since when in seconds, how strong)`.
    pub fn tags_at(&self, t: f64) -> Vec<(usize, bool, f64, f64)> {
        const LIFE: f64 = 0.55;
        let tc = self.fx_clock(t);
        let left = self.left_at_ko(t).unwrap_or(1.0);
        (self.hit_fx.tags.iter())
            .map(|&(tt, k, block)| (k, block, tc - tt))
            .filter(|(_, _, age)| (0.0..LIFE).contains(age))
            .map(|(k, block, age)| (k, block, age, tail_fade(age, LIFE, 0.15) * left))
            .filter(|tag| tag.3 > 0.0)
            .collect()
    }

    /// B2 and K2's bar, on the finished bytes after the HUD: a heavy hit's crack on the bar, the loser's bar
    /// breaking apart at the K.O., and the hit fighter's half of the HUD jolting.
    pub(crate) fn bold_hits_hud(&self, img: &mut Rgb8, hud: &Hud, t: f64) {
        self.hud_marks(img, hud, t);
        let mid = (hud.bars[0].1 + hud.bars[1].0) / 2;
        for (k, (dx, dy)) in self.hud_jolts(t).into_iter().enumerate() {
            if dx == 0 && dy == 0 {
                continue;
            }
            let (x0, x1) = if k == 0 {
                (hud.bars[0].0 - 4, mid)
            } else {
                (mid, hud.bars[1].1 + 4)
            };
            shift(img, (x0, hud.top, x1, SAFE.3), dx, dy);
        }
    }

    /// The marks on the bars: a heavy hit's crack, and the loser's bar breaking apart.
    pub(crate) fn hud_marks(&self, img: &mut Rgb8, hud: &Hud, t: f64) {
        let hx = &self.hit_fx;
        if !hx.on || t < self.show.grid.t_fight {
            return;
        }
        let tc = self.fx_clock(t);
        let bar_off = |k: usize| self.looks[1 - k].foe_bar_off(self, t);
        // B2: a heavy hit cracks the bar where its HP now ends
        for &(th, _, vic, size) in &hx.pops {
            let u = tc - th;
            if size != HitSize::Heavy
                || !(0.0..CRACK_S).contains(&u)
                || (vic == self.lose && t >= self.t_ko)
                || bar_off(vic)
            {
                continue;
            }
            let (xa, xb, y0, y1) = hud.bars[vic];
            let w = f64::from(xb - xa);
            let hp = (self.hp_at(vic, t) / 100.0).clamp(0.0, 1.0);
            let x = if vic == 0 {
                f64::from(xa) + w * hp
            } else {
                f64::from(xb) - w * hp
            };
            let (y0, y1) = (f64::from(y0), f64::from(y1));
            let a = tail_fade(u, CRACK_S, 8.0 * F);
            let pts = [
                (x - 2.0, y0 - 3.0),
                (x + 2.0, y0 + 1.0),
                (x - 1.0, y1 - 2.0),
                (x + 3.0, y1 + 3.0),
            ];
            px::ink_polyline(img, &pts, 1.0, WHITE, a);
            px::ink_line(img, (x + 2.0, y0 + 1.0), (x + 9.0, y0 - 2.0), 1.0, WHITE, a);
        }
        // K2: the loser's bar breaks into pieces that fall away
        let u = t - self.t_ko;
        if hx.ko.is_some() && (0.0..SHATTER_S).contains(&u) && !bar_off(self.lose) {
            let (xa, xb, y0, y1) = hud.bars[self.lose];
            let n: u32 = 14;
            let w = f64::from(xb - xa) / f64::from(n);
            let hgt = f64::from(y1 - y0);
            let col = self.col[self.lose];
            let a = tail_fade(u, SHATTER_S, 8.0 * F);
            for i in 0..n {
                let r = |j: u64| px::rnd(9001, u64::from(i) * 5 + j);
                let fr = (u / F - 2.0).max(0.0);
                let x = f64::from(xa) + w * f64::from(i) + (r(0) - 0.5) * 3.0 * fr;
                let y = f64::from(y0) + (-2.0 - r(1) * 3.0) * fr + 0.4 * fr * fr;
                let piece = [(x, y), (x + w, y), (x + w, y + hgt), (x, y + hgt)];
                px::ink_poly(img, &piece, if u < 3.0 * F { WHITE } else { col }, a);
            }
        }
    }

    /// B2: how far the hit fighter's half of the HUD jolts down and back, a heavy hit sideways too, in pixels.
    pub(crate) fn hud_jolts(&self, t: f64) -> [(i32, i32); 2] {
        let hx = &self.hit_fx;
        if !hx.on || t < self.show.grid.t_fight {
            return [(0, 0); 2];
        }
        let tc = self.fx_clock(t);
        let mut amp = [(0.0f64, 0.0f64); 2];
        for &(th, _, vic, size) in &hx.pops {
            let u = tc - th;
            if !(0.0..JOLT_S).contains(&u) {
                continue;
            }
            let big = match size {
                HitSize::Tap => 2.0,
                HitSize::Solid => 3.0,
                HitSize::Heavy => 6.0,
            };
            let k = 1.0 - u / JOLT_S;
            let dy = big * dmath::cos(u / F * 1.6) * k;
            let dx = if size == HitSize::Heavy {
                dmath::sin(u / F * 2.7) * 2.0 * k
            } else {
                0.0
            };
            if dy.abs() + dx.abs() > amp[vic].0.abs() + amp[vic].1.abs() {
                amp[vic] = (dx, dy);
            }
        }
        amp.map(|(dx, dy)| (dx.round() as i32, dy.round() as i32))
    }
}

/// Moves the pixels of the box `(x0, y0, x1, y1)` (ends exclusive) by `(dx, dy)` inside it; what is uncovered
/// repeats the box's own edge.
fn shift(img: &mut Rgb8, (x0, y0, x1, y1): (i32, i32, i32, i32), dx: i32, dy: i32) {
    let (x0, y0) = (x0.max(0), y0.max(0));
    let (x1, y1) = (x1.min(img.w as i32), y1.min(img.h as i32));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let old = img.clone();
    for y in y0..y1 {
        let sy = (y - dy).clamp(y0, y1 - 1);
        for x in x0..x1 {
            let sx = (x - dx).clamp(x0, x1 - 1);
            let src = old.px(sx as usize, sy as usize).to_vec();
            img.px_mut(x as usize, y as usize).copy_from_slice(&src);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(t: f64, att: usize, dmg: f64) -> Hit {
        Hit {
            t,
            att,
            vic: 1 - att,
            dmg,
            slam: false,
            name: None,
        }
    }

    fn ev(t: f64, kind: &str) -> Event {
        Event {
            t,
            kind: kind.to_string(),
            fields: Vec::new(),
        }
    }

    #[test]
    fn the_finishing_hit_counts_even_when_its_time_reads_later_than_the_ko() {
        // the K.O. at 16439/360 s; the hit and the ko event carry that time rounded up to five places
        let t_ko = 16439.0 / 360.0;
        let evs = vec![
            ev(45.47, "hit"),
            ev(45.66389, "hit"),
            ev(45.66389, "ko"),
            ev(45.66389, "hit"),
            ev(45.7, "hit"),
        ];
        assert!(evs[1].t > t_ko + 1e-6);
        assert_eq!(fight_len(&evs, t_ko), 4);
        // a recording without a ko event goes by the time
        let evs = vec![ev(1.0, "hit"), ev(2.0, "hit"), ev(3.0, "rope")];
        assert_eq!(fight_len(&evs, 2.0), 2);
        assert_eq!(fight_len(&evs, f64::INFINITY), 3);
    }

    #[test]
    fn the_scale_is_the_fights_own_and_keeps_heavy_blows_apart() {
        use HitSize::{Heavy, Solid, Tap};
        // 100 blows a quarter second apart: mostly 0.5, every tenth 2.0, and three big ones close together
        let mut blows: Vec<(f64, usize, f64, HitSize)> = (0..100)
            .map(|i| {
                (
                    f64::from(i) * 0.25,
                    i as usize % 2,
                    if i % 10 == 9 { 2.0 } else { 0.5 },
                    Tap,
                )
            })
            .collect();
        for i in [40, 42, 44] {
            blows[i].2 = 6.0 + i as f64 * 0.01;
        }
        // a look calls one small blow heavy, a quarter second after a bigger one
        blows[90].3 = Heavy;
        let s = Scale::of(blows.clone());
        assert!(
            (s.solid - 0.6).abs() < 1e-9 && (s.heavy - 2.0).abs() < 1e-9,
            "{} {}",
            s.solid,
            s.heavy
        );
        let heavy: Vec<f64> = s.blows.iter().filter(|b| b.3 == Heavy).map(|b| b.0).collect();
        // the biggest of the three big ones stands and the blows within 2.5 s of it are solid; so is the look's
        // pick, which a bigger blow stands too close to
        assert_eq!(heavy, vec![2.25, 4.75, 7.25, 11.0, 14.75, 17.25, 19.75, 22.25, 24.75]);
        for w in heavy.windows(2) {
            assert!(w[1] - w[0] >= HEAVY_GAP);
        }
        for (att, t) in [(0, 10.0), (0, 10.5), (1, 9.75), (1, 12.25), (0, 22.5)] {
            assert_eq!(s.size_at(att, t), Solid, "{att} {t}");
        }
        assert_eq!(s.size_at(0, 0.0), Tap);
        // an empty fight has no sizes
        assert_eq!(Scale::of(Vec::new()).size_at(0, 1.0), Tap);
    }

    #[test]
    fn the_two_fighters_numbers_stand_apart_when_the_balls_touch() {
        // balls touching at x 170 (hit, its hitter on the right) and x 190 (hit, its hitter on the left)
        let (bw, bh) = (40.0, 20.0);
        let left = 170.0 - (SIDE_GAP + bw / 2.0);
        let right = 190.0 + (SIDE_GAP + bw / 2.0);
        // each number stands fully on its own side of its own ball
        assert!(left + bw / 2.0 <= 170.0 - SIDE_GAP + 1e-9 && right - bw / 2.0 >= 190.0 + SIDE_GAP - 1e-9);
        assert!(left + bw / 2.0 < right - bw / 2.0);
        // a number pushed in on top of the other fighter's steps aside, outward, and clears it
        let theirs = [(150.0, 100.0, 190.0, 120.0)];
        let cx = step_aside(175.0, 1.0, (bw, 104.0, bh), &theirs);
        assert!(cx - bw / 2.0 >= 190.0, "{cx}");
        let cx = step_aside(165.0, -1.0, (bw, 104.0, bh), &theirs);
        assert!(cx + bw / 2.0 <= 150.0, "{cx}");
        // one clear of it stays where it is
        assert_eq!(step_aside(240.0, 1.0, (bw, 104.0, bh), &theirs), 240.0);
    }

    #[test]
    fn a_number_that_has_to_step_aside_glides_there() {
        // it came up at 100, and from one step to the next it has to make 60 pixels of room
        let made = |since: usize| -> Vec<(f64, f64)> {
            (0..=GLIDE_N)
                .map(|i| if i <= since { (60.0, 160.0) } else { (0.0, 100.0) })
                .collect()
        };
        assert_eq!(glide(&made(0)), -60.0, "it is still where it was");
        let left: Vec<f64> = (0..GLIDE_N).map(|i| glide(&made(i))).collect();
        assert!(
            left.windows(2).all(|w| w[1] > w[0] && w[1] - w[0] < 60.0 / 11.0),
            "{left:?}"
        );
        assert_eq!(glide(&made(GLIDE_N)), 0.0, "it is there");
        // one that came up there does not move
        assert_eq!(glide(&[(60.0, 160.0)]), 0.0);
        // a ball that takes its number along is followed, and one that carries it against a banner leaves it there
        assert_eq!(glide(&[(0.0, 160.0), (0.0, 130.0), (0.0, 100.0)]), 0.0);
        assert_eq!(glide(&[(40.0, 100.0), (20.0, 100.0), (0.0, 100.0)]), 0.0);
        // there and back within a glide: what is left of both
        let there_and_back = glide(&[(0.0, 100.0), (60.0, 160.0), (60.0, 160.0), (0.0, 100.0)]);
        assert!((0.0..=60.0).contains(&there_and_back), "{there_and_back}");
    }

    #[test]
    fn a_number_keeps_clear_of_what_is_there_already() {
        let room = (98.0, 400.0);
        let up = |bx, banners: &[_], placed: &[_]| clear_of(bx, banners, placed, room, false);
        let number = (100.0, 200.0, 160.0, 240.0);
        // free: it stays where it is
        assert_eq!(up(number, &[], &[]), (200.0, false));
        assert_eq!(clear_of(number, &[], &[], room, true), (200.0, true));
        // a number in its way: above it, or below it where it has to; a banner: under it
        let other = (120.0, 180.0, 180.0, 210.0);
        assert_eq!(up(number, &[], &[other]), (180.0 - 40.0 - 3.0, false));
        assert_eq!(clear_of(number, &[], &[other], room, true), (210.0 + 3.0, true));
        assert_eq!(up(number, &[other], &[]), (210.0 + 2.0, false));
        // at the top edge there is no room above: below what is there, not on top of it
        let high = (100.0, 98.0, 160.0, 150.0);
        let number = (100.0, 105.0, 160.0, 145.0);
        assert_eq!(up(number, &[], &[high]), (150.0 + 3.0, true));
        let next = (100.0, 153.0, 160.0, 193.0);
        assert_eq!(up(number, &[], &[high, next]), (193.0 + 3.0, true));
        // a banner pushes it down onto a number, which would push it up onto the banner again: below both
        let banner = (0.0, 98.0, 200.0, 125.0);
        let under = (100.0, 140.0, 160.0, 180.0);
        assert_eq!(up(number, &[banner], &[under]), (180.0 + 3.0, true));
        // nowhere to go: it stays where it is
        let all = (100.0, 90.0, 160.0, 440.0);
        assert_eq!(up(number, &[], &[all]), (105.0, true));
    }

    #[test]
    fn a_number_goes_over_its_ball_to_the_other_side() {
        let one = [(10.0, -1.0)];
        assert_eq!(side_at(&one, 10.0), (-1.0, -1.0));
        assert_eq!(side_at(&one, 11.0), (-1.0, -1.0));
        let two = [(10.0, -1.0), (10.5, 1.0)];
        assert_eq!(side_at(&two, 10.49), (-1.0, -1.0));
        assert_eq!(side_at(&two, 10.5), (-1.0, 1.0), "it sets off");
        assert!(
            side_at(&two, 10.5 + GLIDE_S / 2.0).0.abs() < 1e-9,
            "over its ball half way"
        );
        assert_eq!(side_at(&two, 10.51 + GLIDE_S), (1.0, 1.0));
    }

    #[test]
    fn a_newer_number_on_the_same_fighter_sends_the_older_one_away() {
        // fighter 1 is hit by a run at 10.0, then by a plain hit at 10.5; fighter 0 is hit at 10.2
        let mut hits: Vec<Hit> = (0..3).map(|i| h(10.0 + 0.1 * f64::from(i), 0, 1.0)).collect();
        hits.push(h(10.21, 1, 1.0));
        hits.push(h(10.9, 0, 1.0));
        let nums = numbers(&hits, None);
        let run = nums
            .iter()
            .position(|n| n.kind == NumKind::Run && n.vic == 1)
            .expect("a run");
        assert_eq!(
            newer_on(&nums, run, 10.8),
            None,
            "the other fighter's number does not send it away"
        );
        assert_eq!(newer_on(&nums, run, 10.95), Some(10.9));
    }

    #[test]
    fn the_size_slider_keeps_whole_font_pixels_and_the_smallest_text() {
        assert_eq!(sized(3, 1.0), 3);
        assert_eq!(sized(3, 0.5), 2);
        assert_eq!(sized(1, 0.5), 1);
        assert_eq!(sized(4, 1.5), 6);
        assert_eq!(sized(2, 0.75), 2);
    }

    #[test]
    fn the_lost_part_of_the_ring_keeps_some_colour_and_is_never_black() {
        for col in [
            [0.0, 0.0, 0.0],
            [255.0, 255.0, 255.0],
            [200.0, 30.0, 40.0],
            [20.0, 40.0, 220.0],
        ] {
            let l = lost_colour(col);
            assert!((0..3).all(|i| l[i] >= LOST_TINT[i] - 1e-9), "{l:?}");
            // and it is darker than the fighter's own colour, so the ring still reads as lost
            assert!(
                l.iter().sum::<f64>()
                    <= col
                        .iter()
                        .sum::<f64>()
                        .max(LOST_TINT.iter().sum::<f64>() / (1.0 - LOST_KEEP))
            );
        }
        // a bright red stays red: its red still leads by far
        let r = lost_colour([220.0, 40.0, 40.0]);
        assert!(r[0] > 2.0 * r[1] && r[0] > 2.0 * r[2], "{r:?}");
    }

    #[test]
    fn the_ko_number_counts_the_finishing_run() {
        let hits = vec![h(49.0, 1, 0.8), h(50.0, 1, 0.8), h(50.2, 1, 0.8), h(50.4, 1, 0.8)];
        let nums = numbers(&hits, Some(3));
        let ko = nums.iter().find(|n| n.kind == NumKind::Ko).expect("a K.O. number");
        assert_eq!(shown(ko.sum(), 10.0), 24);
        assert_eq!(ko.more, 2);
        // a K.O. hit long after the last one counts alone
        let nums = numbers(&[h(49.0, 1, 0.8), h(50.4, 1, 0.8)], Some(1));
        let ko = nums.iter().find(|n| n.kind == NumKind::Ko).expect("a K.O. number");
        assert_eq!((shown(ko.sum(), 10.0), ko.more), (8, 0));
    }

    #[test]
    fn a_fighter_shows_one_tag_of_a_kind_every_tag_gap() {
        // ten blocks in a second are one BLOCK; a dodge by the same fighter and a block by the other still show
        let mut evs: Vec<(f64, usize, bool)> = (0..10).map(|i| (5.0 + 0.1 * f64::from(i), 0, true)).collect();
        evs.push((5.95, 0, false));
        evs.push((5.96, 1, true));
        evs.push((6.6, 0, true));
        assert_eq!(
            tags(evs.into_iter()),
            vec![(5.0, 0, true), (5.95, 0, false), (5.96, 1, true), (6.6, 0, true)]
        );
    }

    #[test]
    fn fast_hits_add_up_and_a_lone_hit_is_plain() {
        // eight 1.7 HP drum-roll hits under 0.4 s apart, then one hit back, then a lone hit later
        let mut hits: Vec<Hit> = (0..8).map(|i| h(10.0 + 0.15 * f64::from(i), 0, 1.7)).collect();
        hits.push(h(11.3, 1, 2.0));
        hits.push(h(13.0, 0, 1.7));
        let nums = numbers(&hits, None);
        assert_eq!(nums.len(), 3);
        assert_eq!(nums[0].kind, NumKind::Run);
        assert_eq!(nums[0].hits_at(f64::INFINITY), 8);
        assert_eq!(shown(nums[0].sum(), 1.0), 14);
        assert_eq!(nums[1].kind, NumKind::Plain);
        assert_eq!(nums[2].kind, NumKind::Plain);
        // part-way through the run the number shows only the hits so far
        assert_eq!(shown(nums[0].sum_at(10.31), 1.0), 5);
    }

    #[test]
    fn a_steady_drain_shows_a_total_every_run_max() {
        // the Oboe's sting: a 0.3 HP hit every 0.21 s for 6 s; no number may stay open past RUN_MAX
        let hits: Vec<Hit> = (0..29).map(|i| h(10.0 + 0.21 * f64::from(i), 1, 0.3)).collect();
        let nums = numbers(&hits, None);
        assert!(nums.len() >= 4, "{} numbers", nums.len());
        for n in &nums {
            assert!(n.t1() - n.t0() < RUN_MAX);
            assert_eq!(n.kind, NumKind::Run);
        }
        let total: f64 = nums.iter().map(Num::sum).sum();
        assert!((total - 8.7).abs() < 1e-9);
    }

    #[test]
    fn hits_that_land_together_are_one_plain_number() {
        let hits: Vec<Hit> = (0..5).map(|_| h(20.0, 0, 1.1)).collect();
        let nums = numbers(&hits, None);
        assert_eq!(nums.len(), 1);
        assert_eq!(nums[0].kind, NumKind::Plain);
        assert_eq!(shown(nums[0].sum(), 1.0), 6);
    }

    #[test]
    fn a_crit_is_three_times_the_usual_hit_and_stands_alone() {
        // the usual hit is 0.85; a 9.35 hit is 11 times that; a 2.6 hit is 3 times but under 4 HP
        let mut hits: Vec<Hit> = (0..9).map(|i| h(f64::from(i), 0, 0.85)).collect();
        hits.push(h(9.1, 0, 9.35));
        hits.push(h(9.3, 0, 0.85));
        hits.push(h(20.0, 0, 2.6));
        let nums = numbers(&hits, None);
        let crit = nums
            .iter()
            .find(|n| matches!(n.kind, NumKind::Crit(_)))
            .expect("a crit");
        assert_eq!(crit.parts, vec![(9.1, 9.35)]);
        assert!(matches!(crit.kind, NumKind::Crit(x) if (x - 11.0).abs() < 0.01));
        assert_eq!(nums.iter().filter(|n| matches!(n.kind, NumKind::Crit(_))).count(), 1);
        // the hit just after the crit starts a number of its own
        assert!(nums.iter().any(|n| n.parts == vec![(9.3, 0.85)]));
    }

    #[test]
    fn the_ko_blow_wins_over_everything() {
        let hits = vec![h(50.0, 1, 2.7), h(50.2, 1, 2.7)];
        let nums = numbers(&hits, Some(1));
        assert_eq!(nums.len(), 2);
        assert_eq!(nums[0].kind, NumKind::Plain);
        assert_eq!(nums[1].kind, NumKind::Ko);
        // HK1: it counts the hit just before it in
        assert_eq!((shown(nums[1].sum(), 1.0), nums[1].more), (5, 1));
    }

    #[test]
    fn hits_landing_with_the_finishing_hit_join_it() {
        let hits = vec![h(50.0, 1, 1.5), h(50.0, 1, 1.5)];
        let nums = numbers(&hits, Some(0));
        assert_eq!(nums.len(), 1);
        assert_eq!(nums[0].kind, NumKind::Ko);
        assert_eq!(shown(nums[0].sum(), 1.0), 3);
    }

    #[test]
    fn a_ball_flashes_at_most_once_a_tenth_of_a_second() {
        let pops: Vec<(f64, usize, HitSize)> = (0..8)
            .map(|i| (10.0 + 0.05 * f64::from(i), 1, HitSize::Solid))
            .collect();
        let f = flashes(&pops);
        assert_eq!(f[1].len(), 4);
        assert!(f[0].is_empty());
        let f = flashes(&[(1.0, 0, HitSize::Tap), (1.05, 0, HitSize::Heavy)]);
        assert_eq!(f[0], vec![(1.0, true)]);
    }

    #[test]
    fn shown_damage_is_rounded_and_never_zero() {
        assert_eq!(shown(0.4, 1.0), 1);
        assert_eq!(shown(1.5, 1.0), 2);
        assert_eq!(shown(14.63, 1.0), 15);
        // the rework's 1000 HP: the same hits, times ten
        assert_eq!(shown(0.7, 10.0), 7);
        assert_eq!(shown(0.04, 10.0), 1);
        assert_eq!(shown(14.63, 10.0), 146);
    }
}
