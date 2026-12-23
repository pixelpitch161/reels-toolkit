//! BABY TEETH (`bf_sim::brain::sarrus::baby`) in the picture: a speckled egg that rocks and cracks, a T. rex a hand
//! high with half of it for a hat, its sixteenth-note sprint, the fall over its own feet, the jump, the flag it makes
//! on the enemy's rim, the tug of war, and the trot home with a bone in its mouth. The baby is the T. rex's own rig,
//! smaller, with a head too big for it.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::layer_blend;
use bf_picture::scene::R_BALL as R;

use super::canvas::{Canvas, Rgb};
use super::poses as ps;
use super::props::{Prop, dog_bone, ease, floor_disc, lerp, lerp2, puff, rig_scale, rnd, screen, seed, slam, vfx};
use super::rig::{self, Built, IDLE, OUT, Part, Pose, Stand};
use super::track::{D, U, W2, drawn};

/// The eggshell: lit, shade, its speckles.
const SHELL: [Rgb; 3] = [[250, 246, 220], [206, 198, 160], [92, 134, 0]];
/// How big the first baby, the second and the ones after are, against their parent.
const SIZE: [f64; 3] = [0.58, 0.66, 0.72];
/// Seconds it tumbles when it is thrown off, and beats until the egg is out.
const TUMBLE: f64 = 0.34;
const LAID: f64 = 0.55;
/// Seconds after the K.O. scene starts that the winner lays its last egg, and that it hatches.
pub(super) const LAST: [f64; 2] = [1.0, 2.6];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Run,
    Trip,
    Leap,
    Hang,
    Tug,
    Off,
    /// Into its parent's ribs.
    In,
    /// Beside its parent, which has won.
    Cheer,
}

/// A stretch of its life: from `from` to `to`, `t0` to `t1`.
#[derive(Clone, Copy, Debug)]
struct Seg {
    kind: Kind,
    from: W2,
    to: W2,
    t0: f64,
    t1: f64,
    home: bool,
    bone: bool,
}

/// One egg and what came out of it.
#[derive(Clone, Debug)]
pub(super) struct Hatch {
    at: W2,
    t0: f64,
    crack: f64,
    n: usize,
    beat: f64,
    segs: Vec<Seg>,
    /// Its nips, and the POP: when, where.
    nips: Vec<f64>,
    pop: Option<(f64, W2)>,
    /// Whether it hatches alive: its parent was when it was laid.
    green: bool,
    /// Laid after its parent has won: this one stays.
    last: bool,
}

/// Reads fighter `k`'s eggs.
pub(super) fn read(p: &PictureCtx, k: usize) -> Vec<Hatch> {
    let mut out: Vec<Hatch> = Vec::new();
    let mut green = false;
    let mine = |e: &&Event| e.who() == Some(k) && e.t <= p.t_ko;
    for e in p.rec.events.iter().filter(mine) {
        let t = e.t;
        if e.kind == "sx_alive" {
            green = true;
        }
        if e.kind == "sx_egg" {
            out.push(Hatch {
                at: [e.f(3), e.f(4)],
                t0: t,
                crack: e.f(5),
                n: e.i(6).max(0) as usize,
                beat: p.show.grid.beat,
                segs: Vec::new(),
                nips: Vec::new(),
                pop: None,
                green,
                last: false,
            });
            continue;
        }
        let Some(h) = out.last_mut() else { continue };
        let last = h.segs.last().copied();
        let here = last.map_or(h.at, |s| s.to);
        let home = last.is_some_and(|s| s.home);
        let bone = last.is_some_and(|s| s.bone);
        let mut add = |kind: Kind, from: W2, to: W2, t1: f64, home: bool, bone: bool| {
            h.segs.push(Seg {
                kind,
                from,
                to,
                t0: t,
                t1,
                home,
                bone,
            });
        };
        match e.kind.as_str() {
            "sx_pat" => add(Kind::Run, [e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7), home, bone),
            "sx_trip" => add(Kind::Trip, here, here, e.f(5), false, false),
            "sx_leap" => add(Kind::Leap, [e.f(3), e.f(4)], here, e.f(5), false, false),
            "sx_hang" => add(Kind::Hang, here, [e.f(3), e.f(4)], f64::INFINITY, false, false),
            "sx_tug" => add(Kind::Tug, here, [e.f(3), e.f(4)], e.f(5), false, false),
            "sx_shaken" => add(Kind::Off, [e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7), false, false),
            "sx_home" => {
                let b = e.i(3) != 0;
                add(Kind::Run, here, here, t, true, b);
            }
            "sx_in" => add(Kind::In, here, here, t + 0.24, true, bone),
            "sx_nip" => h.nips.push(t),
            "sx_pop" => h.pop = Some((t, [e.f(3), e.f(4)])),
            _ => {}
        }
    }
    let (t0, crack) = (p.t_hs + LAST[0], p.t_hs + LAST[1]);
    if k == p.win && crack + 2.0 < p.show.grid.t_glide {
        // it has won: one more egg, in front of its feet, and what comes out of it is alive
        let me = p.fighter(k, crack).p;
        let at = |right: f64, near: f64| -> W2 { std::array::from_fn(|i| me[i] + U[i] * right + D[i] * near) };
        let egg = at(0.95, 1.0);
        out.push(Hatch {
            at: egg,
            t0,
            crack,
            n: SIZE.len() - 1,
            beat: p.show.grid.beat,
            segs: vec![Seg {
                kind: Kind::Cheer,
                from: egg,
                to: at(1.45, 0.8),
                t0: crack,
                t1: crack + 0.3,
                home: false,
                bone: false,
            }],
            nips: Vec::new(),
            pop: None,
            green: true,
            last: true,
        });
    }
    out
}

/// A facing kept side-on enough to be read.
fn side_on(yaw: f64) -> f64 {
    let y = dmath::atan2(dmath::sin(yaw), dmath::cos(yaw));
    if dmath::cos(y) >= 0.0 {
        y.clamp(-0.7, 0.7)
    } else {
        PI + dmath::atan2(dmath::sin(y - PI), dmath::cos(y - PI)).clamp(-0.7, 0.7)
    }
}

fn toward(a: W2, b: W2) -> f64 {
    side_on(drawn(dmath::atan2(b[1] - a[1], b[0] - a[0])))
}

/// Which piece of the shell is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Whole,
    Hat,
    Cup,
}

/// The crack's height across the egg, -1 to 1 wide.
fn zigzag(x: f64) -> f64 {
    let v = (x * 2.4 + 0.3).rem_euclid(1.0);
    (if v < 0.5 { v } else { 1.0 - v }) * 0.5 - 0.12
}

/// An egg (or half of one) round `c`, `r` px high from its middle, turned `rot`, cracked as far as `crack` (0 to 1).
fn egg(cv: &mut Canvas, c: (f64, f64), r: f64, rot: f64, crack: f64, piece: Piece) {
    let (sn, cs) = (dmath::sin(rot), dmath::cos(rot));
    let m = r.ceil() as i32 + 2;
    let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
    let inside = |x: f64, y: f64| -> Option<(f64, f64)> {
        // in the egg's own frame, 1 its half height
        let (dx, dy) = (x - c.0, y - c.1);
        let (u, v) = ((dx * cs + dy * sn) / r, (-dx * sn + dy * cs) / r);
        let wide = 0.80 + 0.13 * v;
        let on = (u / wide) * (u / wide) + v * v <= 1.0;
        let cut = zigzag(u);
        let kept = match piece {
            Piece::Whole => true,
            Piece::Hat => v < cut,
            Piece::Cup => v > cut,
        };
        (on && kept).then_some((u, v))
    };
    for y in cy - m..=cy + m {
        for x in cx - m..=cx + m {
            let (fx, fy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            if let Some((u, v)) = inside(fx, fy) {
                let line = (v - zigzag(u)).abs() < 1.1 / r && u.abs() < crack * 0.95;
                let spot = vfx::noise3(u * 3.1 + 5.0, v * 3.1 + 9.0, 0.5) > 0.66;
                let col = if crack > 0.0 && piece == Piece::Whole && line {
                    OUT
                } else if spot {
                    SHELL[2]
                } else if u * cs + v * 0.6 > 0.32 {
                    SHELL[1]
                } else {
                    SHELL[0]
                };
                cv.put(x, y, col);
            } else if [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                .iter()
                .any(|d| inside(fx + d.0, fy + d.1).is_some())
            {
                cv.put(x, y, OUT);
            }
        }
    }
}

impl Hatch {
    fn seg(&self, t: f64) -> Option<&Seg> {
        self.segs.iter().rev().find(|s| s.t0 <= t)
    }

    fn size(&self) -> f64 {
        SIZE[self.n.min(SIZE.len() - 1)]
    }

    /// Whether it is over and drawn no more.
    fn gone(&self, t: f64, t_hs: f64) -> bool {
        t < self.t0 || !self.last && t >= t_hs + 1.2 || self.seg(t).is_some_and(|s| s.kind == Kind::In && t >= s.t1)
    }

    /// Where it stands at `t` and how high it is off the floor, with the enemy at `foe` and its parent at `me`.
    fn place(&self, t: f64, me: W2, foe: W2) -> Option<(W2, f64)> {
        let s = self.seg(t)?;
        let u = ((t - s.t0) / (s.t1 - s.t0).max(1e-3)).clamp(0.0, 1.0);
        Some(match s.kind {
            Kind::Run => (lerp2(s.from, s.to, u), 0.16 * dmath::sin(PI * u)),
            Kind::Trip => (s.from, 0.0),
            // out it jumps, and on the spot on every beat
            Kind::Cheer => {
                let b = (t / self.beat).rem_euclid(1.0);
                let hop = if u < 1.0 {
                    0.7 * u * (1.0 - u) * 4.0
                } else {
                    0.30 * 4.0 * b * (1.0 - b)
                };
                (lerp2(s.from, s.to, u), hop)
            }
            Kind::Leap => {
                let gap = [foe[0] - s.from[0], foe[1] - s.from[1]];
                let l = (gap[0] * gap[0] + gap[1] * gap[1]).sqrt().max(1e-6);
                let to = [foe[0] - gap[0] / l * 0.9, foe[1] - gap[1] / l * 0.9];
                (lerp2(s.from, to, u), 0.5 * u + 0.9 * 4.0 * u * (1.0 - u))
            }
            Kind::Hang | Kind::Tug => (foe, 0.0),
            Kind::Off => {
                let v = ((t - s.t0) / TUMBLE).min(1.0);
                (lerp2(s.from, s.to, v), 0.7 * (1.0 - v) + 0.9 * 4.0 * v * (1.0 - v))
            }
            Kind::In => (
                lerp2(s.from, me, ease(u)),
                lerp(0.0, 1.0, u) + 0.8 * 4.0 * u * (1.0 - u),
            ),
        })
    }

    pub fn floor(&self, cam: &Cam, t: f64, t_hs: f64, me: W2, foe: W2, arr: &mut Img<f32>) {
        if self.gone(t, t_hs) {
            return;
        }
        let dark = [10.0, 6.0, 16.0];
        if t < self.crack {
            let up = ease((t - self.t0) / self.beat - LAID + 0.3);
            layer_blend(arr, &[floor_disc(cam, self.at, 0.34 * up)], dark, 0.35, None);
        } else if let Some((q, _)) = self.place(t, me, foe)
            && self.seg(t).is_some_and(|s| !matches!(s.kind, Kind::Hang | Kind::Tug))
        {
            layer_blend(arr, &[floor_disc(cam, q, 0.55 * self.size())], dark, 0.35, None);
        }
    }

    /// Its things to draw at `f.t`: fighter `k`'s egg, chips, baby.
    pub fn items(&self, f: &FrameCtx<'_>, k: usize, t_hs: f64) -> Vec<Prop> {
        let (t, cam) = (f.t, f.cam);
        let mut out = Vec::new();
        if self.gone(t, t_hs) {
            return out;
        }
        let sc = rig_scale(cam, self.at) * self.size() / 0.52;
        let r = 11.5 * sc;
        let depth = |q: W2, h: f64| vfx::at(cam, q[0], q[1], h).z;
        if t < self.crack {
            // it drops out, settles, and rocks harder and harder
            let b = (t - self.t0) / self.beat - LAID;
            if b < 0.0 {
                return out;
            }
            let u = (b / 0.35).min(1.0);
            let hop = if u < 1.0 { 0.5 * (1.0 - u) } else { 0.0 };
            let life = ((b - 0.6) / 1.7).clamp(0.0, 1.0);
            let kick = dmath::sin(b * TAU * 2.0) * (0.10 + 0.24 * life) * f64::from(b > 0.6);
            let base = screen(cam, self.at, hop);
            // rolling on its round end
            let c = (base.0 + kick * r * 0.8, base.1 - r * (0.94 - 0.2 * kick * kick));
            let mut cv = Canvas::round(c, 30, 34);
            let fat = r * (1.0 + 0.16 * dmath::sin(PI * u) * f64::from(u < 1.0));
            egg(&mut cv, c, fat, kick, ((b - 1.0) / 1.3).clamp(0.0, 1.0), Piece::Whole);
            out.push(Prop::new(cv, depth(self.at, 0.2)));
            return out;
        }
        let age = t - self.crack;
        let base = screen(cam, self.at, 0.0);
        if age < 1.6 && (age < 1.1 || (age * 12.0) as i64 % 2 == 0) {
            // the cup stays where it was
            let c = (base.0, base.1 - r * 0.9);
            let mut cv = Canvas::round(c, 30, 34);
            egg(&mut cv, c, r, 0.0, 0.0, Piece::Cup);
            out.push(Prop::new(cv, depth(self.at, 0.0) + 0.02));
        }
        if age < 0.5 {
            let mut cv = Canvas::round(base, 60, 60);
            for i in 0..9 {
                let q = |n: u64| rnd(seed(self.crack) + i, n);
                let a = PI * (0.1 + 0.8 * q(0));
                let v = 60.0 + 70.0 * q(1);
                let x = base.0 + dmath::cos(a) * v * age * sc;
                let y = base.1 - r - dmath::sin(a) * v * age * sc * 1.4 + 260.0 * age * age * sc;
                let w = 1.6 + 1.4 * q(2);
                let turn = age * 14.0 * (q(3) - 0.5);
                let tri: Vec<(f64, f64)> = (0..3)
                    .map(|j| {
                        let b = turn + TAU * f64::from(j) / 3.0;
                        (x + w * dmath::cos(b), y + w * dmath::sin(b))
                    })
                    .collect();
                cv.poly(&tri, SHELL[(i % 2) as usize], Some(OUT));
            }
            out.push(Prop::new(cv, depth(self.at, 0.6) - 0.2));
        }
        if let Some((tp, q)) = self.pop {
            let c = screen(cam, q, 0.0);
            out.extend(slam(
                (c.0, c.1 + 30.0),
                "POP!",
                5,
                [255, 255, 180],
                [255, 150, 28],
                t,
                tp,
                0.6,
            ));
        }
        out.extend(self.baby(f, k));
        out
    }

    /// The baby itself.
    fn baby(&self, f: &FrameCtx<'_>, k: usize) -> Vec<Prop> {
        let (t, cam) = (f.t, f.cam);
        let (me, them) = (f.fs[k].p, &f.fs[1 - k]);
        let foe = them.p;
        let mut out = Vec::new();
        let (Some(s), Some((q, h))) = (self.seg(t).copied(), self.place(t, me, foe)) else {
            return out;
        };
        let ph = t / self.beat;
        let u = ((t - s.t0) / (s.t1 - s.t0).max(1e-3)).clamp(0.0, 1.0);
        let mut size = rig_scale(cam, q) * self.size();
        let mut st = Stand::new();
        st.big = 1.32;
        st.bones = 3.0;
        st.skin = [f64::from(u8::from(self.green)); 6];
        // legs going round, `on` of the way through a step
        let legs = |st: &mut Stand, a: f64, yaw: f64, up: f64| {
            for j in 0..2 {
                let b = a + PI * j as f64;
                let v = rig::yawed(
                    [-0.46 + 0.42 * dmath::cos(b), if j == 0 { 0.17 } else { -0.17 }, 0.0],
                    yaw,
                );
                st.feet[j] = [v[0], v[1], -0.94 + up * dmath::sin(b).max(0.0)];
            }
        };
        let mut yaw;
        let mut rim: Option<(f64, f64)> = None;
        let mut spin = 0.0;
        let mut dizzy = false;
        let mut z = vfx::at(cam, q[0], q[1], 0.3).z;
        st.pose = Pose { jaw: 24.0, ..IDLE };
        match s.kind {
            Kind::Run => {
                let to = if s.home { me } else { foe };
                yaw = toward(q, to);
                let still = t >= s.t1 + 0.05;
                let step = (s.t0 / (0.25 * self.beat)).round();
                legs(
                    &mut st,
                    if still { 1.6 } else { (step + u) * PI },
                    yaw,
                    if still { 0.0 } else { 0.4 },
                );
                st.pose = Pose {
                    pitch: -10.0,
                    neck: [30.0, 45.0, 5.0],
                    skull: [4.0 + 8.0 * dmath::sin(ph * TAU * 2.0), 0.0],
                    jaw: if s.home { 6.0 } else { 34.0 },
                    arm: [10.0 + 50.0 * dmath::sin(ph * TAU * 4.0), 60.0],
                    elbow: 0.14,
                    tail: [26.0, 4.0, 16.0 * dmath::sin(ph * TAU * 2.0), 4.0],
                    ..IDLE
                };
            }
            Kind::Trip => {
                yaw = toward(q, foe);
                legs(&mut st, 0.6 + 0.5 * dmath::sin(t * 30.0) * f64::from(u > 0.4), yaw, 0.5);
                let down = ease(u / 0.18) * (1.0 - ease((u - 0.72) / 0.28));
                st.pose = IDLE.to(&ps::CHIN, down);
            }
            Kind::Cheer => {
                yaw = 0.35;
                legs(&mut st, 1.6, yaw, 0.0);
                // its first ROAR, and one on every other beat
                let b = ((t - s.t0) / self.beat).rem_euclid(2.0);
                let call = ease(b / 0.2) * (1.0 - ease((b - 0.7) / 0.4));
                let arms = dmath::sin(ph * TAU * 2.0);
                let calm = Pose {
                    arm: [20.0 + 60.0 * arms, 60.0],
                    tail: [10.0, 4.0, 14.0 * dmath::sin(ph * TAU), 4.0],
                    ..IDLE
                };
                st.pose = calm.to(&ps::ROAR, call);
            }
            Kind::Leap => {
                yaw = toward(s.from, foe);
                legs(&mut st, 0.8, yaw, 0.3);
                st.pose = Pose {
                    pitch: 14.0,
                    ..ps::LEAP
                };
                z = vfx::at(cam, foe[0], foe[1], R).z - 0.1;
            }
            Kind::Hang | Kind::Tug => {
                // its teeth in the rim, the rest of it a flag
                let a = if s.kind == Kind::Tug {
                    [s.to[0] * R, s.to[1] * R]
                } else {
                    s.to
                };
                yaw = side_on(drawn(dmath::atan2(-a[1], -a[0])));
                rim = Some(screen(cam, [foe[0] + a[0] * 0.92, foe[1] + a[1] * 0.92], R + them.lift));
                let near = a[0] * D[0] + a[1] * D[1] >= -0.15;
                z = vfx::at(cam, foe[0], foe[1], them.paint_h.unwrap_or(R + them.lift)).z
                    + if near { -0.12 } else { 0.12 };
                let bit = self.nips.iter().rev().find(|x| **x <= t).map_or(9.0, |x| t - x);
                let shake = dmath::exp(-bit / 0.16);
                if s.kind == Kind::Tug {
                    let v = (t - s.t0) / self.beat;
                    legs(&mut st, t * 26.0, yaw, 0.3);
                    st.pose = Pose {
                        pitch: 20.0 + 14.0 * dmath::sin(v * TAU),
                        neck: [16.0, 6.0, 0.0],
                        skull: [0.0, 0.0],
                        jaw: 4.0,
                        arm: [30.0, 70.0],
                        ..ps::ROPE
                    };
                } else {
                    let wave = dmath::sin(ph * PI);
                    legs(&mut st, t * 15.0, yaw, 0.35);
                    st.pose = Pose {
                        pitch: 34.0 + 16.0 * wave + 26.0 * shake,
                        neck: [10.0 + 8.0 * wave, 4.0, 0.0],
                        skull: [6.0, 0.0],
                        jaw: 4.0 + 26.0 * (bit - 0.30).clamp(0.0, 0.12) / 0.12 * f64::from(bit > 0.3 && bit < 0.5),
                        arm: [60.0 * dmath::sin(ph * TAU * 2.0), 60.0],
                        elbow: 0.14,
                        tail: [-6.0 - 18.0 * wave, -8.0, 0.0, 0.0],
                        ..IDLE
                    };
                }
            }
            Kind::Off => {
                yaw = toward(q, foe);
                let v = (t - s.t0) / TUMBLE;
                if v < 1.0 {
                    spin = v;
                    legs(&mut st, 2.0 + 9.0 * v, yaw, 0.3);
                    st.pose = ps::TRIP;
                } else {
                    dizzy = true;
                    st.pose = Pose {
                        skull: [10.0 * dmath::sin(ph * TAU), 20.0 * dmath::cos(ph * TAU)],
                        jaw: 20.0,
                        ..ps::SIT
                    };
                }
            }
            Kind::In => {
                yaw = toward(s.from, me);
                legs(&mut st, 0.8, yaw, 0.3);
                st.pose = ps::LEAP;
                size *= 1.0 - 0.45 * u;
                z = vfx::at(cam, me[0], me[1], R).z + if u > 0.6 { 0.1 } else { -0.2 };
            }
        }
        if s.kind == Kind::Run && s.home {
            yaw = side_on(yaw);
        }
        st.yaw = yaw;
        st.skull_yaw = yaw + rig::rad(st.pose.skull[1]);
        st.tail_yaw = [yaw + PI; rig::TAIL_MAX];
        let b = Built::new(&st, size);
        // from the floor up to its middle
        let foot = screen(cam, q, h);
        let mut c = (foot.0, foot.1 - 0.80 * rig::P * size);
        if let Some(e) = rim {
            let (m, _) = rig::px(b.mouth, size);
            c = (e.0 - m.0, e.1 - m.1);
        }
        let mut cv = Canvas::round(c, 58, 58);
        b.draw(&mut cv, c, Part::Body, Some(true), t);
        b.draw(&mut cv, c, Part::Tail, None, t);
        b.draw(&mut cv, c, Part::Body, Some(false), t);
        b.draw(&mut cv, c, Part::Head, None, t);
        let (mouth, _) = rig::px(b.mouth, size);
        if s.bone && s.kind == Kind::Run {
            let m = (c.0 + mouth.0, c.1 + mouth.1);
            dog_bone(&mut cv, m, 5.0, 0.25 * dmath::sin(ph * TAU * 2.0), 0.85);
        }
        if s.kind != Kind::In {
            // the hat, on the back of its skull; it slips over its eyes when it falls
            let (n, _) = rig::px(b.neck, size);
            let (e, _) = rig::px(b.snout, size);
            let slip = if s.kind == Kind::Trip { 0.5 } else { 0.24 };
            let lift = 0.40 * rig::P * size * st.big;
            let hat = (c.0 + lerp(n.0, e.0, slip), c.1 + lerp(n.1, e.1, slip) - lift);
            let lean = 0.16 * dmath::sin(ph * TAU) + if e.0 > n.0 { -0.2 } else { 0.2 };
            egg(
                &mut cv,
                (hat.0, hat.1 + 1.5),
                9.0 * size / 0.44 * 0.9,
                lean,
                0.0,
                Piece::Hat,
            );
        }
        if spin > 0.0 {
            // over and over it goes: a quarter turn at a time
            cv.turn((spin * 6.0) as i32 % 4, c);
        }
        if s.kind == Kind::Run && u < 0.9 && h > 0.0 {
            let mut dust = Canvas::round(foot, 16, 12);
            let back = screen(cam, s.from, 0.05);
            puff(&mut dust, back, 2.6, 0.3 + 0.7 * u, [[238, 226, 206], [196, 176, 158]]);
            out.push(Prop::new(dust, z + 0.1));
        }
        if dizzy {
            for i in 0..3 {
                let a = t * 6.0 + TAU * f64::from(i) / 3.0;
                let at = (
                    c.0 + dmath::cos(a) * 12.0,
                    c.1 - 0.75 * rig::P * size - 5.0 + dmath::sin(a) * 4.0,
                );
                super::props::star(&mut cv, at, 3.2, 5, a, [255, 224, 90]);
            }
        }
        out.push(Prop::new(cv, z));
        out
    }

    /// How the enemy is pulled out of shape at `t`: wider, flatter.
    pub fn stretch(&self, t: f64) -> Option<f64> {
        let s = self.seg(t).filter(|s| s.kind == Kind::Tug)?;
        let u = ((t - s.t0) / (s.t1 - s.t0)).clamp(0.0, 1.0);
        Some(0.06 + 0.16 * u)
    }
}
