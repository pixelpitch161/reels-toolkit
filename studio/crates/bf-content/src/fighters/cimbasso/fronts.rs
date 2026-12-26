//! HOUSE DOWN in the picture: the painted fronts the CIMBASSO drives ahead of it and blows over, or, on an enemy that
//! has slipped in close, pulls down over itself.
//!
//! A front comes up out of the floor with a CLACK ([`RISE`]), leans back while it is driven, creaks when it is blown,
//! goes over faster and faster and lies flat on the slam, with dust all round it. Where it will land, its shadow lies
//! on the floor from the start with the open window lit in it, so everybody sees where the one safe place is. An enemy under
//! the wood bursts up through it and leaves a ragged hole; one in the window is spared, and the shutters clap on it. The
//! front lies there until the next one comes up, then drops through the floor plank by plank.

use std::sync::{Arc, OnceLock};

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;

use super::art::{self, House};
use super::bits::{self, Bits, rnd};
use super::flat::{Art, Board, P2, Paint, across, draw, mix, scale};
use super::nums::{BLOW, CLAP, HANG, HOLE_H, HOLE_W, KINDS, REACH, SLAM, TOOT, WRONG};

/// Seconds a front takes to come up; beats it creaks before it goes.
const RISE: f64 = 0.17;
const CREAK: f64 = 0.3;
/// How thick a front is.
const THICK: f64 = 0.2;
/// How far it leans back while it stands, falling toward the camera or away from it.
const LEAN_NEAR: f64 = -20.0;
const LEAN_FAR: f64 = -3.0;
/// How far from the ring's middle the ropes break off what falls over them.
const EDGE: f64 = 2.98;
/// How wide the lit line round its shadow is.
const RIM: f64 = 0.06;
/// Planks a front drops in.
const PLANKS: usize = 9;

/// A house front in the fight.
#[derive(Clone, Debug)]
struct Front {
    t0: f64,
    kind: usize,
    /// The way it faces as it is driven; pulled over (`back`), it falls the other way: see [`Front::way`].
    u: P2,
    back: bool,
    hole: P2,
    hang: bool,
    night: bool,
    seed: u64,
    /// Blown over: when, and where its foot stays.
    blow: Option<(f64, P2)>,
    toot: Option<f64>,
    /// Landed: when, how (0 missed, 1 hit, 2 spared), where the enemy was on it (across, up).
    slam: Option<(f64, i64, P2)>,
    clap: Option<f64>,
    /// Falls the wrong way: when, and where its foot was.
    wrong: Option<(f64, P2)>,
    /// Folds down for a special; the next one comes up.
    off: Option<f64>,
    next: Option<f64>,
    paint: Arc<OnceLock<House>>,
}

/// The fronts of the fight, read off its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Fronts {
    all: Vec<Front>,
    beat: f64,
}

/// A note of the cimbasso's that moves a front.
pub(super) struct Blow {
    /// Seconds since it began.
    pub age: f64,
    /// Where the bell points.
    pub u: P2,
    /// The second, short one, for a front that hangs.
    pub toot: bool,
    /// Breathed in: it pulls the front over.
    pub inward: bool,
}

/// A front as it stands at a moment.
struct Pose {
    base: P2,
    /// How far below the floor its foot still is.
    down: f64,
    tilt: f64,
}

impl Fronts {
    pub(super) fn new(beat: f64) -> Fronts {
        Fronts { all: Vec::new(), beat }
    }

    /// Takes one of the CIMBASSO's events.
    pub(super) fn read(&mut self, e: &Event) {
        let t = e.t;
        if e.kind == "cs_up" {
            if let Some(w) = self.all.last_mut() {
                w.next = w.next.or(Some(t));
            }
            self.all.push(Front {
                t0: t,
                kind: e.i(3).clamp(0, 5) as usize,
                u: [e.f(4), e.f(5)],
                back: false,
                hole: [e.f(6), e.f(7)],
                hang: e.i(8) != 0,
                night: e.i(9) != 0,
                seed: e.i(10) as u64,
                blow: None,
                toot: None,
                slam: None,
                clap: None,
                wrong: None,
                off: None,
                next: None,
                paint: Arc::new(OnceLock::new()),
            });
            return;
        }
        let Some(w) = self.all.last_mut() else {
            return;
        };
        match e.kind.as_str() {
            "cs_blow" => {
                w.blow = Some((t, [e.f(3), e.f(4)]));
                w.back = e.i(6) != 0;
            }
            "cs_toot" => w.toot = Some(t),
            "cs_slam" => w.slam = Some((t, e.i(3), [e.f(4), e.f(5)])),
            "cs_clap" => w.clap = Some(t),
            "cs_wrong" => w.wrong = Some((t, [e.f(3), e.f(4)])),
            "cs_off" => w.off = Some(t),
            "cg_start" | "cd_start" | "ch_start" => w.next = w.next.or(Some(t)),
            _ => {}
        }
    }

    fn at(&self, t: f64) -> Option<&Front> {
        self.all.iter().rev().find(|w| w.t0 <= t)
    }

    /// The front before the one that is up, while it still drops.
    fn before(&self, t: f64) -> Option<&Front> {
        let i = self.all.iter().rposition(|w| w.t0 <= t)?;
        i.checked_sub(1).map(|j| &self.all[j])
    }

    /// The board the enemy stands on at `t`, if a front lies flat under the point `p`: how high its top is.
    pub(super) fn under(&self, t: f64, p: P2) -> f64 {
        for w in [self.at(t), self.before(t)].into_iter().flatten() {
            if let Some((ts, ..)) = w.slam
                && t >= ts
                && t < w.gone(self.beat)
                && let Some((_, base)) = w.blow
            {
                let q = on(p, base, w.way(t));
                let k = KINDS[w.kind];
                if q[0].abs() < k.half && q[1] > 0.0 && q[1] < k.tall && !in_hole(q, w.hole) && !w.torn(q[0], q[1]) {
                    return THICK * 0.6;
                }
            }
        }
        0.0
    }

    /// Whether the enemy at `t` is being thrown up through a front, and for how long.
    pub(super) fn thrown(&self, t: f64) -> Option<f64> {
        let w = self.at(t)?;
        let (ts, how, _) = w.slam?;
        (how == 1 && t >= ts && t < ts + 0.42).then_some(t - ts)
    }

    /// The shutters on a spared enemy: seconds since they clapped.
    pub(super) fn clapped(&self, t: f64) -> Option<f64> {
        let tc = self.at(t)?.clap?;
        (t >= tc && t < tc + 0.3).then_some(t - tc)
    }

    /// The last blow or toot, if it is still sounding.
    pub(super) fn blowing(&self, t: f64) -> Option<Blow> {
        let w = self.at(t)?;
        let blow = |age: f64, toot: bool| Blow {
            age,
            u: w.u,
            toot,
            inward: w.back,
        };
        if let Some(tt) = w.toot
            && t >= tt
            && t < tt + 0.45
        {
            return Some(blow(t - tt, true));
        }
        let (tb, _) = w.blow?;
        (t >= tb && t < tb + 0.55).then(|| blow(t - tb, false))
    }

    /// The canvas: the shadow where the front will land, with the window lit in it.
    pub(super) fn canvas(&self, f_own: P2, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some(w) = self.at(t) else {
            return;
        };
        if w.wrong.is_some_and(|x| t >= x.0) || w.off.is_some_and(|x| t >= x) || w.slam.is_some_and(|x| t >= x.0) {
            return;
        }
        let base = w.foot(t, f_own);
        let k = KINDS[w.kind];
        let up = w.told(t);
        let u = w.way(t);
        // darker and darker as it comes down
        let near = w.blow.map_or(0.0, |b| ((t - b.0) / self.beat).clamp(0.0, 1.0));
        let dark = 1.0 - up * (0.42 + 0.2 * near);
        let e = across(u);
        for (j, light) in ic.iter_mut().enumerate() {
            let r = [c.sxp[j] - base[0], c.szp[j] - base[1]];
            let q = [r[0] * e[0] + r[1] * e[1], r[0] * u[0] + r[1] * u[1]];
            if q[0].abs() > k.half + 0.4 || q[1] < -0.1 || q[1] > k.tall + 0.15 {
                continue;
            }
            let hq = [(q[0] - w.hole[0]).abs() - HOLE_W, (q[1] - w.hole[1]).abs() - HOLE_H];
            let d = hq[0].max(hq[1]);
            if d < 0.0 {
                // (the one safe place: lit by `paint`)
                let k = 1.0 + 0.5 * up;
                for v in light {
                    *v *= k;
                }
            } else if w.house().front.at(q[0], q[1])[3] != 0 {
                for v in light {
                    *v *= dark;
                }
            }
        }
    }

    /// The canvas's own colour: the window's light on the floor, limelight on any floor.
    pub(super) fn paint(&self, own: P2, col: &mut [V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some(w) = self.at(t) else {
            return;
        };
        let landed = w.slam.map(|x| x.0);
        let u = w.way(t);
        if let Some(ts) = landed
            && t >= ts
        {
            // the floor jumps under the slam: a wave of pale dust runs out from under it
            let age = t - ts;
            if age < 0.42
                && let Some((_, base)) = w.blow
            {
                let k = KINDS[w.kind];
                let (e, r) = (across(u), 0.1 + 1.25 * bits::ease_out(age / 0.42));
                let wide = 0.17 * (1.0 - age / 0.5);
                for (j, out) in col.iter_mut().enumerate() {
                    let p = [c.sxp[j] - base[0], c.szp[j] - base[1]];
                    let q = [p[0] * e[0] + p[1] * e[1], p[0] * u[0] + p[1] * u[1]];
                    let (dx, dy) = ((q[0].abs() - k.half).max(0.0), (q[1] - k.tall).max(-q[1]).max(0.0));
                    let d = dmath::hypot(dx, dy);
                    if (d - r).abs() < wide {
                        *out = mix(*out, [255.0, 246.0, 224.0], 0.55 * (1.0 - age / 0.42));
                    }
                }
            }
            return;
        }
        if w.wrong.is_some_and(|x| t >= x.0) || w.off.is_some_and(|x| t >= x) {
            return;
        }
        let base = w.foot(t, own);
        let e = across(u);
        let up = w.told(t);
        let pulse = 0.5 + 0.5 * dmath::cos(dmath::TAU * (t - w.t0) / self.beat);
        let (k, art) = (KINDS[w.kind], &w.house().front);
        for (j, out) in col.iter_mut().enumerate() {
            let r = [c.sxp[j] - base[0], c.szp[j] - base[1]];
            let q = [r[0] * e[0] + r[1] * e[1], r[0] * u[0] + r[1] * u[1]];
            let d = ((q[0] - w.hole[0]).abs() - HOLE_W).max((q[1] - w.hole[1]).abs() - HOLE_H);
            if d >= 0.0 {
                // a thin line of limelight round the shadow, which a dark floor would not show
                if q[0].abs() < k.half + 0.4 && q[1] > -0.1 && q[1] < k.tall + 0.15 && art.at(q[0], q[1])[3] != 0 {
                    let rim = [[RIM, 0.0], [-RIM, 0.0], [0.0, RIM], [0.0, -RIM]].iter().any(|o| {
                        art.at(q[0] + o[0], q[1] + o[1])[3] == 0 && !in_hole([q[0] + o[0], q[1] + o[1]], w.hole)
                    });
                    if rim {
                        *out = mix(*out, [206.0, 255.0, 150.0], 0.5 * up);
                    }
                }
                continue;
            }
            // a bright rim, and the cross of the window's bars in the light
            let (x, lit) = if d > -0.09 {
                ([236.0, 255.0, 204.0], 0.95)
            } else {
                ([176.0, 240.0, 128.0], 0.5 + 0.2 * pulse)
            };
            *out = mix(*out, x, lit * up);
        }
    }

    /// Whether anything of a front is to be drawn at `t`: what lies on the floor (first of all the items) and what stands or
    /// falls (last).
    pub(super) fn draws(&self, t: f64) -> [bool; 2] {
        let lies = |w: &Front| w.landed(self.beat).is_some_and(|tl| t >= tl) && t < w.gone(self.beat);
        let stands = |w: &Front| w.landed(self.beat).is_none_or(|tl| t < tl) && w.off.is_none_or(|x| t < x + RISE);
        [
            self.before(t).is_some_and(lies) || self.at(t).is_some_and(lies),
            self.at(t).is_some_and(stands),
        ]
    }

    /// Draws the fronts that lie on the floor (`flat`), or the one that stands or falls.
    pub(super) fn draw(&self, p: &PictureCtx, own: P2, f: &FrameCtx<'_>, fr: &mut Frame, flat: bool) {
        let t = f.t;
        for w in [self.before(t), self.at(t)].into_iter().flatten() {
            let landed = w.landed(self.beat).is_some_and(|tl| t >= tl);
            if landed != flat || (landed && t >= w.gone(self.beat)) {
                continue;
            }
            if !landed && (self.at(t).is_some_and(|x| x.t0 > w.t0) || w.off.is_some_and(|x| t >= x + RISE)) {
                continue;
            }
            w.draw(p, self.beat, own, f, fr, landed);
        }
    }

    /// Bits of wood, tiles, shutters and dust.
    pub(super) fn bits(&self, t: f64, out: &mut Bits) {
        for w in [self.before(t), self.at(t)].into_iter().flatten() {
            w.bits(t, out);
        }
    }
}

/// Where `p` is on a front whose foot is at `base` and which falls along `u`: across, up.
fn on(p: P2, base: P2, u: P2) -> P2 {
    let e = across(u);
    let r = [p[0] - base[0], p[1] - base[1]];
    [r[0] * e[0] + r[1] * e[1], r[0] * u[0] + r[1] * u[1]]
}

/// Whether the point `(a, v)` of a board that lies along `u` with its foot at `base` is over the ropes, which break it off.
pub(super) fn over_ropes(base: P2, u: P2, a: f64, v: f64, seed: u64) -> bool {
    let e = across(u);
    let p = [base[0] + e[0] * a + u[0] * v, base[1] + e[1] * a + u[1] * v];
    let jag = 0.1 * (rnd(seed * 5 + 9, ((a + v) * 7.0 + 90.0) as u64) - 0.5);
    p[0].abs().max(p[1].abs()) > EDGE + jag
}

fn in_hole(q: P2, hole: P2) -> bool {
    (q[0] - hole[0]).abs() < HOLE_W && (q[1] - hole[1]).abs() < HOLE_H
}

impl Front {
    fn house(&self) -> &House {
        self.paint.get_or_init(|| art::house(self.kind, self.hole, self.night))
    }

    /// The way it falls, or lies, at `t`.
    fn way(&self, t: f64) -> P2 {
        if self.back && self.blow.is_some_and(|b| t >= b.0) {
            [-self.u[0], -self.u[1]]
        } else {
            self.u
        }
    }

    /// How plainly the floor shows where it will land: faintly while it is driven, since it may yet go either way,
    /// and fully from the blow on.
    fn told(&self, t: f64) -> f64 {
        let blown = self.blow.map_or(0.0, |b| ((t - b.0) / 0.08).clamp(0.0, 1.0));
        ((t - self.t0) / 0.2).clamp(0.0, 1.0) * (0.45 + 0.55 * blown)
    }

    /// When it lies flat.
    fn landed(&self, beat: f64) -> Option<f64> {
        self.slam
            .map(|s| s.0)
            .or(self.wrong.map(|w| w.0 + WRONG * beat))
            .filter(|_| self.off.is_none())
    }

    /// When its last plank has dropped.
    fn gone(&self, beat: f64) -> f64 {
        self.leaves(beat) + bits::planks_last(PLANKS)
    }

    /// When its planks begin to drop: as the next one comes up, or a while after it landed.
    fn leaves(&self, beat: f64) -> f64 {
        let own = self.landed(beat).unwrap_or(self.t0) + 1.6 * beat;
        self.next.map_or(own, |n| n.min(own))
    }

    /// The middle of its foot at `t`; until it is blown it moves with the cimbasso at `own`.
    fn foot(&self, t: f64, own: P2) -> P2 {
        if let Some((tb, base)) = self.blow
            && t >= tb
        {
            return base;
        }
        if let Some((tw, base)) = self.wrong
            && t >= tw
        {
            return base;
        }
        let e = across(self.u);
        [
            own[0] + self.u[0] * REACH - e[0] * self.hole[0],
            own[1] + self.u[1] * REACH - e[1] * self.hole[0],
        ]
    }

    /// How it stands at `t`.
    fn pose(&self, t: f64, beat: f64, own: P2) -> Pose {
        let k = KINDS[self.kind];
        let lean = if self.u[0] + self.u[1] > 0.1 {
            LEAN_NEAR
        } else {
            LEAN_FAR
        };
        // (seen from the other side once it is pulled over)
        let lean = if self.way(t) == self.u { lean } else { -lean };
        let up = ((t - self.t0) / RISE).clamp(0.0, 1.0);
        let mut down = k.tall * (1.0 - bits::ease_out(up));
        if let Some(x) = self.off
            && t >= x
        {
            down = k.tall * ((t - x) / RISE).clamp(0.0, 1.0);
        }
        // it rocks as it is driven
        let rock = 2.0 * dmath::sin((t - self.t0) * 17.0) * dmath::exp(-(t - self.t0) * 2.0);
        let mut tilt = lean + rock;
        let mut base = self.foot(t, own);
        if let Some((tw, _)) = self.wrong
            && t >= tw
        {
            // backwards, over the cimbasso; its foot slides so that the window comes down round it
            let x = ((t - tw) / (WRONG * beat)).clamp(0.0, 1.0);
            tilt = lean + (-90.0 - lean) * x * x;
            let slide = (self.hole[1] - REACH) * x;
            base = [base[0] + self.u[0] * slide, base[1] + self.u[1] * slide];
        } else if let Some((tb, _)) = self.blow
            && t >= tb
        {
            let b = (t - tb) / beat;
            let shiver = 1.6 * dmath::sin(t * 70.0) * (1.0 - (b / 0.5).min(1.0));
            tilt = if self.hang {
                // over as far as half way, where it hangs and creaks until the second note
                let to = (SLAM - HANG, TOOT - HANG);
                if b < to.1 {
                    let x = (b / 0.8).min(1.0);
                    let settle = 7.0 * dmath::exp(-(b - 0.8).max(0.0) * 3.0) * dmath::sin((b - 0.8).max(0.0) * 14.0);
                    lean + (47.0 - lean) * x * x + settle + 1.2 * dmath::sin(t * 33.0) * x
                } else {
                    let x = ((b - to.1) / (to.0 - to.1)).clamp(0.0, 1.0);
                    47.0 + 43.0 * x * x
                }
            } else {
                let fall = SLAM - BLOW;
                if b < CREAK {
                    lean + (6.0 - lean) * bits::ease(b / CREAK) + shiver
                } else {
                    let x = ((b - CREAK) / (fall - CREAK)).clamp(0.0, 1.0);
                    6.0 + 84.0 * x * x
                }
            };
        }
        Pose { base, down, tilt }
    }

    /// Whether the point `(a, v)` of a front that lies with its foot at `base` hangs over the ropes: it is broken off there.
    fn over_ropes(&self, base: P2, a: f64, v: f64) -> bool {
        over_ropes(base, self.lies(), a, v, self.seed)
    }

    /// The way it lies in the end.
    fn lies(&self) -> P2 {
        self.way(f64::INFINITY)
    }

    /// Whether the point `(a, v)` of the front is torn away where the enemy burst through it.
    fn torn(&self, a: f64, v: f64) -> bool {
        let Some((_, 1, q)) = self.slam else {
            return false;
        };
        let (da, dv) = (a - q[0], v - q[1]);
        let r = dmath::hypot(da, dv);
        r < 1.3 && r < 0.86 * art::ragged(dmath::atan2(dv, da), self.seed)
    }

    fn draw(&self, _p: &PictureCtx, beat: f64, own: P2, f: &FrameCtx<'_>, fr: &mut Frame, landed: bool) {
        let t = f.t;
        let h = self.house();
        let k = KINDS[self.kind];
        // the painted side shows when it falls away from the camera, the room when it falls toward it
        let u = self.way(t);
        let far = u[0] + u[1] < 0.1;
        let (top, under) = if far { (&h.front, &h.back) } else { (&h.back, &h.front) };
        if !landed {
            let q = self.pose(t, beat, own);
            let b = Board::falling(q.base, -q.down, u, q.tilt, THICK);
            // (leaning back, the side on top is the one behind)
            let (top, under) = if q.tilt < 0.0 { (under, top) } else { (top, under) };
            let mut paint = Paint::new(top, under);
            paint.floor = q.down > 0.0;
            // it darkens a little as it turns away from the spot
            paint.shade = 1.0 - 0.14 * (q.tilt / 45.0).clamp(-1.0, 1.0).abs();
            draw(fr, f, &b, &paint);
            return;
        }
        let tl = self.landed(beat).unwrap_or(t);
        let leaves = self.leaves(beat);
        let wrong = self.wrong.is_some();
        let base = if wrong {
            // where the window came down round it
            let q = self.pose(tl, beat, own);
            q.base
        } else {
            self.blow.map_or(own, |b| b.1)
        };
        let half = k.half + 0.36;
        let gone = |a: f64, v: f64| {
            if self.over_ropes(base, a, v) || (!wrong && self.torn(a, v)) {
                return true;
            }
            bits::plank_gone(a, half, PLANKS, t - leaves)
        };
        let b = Board::falling(base, 0.0, u, if wrong { -90.0 } else { 90.0 }, THICK);
        let (top, under) = if wrong { (under, top) } else { (top, under) };
        let mut paint = Paint::new(top, under);
        paint.gone = Some(&gone);
        paint.hidden = false;
        // a flash of light on the frame it lands
        let flash = (1.0 - (t - tl) / 0.1).clamp(0.0, 1.0);
        paint.shade = 0.94 + 0.35 * flash;
        if t > leaves {
            paint.shade *= 1.0 - 0.5 * ((t - leaves) / 0.3).clamp(0.0, 1.0);
        }
        draw(fr, f, &b, &paint);
    }

    /// Its shutters, closing over the window on a spared enemy: `(shut, their colour)`, 0 open flat, 1 shut.
    fn shutters(&self, t: f64, beat: f64) -> Option<f64> {
        let (ts, how, _) = self.slam?;
        if how != 2 || t < ts || t >= self.leaves(beat) + 0.1 {
            return None;
        }
        let tc = ts + (CLAP - SLAM) * beat;
        let shut = 1.0 - ((tc - t) / 0.12).clamp(0.0, 1.0);
        let open = ((t - tc - 0.16) / 0.25).clamp(0.0, 1.0);
        Some(shut - 0.45 * open)
    }

    fn bits(&self, t: f64, out: &mut Bits) {
        let h = self.house();
        let k = KINDS[self.kind];
        let u = self.way(t);
        let e = across(u);
        // coming up: dust along its foot
        let place = |base: P2, a: f64, v: f64| [base[0] + e[0] * a + u[0] * v, base[1] + e[1] * a + u[1] * v];
        if let Some((tb, base)) = self.blow {
            // the note tears its shutters and a few tiles off
            let age = t - tb;
            if (0.0..0.9).contains(&age) {
                for i in 0..7u64 {
                    let r = |n: u64| rnd(self.seed * 31 + 5, i * 9 + n);
                    let a = (r(0) - 0.5) * 2.0 * k.half;
                    let at = place(base, a, -0.1);
                    let vel = [
                        u[0] * (1.2 + 2.0 * r(1)) + e[0] * (r(2) - 0.5) * 3.0,
                        u[1] * (1.2 + 2.0 * r(1)) + e[1] * (r(2) - 0.5) * 3.0,
                    ];
                    let (size, col) = if i < 2 { (0.3, h.shutter) } else { (0.15, h.tile) };
                    out.chip(
                        at,
                        1.4 + r(3) * 2.0,
                        vel,
                        2.0 + 2.0 * r(4),
                        age,
                        size,
                        col,
                        self.seed + i,
                    );
                }
            }
        }
        if let Some((ts, how, q)) = self.slam
            && let Some((_, base)) = self.blow
        {
            let age = t - ts;
            if (0.0..0.6).contains(&age) {
                // dust out from under all its edges
                for i in 0..22u64 {
                    let r = |n: u64| rnd(self.seed * 17 + 3, i * 7 + n);
                    let (a, v, o) = match i % 4 {
                        0 => (-k.half, r(0) * k.tall, [-1.0, 0.0]),
                        1 => (k.half, r(0) * k.tall, [1.0, 0.0]),
                        2 => ((r(0) - 0.5) * 2.0 * k.half, k.tall, [0.0, 1.0]),
                        _ => ((r(0) - 0.5) * 2.0 * k.half, 0.0, [0.0, -1.0]),
                    };
                    let go = 0.15 + (0.6 + 0.5 * r(1)) * bits::ease_out(age / 0.6);
                    let at = place(base, a + o[0] * go, v + o[1] * go);
                    out.puff(
                        at,
                        0.12 + 0.25 * age,
                        (0.2 + 0.16 * r(2)) * (1.0 - age / 0.75),
                        age / 0.6,
                    );
                }
            }
            if (0.0..1.1).contains(&age) {
                // what hung over the ropes flies on
                let n = 26u64;
                for i in 0..n {
                    let r = |n: u64| rnd(self.seed * 53 + 11, i * 13 + n);
                    let (a, v) = ((r(0) - 0.5) * 2.0 * k.half, r(1) * k.tall);
                    if !self.over_ropes(base, a, v) || in_hole([a, v], self.hole) {
                        continue;
                    }
                    let px = if u[0] + u[1] < 0.1 {
                        h.front.at(a, v)
                    } else {
                        h.back.at(a, v)
                    };
                    if px[3] == 0 {
                        continue;
                    }
                    let vel = [
                        u[0] * (1.0 + 2.2 * r(2)) + e[0] * (r(3) - 0.5) * 1.6,
                        u[1] * (1.0 + 2.2 * r(2)) + e[1] * (r(3) - 0.5) * 1.6,
                    ];
                    let col = [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])];
                    out.chip(
                        place(base, a, v),
                        0.3,
                        vel,
                        1.6 + 2.4 * r(4),
                        age,
                        0.34 + 0.2 * r(5),
                        col,
                        self.seed * 7 + i,
                    );
                }
            }
            if how == 1 && (0.0..1.0).contains(&age) {
                // splinters up through the hole
                let at = place(base, q[0], q[1]);
                for i in 0..16u64 {
                    let r = |n: u64| rnd(self.seed * 91 + 1, i * 11 + n);
                    let th = dmath::TAU * r(0);
                    let s = 0.8 + 2.4 * r(1);
                    let col = match i % 3 {
                        0 => super::flat::WOOD,
                        1 => h.wall,
                        _ => scale(mix(h.wall, h.tile, 0.6), 0.9),
                    };
                    let vel = [dmath::cos(th) * s, dmath::sin(th) * s];
                    out.chip(
                        at,
                        0.2,
                        vel,
                        3.4 + 2.6 * r(2),
                        age,
                        0.14 + 0.16 * r(3),
                        col,
                        self.seed * 3 + i,
                    );
                }
            }
        }
    }
}

/// Draws the shutters that clap on a spared enemy.
pub(super) fn draw_shutters(w: &Fronts, f: &FrameCtx<'_>, fr: &mut Frame) {
    let t = f.t;
    let Some(x) = w.at(t) else {
        return;
    };
    let (Some(shut), Some((_, base))) = (x.shutters(t, w.beat), x.blow) else {
        return;
    };
    let art: Art = art::shutter(x.house().shutter);
    let floor = Board::falling(base, 0.0, x.lies(), 90.0, THICK);
    for side in [-1.0, 1.0] {
        let hinge = x.hole[0] + side * HOLE_W;
        // from flat on the wall beside the window, up and over it
        let deg = 180.0 - 128.0 * shut;
        let b = Board::leaf(&floor, hinge, x.hole[1] - HOLE_H, -side, deg, 0.07);
        let mut paint = Paint::new(&art, &art);
        paint.shade = 0.9;
        draw(fr, f, &b, &paint);
    }
}

/// Whether the picture has shutters to draw at `t`.
pub(super) fn has_shutters(w: &Fronts, t: f64) -> bool {
    w.at(t).is_some_and(|x| x.shutters(t, w.beat).is_some())
}

/// The note that blows a front over: `n` rings of sound out of the bell at `own` toward `u`, `age` seconds after the
/// first, drawn over everything. Breathed in (`inward`), they run back into the bell.
#[expect(clippy::too_many_arguments, reason = "one drawing call")]
pub(super) fn rings(arr: &mut Img<f32>, f: &FrameCtx<'_>, own: P2, age: f64, u: P2, n: i32, inward: bool, col: V3) {
    use bf_picture::bold::{self, px};
    let from = bold::at(f.cam, own[0], own[1], 0.7);
    let to = bold::at(f.cam, own[0] + u[0], own[1] + u[1], 0.7);
    let ang = dmath::atan2(to.1 - from.1, to.0 - from.0);
    for i in 0..n {
        let a = age - 0.055 * f64::from(i);
        if !(0.0..0.3).contains(&a) {
            continue;
        }
        let q = a / 0.3;
        let q = if inward { 1.0 - q } else { q };
        let r = 26.0 + 66.0 * bits::ease_out(q);
        let (thick, wide) = (6.5 * (1.0 - 0.6 * q), 0.72 - 0.16 * q);
        px::arc(
            arr,
            from,
            r,
            thick + 2.6,
            ang - wide - 0.03,
            ang + wide + 0.03,
            super::flat::INK,
            1.0 - q * q,
        );
        px::arc(arr, from, r, thick, ang - wide, ang + wide, col, 1.0 - 0.5 * q);
    }
}
