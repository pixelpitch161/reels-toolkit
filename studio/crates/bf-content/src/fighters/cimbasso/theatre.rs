//! FULL HOUSE in the picture: a whole opera house goes up behind a far rope, a storey a beat, and comes down over the whole
//! ring. Its shadow lies over everything but one lit square. Down, it shows its inside: red velvet from rope to rope, gold
//! boxes, and one open window with one ball in it. The enemy is a lump that runs about under the velvet and bursts out.

use std::sync::OnceLock;

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::scene::to_world;

use super::art::{CREAM, GOLD};
use super::bits::{self, Bits, ease, ease_out, rnd};
use super::flat::{Art, Board, INK, P2, Paint, across, draw, mix, quad, round, scale};
use super::fronts::over_ropes;
use super::men::Cel;
use super::nums::theatre::{BLOW, SLAM, SPOT, TINK};
use super::nums::{HOLE_H, HOLE_W};

/// How wide it is to each side, how high its walls and the point of its gable are, how thick it is.
const HALF: f64 = 3.12;
const WALLS: f64 = 5.35;
const TALL: f64 = 6.75;
const THICK: f64 = 0.24;
/// Where its foot is, along the way it falls: just behind the rope.
const FOOT: f64 = -3.12;
/// The tops of its storeys.
const TOPS: [f64; 4] = [1.55, 3.1, WALLS, TALL + 0.35];
const RISE: f64 = 0.16;
/// How far it leans back as it stands, and beats it creaks before it goes.
const LEAN: f64 = -20.0;
const CREAK: f64 = 0.55;
const PLANKS: usize = 17;
const VELVET: V3 = [196.0, 24.0, 46.0];

/// One FULL HOUSE of the fight.
#[derive(Clone, Debug, Default)]
struct Act {
    t0: f64,
    w: P2,
    spot: P2,
    storeys: Vec<f64>,
    blow: Option<f64>,
    /// Down: when, where the enemy went under, whether it did.
    slam: Option<(f64, P2, bool)>,
    /// Out again: when, where, which way.
    burst: Option<(f64, P2, P2)>,
    drop: Option<f64>,
    tink: Option<f64>,
    end: Option<(f64, bool)>,
}

/// The specials of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Theatre {
    all: Vec<Act>,
    beat: f64,
}

impl Theatre {
    pub(super) fn new(beat: f64) -> Theatre {
        Theatre { all: Vec::new(), beat }
    }

    pub(super) fn read(&mut self, e: &Event) {
        let t = e.t;
        if e.kind == "ch_start" {
            self.all.push(Act {
                t0: t,
                w: [e.f(3), e.f(4)],
                spot: [e.f(5), e.f(6)],
                ..Act::default()
            });
            return;
        }
        let Some(a) = self.all.last_mut() else {
            return;
        };
        match e.kind.as_str() {
            "ch_storey" => a.storeys.push(t),
            "ch_blow" => a.blow = Some(t),
            "ch_slam" => a.slam = Some((t, [e.f(3), e.f(4)], e.i(5) != 0)),
            "ch_burst" => a.burst = Some((t, [e.f(3), e.f(4)], [e.f(5), e.f(6)])),
            "ch_drop" => a.drop = Some(t),
            "ch_tink" => a.tink = Some(t),
            "ch_break" if a.end.is_none() => a.end = Some((t, true)),
            "ch_end" => a.end = Some((t, false)),
            _ => {}
        }
    }

    fn act(&self, t: f64) -> Option<&Act> {
        let a = self.all.iter().rev().find(|a| a.t0 <= t)?;
        a.end.is_none_or(|(e, _)| t < e + 1.2).then_some(a)
    }

    /// The enemy: out of sight under the velvet, thrown up as it bursts out.
    pub(super) fn state(&self, own: bool, st: &mut BallState, t: f64) {
        let Some(a) = self.act(t) else {
            return;
        };
        if own {
            if let Some(tb) = a.blow {
                // the great note: it swells, and swells
                let x = (t - tb) / (0.9 * self.beat);
                if (0.0..1.0).contains(&x) {
                    let s = 0.2 * dmath::sin(dmath::PI * x);
                    st.sx = Some(1.0 + s);
                    st.sy = Some(1.0 - 0.6 * s);
                }
            }
            return;
        }
        if let Some((ts, _, true)) = a.slam
            && t >= ts
        {
            match a.burst {
                Some((tb, ..)) if t >= tb => {
                    let x = (t - tb) / 0.4;
                    if x < 1.0 {
                        st.lift += 1.4 * 4.0 * x * (1.0 - x);
                        st.air_bias = st.air_bias.max(0.6);
                    }
                }
                _ if a.end.is_none_or(|(e, _)| t < e) => st.vis = false,
                _ => {}
            }
        }
    }

    /// Whether it is standing or falling (drawn last, over all), or lying (drawn first), or not there.
    pub(super) fn draws(&self, t: f64) -> [bool; 2] {
        let Some(a) = self.act(t) else {
            return [false; 2];
        };
        let there = !a.storeys.is_empty() && a.gone_at(self.beat).is_none_or(|x| t < x);
        let lies = a.slam.is_some_and(|s| t >= s.0);
        [there && lies, there && !lies]
    }

    pub(super) fn draw(&self, f: &FrameCtx<'_>, fr: &mut Frame, foe: P2) {
        if let Some(a) = self.act(f.t) {
            a.draw(f.t, self.beat, f, fr, foe);
        }
    }

    /// The flower pot: how far from the camera, if it is in the air or on the floor.
    pub(super) fn pot(&self, f: &FrameCtx<'_>) -> Option<f64> {
        let a = self.act(f.t)?;
        let (p, _) = a.pot(f.t, self.beat)?;
        Some(f.cam.depth(&[to_world(p[0], p[1], 0.6)])[0])
    }

    pub(super) fn draw_pot(&self, f: &FrameCtx<'_>, fr: &mut Frame) {
        if let Some(a) = self.act(f.t)
            && let Some((p, h)) = a.pot(f.t, self.beat)
        {
            flower(f, fr, p, h);
        }
    }

    /// Its shadow over the ring, darker storey by storey, but for the square the window will land on.
    pub(super) fn canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>) {
        use bf_picture::bold::floor;
        let t = c.t;
        let Some(a) = self.act(t) else {
            return;
        };
        if let Some((p, h)) = a.pot(t, self.beat)
            && a.tink.is_none_or(|x| t < x)
        {
            floor::shade(ic, c, p[0], p[1], 0.3 + 0.03 * h, (0.9 - 0.1 * h).clamp(0.2, 0.8));
        }
        if a.slam.is_some_and(|s| t >= s.0) || a.end.is_some_and(|(e, _)| t >= e) {
            return;
        }
        let up = a.risen(t);
        if up <= 0.0 {
            return;
        }
        let fall = a
            .blow
            .map_or(0.0, |b| ((t - b) / ((SLAM - BLOW) * self.beat)).clamp(0.0, 1.0));
        let dark = 0.44 - 0.16 * fall;
        let e = across(a.w);
        let art = &paint().front;
        for (j, light) in ic.iter_mut().enumerate() {
            let p = [c.sxp[j], c.szp[j]];
            let q = [p[0] * e[0] + p[1] * e[1], p[0] * a.w[0] + p[1] * a.w[1] - FOOT];
            if in_hole(q) || !shaded(art, q, up) {
                continue;
            }
            for v in light {
                *v *= dark;
            }
        }
    }

    /// The square in limelight, and a thin line of it round the shadow, which a dark floor would not show.
    pub(super) fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some(a) = self.act(t) else {
            return;
        };
        if a.slam.is_some_and(|s| t >= s.0) || a.end.is_some_and(|(e, _)| t >= e) {
            return;
        }
        let up = ((a.risen(t) - 3.0) / 1.0).clamp(0.0, 1.0);
        let pulse = 0.5 + 0.5 * dmath::cos(dmath::TAU * (t - a.t0) / self.beat);
        let e = across(a.w);
        let (art, tall) = (&paint().front, a.risen(t));
        for (j, out) in col.iter_mut().enumerate() {
            let p = [c.sxp[j], c.szp[j]];
            let q = [p[0] * e[0] + p[1] * e[1], p[0] * a.w[0] + p[1] * a.w[1] - FOOT];
            if tall > 0.0 && shaded(art, q, tall) {
                // a bright line, and its glow falling off into the shadow
                let lit = RIM.iter().find(|(wide, _)| {
                    [[*wide, 0.0], [-wide, 0.0], [0.0, *wide]]
                        .iter()
                        .any(|d| !shaded(art, [q[0] + d[0], q[1] + d[1]], tall))
                });
                if let Some((_, k)) = lit {
                    *out = mix(*out, [206.0, 255.0, 150.0], *k);
                }
            }
            let p = [c.sxp[j] - a.spot[0], c.szp[j] - a.spot[1]];
            let q = [
                (p[0] * e[0] + p[1] * e[1]).abs() - HOLE_W,
                (p[0] * a.w[0] + p[1] * a.w[1]).abs() - HOLE_H,
            ];
            let d = q[0].max(q[1]);
            if d < 0.0 {
                let (x, k) = if d > -0.09 {
                    ([236.0, 255.0, 204.0], 0.95)
                } else {
                    ([176.0, 240.0, 128.0], 0.55 + 0.2 * pulse)
                };
                *out = mix(*out, x, k * up);
            }
        }
    }

    pub(super) fn bits(&self, t: f64, out: &mut Bits) {
        if let Some(a) = self.act(t) {
            a.bits(t, self.beat, out);
        }
    }

    /// The great note: rings of sound out of the bell, one after another.
    pub(super) fn blowing(&self, t: f64) -> Option<(f64, P2)> {
        let a = self.act(t)?;
        let age = t - a.blow?;
        (0.0..0.95 * self.beat)
            .contains(&age)
            .then_some((age, [-a.w[0], -a.w[1]]))
    }

    /// A flash over the picture on the slam.
    pub(super) fn flash(&self, arr: &mut Img<f32>, t: f64) {
        let Some((ts, ..)) = self.act(t).and_then(|a| a.slam) else {
            return;
        };
        let age = t - ts;
        if (0.0..0.1).contains(&age) {
            let k = (0.55 * (1.0 - age / 0.1)) as f32;
            for v in &mut arr.data {
                *v += (255.0 - *v) * k;
            }
        }
    }
}

/// The light round the shadow: how far in from its edge, and how strong.
const RIM: [(f64, f64); 4] = [(0.1, 0.85), (0.2, 0.34), (0.32, 0.22), (0.46, 0.12)];

/// Whether the point `q` (across, up the front) of the floor lies in the shadow of a theatre that is `up` high so far.
fn shaded(art: &Art, q: P2, up: f64) -> bool {
    q[1] <= up && art.at(q[0], q[1] + TALL - up.min(TALL))[3] != 0
}

fn in_hole(q: P2) -> bool {
    (q[0] - SPOT[1]).abs() < HOLE_W && (q[1] - (SPOT[0] - FOOT)).abs() < HOLE_H
}

impl Act {
    /// How high it has risen out of the floor.
    fn risen(&self, t: f64) -> f64 {
        let mut up = 0.0;
        for (i, &ts) in self.storeys.iter().enumerate().take(4) {
            // (its top storey comes first)
            let h = TOPS[3 - i] - if i < 3 { TOPS[2 - i] } else { 0.0 };
            up += h * ease_out((t - ts) / RISE);
        }
        up
    }

    /// When its last plank is gone.
    fn gone_at(&self, _beat: f64) -> Option<f64> {
        if let Some((e, true)) = self.end
            && self.drop.is_none()
        {
            return Some(e + 0.35);
        }
        self.drop.map(|d| d + bits::planks_last(PLANKS))
    }

    fn base(&self) -> P2 {
        [self.w[0] * FOOT, self.w[1] * FOOT]
    }

    fn draw(&self, t: f64, beat: f64, f: &FrameCtx<'_>, fr: &mut Frame, foe: P2) {
        let art = paint();
        if let Some((ts, _, under)) = self.slam
            && t >= ts
        {
            self.draw_down(t, ts, under, f, fr, foe);
            return;
        }
        let mut y = -(TOPS[3] - self.risen(t));
        let mut tilt = LEAN;
        // every storey lands with a jolt
        if let Some(&ts) = self.storeys.iter().rev().find(|&&x| t >= x) {
            let age = t - ts - RISE;
            if age > 0.0 {
                tilt += 2.6 * dmath::exp(-age * 9.0) * dmath::sin(age * 40.0);
            }
        }
        if let Some(tb) = self.blow
            && t >= tb
        {
            let b = (t - tb) / beat;
            let whole = SLAM - BLOW;
            tilt = if b < CREAK {
                // it holds its breath, creaks, and leans the wrong way first
                LEAN - 4.0 * ease(b / CREAK) + 0.9 * dmath::sin(t * 75.0)
            } else {
                let x = ((b - CREAK) / (whole - CREAK)).clamp(0.0, 1.0);
                LEAN - 4.0 + (94.0 - LEAN) * dmath::pow(x, 2.1)
            };
        }
        if let Some((e, _)) = self.end
            && t >= e
        {
            y -= (TOPS[3] + 0.5) * (t - e) / 0.35;
        }
        let b = Board::falling(self.base(), y, self.w, tilt, THICK);
        let (top, under) = if tilt < 0.0 {
            (&art.front, &art.back)
        } else {
            (&art.back, &art.front)
        };
        let mut p = Paint::new(top, under);
        p.floor = y < 0.0;
        // (it stands behind the ropes)
        p.slack = if tilt < 8.0 { 0.03 } else { 0.35 };
        p.shade = if tilt < 0.0 { 1.0 } else { 0.8 };
        draw(fr, f, &b, &p);
    }

    /// Down: the auditorium from rope to rope, with the lump under it.
    fn draw_down(&self, t: f64, ts: f64, under: bool, f: &FrameCtx<'_>, fr: &mut Frame, foe: P2) {
        let art = paint();
        let base = self.base();
        let e = across(self.w);
        let on = |p: P2| {
            let r = [p[0] - base[0], p[1] - base[1]];
            [r[0] * e[0] + r[1] * e[1], r[0] * self.w[0] + r[1] * self.w[1]]
        };
        let hole = self.burst.map(|b| (b.0, on(b.1)));
        let gone = |a: f64, v: f64| {
            if over_ropes(base, self.w, a, v, 5) {
                return true;
            }
            if let Some((tb, q)) = hole
                && under
                && t >= tb
            {
                let (da, dv) = (a - q[0], v - q[1]);
                let r = dmath::hypot(da, dv);
                if r < 1.2 && r < 0.85 * super::art::ragged(dmath::atan2(dv, da), 3) {
                    return true;
                }
            }
            self.drop
                .is_some_and(|d| bits::plank_gone(a, HALF + 0.1, PLANKS, t - d))
        };
        let runs = under && hole.is_none_or(|(tb, _)| t < tb);
        let q = on(foe);
        // the lump: a dome under the cloth, lit from up-screen, that breathes as it runs
        let r0 = 0.92 + 0.05 * dmath::sin(t * 26.0);
        let grow = ease_out((t - ts - 0.1) / 0.15);
        let (toward, right) = (super::S2 * (self.w[0] + self.w[1]), super::S2 * (e[0] + e[1]));
        let bump = |a: f64, v: f64| {
            let (da, dv) = (a - q[0], v - q[1]);
            let r = dmath::hypot(da, dv) / r0;
            if r >= 1.35 || !runs {
                return (a, v, 1.0);
            }
            if r >= 1.0 {
                // its shadow, on the side toward the camera
                let down = (da * right + dv * toward) / (r * r0);
                return (a, v, 1.0 - 0.4 * grow * (1.35 - r) / 0.35 * down.max(0.0));
            }
            let h = (1.0 - r * r).sqrt() * grow;
            // what one sees there is further toward the camera, pulled up over the dome
            let shift = 0.42 * h;
            let light = -(da * right + dv * toward) / r0;
            (
                a + right * shift,
                v + toward * shift,
                1.0 + (0.62 * light + 0.16 * h) * grow,
            )
        };
        let b = Board::falling(base, 0.0, self.w, 90.0, THICK);
        let mut p = Paint::new(&art.back, &art.front);
        p.gone = Some(&gone);
        p.bump = Some(&bump);
        p.hidden = false;
        p.shade = 0.95 + 0.4 * (1.0 - (t - ts) / 0.12).clamp(0.0, 1.0);
        if let Some(d) = self.drop {
            p.shade *= 1.0 - 0.4 * ((t - d) / 0.5).clamp(0.0, 1.0);
        }
        draw(fr, f, &b, &p);
    }

    /// The late flower pot: where it lands, and how high it still is.
    fn pot(&self, t: f64, beat: f64) -> Option<(P2, f64)> {
        self.drop?;
        if self.end.is_some_and(|(_, broke)| broke) {
            return None;
        }
        let lands = self.t0 + TINK * beat;
        let left = lands - t;
        if left > 0.62 || t > lands {
            return None;
        }
        let e = across(self.w);
        let at = [
            self.spot[0] + e[0] * 1.3 - self.w[0] * 0.4,
            self.spot[1] + e[1] * 1.3 - self.w[1] * 0.4,
        ];
        Some((at, 1.2 * left + 0.5 * 26.0 * left * left))
    }

    fn bits(&self, t: f64, beat: f64, out: &mut Bits) {
        let e = across(self.w);
        let base = self.base();
        let place = |a: f64, v: f64| [base[0] + e[0] * a + self.w[0] * v, base[1] + e[1] * a + self.w[1] * v];
        // dust along its foot as each storey lands
        for (n, &ts) in self.storeys.iter().enumerate() {
            let age = t - ts - RISE;
            if (0.0..0.4).contains(&age) {
                for i in 0..10u64 {
                    let r = |m: u64| rnd(n as u64 * 17 + 5, i * 5 + m);
                    let at = place((r(0) - 0.5) * 2.0 * HALF, 0.15 + 0.5 * ease_out(age / 0.4));
                    out.puff(at, 0.1 + 0.3 * age, (0.14 + 0.12 * r(1)) * (1.0 - age / 0.6), age / 0.4);
                }
            }
        }
        if let Some((ts, ..)) = self.slam {
            let age = t - ts;
            if (0.0..0.75).contains(&age) {
                // out over all four ropes
                for i in 0..56u64 {
                    let r = |m: u64| rnd(91, i * 7 + m);
                    let along = (r(0) - 0.5) * 6.0;
                    let far = 3.0 + (0.5 + 0.9 * r(1)) * ease_out(age / 0.75);
                    let p = match i % 4 {
                        0 => [far, along],
                        1 => [-far, along],
                        2 => [along, far],
                        _ => [along, -far],
                    };
                    out.puff(
                        p,
                        0.1 + 0.9 * age,
                        (0.26 + 0.24 * r(2)) * (1.0 - age / 0.95),
                        age / 0.75,
                    );
                }
            }
            if (0.0..1.3).contains(&age) {
                // the gable, broken off by the ropes, flies on
                for i in 0..34u64 {
                    let r = |m: u64| rnd(47, i * 13 + m);
                    let (a, v) = (
                        (r(0) - 0.5) * 2.0 * HALF,
                        if i < 26 { 6.0 + 0.9 * r(1) } else { r(1) * 6.0 },
                    );
                    let px = paint().front.at(a, v);
                    if px[3] == 0 || !over_ropes(base, self.w, a, v, 5) {
                        continue;
                    }
                    let s = 1.6 + 2.6 * r(2);
                    let vel = [
                        self.w[0] * s + e[0] * (r(3) - 0.5) * 2.4,
                        self.w[1] * s + e[1] * (r(3) - 0.5) * 2.4,
                    ];
                    let col = [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])];
                    out.chip(
                        place(a, v),
                        0.3,
                        vel,
                        2.0 + 3.0 * r(4),
                        age,
                        0.4 + 0.3 * r(5),
                        col,
                        700 + i,
                    );
                }
            }
        }
        if let Some((tb, p, way)) = self.burst {
            let age = t - tb;
            if (0.0..1.1).contains(&age) {
                for i in 0..22u64 {
                    let r = |m: u64| rnd(63, i * 11 + m);
                    let th = dmath::TAU * r(0);
                    let s = 0.6 + 2.0 * r(1);
                    let vel = [dmath::cos(th) * s + way[0] * 1.2, dmath::sin(th) * s + way[1] * 1.2];
                    let col = match i % 4 {
                        0 => super::flat::WOOD,
                        1 => GOLD,
                        _ => scale(VELVET, 0.8 + 0.4 * r(4)),
                    };
                    out.chip(p, 0.3, vel, 3.6 + 2.8 * r(2), age, 0.18 + 0.2 * r(3), col, 800 + i);
                }
            }
        }
        if let Some(tk) = self.tink {
            let age = t - tk;
            let at = {
                let lands = self.t0 + TINK * beat;
                self.pot(lands, beat).map(|x| x.0)
            };
            if let Some(at) = at
                && (0.0..1.0).contains(&age)
            {
                for i in 0..12u64 {
                    let r = |m: u64| rnd(29, i * 11 + m);
                    let th = dmath::TAU * r(0);
                    let s = 0.5 + 1.3 * r(1);
                    let col = match i % 4 {
                        0 => [92.0, 58.0, 40.0],
                        1 => [232.0, 62.0, 90.0],
                        _ => [226.0, 112.0, 62.0],
                    };
                    out.chip(
                        at,
                        0.1,
                        [dmath::cos(th) * s, dmath::sin(th) * s],
                        1.8 + 1.8 * r(2),
                        age,
                        0.2,
                        col,
                        900 + i,
                    );
                }
            }
        }
    }
}

/// A flower in a pot, `h` above the floor at `at`.
fn flower(f: &FrameCtx<'_>, fr: &mut Frame, at: P2, h: f64) {
    let c = f.cam.to_cam(&[to_world(at[0], at[1], h), to_world(at[0], at[1], 0.0)]);
    if c[0][2] < 1.0 {
        return;
    }
    let s = f.cam.proj(&c);
    let k = f.cam.f / c[0][2] / 36.0;
    let mut cel = Cel::new(50, 60, (25.0, 54.0));
    let q = |x: f64, y: f64| (x * k, y * k);
    let clay = [226.0, 112.0, 62.0];
    cel.line(q(0.0, 12.0), q(1.0, 26.0), 2.4 * k, [52.0, 150.0, 70.0]);
    cel.poly(&[q(0.0, 17.0), q(8.0, 21.0), q(3.0, 14.0)], [70.0, 176.0, 84.0]);
    for i in 0..6 {
        let th = dmath::TAU * f64::from(i) / 6.0;
        cel.disc(
            q(1.0 + 5.4 * dmath::cos(th), 30.0 + 5.4 * dmath::sin(th)),
            3.6 * k,
            [238.0, 66.0, 96.0],
        );
    }
    cel.disc(q(1.0, 30.0), 3.4 * k, GOLD);
    cel.poly(&[q(-5.0, 0.0), q(5.0, 0.0), q(7.5, 11.0), q(-7.5, 11.0)], clay);
    cel.poly(
        &[q(-5.0, 0.0), q(-2.0, 0.0), q(-3.5, 11.0), q(-7.5, 11.0)],
        scale(clay, 0.78),
    );
    cel.line(q(-8.0, 12.0), q(8.0, 12.0), 3.6 * k, mix(clay, [255.0; 3], 0.25));
    cel.paste(fr, s[0], c[0][2] - 0.3, 1.0, None);
}

/// Its two sides, painted once.
struct Opera {
    front: Art,
    back: Art,
}

fn paint() -> &'static Opera {
    static ART: OnceLock<Opera> = OnceLock::new();
    ART.get_or_init(|| {
        let front = front();
        let back = inside(&front);
        Opera { front, back }
    })
}

/// The front of the house: an arcade with a marquee, two floors of tall lit windows with red balconies, a gable with a mask
/// and flags.
fn front() -> Art {
    const STONE: V3 = [250.0, 226.0, 176.0];
    const SHADE: V3 = [220.0, 184.0, 130.0];
    const ROSE: V3 = [214.0, 60.0, 76.0];
    const NIGHT: V3 = [44.0, 50.0, 118.0];
    const LAMP: V3 = [255.0, 224.0, 118.0];
    let (w, h) = (HALF, WALLS);
    let mut f = Art::new(-w - 0.12, -0.02, w + 0.12, TOPS[3] + 0.05);
    // the gable first: a blue field in a gold frame
    let gable = |g: f64| [[-2.35 + g, h], [2.35 - g, h], [0.0, TALL - 0.5 * g]];
    f.poly(
        &[
            [-2.6, h - 0.1],
            [2.6, h - 0.1],
            [2.6, h + 0.1],
            [0.0, TALL + 0.18],
            [-2.6, h + 0.1],
        ],
        INK,
    );
    f.poly(
        &[
            [-2.52, h],
            [2.52, h],
            [2.52, h + 0.08],
            [0.0, TALL + 0.1],
            [-2.52, h + 0.08],
        ],
        GOLD,
    );
    f.poly(&gable(0.45), INK);
    f.poly(&gable(0.58), NIGHT);
    // the two masks
    for (a, up, c) in [(-0.42, 1.0, CREAM), (0.42, -1.0, GOLD)] {
        let m = [a, h + 0.45];
        f.poly(&round(m, 0.38, 0.4, 18), INK);
        f.poly(&round(m, 0.33, 0.35, 18), c);
        for s in [-0.13, 0.13] {
            f.poly(&round([a + s, m[1] + 0.09], 0.07, 0.05, 8), INK);
        }
        for i in 0..5 {
            let x = -0.16 + 0.08 * f64::from(i);
            let y = m[1] - 0.12 + up * (x * x * 4.0 - 0.05);
            f.rect(a + x - 0.045, y - 0.035, a + x + 0.045, y + 0.035, INK);
        }
    }
    // flags on the corners
    for s in [-1.0, 1.0] {
        let a = s * (w - 0.25);
        f.bar([a, h], [a, TALL - 0.1], 0.1, INK);
        f.poly(&[[a, TALL - 0.08], [a, TALL - 0.62], [a - s * 0.62, TALL - 0.36]], INK);
        f.poly(
            &[
                [a - s * 0.03, TALL - 0.16],
                [a - s * 0.03, TALL - 0.54],
                [a - s * 0.48, TALL - 0.36],
            ],
            ROSE,
        );
    }
    // the walls
    f.rect(-w - 0.06, 0.0, w + 0.06, h + 0.05, INK);
    f.rect(-w, 0.0, w, h, STONE);
    f.rect(-w - 0.1, h - 0.34, w + 0.1, h + 0.06, INK);
    f.rect(-w - 0.05, h - 0.29, w + 0.05, h, GOLD);
    let mut a = -w + 0.1;
    while a < w - 0.1 {
        f.rect(a, h - 0.29, a + 0.13, h - 0.19, scale(GOLD, 0.72));
        a += 0.26;
    }
    // windows, seven across, on two floors; pilasters between them
    for (v0, tall) in [(1.95, 1.0), (3.45, 1.2)] {
        for i in 0..7 {
            let a = -w + 0.45 + (2.0 * w - 0.9) * f64::from(i) / 6.0;
            f.rect(a - 0.33, v0 - 0.02, a + 0.33, v0 + tall + 0.08, SHADE);
            f.poly(&round([a, v0 + tall], 0.27, 0.2, 14), INK);
            f.rect(a - 0.27, v0, a + 0.27, v0 + tall, INK);
            let lamp = if (i * 5 + v0 as i32) % 4 == 1 {
                [120.0, 90.0, 150.0]
            } else {
                LAMP
            };
            f.lit(&round([a, v0 + tall], 0.21, 0.14, 14), lamp);
            f.lit(&quad(a - 0.21, v0 + 0.05, a + 0.21, v0 + tall), lamp);
            f.rect(a - 0.025, v0, a + 0.025, v0 + tall + 0.14, INK);
            f.rect(a - 0.21, v0 + tall * 0.55, a + 0.21, v0 + tall * 0.55 + 0.05, INK);
            // a red balcony
            f.rect(a - 0.4, v0 - 0.16, a + 0.4, v0 + 0.16, INK);
            f.rect(a - 0.36, v0 - 0.12, a + 0.36, v0 + 0.12, ROSE);
            f.rect(a - 0.36, v0 + 0.05, a + 0.36, v0 + 0.12, mix(ROSE, [255.0; 3], 0.35));
        }
    }
    f.rect(-w, 3.02, w, 3.12, INK);
    f.rect(-w, 3.05, w, 3.09, GOLD);
    // the arcade: dark red doors behind white columns
    f.rect(-w, 0.0, w, 1.48, scale(SHADE, 0.8));
    for i in 0..6 {
        let a = -w + 0.62 + (2.0 * w - 1.24) * f64::from(i) / 5.0;
        f.poly(&round([a, 0.98], 0.4, 0.34, 16), INK);
        f.rect(a - 0.4, 0.0, a + 0.4, 0.98, INK);
        f.lit(&round([a, 0.98], 0.34, 0.27, 16), LAMP);
        f.rect(a - 0.34, 0.0, a + 0.34, 0.88, [136.0, 22.0, 44.0]);
        f.rect(a - 0.025, 0.0, a + 0.025, 0.88, INK);
    }
    for i in 0..7 {
        let a = -w + 0.12 + (2.0 * w - 0.24) * f64::from(i) / 6.0;
        f.rect(a - 0.15, 0.0, a + 0.15, 1.42, INK);
        f.rect(a - 0.1, 0.0, a + 0.1, 1.42, CREAM);
        f.rect(a + 0.03, 0.0, a + 0.1, 1.42, scale(CREAM, 0.8));
    }
    // steps
    f.rect(-w, 0.0, w, 0.14, INK);
    f.rect(-w, 0.03, w, 0.1, scale(STONE, 0.85));
    // the marquee, with its bulbs
    f.rect(-1.95, 1.18, 1.95, 1.86, INK);
    f.rect(-1.89, 1.24, 1.89, 1.8, ROSE);
    f.rect(-1.72, 1.34, 1.72, 1.7, NIGHT);
    f.words("FULL HOUSE", [0.0, 1.52], 0.3, LAMP);
    let mut a = -1.8;
    while a < 1.85 {
        for v in [1.29, 1.75] {
            f.lit(&round([a, v], 0.045, 0.045, 8), [255.0, 250.0, 214.0]);
        }
        a += 0.24;
    }
    // the open window
    let (c, m) = (SPOT[1], SPOT[0] - FOOT);
    let (a0, a1, v0, v1) = (c - HOLE_W, c + HOLE_W, m - HOLE_H, m + HOLE_H);
    f.rect(a0 - 0.24, v0 - 0.24, a1 + 0.24, v1 + 0.24, INK);
    f.rect(a0 - 0.18, v0 - 0.18, a1 + 0.18, v1 + 0.18, GOLD);
    f.rect(a0 - 0.08, v0 - 0.08, a1 + 0.08, v1 + 0.08, scale(GOLD, 0.7));
    f.cut(&quad(a0, v0, a1, v1));
    f
}

/// The inside: velvet in deep folds from rope to rope, a gold rail with little boxes along two sides, gold cords. It has no
/// right way up.
fn inside(front: &Art) -> Art {
    let (a0, v0, a1, v1) = front.extent();
    let mut b = Art::new(a0, v0, a1, v1);
    b.poly(&quad(a0, v0, a1, v1), VELVET);
    // folds: soft stripes along the way it fell, that swing a little
    b.tint(|a, v, c| {
        let x = a * 7.4 + 0.5 * dmath::sin(v * 1.3 + a) + 0.25 * dmath::sin(v * 3.1);
        let s = dmath::sin(x);
        let k = if s > 0.72 {
            1.32
        } else if s > 0.1 {
            1.06
        } else if s > -0.6 {
            0.84
        } else {
            0.6
        };
        scale(c, k)
    });
    // boxes along the sides: gold fronts, dark inside, a pale face or two in each
    for side in [-1.0, 1.0] {
        let edge = |x: f64| side * (HALF - x);
        let r = |x0: f64, x1: f64| (edge(x0).min(edge(x1)), edge(x0).max(edge(x1)));
        let (p, q) = r(0.0, 0.78);
        b.rect(p, 0.2, q, 6.2, INK);
        let (p, q) = r(0.0, 0.7);
        b.rect(p, 0.2, q, 6.2, scale(GOLD, 0.86));
        for i in 0..8 {
            let v = 0.55 + 0.74 * f64::from(i);
            let (p, q) = r(0.14, 0.58);
            b.rect(p, v - 0.27, q, v + 0.27, INK);
            b.rect(p + 0.04, v - 0.23, q - 0.04, v + 0.23, [92.0, 14.0, 40.0]);
            for (n, dv) in [-0.11, 0.12].into_iter().enumerate() {
                if (i * 3 + n as i32) % 4 != 1 {
                    let c = [edge(0.34 + 0.06 * n as f64), v + dv];
                    b.disc(c, 0.1, INK);
                    b.disc(c, 0.075, [250.0, 206.0, 170.0]);
                }
            }
        }
        // a cord with tassels
        let (p, q) = r(0.78, 0.9);
        b.rect(p, 0.2, q, 6.2, GOLD);
        for i in 0..20 {
            let v = 0.35 + 0.3 * f64::from(i);
            b.poly(&round([edge(0.96), v], 0.07, 0.09, 8), GOLD);
        }
    }
    // the window's gold frame, wide, with corner roses
    let (c, m) = (SPOT[1], SPOT[0] - FOOT);
    for (g, col) in [
        (0.42, INK),
        (0.36, GOLD),
        (0.22, scale(GOLD, 0.7)),
        (0.14, CREAM),
        (0.05, INK),
    ] {
        b.rect(c - HOLE_W - g, m - HOLE_H - g, c + HOLE_W + g, m + HOLE_H + g, col);
    }
    for sa in [-1.0, 1.0] {
        for sv in [-1.0, 1.0] {
            let q = [c + sa * (HOLE_W + 0.26), m + sv * (HOLE_H + 0.26)];
            b.disc(q, 0.24, INK);
            b.disc(q, 0.19, GOLD);
            b.disc(q, 0.09, VELVET);
        }
    }
    b.within(front);
    b
}
