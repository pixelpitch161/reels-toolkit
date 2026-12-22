//! MIND THE GLASS in the picture: two stagehands with a big pane where nobody wants one, the crash, two more with a bigger
//! pane, the ropes stretched like a sling, the crash back through that one, and one last man with a very small pane.
//!
//! The panes are the board tool's, one sees through them, with a big whitewash cross on them as real ones have; they break
//! into the triangles they are made of, the middle ones flying farthest.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold::px;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::scene::to_world;

use super::bits::{ease, ease_out, lerp, lerp2, rnd, vfx};
use super::flat::{Art, Board, INK, P2, Paint, across, draw, quad};
use super::men::{self, Pose};
use super::nums::glass::{AGAIN, ASIDE, CRASH2, DASH, END, PANE, PANE2, ROPE, STAND, TINK, TWANG};

/// How tall the two panes are, how high the men carry them, how thick they are.
const TALL: [f64; 2] = [1.95, 2.35];
const CARRY: f64 = 0.28;
const THICK: f64 = 0.06;
/// Seconds the men take to come up out of the floor, and to jump back into it.
const RISE: f64 = 0.17;
/// How far they lean the pane back.
const LEAN: f64 = 14.0;
/// How far the ropes give when the enemy is pressed into them, and pressed again.
const GIVE: [f64; 2] = [0.5, 0.78];
/// The neckerchiefs of the five men.
const SCARVES: [V3; 5] = [
    [226.0, 58.0, 48.0],
    [40.0, 120.0, 214.0],
    [240.0, 168.0, 32.0],
    [150.0, 70.0, 190.0],
    [30.0, 160.0, 110.0],
];
const PALE: V3 = [206.0, 238.0, 246.0];

/// One MIND THE GLASS of the fight.
#[derive(Clone, Debug, Default)]
struct Act {
    t0: f64,
    /// The run's way.
    w: P2,
    /// Where the first pane is (along the run, across it), as the men follow the enemy.
    pane: Vec<(f64, P2)>,
    /// When the second pair comes, and where they stand.
    pane2: Option<(f64, P2)>,
    /// The two crashes.
    crash: [Option<f64>; 2],
    rope: Option<f64>,
    /// Where the enemy meets the ropes.
    at: P2,
    twang: Option<f64>,
    tink: Option<f64>,
    /// Over: when, and whether it was broken off.
    end: Option<(f64, bool)>,
    seed: u64,
}

/// The specials of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Glass {
    all: Vec<Act>,
    beat: f64,
}

/// What a painter item of it draws.
pub(super) enum Part {
    Man(usize),
    Pane(usize),
    Tiny,
}

impl Glass {
    pub(super) fn new(beat: f64) -> Glass {
        Glass { all: Vec::new(), beat }
    }

    pub(super) fn read(&mut self, e: &Event) {
        let t = e.t;
        if e.kind == "cg_start" {
            self.all.push(Act {
                t0: t,
                w: [e.f(3), e.f(4)],
                pane: vec![(t, [e.f(5), e.f(6)])],
                seed: self.all.len() as u64 * 101 + 7,
                ..Act::default()
            });
            return;
        }
        let Some(a) = self.all.last_mut() else {
            return;
        };
        match e.kind.as_str() {
            "cg_pane" if a.rope.is_some() => a.pane2 = Some((t, [e.f(3), e.f(4)])),
            "cg_pane" => a.pane.push((t, [e.f(3), e.f(4)])),
            "cg_crash" => a.crash[(e.i(3) - 1).clamp(0, 1) as usize] = Some(t),
            "cg_rope" => {
                a.rope = Some(t);
                a.at = [e.f(3), e.f(4)];
            }
            "cg_twang" => a.twang = Some(t),
            "cg_tink" => a.tink = Some(t),
            "cg_break" if a.end.is_none() => a.end = Some((t, true)),
            "cg_end" => a.end = Some((t, false)),
            _ => {}
        }
    }

    fn act(&self, t: f64) -> Option<&Act> {
        let a = self.all.iter().rev().find(|a| a.t0 <= t)?;
        a.end.is_none_or(|(e, _)| t < e + 0.8).then_some(a)
    }

    /// The ball's place while it is pressed into the ropes: pushed out with them.
    pub(super) fn state(&self, own: bool, st: &mut BallState, t: f64) {
        let Some(a) = self.act(t) else {
            return;
        };
        let Some((push, side)) = a.press(t, self.beat) else {
            return;
        };
        let k = if own { side } else { 1.0 };
        st.p = [st.p[0] + a.w[0] * push * k, st.p[1] + a.w[1] * push * k];
    }

    /// How far the rope of the side facing `out` gives, and where the enemy lies in it.
    pub(super) fn give(&self, t: f64, out: P2) -> Option<(f64, P2)> {
        let a = self.act(t)?;
        if a.w[0] * out[0] + a.w[1] * out[1] < 0.9 {
            return None;
        }
        a.press(t, self.beat).map(|x| (x.0, a.at))
    }

    /// The things to paint at `t`: how far from the camera, and what.
    pub(super) fn items(&self, f: &FrameCtx<'_>) -> Vec<(f64, Part)> {
        let mut out = Vec::new();
        let Some(a) = self.act(f.t) else {
            return out;
        };
        let deep = |p: P2| f.cam.depth(&[to_world(p[0], p[1], 0.6)])[0];
        for i in 0..4 {
            if let Some(m) = a.man(i, f.t, self.beat) {
                out.push((deep(m.at), Part::Man(i)));
            }
        }
        for n in 0..2 {
            if a.pane_up(n, f.t, self.beat) {
                // (last: what is behind it shows through)
                out.push((-0.5, Part::Pane(n)));
            }
        }
        if let Some(m) = a.tiny(f.t, self.beat) {
            out.push((deep(m.at), Part::Tiny));
        }
        out
    }

    pub(super) fn draw(&self, part: &Part, own: P2, f: &FrameCtx<'_>, fr: &mut Frame) {
        let t = f.t;
        let Some(a) = self.act(t) else {
            return;
        };
        match *part {
            Part::Man(i) => {
                if let Some(m) = a.man(i, t, self.beat) {
                    let p = a.pose(i, &m, t, self.beat, own, f);
                    men::man(fr, f, m.at, m.h, i % 2 == 1, SCARVES[i], &p, 1.0);
                }
            }
            Part::Pane(n) => a.draw_pane(n, t, self.beat, f, fr),
            Part::Tiny => {
                if let Some(m) = a.tiny(t, self.beat) {
                    a.draw_tiny(&m, t, self.beat, f, fr);
                }
            }
        }
    }

    /// Their shadows, and the light the panes throw.
    pub(super) fn canvas(&self, ic: &mut [V3], c: &CanvasCtx<'_>) {
        use bf_picture::bold::floor;
        let Some(a) = self.act(c.t) else {
            return;
        };
        for i in 0..4 {
            if let Some(m) = a.man(i, c.t, self.beat)
                && m.h > -0.6
                && m.at[0].abs().max(m.at[1].abs()) < 3.3
            {
                floor::shade(ic, c, m.at[0], m.at[1], 0.42, 0.6);
            }
        }
        for n in 0..2 {
            if a.pane_up(n, c.t, self.beat) && a.crash[n].is_none_or(|x| c.t < x) {
                let (m, half) = (a.middle(n, c.t, self.beat), [PANE, PANE2][n]);
                let e = across(a.w);
                let end = |k: f64| [m[0] + e[0] * half * k, m[1] + e[1] * half * k];
                floor::lane(ic, c, end(-1.0), end(1.0), 0.09, [0.9, 1.1, 1.2], 0.55);
            }
        }
        if let Some(m) = a.tiny(c.t, self.beat)
            && m.h > -0.6
        {
            floor::shade(ic, c, m.at[0], m.at[1], 0.42, 0.6);
        }
    }

    /// The broken glass, over everything.
    pub(super) fn over(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        let Some(a) = self.act(f.t) else {
            return;
        };
        for n in 0..2 {
            if let Some(tc) = a.crash[n] {
                a.shatter(n, f.t - tc, self.beat, f, arr, depth);
            }
        }
        if let Some(tk) = a.tink {
            a.tinkle(f.t - tk, self.beat, f, arr, depth);
        }
    }
}

/// Where a man is, and how high above the floor (below it while he comes up).
struct Man {
    at: P2,
    h: f64,
    /// How long he has been running away.
    away: Option<f64>,
    walking: bool,
}

impl Act {
    /// How far the enemy (and by how much of that the cimbasso) is pressed out over the ropes.
    fn press(&self, t: f64, beat: f64) -> Option<(f64, f64)> {
        let tr = self.rope?;
        if t < tr || self.end.is_some_and(|(e, broke)| broke && t >= e) {
            return None;
        }
        let b = (t - tr) / beat + ROPE;
        if let Some(tw) = self.twang
            && t >= tw
        {
            let x = (t - tw) / (0.14 * beat);
            return (x < 1.0).then_some((GIVE[1] * (1.0 - x * x), 0.0));
        }
        let first =
            GIVE[0] * ease_out((b - ROPE) / 0.45) + 0.1 * dmath::sin((b - ROPE) * 9.0) * dmath::exp(-(b - ROPE) * 2.2);
        let push = lerp(first, GIVE[1], ease_out((b - AGAIN + 0.12) / 0.2));
        // the cimbasso lets go before the ropes do
        let side = 1.0 - ease((b - ASIDE) / (TWANG - ASIDE - 0.05));
        Some((push, side))
    }

    fn place(&self, q: P2) -> P2 {
        let s = across(self.w);
        [self.w[0] * q[0] + s[0] * q[1], self.w[1] * q[0] + s[1] * q[1]]
    }

    /// When a pair comes up.
    fn comes(&self, n: usize) -> Option<f64> {
        if n == 0 { Some(self.t0) } else { self.pane2.map(|p| p.0) }
    }

    /// Where the pane's middle is, along the run and across it.
    fn spot(&self, n: usize, t: f64, beat: f64) -> P2 {
        let stop = self.crash[n].unwrap_or(f64::INFINITY);
        let t = t.min(stop);
        let (t0, q) = if n == 0 {
            // (between two of the engine's words, a straight walk)
            let i = self.pane.partition_point(|p| p.0 <= t).max(1);
            let a = self.pane[i - 1];
            let q = self
                .pane
                .get(i)
                .filter(|b| b.0 - a.0 < 0.6 * beat)
                .map_or(a.1, |b| lerp2(a.1, b.1, ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)));
            (self.t0, q)
        } else {
            self.pane2.unwrap_or((self.t0, [0.0; 2]))
        };
        // they come in sideways, from the ring's open side
        let from = if q[1] > 0.0 { -1.25 } else { 1.25 };
        let x = 1.0 - ease((t - t0) / (1.25 * beat));
        [q[0], q[1] + from * x]
    }

    /// The same in the ring.
    fn middle(&self, n: usize, t: f64, beat: f64) -> P2 {
        self.place(self.spot(n, t, beat))
    }

    /// When a pair takes fright and leaves: a beat after its crash, or as the special is broken off.
    fn flees(&self, n: usize, beat: f64) -> f64 {
        let own = self.crash[n].map_or(f64::INFINITY, |c| c + 1.15 * beat);
        self.end.map_or(own, |(e, _)| own.min(e))
    }

    fn pane_up(&self, n: usize, t: f64, beat: f64) -> bool {
        self.comes(n).is_some_and(|c| t >= c) && t < self.flees(n, beat) + 0.08
    }

    /// Man `i`: 0 and 1 carry the first pane, 2 and 3 the second.
    fn man(&self, i: usize, t: f64, beat: f64) -> Option<Man> {
        let n = i / 2;
        let t0 = self.comes(n)?;
        if t < t0 {
            return None;
        }
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let half = [PANE, PANE2][n] + 0.26;
        let q = self.spot(n, t, beat);
        let mut at = [q[0], q[1] + side * half];
        let mut h = -2.6 * (1.0 - ease_out((t - t0) / RISE));
        let walking = t < t0 + 1.25 * beat || (n == 0 && self.crash[0].is_none() && self.moves(t, beat));
        let gone = self.flees(n, beat);
        let mut away = None;
        if t >= gone {
            // off over the ropes, legs first
            let x = (t - gone) / (0.95 * beat);
            if x >= 1.0 {
                return None;
            }
            let go = x * x * 3.4 + 0.3 * x;
            at[1] += side * go;
            let over = ((x - 0.35) / 0.65).max(0.0);
            h = 4.4 * over * (1.0 - 1.12 * over);
            away = Some(t - gone);
        }
        Some(Man {
            at: self.place(at),
            h,
            away,
            walking,
        })
    }

    /// Whether the first pair has to shuffle after the enemy.
    fn moves(&self, t: f64, beat: f64) -> bool {
        let (a, b) = (self.spot(0, t - 0.05, beat), self.spot(0, t + 0.05, beat));
        dmath::hypot(a[0] - b[0], a[1] - b[1]) > 0.06
    }

    fn pose(&self, i: usize, m: &Man, t: f64, beat: f64, own: P2, f: &FrameCtx<'_>) -> Pose {
        let n = i / 2;
        let ring = |p: P2, h: f64| {
            let c = f.cam.to_cam(&[to_world(p[0], p[1], h)]);
            f.cam.proj(&c)[0]
        };
        let foot = ring(m.at, m.h);
        let k = f.cam.f / f.cam.depth(&[to_world(m.at[0], m.at[1], 0.0)])[0] / 36.0;
        let rel = |s: (f64, f64)| ((s.0 - foot.0) / k, (foot.1 - s.1) / k);
        let toward = |p: P2| ((ring(p, 0.6).0 - foot.0) / 60.0).clamp(-1.0, 1.0);
        let mut pose = Pose {
            step: m.walking.then_some(t * 24.0 + i as f64),
            ..Pose::default()
        };
        let crash = self.crash[n];
        if let Some(age) = m.away {
            // arms in the air
            let w = 3.0 * dmath::sin(age * 40.0);
            pose.hands = [(-9.0 + w, 46.0 - w), (9.0 + w, 46.0 + w)];
            pose.step = Some(t * 46.0);
            pose.scared = true;
            pose.look = (if i.is_multiple_of(2) { -1.0 } else { 1.0 }, 0.0);
            pose.lean = 7.0 * pose.look.0;
            pose.cap = 5.0;
            return pose;
        }
        // his hands are on the edge of the glass
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let b = self.board(n, t, beat);
        let hold = |v: f64| {
            let w = b.at(side * [PANE, PANE2][n], v, 0.0);
            let c = f.cam.to_cam(&[w]);
            rel(f.cam.proj(&c)[0])
        };
        pose.hands = [hold(0.5), hold(1.15)];
        let first = if n == 0 {
            self.t0 + STAND * beat
        } else {
            self.t0 + AGAIN * beat
        };
        let foe = f.fs.iter().find(|s| s.p != own).map_or(own, |s| s.p);
        if let Some(tc) = crash
            && t >= tc
        {
            // it is gone, and his hands are still up; then he looks at his friend
            let age = (t - tc) / beat;
            pose.scared = true;
            pose.cap = 13.0 * 4.0 * (age / 0.6).min(1.0) * (1.0 - (age / 0.6).min(1.0));
            pose.look = if age < 0.55 { (0.0, 0.0) } else { (-side, 0.0) };
        } else if t >= first {
            // they stand; they look at the cimbasso
            let on = if n == 0 { own } else { foe };
            pose.look = (toward(on), -0.4);
            let near = if n == 0 {
                self.t0 + DASH * beat
            } else {
                self.t0 + ASIDE * beat
            };
            pose.scared = t >= near;
            pose.cap = if pose.scared {
                4.0 * ease_out((t - near) / 0.08)
            } else {
                0.0
            };
            pose.lean = if pose.scared { -4.0 * toward(on) } else { 0.0 };
        } else {
            pose.look = (-side * 0.8, 0.0);
        }
        pose
    }

    fn board(&self, n: usize, t: f64, beat: f64) -> Board {
        let m = self.middle(n, t, beat);
        let t0 = self.comes(n).unwrap_or(self.t0);
        let up = ease_out((t - t0) / RISE);
        // set down for the stand, and trembling when it sees what is coming
        let (stand, sees) = if n == 0 { (STAND, DASH) } else { (AGAIN, ASIDE) };
        let b = (t - self.t0) / beat;
        let held = CARRY * (1.0 - ease((b - stand + 0.35) / 0.25)) + 0.03;
        let bob = if b < stand {
            0.05 * dmath::sin(t * 24.0).abs()
        } else {
            0.0
        };
        let shiver = if b > sees { 2.2 * dmath::sin(t * 90.0) } else { 0.0 };
        let y = held + bob - (TALL[n] + CARRY) * (1.0 - up);
        // it leans away from the camera
        let lean = if self.w[0] + self.w[1] < 0.0 { LEAN } else { -LEAN };
        Board::falling(m, y, self.w, lean + shiver, THICK)
    }

    fn draw_pane(&self, n: usize, t: f64, beat: f64, f: &FrameCtx<'_>, fr: &mut Frame) {
        let (half, tall) = ([PANE, PANE2][n], TALL[n]);
        let art = pane(half, tall);
        let b = self.board(n, t, beat);
        let seed = self.seed + n as u64;
        let mut p = Paint::new(&art, &art);
        p.edge = [150.0, 200.0, 210.0];
        p.floor = t < self.comes(n).unwrap_or(self.t0) + RISE;
        let crash = self.crash[n];
        // only what their hands hold is left of it
        let jag = |a: f64, v: f64| {
            let i = (v * 5.0).floor();
            let x = v * 5.0 - i;
            let r = |j: f64| 0.1 + 0.3 * rnd(seed * 7 + 1, (j + 40.0) as u64 + if a > 0.0 { 50 } else { 0 });
            a.abs() < half - lerp(r(i), r(i + 1.0), x)
        };
        if crash.is_some_and(|c| t >= c) {
            p.gone = Some(&jag);
        }
        draw(fr, f, &b, &p);
    }

    /// The glass flying, `age` seconds after crash `n`.
    fn shatter(&self, n: usize, age: f64, beat: f64, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        if !(0.0..1.7).contains(&age) {
            return;
        }
        let Some(tc) = self.crash[n] else {
            return;
        };
        let (half, tall) = ([PANE, PANE2][n], TALL[n]);
        let b = self.board(n, tc, beat);
        let way = if n == 0 { 1.0 } else { -1.0 };
        let go = to_world(self.w[0] * way, self.w[1] * way, 0.0);
        let (nx, ny) = (7usize, 4usize);
        let seed = self.seed * 13 + n as u64 * 7;
        let corner = |i: usize, j: usize| {
            let r = |m: u64| rnd(seed, (j * 16 + i) as u64 * 4 + m) - 0.5;
            let jx = if i == 0 || i == nx { 0.0 } else { 0.8 * r(0) };
            let jy = if j == 0 || j == ny { 0.0 } else { 0.8 * r(1) };
            [
                -half + 2.0 * half * (i as f64 + jx) / nx as f64,
                tall * (j as f64 + jy) / ny as f64,
            ]
        };
        for j in 0..ny {
            for i in 0..nx {
                let c = [corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1)];
                for (h, tri) in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]].into_iter().enumerate() {
                    let id = ((j * 16 + i) * 2 + h) as u64;
                    let m = [
                        (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0,
                        (tri[0][1] + tri[1][1] + tri[2][1]) / 3.0,
                    ];
                    let far = dmath::hypot(m[0], m[1] - 0.75);
                    let push = 0.5 + 5.2 * dmath::exp(-far * far / 0.8) * (0.7 + 0.6 * rnd(seed, id + 700));
                    let out = 1.7 * dmath::exp(-far / 1.6);
                    let up = 1.0 + 3.0 * dmath::exp(-far * far / 1.2) + 1.2 * rnd(seed, id + 900);
                    // where its middle is
                    let g = 10.0;
                    let from = b.at(m[0], m[1], 0.0);
                    let land = (up + (up * up + 2.0 * g * from[1].max(0.0)).sqrt()) / g;
                    let air = age.min(land);
                    let lies = age - land;
                    if lies > 0.4 {
                        continue;
                    }
                    let a = 1.0 - (lies / 0.4).max(0.0);
                    let slide =
                        push * air * (1.0 - 0.18 * air) + if lies > 0.0 { 0.35 * ease_out(lies / 0.4) } else { 0.0 };
                    let mid = [
                        from[0] + go[0] * slide + b.a[0] * m[0] * out * air,
                        (from[1] + up * air - 0.5 * g * air * air).max(0.02),
                        from[2] + go[2] * slide + b.a[2] * m[0] * out * air,
                    ];
                    // it turns about its own axis as it flies, and lies flat at last
                    let spin = air * (5.0 + 9.0 * rnd(seed, id + 300)) * if id.is_multiple_of(2) { 1.0 } else { -1.0 };
                    let (s1, c1) = (dmath::sin(spin), dmath::cos(spin));
                    let far_in = air / land;
                    let flat = ease(far_in * far_in * far_in);
                    let pts: Vec<V3> = tri
                        .iter()
                        .map(|q| {
                            let (da, dv) = (q[0] - m[0], q[1] - m[1]);
                            let (ra, rv) = (da * c1 - dv * s1, da * s1 + dv * c1);
                            std::array::from_fn(|k| {
                                let stand = b.v[k] * rv;
                                let lying = go[k] * rv;
                                mid[k] + b.a[k] * ra + stand * (1.0 - flat) + lying * flat
                            })
                        })
                        .collect();
                    let cam = f.cam.to_cam(&pts);
                    if cam.iter().any(|q| q[2] < 1.0) {
                        continue;
                    }
                    let s = f.cam.proj(&cam);
                    let z = cam.iter().map(|q| q[2]).sum::<f64>() / 3.0 - 0.1;
                    // a flash as it turns through the light
                    let glint = dmath::cos(spin * 1.7 + 6.0 * rnd(seed, id + 500)) > 0.72 && lies < 0.0;
                    let (col, al) = if glint { ([255.0; 3], 0.95) } else { (PALE, 0.6) };
                    vfx::poly(arr, depth, &s, z, col, al * a);
                    for e in 0..3 {
                        let (p, q) = (s[e], s[(e + 1) % 3]);
                        vfx::seg(
                            arr,
                            depth,
                            p,
                            q,
                            z,
                            1.0,
                            if e == 0 { [60.0, 104.0, 128.0] } else { [255.0; 3] },
                            0.9 * a,
                        );
                    }
                }
            }
        }
        // the crash itself: two frames of white star
        if age < 0.066 {
            let c = f.cam.to_cam(&[b.at(0.0, 0.8, 0.0)]);
            let s = f.cam.proj(&c)[0];
            let k = if age < 0.033 { 1.0 } else { 0.72 };
            px::star(arr, s, 74.0 * k, 26.0 * k, 11, 0.3 + age * 9.0, INK, 1.0);
            px::star(arr, s, 68.0 * k, 22.0 * k, 11, 0.3 + age * 9.0, [255.0; 3], 1.0);
        }
    }

    // ---- the last man

    /// The man with the little pane: he comes up as the enemy is let go, walks, trips, and slides on his face.
    fn tiny(&self, t: f64, beat: f64) -> Option<Man> {
        self.crash[1]?;
        if self.end.is_some_and(|(_, broke)| broke) {
            return None;
        }
        let b = (t - self.t0) / beat;
        let come = CRASH2 + 0.25;
        if b < come || b >= END + 0.55 {
            return None;
        }
        // away from where the cimbasso rolled
        let (_, q) = self.pane2?;
        let side = if q[1] > 0.0 { 1.0 } else { -1.0 };
        let x = ((b - come) / (TRIP - come)).clamp(0.0, 1.0);
        let slide = ease_out((b - TRIP) / 0.5);
        let at = [0.95, side * (2.2 - 1.45 * x - 0.45 * slide)];
        let mut h = -2.6 * (1.0 - ease_out((b - come) * beat / RISE));
        if b > END + 0.2 {
            h = -2.6 * ((b - END - 0.2) / 0.35);
        }
        Some(Man {
            at: self.place(at),
            h,
            away: None,
            walking: b < TRIP,
        })
    }

    fn draw_tiny(&self, m: &Man, t: f64, beat: f64, f: &FrameCtx<'_>, fr: &mut Frame) {
        let b = (t - self.t0) / beat;
        let (_, q) = self.pane2.unwrap_or_default();
        let side = if q[1] > 0.0 { 1.0 } else { -1.0 };
        // (which way on the screen he walks)
        let go = -side;
        let mut pose = Pose {
            step: Some(t * 22.0),
            look: (go, 0.0),
            hands: [(go * 11.0 - 3.0, 22.0), (go * 11.0 + 3.0, 22.0)],
            lean: go * 2.0,
            ..Pose::default()
        };
        let art = pane(0.27, 0.62);
        let e = across(self.w);
        let mut p = Paint::new(&art, &art);
        p.edge = [150.0, 200.0, 210.0];
        if b < TRIP {
            men::man(fr, f, m.at, m.h, true, SCARVES[4], &pose, 1.0);
            let at = [m.at[0] + e[0] * go * 0.36, m.at[1] + e[1] * go * 0.36];
            let b = Board::falling(
                [at[0] + 0.12, at[1] + 0.12],
                0.75 + m.h,
                [super::S2, super::S2],
                -8.0,
                0.05,
            );
            p.floor = m.h < 0.0;
            draw(fr, f, &b, &p);
            return;
        }
        pose.flat = Some(go);
        pose.scared = true;
        pose.cap = 6.0 * (1.0 - (b - TRIP) / 0.8).max(0.0);
        if m.h > -0.4 {
            men::man(fr, f, m.at, m.h.max(0.0), true, SCARVES[4], &pose, 1.0);
        }
        // the little pane, up in the air, over and over
        if b < TINK {
            let x = (b - TRIP) / (TINK - TRIP);
            let to = self.tink_at();
            let from = [m.at[0] + e[0] * go * 0.36, m.at[1] + e[1] * go * 0.36];
            let at = lerp2(from, to, x);
            let y = lerp(0.75, 0.0, x) + 4.0 * 1.5 * x * (1.0 - x);
            let b = Board::falling(at, y, [super::S2, super::S2], 20.0 * dmath::sin(x * 21.0), 0.05);
            draw(fr, f, &b, &p);
        }
    }

    /// Where the little pane comes down.
    fn tink_at(&self) -> P2 {
        let (_, q) = self.pane2.unwrap_or_default();
        let side = if q[1] > 0.0 { 1.0 } else { -1.0 };
        self.place([0.95, side * -0.9])
    }

    /// The little pane, broken: a few crumbs and a very small word.
    fn tinkle(&self, age: f64, _beat: f64, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
        if !(0.0..0.75).contains(&age) {
            return;
        }
        let at = self.tink_at();
        let mut out = super::bits::Bits::default();
        for i in 0..9u64 {
            let r = |n: u64| rnd(self.seed * 5 + 2, i * 5 + n);
            let th = dmath::TAU * r(0);
            let s = 0.4 + 0.9 * r(1);
            out.shard(
                at,
                0.05,
                [s * dmath::cos(th), s * dmath::sin(th)],
                1.6 + 1.6 * r(2),
                age,
                0.17,
                PALE,
                i + 900,
            );
        }
        out.draw(f, arr, depth);
        let c = f.cam.to_cam(&[to_world(at[0], at[1], 0.55)]);
        let s = f.cam.proj(&c)[0];
        let rise = 9.0 * ease_out(age / 0.25);
        word(
            arr,
            "TINK",
            (s.0, s.1 - rise),
            [255.0; 3],
            (1.0 - (age - 0.5) / 0.25).clamp(0.0, 1.0),
        );
    }
}

/// When the last man trips.
pub(super) const TRIP: f64 = 8.05;

/// A very small word in the picture's pixel letters, inked, its middle at `c`.
fn word(arr: &mut Img<f32>, text: &str, c: (f64, f64), col: V3, a: f64) {
    use px::Surface;
    let wide = text.chars().count() as i32 * 6 - 1;
    let (x0, y0) = (c.0.round() as i32 - wide / 2, c.1.round() as i32 - 4);
    for pass in 0..2 {
        for (i, ch) in text.chars().enumerate() {
            let Some(g) = bf_picture::font::glyph(ch) else {
                continue;
            };
            for (y, row) in g.iter().enumerate() {
                for (x, _) in row.iter().enumerate().filter(|(_, on)| **on) {
                    let (px, py) = (x0 + i as i32 * 6 + x as i32, y0 + y as i32);
                    if pass == 0 {
                        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                            arr.mix(px + dx, py + dy, INK, a);
                        }
                    } else {
                        arr.mix(px, py, col, a);
                    }
                }
            }
        }
    }
}

/// A pane: clear glass with light across it, a whitewash cross and a bright rim.
fn pane(half: f64, tall: f64) -> Art {
    let mut a = Art::new(-half, 0.0, half, tall);
    a.sheer(&quad(-half, 0.0, half, tall), PALE, 0.36);
    // the light across it
    let k = tall * 0.62;
    for (x, w) in [(-half * 0.72, 0.26), (-half * 0.72 + 0.4, 0.1), (half * 0.42, 0.18)] {
        a.sheer(
            &[[x, 0.0], [x + w, 0.0], [x + w + k, tall], [x + k, tall]],
            [255.0; 3],
            0.6,
        );
    }
    if half > 0.6 {
        // the glazier's cross, so that nobody walks into it
        let r = 0.5;
        let m = tall * 0.52;
        for s in [-1.0, 1.0] {
            let w = 0.13;
            a.sheer(
                &[
                    [-r - w, m - r * s],
                    [-r + w, m - r * s],
                    [r + w, m + r * s],
                    [r - w, m + r * s],
                ],
                [255.0, 252.0, 240.0],
                0.94,
            );
        }
    }
    let rim = 0.05;
    let c = [232.0, 250.0, 252.0];
    a.rect(-half, 0.0, half, rim, c);
    a.rect(-half, tall - rim, half, tall, c);
    a.rect(-half, 0.0, -half + rim, tall, c);
    a.rect(half - rim, 0.0, half, tall, c);
    a
}
