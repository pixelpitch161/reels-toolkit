//! The reworked TUBA (its second form, the engine's `bf_sim::brain::tuba`) in the bold picture, first half: how a
//! form-2 fight is told from the others, what the two files share, the changes to the balls and everything on the
//! floor. `form2_ink.rs` holds what stands in the ring and the crisp marks over the picture. A fight whose TUBA is
//! not in its second form draws nothing of this: every hook is behind [`TubaLook`]'s `form2`.
//!
//! The looks are the ones Aedan picked on the rework's second page (2026-12-08):
//!
//! - the breath: Wind tunnel, the true pull cone with straight streaks from its far end into the bell; the tuba
//!   swells with its mouth full, dust rolls off the bell at the spit and the floor lifts where the cannonball
//!   meets the rope;
//! - the gust: Brass shout (the floor flashes gold, brass bands and arches of sound march out);
//! - the rampage: Brass meteor (it draws itself in and glows, then a ribbon of gold and hoops of broken air);
//! - the brass pen: Portcullis (spiked bars drop in on chains);
//! - the belly flop: Subsonic boom (the low note comes down ahead of it, then the whole floor shakes out);
//! - the heavyweight: every footfall leaves a dent and a puff, and a shrugged hit clanks on its rim.

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_picture::bold;
use bf_picture::bold::floor::{self, Family};
use bf_picture::camera::V3;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{A, R_BALL as R};

use super::bold::rope_point;
use super::{TubaLook, bayer, mouth_of, q3, unit};

/// White heat as a colour, and white heat and gold as light.
pub(super) const HOT: V3 = [255.0, 250.0, 226.0];
const HOT_L: V3 = [1.6, 1.5, 1.3];
const GOLD_L: V3 = [1.55, 1.2, 0.55];

/// From angle `b` the short way round to `a`.
pub(super) fn adiff(a: f64, b: f64) -> f64 {
    (a - b + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI
}

/// The rope side (as the picture numbers them) nearest to a point.
fn side_near(p: [f64; 2]) -> usize {
    if p[1].abs() >= p[0].abs() {
        if p[1] >= 0.0 { 0 } else { 2 }
    } else if p[0] >= 0.0 {
        1
    } else {
        3
    }
}

/// Adds light, cut into the canvas's three dithered steps.
fn lit(light: &mut V3, tint: V3, v: f64, b: f64) {
    let q = q3(v.clamp(0.0, 1.0), b);
    if q > 0.0 {
        for ch in 0..3 {
            light[ch] += q * tint[ch];
        }
    }
}

/// Darkens to `1 - k` where `v` is 1, in the same steps.
fn dark(light: &mut V3, v: f64, b: f64, k: f64) {
    let q = q3(v.clamp(0.0, 1.0), b);
    if q > 0.0 {
        let m = 1.0 - k.min(1.0) * q;
        for ch in light.iter_mut() {
            *ch *= m;
        }
    }
}

/// A filled wedge of light from `at` toward `ang`, `half` wide to either side, between `r0` and `r1`.
#[allow(clippy::too_many_arguments)]
fn wedge(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], ang: f64, half: f64, r0: f64, r1: f64, tint: V3, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d < r0 || d > r1 {
            continue;
        }
        let off = adiff(dmath::atan2(dz, dx), ang).abs();
        if off > half {
            continue;
        }
        let v = ((half - off) / 0.12).min(1.0) * ((r1 - d) / 0.3).min(1.0);
        lit(light, tint, v * k, bayer(c.xs[j], c.ys[j]));
    }
}

/// The breath's true half-angle: the engine pulls 40 degrees to either side of the bell.
pub(super) const CONE_HALF: f64 = 0.698;
/// How long the pen's bars take to go when it ends.
const PEN_DOWN: f64 = 0.3;

/// The breath drawn only where it pulls: the cone from the ball at `at` toward `th` out to `far`, a shade
/// darker than the floor with a bright rim, and straight streaks down nine rays that start at its far end and run
/// in to the bell.
fn cone_floor(ic: &mut [V3], c: &CanvasCtx<'_>, at: [f64; 2], th: f64, far: f64, k: f64, t: f64) {
    if k <= 0.0 || far <= R {
        return;
    }
    for (j, light) in ic.iter_mut().enumerate() {
        let (dx, dz) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d = dmath::hypot(dx, dz);
        if d < R * 0.95 || d > far {
            continue;
        }
        let a = adiff(dmath::atan2(dz, dx), th);
        if a.abs() > CONE_HALF {
            continue;
        }
        let b = bayer(c.xs[j], c.ys[j]);
        let w = a / CONE_HALF;
        let u = (d - R) / (far - R);
        dark(light, 1.0, b, (0.42 - 0.2 * u) * k);
        // the rim: its two sides and the far end the lines start from
        let side = d * (CONE_HALF - a.abs());
        if side < 0.05 || far - d < 0.06 {
            lit(light, [1.3, 1.4, 1.8], 1.6 * k, b);
            continue;
        }
        let rc = (w * 0.5 + 0.5) * 9.0;
        let ray = rc.floor();
        let off = (rc - ray - 0.5).abs() * (2.0 * CONE_HALF / 9.0) * d;
        let s = (dmath::pow(u, 0.7) * 2.2 + t * 3.4 + bold::px::rnd(ray as u64, 5)).rem_euclid(1.0);
        if off < 0.045 && s < 0.55 {
            lit(light, [1.4, 1.5, 1.9], (1.0 - s / 0.55) * 2.2 * k, b);
        }
    }
}

/// The fighter's events of the last `back` seconds, with their places in the recording.
pub(super) fn recent(p: &PictureCtx, k: usize, t: f64, back: f64) -> impl Iterator<Item = (usize, &Event)> {
    let i0 = p.ev_t.partition_point(|&te| te < t - back);
    let i1 = p.ev_t.partition_point(|&te| te <= t).max(i0);
    p.rec.events[i0..i1]
        .iter()
        .enumerate()
        .filter(move |(_, e)| e.who() == Some(k))
        .map(move |(i, e)| (i0 + i, e))
}

/// One charge of the rampage: its `dash` event, where it began, when it ended and the ram that ended it.
pub(super) struct Charge<'a> {
    pub e: &'a Event,
    pub from: [f64; 2],
    pub dir: [f64; 2],
    pub t_end: f64,
    pub hit: Option<&'a Event>,
}

impl TubaLook {
    /// Whether this fight's TUBA is the reworked one: a rework fight whose `forms` gives it its second form (the
    /// engine's `brain::tuba::FORM`).
    pub(super) fn form2_setup(&mut self, p: &PictureCtx, k: usize) {
        let rules = &p.rec.rules;
        let form = match rules.get("forms") {
            Some(Value::List(forms)) => forms.get(k).cloned(),
            _ => None,
        };
        self.form2 = rules.get("rework") == Some(&Value::Int(1)) && form == Some(Value::Int(2));
    }

    /// The pen standing at `t`: its event, and how long ago it ended (`None`: it still stands).
    pub(super) fn pen_at<'a>(&self, p: &'a PictureCtx, t: f64) -> Option<(&'a Event, Option<f64>)> {
        let k = self.k;
        let i1 = p.ev_t.partition_point(|&te| te <= t);
        let (i, e) = recent(p, k, t, 12.0).filter(|(_, e)| e.kind == "fx_pen").last()?;
        let end = p.rec.events[i + 1..i1]
            .iter()
            .find(|s| s.kind == "fx_pen_end" && s.who() == Some(k))
            .map(|s| t - s.t);
        if end.is_some_and(|d| d > PEN_DOWN) {
            return None;
        }
        Some((e, end))
    }

    /// The belly flop's leap at `t`: how far through it (0 to 1), its height, and how long ago it landed.
    fn hop_at(&self, p: &PictureCtx, t: f64) -> Option<(f64, f64, f64)> {
        recent(p, self.k, t, 4.0)
            .filter(|(_, e)| e.kind == "fx_hop")
            .last()
            .map(|(_, e)| ((t - e.t) / e.f(3).max(1e-6), e.f(4), t - e.t - e.f(3)))
    }

    /// The rampage's charges that began in the last `back` seconds.
    pub(super) fn charges<'a>(&self, p: &'a PictureCtx, t: f64, back: f64) -> Vec<Charge<'a>> {
        let k = self.k;
        let beat = p.show.grid.beat;
        recent(p, k, t, back)
            .filter(|(_, e)| e.kind == "dash" && e.fields.len() >= 4)
            .map(|(_, e)| {
                let hit = bold::events_in(p, k, &["hit:ram"], e.t, e.t + 1.1 * beat).next();
                Charge {
                    e,
                    from: p.run.p(p.sim_i(e.t), k),
                    dir: [e.f(3), e.f(4)],
                    t_end: hit.map_or(e.t + 1.05 * beat, |h| h.t),
                    hit,
                }
            })
            .collect()
    }

    /// When and where the enemy spat at `t_spit` meets the rope as a cannonball (a second on, where it then is,
    /// when it meets none).
    pub(super) fn cannon_of(&self, p: &PictureCtx, t_spit: f64) -> (f64, [f64; 2]) {
        match bold::events_in(p, self.k, &["hit:cannon"], t_spit, t_spit + 1.0).next() {
            Some(h) => (h.t, [h.f(5), h.f(6)]),
            None => (t_spit + 1.0, p.run.p(p.sim_i(t_spit + 1.0), 1 - self.k)),
        }
    }

    /// The rampage's wind-up at `t`: how far through it (0 to 1).
    pub(super) fn winding(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        let beat = p.show.grid.beat;
        recent(p, self.k, t, 0.75 * beat)
            .filter(|(_, e)| e.kind == "tell" && (e.f(3) - 0.75 * beat).abs() < 0.02)
            .last()
            .map(|(_, e)| ((t - e.t) / (0.75 * beat)).clamp(0.0, 1.0))
    }

    /// The belly flop in the air at `t`: its `fx_hop` event and how far through it.
    pub(super) fn flopping<'a>(&self, p: &'a PictureCtx, t: f64) -> Option<(&'a Event, f64)> {
        let (_, e) = recent(p, self.k, t, 3.0)
            .filter(|(_, e)| e.kind == "fx_hop" && e.i(5) == 1)
            .last()?;
        let u = (t - e.t) / e.f(3).max(1e-6);
        (0.0..1.0).contains(&u).then_some((e, u))
    }

    /// The reworked tuba's changes to the balls.
    pub(super) fn form2_state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64) {
        let k = self.k;
        if kk == k {
            // the belly flop: up fast, it hangs over its shadow, and down like a stone; the landing squashes it
            if let Some((u, h, after)) = self.hop_at(p, t) {
                if (0.0..1.0).contains(&u) {
                    let up = bold::ease_out(u / 0.16);
                    let down = bold::ease_in((u - 0.9) / 0.1);
                    st.lift += h * up * (1.0 - down) + 0.06 * dmath::sin(t * 9.0) * up;
                    st.air_bias = 1.0;
                } else if (0.0..0.2).contains(&after) {
                    let q = 1.0 - after / 0.2;
                    st.sx = Some(1.0 + 0.3 * q);
                    st.sy = Some(1.0 - 0.28 * q);
                }
            }
            // its mouth full: fit to burst
            let full = self.holding(t);
            if full > 0.0 {
                st.scale *= 1.0 + 0.15 * full + 0.03 * full * dmath::sin(t * 38.0);
            }
            // the rampage: it draws itself in and glows as it winds up, and its own speed stretches it
            if let Some(u) = self.winding(p, t) {
                st.scale *= 1.0 - 0.12 * u;
                st.glow += 1.2 * u;
            }
            if self.charges(p, t, 0.6).iter().any(|c| t < c.t_end) {
                st.sx = Some(1.12);
                st.sy = Some(0.92);
                st.glow += 1.4;
            }
            return;
        }
        // the enemy: stretched toward the bell while the breath has it
        if let Some((reach, kq)) = self.inhaling(t)
            && st.vis
        {
            let (me, th, _) = self.mouth(p, t);
            let rel = [st.p[0] - me[0], st.p[1] - me[1]];
            let d = dmath::hypot(rel[0], rel[1]);
            if d < reach + 2.2 * R && adiff(dmath::atan2(rel[1], rel[0]), th).abs() < 0.75 {
                let pull = 0.22 * kq * (1.0 - d / (reach + 2.2 * R)).max(0.2);
                let across = (rel[0] / d.max(1e-6)).abs();
                st.sx = Some(1.0 + pull * (2.0 * across - 1.0));
                st.sy = Some(1.0 - pull * (2.0 * across - 1.0));
            }
        }
        // squeezed by the shout
        if let Some((age, _)) = bold::since(p, k, &["hit:gust"], t, 0.2) {
            let q = 1.0 - age / 0.2;
            st.sx = Some(1.0 - 0.3 * q);
            st.sy = Some(1.0 + 0.24 * q);
        }
        // thrown up by the boom
        if let Some((age, _)) = bold::since(p, k, &["hit:flop"], t, 0.6) {
            st.lift += 1.1 * dmath::sin(dmath::PI * (age / 0.6).min(1.0));
        }
    }

    /// The breath on the floor: its true pull cone (the plain cone's place).
    pub(super) fn form2_breath(&self, ic: &mut [V3], c: &CanvasCtx<'_>, reach: f64, kk: f64) {
        let st = &c.fs[self.k];
        cone_floor(ic, c, st.p, st.th, R * 2.0 + reach, kk, c.t);
    }

    /// Everything else the reworked tuba puts on the floor.
    pub(super) fn form2_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let k = self.k;
        let o = 1 - k;
        let t = c.t;
        if t >= p.t_ko {
            return;
        }
        let tint = bold::light(p.col[k]);
        let gold = bold::light(bold::GOLD);
        // ---- the heavyweight: every footfall leaves a dent and a puff
        for (_, e) in recent(p, k, t, 0.8) {
            if e.kind == "fx_step" {
                let age = t - e.t;
                let side = if e.i(5) == 1 { 0.2 } else { -0.2 };
                let me = p.run.p(p.sim_i(e.t), k);
                let vel = {
                    let b4 = p.run.p(p.sim_i(e.t - 0.05), k);
                    unit(dmath::atan2(me[1] - b4[1], me[0] - b4[0]))
                };
                let at = [e.f(3) - vel[1] * side, e.f(4) + vel[0] * side];
                floor::shade(ic, c, at[0], at[1], 0.3, 0.3 * (1.0 - age / 0.8));
                if age < 0.28 {
                    let u = age / 0.28;
                    floor::band(
                        ic,
                        c,
                        Family::Air,
                        at[0],
                        at[1],
                        0.25 + 0.4 * u,
                        1.0 - u,
                        t,
                        [1.0, 1.0, 1.1],
                        0.55,
                    );
                }
            }
        }
        // ---- the swallow: the carry and the spit
        for q in &self.pahs {
            let age = t - q.t;
            if q.caught == 0 || !(0.0..4.0).contains(&age) || q.t > p.t_ko {
                continue;
            }
            let (_, _, m) = self.bold_mouth(p, q.t);
            let (t_hit, end) = self.cannon_of(p, q.t);
            let since = t - t_hit;
            // dust rolls off the bell, and the floor lifts where the cannonball meets the rope
            let w = age / 0.5;
            if w < 1.0 {
                floor::band(
                    ic,
                    c,
                    Family::Air,
                    m[0],
                    m[1],
                    0.3 + 1.9 * bold::ease_out(w),
                    1.0 - w,
                    t,
                    [1.1, 1.1, 1.2],
                    1.3,
                );
            }
            for (lag, kq) in [(0.0, 1.6), (0.2, 1.0)] {
                let w = since / 0.55 - lag;
                if (0.0..1.0).contains(&w) {
                    let r = 0.3 + 2.4 * bold::ease_out(w);
                    floor::band(ic, c, Family::Quake, end[0], end[1], r, 1.0 - w, t, tint, kq);
                }
            }
        }
        // while it carries the enemy
        if let Some((h, _)) = self.ride(t, 0.0) {
            let at = c.fs[k].p;
            // the whirlpool closes on the bell as it gulps
            let w = (t - h.t_gulp) / 0.2;
            if w < 1.0 {
                let m = mouth_of(at, c.fs[k].th);
                floor::ring(ic, c, m[0], m[1], 2.2 * (1.0 - w), 0.1, [0.9, 1.05, 1.4], 1.0 - w);
            }
        }
        // ---- the gust
        for (_, e) in recent(p, k, t, 3.0) {
            if e.kind != "fx_arc" || e.i(10) != 0 {
                continue;
            }
            let at = [e.f(3), e.f(4)];
            let (ang, half, r0, r1) = (e.f(5), e.f(6), e.f(7), e.f(8));
            let age = t - e.t;
            // a shout: the floor in front flashes gold and brass bands roll out
            if age < 0.3 {
                wedge(ic, c, at, ang, half, r0, r1, GOLD_L, 1.1 * (1.0 - age / 0.3));
            }
            for (lag, kq) in [(0.0, 1.6), (0.18, 1.2), (0.36, 0.8)] {
                let w = age / 0.5 - lag;
                if (0.0..1.0).contains(&w) {
                    let r = r0 + (r1 - r0) * bold::ease_out(w);
                    floor::sector(ic, c, Family::Brass, at[0], at[1], r, 1.0 - w, t, tint, kq, ang, half);
                }
            }
        }
        // ---- the rampage
        if let Some(u) = self.winding(p, t) {
            let me = c.fs[k].p;
            let foe = c.fs[o].p;
            let aim = dmath::atan2(foe[1] - me[1], foe[0] - me[0]);
            for j in 0..3 {
                let ph = (u * 2.0 + f64::from(j) / 3.0).rem_euclid(1.0);
                floor::ring(
                    ic,
                    c,
                    me[0],
                    me[1],
                    0.6 + 1.5 * (1.0 - ph),
                    0.06,
                    gold,
                    dmath::sin(dmath::PI * ph),
                );
            }
            let to = rope_point(me, aim);
            floor::lane(ic, c, me, to, 0.03, gold, 0.9 * u);
        }
        for ch in self.charges(p, t, 4.0) {
            let age = t - ch.e.t;
            let live = t < ch.t_end;
            let now = if live { c.fs[k].p } else { p.run.p(p.sim_i(ch.t_end), k) };
            let since = (t - ch.t_end).max(0.0);
            let hit = ch.hit.filter(|_| !live);
            if age < 1.0 {
                floor::lane(ic, c, ch.from, now, 0.2, gold, 1.6 * (1.0 - age));
                floor::lane(ic, c, ch.from, now, 0.07, HOT_L, 1.8 * (1.0 - age));
            }
            if let Some(h) = hit
                && since < 0.5
            {
                let w = since / 0.5;
                let at = [h.f(5), h.f(6)];
                floor::disc(ic, c, at[0], at[1], 1.2, HOT_L, 1.6 * (1.0 - w * 3.0).max(0.0));
                for (lag, kq) in [(0.0, 1.6), (0.25, 1.0)] {
                    let x = w - lag;
                    if x > 0.0 {
                        floor::band(
                            ic,
                            c,
                            Family::Brass,
                            at[0],
                            at[1],
                            0.3 + 2.4 * bold::ease_out(x),
                            1.0 - x,
                            t,
                            gold,
                            kq,
                        );
                    }
                }
            }
        }
        // ---- the brass pen
        if let Some((e, end)) = self.pen_at(p, t) {
            let at = [e.f(3), e.f(4)];
            let rad = e.f(5);
            let age = t - e.t;
            let fade = end.map_or(1.0, |d| (1.0 - d / 0.3).max(0.0));
            // a groove where the bars stand, and the dust of their landing
            for (j, light) in ic.iter_mut().enumerate() {
                let d = dmath::hypot(c.sxp[j] - at[0], c.szp[j] - at[1]);
                dark(light, 1.0 - (d - rad).abs() / 0.14, bayer(c.xs[j], c.ys[j]), 0.6 * fade);
            }
            let w = (age - 0.2) / 0.5;
            if (0.0..1.0).contains(&w) {
                floor::band(
                    ic,
                    c,
                    Family::Air,
                    at[0],
                    at[1],
                    rad + 0.5 * w,
                    1.0 - w,
                    t,
                    [1.1, 1.1, 1.2],
                    1.2,
                );
                floor::band(
                    ic,
                    c,
                    Family::Quake,
                    at[0],
                    at[1],
                    rad + 0.9 * bold::ease_out(w),
                    1.0 - w,
                    t,
                    tint,
                    1.0,
                );
            }
        }
        // ---- the belly flop
        if let Some((e, u)) = self.flopping(p, t) {
            let at = c.fs[k].p;
            let r = e.f(8);
            // the low note comes down ahead of it: rings close on the spot and the floor there sinks
            floor::shade(ic, c, at[0], at[1], r, 0.35 + 0.4 * u);
            for j in 0..4 {
                let ph = (t * 2.2 + f64::from(j) / 4.0).rem_euclid(1.0);
                floor::ring(
                    ic,
                    c,
                    at[0],
                    at[1],
                    r * (1.9 - 1.5 * ph),
                    0.06,
                    tint,
                    dmath::sin(dmath::PI * ph),
                );
            }
            floor::band(ic, c, Family::Strings, at[0], at[1], r, 1.0, t, tint, 0.9);
        }
        for (_, e) in recent(p, k, t, 4.5) {
            if e.kind != "flop" {
                continue;
            }
            let at = [e.f(3), e.f(4)];
            let r = e.f(5);
            let age = t - e.t;
            // the whole floor shakes out in tiles, wave after wave
            for (lag, kq) in [(0.0, 1.8), (0.14, 1.4), (0.28, 1.0), (0.42, 0.7)] {
                let w = age / 1.0 - lag;
                if (0.0..1.0).contains(&w) {
                    floor::band(
                        ic,
                        c,
                        Family::Quake,
                        at[0],
                        at[1],
                        r * 0.4 + 6.5 * w,
                        1.0 - w * 0.8,
                        t,
                        tint,
                        kq,
                    );
                }
            }
            if age < 0.2 {
                let w = 1.0 - age / 0.2;
                for light in ic.iter_mut() {
                    for (ch, &tn) in light.iter_mut().zip(&tint) {
                        *ch += 0.45 * w * tn;
                    }
                }
            }
            floor::shade(ic, c, at[0], at[1], r, 0.5 * (1.0 - age / 2.0).max(0.0));
        }
    }

    /// The camera's jolt for one of the reworked tuba's events.
    pub(super) fn form2_shake(&self, e: &Event) -> Option<f64> {
        match (e.kind.as_str(), super::how(e)) {
            ("gust", _) => Some(0.9),
            ("hit", "ram") => Some(2.0),
            ("flop", _) => Some(2.4),
            ("fx_pen", _) => Some(0.6),
            ("hit", "cannon") => Some(2.6),
            ("hit", "shove") => Some(0.5),
            _ => None,
        }
    }

    /// More jolts: the portcullis landing, the boom's second and third waves.
    pub(super) fn form2_shake_more(&self, e: &Event) -> Vec<(f64, f64)> {
        match e.kind.as_str() {
            "fx_pen" => vec![(e.t + 0.2, 1.6)],
            "flop" => vec![(e.t + 0.14, 1.6), (e.t + 0.28, 1.0)],
            _ => Vec::new(),
        }
    }

    /// The ropes take the big moments too: all four when the belly flop lands, and the one the cannonball meets.
    pub(super) fn form2_rope_events(&self, p: &PictureCtx) -> Vec<RopeEv> {
        let k = self.k;
        let mut out = Vec::new();
        let lim = A - 0.05;
        let edge = |side: usize, at: [f64; 2]| -> (f64, f64) {
            match side {
                0 => (at[0], lim),
                1 => (lim, at[1]),
                2 => (at[0], -lim),
                _ => (-lim, at[1]),
            }
        };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k) && e.t < p.t_ko) {
            match e.kind.as_str() {
                "flop" => {
                    for side in 0..4 {
                        let (x, z) = edge(side, [e.f(3), e.f(4)]);
                        out.push(RopeEv {
                            t: e.t + 0.08,
                            side,
                            x,
                            z,
                            spd: 3.0,
                        });
                    }
                }
                "hit" if super::how(e) == "cannon" => {
                    let at = [e.f(5), e.f(6)];
                    let side = side_near(at);
                    let (x, z) = edge(side, at);
                    out.push(RopeEv {
                        t: e.t + 0.02,
                        side,
                        x,
                        z,
                        spd: 4.2,
                    });
                }
                _ => {}
            }
        }
        out
    }
}
