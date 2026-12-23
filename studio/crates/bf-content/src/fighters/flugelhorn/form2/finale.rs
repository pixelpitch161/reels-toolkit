//! The end of a fight. It won: its lamp is out, and that was not the idea. Then it sees another light: yours. It flies at the inside of
//! the screen, tink, tink, until a CLICK behind it. It lost: it comes down like a leaf, somebody puts a drinking glass over it and a
//! postcard with the moon on it under it, and carries it out.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::act::Scene;
use super::body::{Body, Held, eyes};
use super::draw::{shadow, spring};
use super::kit::{
    CREAM, FUR, GLOW, INK, MOON, NIGHT, P2, Pix, SAGE, SPOT, Sheet, W2, WHITE, deep, lerp, line, mix, ppu, px, ring, ss,
};
use super::lamp::{rays, shade};
use crate::fighters::flugelhorn::ending::{Lost, Won, lost, won};

/// Its shatter parts and how many of each.
pub(super) const PARTS: [(&str, usize); 4] = [("tube", 4), ("valve", 3), ("bell", 1), ("scale", 8)];

/// How big it is with its nose on the screen, and how far toward you that is (ring units).
const NEAR: f64 = 2.35;
const THERE: f64 = 1.1;

/// The end as the picture needs it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct End {
    k: usize,
    won: Option<Won>,
    lost: Option<Lost>,
    /// Where the enemy, or the moth itself, went to pieces.
    at: W2,
}

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

mod kind {
    pub(super) const LAMP: u32 = 0;
    pub(super) const LEAF: u32 = 1;
    pub(super) const OVER: u32 = 2;
}

impl End {
    pub(super) fn of(p: &PictureCtx, k: usize) -> End {
        let mut e = End { k, ..End::default() };
        if !p.t_ko.is_finite() {
            return e;
        }
        let end = p.show.grid.t_reassemble;
        // (the winner goes to the ring's middle: what lies there makes room)
        let at = p.run.p(p.sim_i(p.t_ko), 1 - p.win);
        let (x, z) = ((at[0] - at[1]) * S2, (at[0] + at[1]) * S2);
        let x = if x.abs() < 2.1 {
            2.1_f64.copysign(if x == 0.0 { 1.0 } else { x })
        } else {
            x.clamp(-2.6, 2.6)
        };
        let z = z.clamp(-0.5, 0.9);
        e.at = [(x + z) * S2, (z - x) * S2];
        if k == p.win {
            e.won = Some(won(p.t_hs, end));
        } else {
            e.lost = Some(lost(p.t_hs, end));
        }
        e
    }

    /// How big the moth is, how far it is on its way to the screen (0..1) and back to its lamp (0..1), at `t`.
    fn way(w: &Won, t: f64) -> (f64, f64, f64) {
        let (_, f) = w.at(t);
        let u = ((t - f.flies) / (f.tink[0] - f.flies)).clamp(0.0, 1.0);
        let mut there = u * u;
        // back a little, and again
        if t > f.tink[0] && t < f.tink[1] {
            let v = (t - f.tink[0]) / (f.tink[1] - f.tink[0]);
            there = 1.0 - 0.9 * v * (1.0 - v);
        }
        let v = ((t - f.click - 0.1) / (f.hugs - f.click - 0.1)).clamp(0.0, 1.0);
        let back = v * v * (3.0 - 2.0 * v);
        (lerp(lerp(1.0, NEAR, there), 1.0, back), there * (1.0 - back), back)
    }

    /// The moth's ball after the K.O.
    pub(super) fn state(&self, kk: usize, st: &mut BallState, t: f64) {
        let Some(w) = self.won.filter(|_| kk == self.k) else {
            return;
        };
        let (big, there, back) = Self::way(&w, t);
        let (i, _) = w.at(t);
        let gone = 1.0 - ss(w.end - 0.05, w.end + 0.3, t);
        let bob = 0.1 * (0.5 - 0.5 * dmath::cos(TAU * 0.9 * (t - w.drops)));
        st.lift = st.lift.max(bob * (1.0 - back) * f64::from(u8::from(i == 0)) * gone);
        if there > 0.0 {
            // (over everything in the ring)
            st.air_bias = st.air_bias.max(6.0);
        }
        // it starts from the ring's middle; later from its lamp, where it comes back to
        let on = |a: W2, b: W2, u: f64| -> W2 { [lerp(a[0], b[0], u), lerp(a[1], b[1], u)] };
        let lamp = on(st.p, self.beside(), gone);
        let p = on(if i == 0 { st.p } else { lamp }, [THERE * S2, THERE * S2], there);
        st.p = on(p, lamp, back);
        st.scale *= big;
    }

    /// Where it lies with its lamp.
    fn beside(&self) -> W2 {
        let x = (self.at[0] - self.at[1]).signum();
        [self.at[0] - 0.95 * x * S2, self.at[1] + 0.95 * x * S2]
    }

    /// Whether the lamp on the floor is on.
    fn lit(w: &Won, t: f64) -> bool {
        let (i, f) = w.at(t);
        t < w.end + 0.1 && if i == 0 && t < f.out { true } else { t >= f.click }
    }

    /// How dark the ring is, and whether the lamp on the floor is on.
    fn dark(&self, t: f64) -> (f64, bool) {
        self.won.map_or((0.0, false), |w| {
            let from = w.flights()[0].out;
            (
                ss(from, from + 0.3, t) * (1.0 - ss(w.end - 0.1, w.end + 0.35, t)),
                Self::lit(&w, t),
            )
        })
    }

    pub(super) fn paint(&self, p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let (dark, on) = self.dark(c.t);
        if dark <= 0.0 {
            return;
        }
        let black = p.dark_floor() > 0.5;
        for (i, q) in col.iter_mut().enumerate() {
            let d = ((c.sxp[i] - self.at[0]) * (c.sxp[i] - self.at[0])
                + (c.szp[i] - self.at[1]) * (c.szp[i] - self.at[1]))
                .sqrt();
            let l = ((ic[i][0] + ic[i][1] + ic[i][2]) / 3.0).clamp(0.6, 1.1);
            *q = if on && d < 1.9 {
                let a = if d < 1.3 { 0.62 } else { 0.34 };
                // (white light on a black floor is only grey: there it is amber, as the lamp's in the fight)
                let to = mix(GLOW[2], [244.0, 190.0, 92.0], if black { 0.75 } else { 0.0 });
                mix(*q, to.map(|v| v * if black { 1.1 } else { l }), a)
            } else {
                mix(*q, NIGHT.map(|v| v * l), 0.62 * dark)
            };
        }
    }

    /// How the moth holds itself after its win.
    pub(super) fn body(&self, s: &Scene<'_>, b: &mut Body) {
        let Some(w) = self.won.filter(|w| s.f.t >= w.drops - 0.3) else {
            return;
        };
        let t = s.f.t;
        let (big, there, back) = Self::way(&w, t);
        let (i, f) = w.at(t);
        b.r = s.ball_r(s.me) * big;
        b.lag = (2.0 * dmath::sin(1.7 * t), 0.0);
        let lamp = px(s.cam(), self.at, 0.5);
        let to = eyes((lamp.0 - b.c.0, lamp.1 - b.c.1));
        let side = (self.at[0] - self.at[1]).signum();
        let flap = |hz: f64, deep: f64| 1.0 - deep * (0.5 - 0.5 * dmath::cos(TAU * hz * (t - w.drops)));
        let breath = 0.05 * dmath::sin(1.9 * (t - f.hugs));
        // on its lamp, asleep
        let asleep = Held {
            feel: 0.3,
            look: to,
            head: 0.55 * side,
            rot: 0.25 * side,
            shut: 1.0,
            open: [0.72 + breath; 2],
            ..Held::default()
        };
        let held = if t < w.looks {
            // it was only a lamp to it; and now it is out
            Held {
                feel: lerp(0.0, -2.0, ss(w.drops, f.out, t)),
                look: to,
                open: [flap(1.8, 0.35); 2],
                ..Held::default()
            }
        } else if t < f.sees && i == 0 {
            // it looks left; it looks right
            let u = (t - w.looks) / (f.sees - w.looks);
            let turned = if !(0.08..=0.92).contains(&u) {
                0.0
            } else if u < 0.5 {
                -1.0
            } else {
                1.0
            };
            Held {
                feel: -2.0,
                head: 0.3 * turned,
                look: (3.0 * turned, 0.5),
                open: [flap(1.8, 0.35); 2],
                ..Held::default()
            }
        } else if t < f.sees {
            // out again: it opens its eyes
            Held {
                feel: -2.0,
                shut: 0.0,
                ..asleep
            }
        } else if back <= 0.0 {
            // you
            let press = f
                .tink
                .iter()
                .map(|q| if t >= *q { dmath::exp(-9.0 * (t - q)) } else { 0.0 })
                .fold(0.0, f64::max);
            Held {
                feel: 1.0,
                look: if t > f.click {
                    (3.0 * to.0.signum(), 1.0)
                } else {
                    (0.0, 0.8)
                },
                press: 0.9 * press,
                open: [if there > 0.98 { 1.04 } else { flap(2.6, 0.45) }; 2],
                ..Held::default()
            }
        } else {
            let there = ss(0.75, 1.0, back);
            Held {
                feel: lerp(-1.0, 0.3, there),
                shut: if there > 0.9 { 1.0 } else { 0.0 },
                rot: 0.25 * side * there,
                ..asleep
            }
        };
        // (from what it did before into this)
        b.held = b.held.glide(held, (t - w.drops + 0.3) / 0.3);
        let gone = 1.0 - ss(w.end - 0.25, w.end, t);
        b.held.open = b.held.open.map(|o| o * gone);
        b.shine = None;
    }

    /// What there is to draw.
    pub(super) fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let t = s.f.t;
        let mut all = Vec::new();
        if let Some(w) = self.won
            && t >= w.drops
            && t < w.end + 0.3
        {
            all.push((deep(s.cam(), self.at, 0.4), kind::LAMP));
            all.push((f64::MIN, kind::OVER));
        }
        if let Some(l) = self.lost
            && t >= l.falls
            && t < l.gone.max(l.end)
        {
            all.push((deep(s.cam(), self.at, 0.6) - 0.4, kind::LEAF));
        }
        all
    }

    pub(super) fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        match layer {
            kind::LAMP => self.lies(s, arr),
            kind::LEAF => self.leaf(s, arr),
            _ => self.screen(s, arr),
        }
    }

    /// The lamp on the floor: what is left of the enemy.
    fn lies(&self, s: &Scene<'_>, arr: &mut Pix) {
        let Some(w) = self.won else { return };
        let t = s.f.t;
        let k = 1.0 - ss(w.end, w.end + 0.25, t);
        if k < 0.1 {
            return;
        }
        let c = px(s.cam(), self.at, 0.0);
        let u = ((t - w.drops) / 0.4).min(1.0);
        let y = c.1
            - 150.0 * (1.0 - u * u)
            - 5.0 * spring((t - w.drops - 0.4).max(0.0), 3.5, 6.0).abs() * ss(0.4, 0.41, t - w.drops);
        let on = Self::lit(&w, t);
        let (i, f) = w.at(t);
        let pulled = if on && (i > 0 || t >= f.click) {
            t - f.click
        } else {
            -1.0
        };
        shadow(arr, (c.0 + 5.0, c.1 + 3.0), 30.0 * k, 9.0 * k, 0.4);
        let mut sh = Sheet::new((c.0, y - 26.0), 58.0);
        let glass = if on { GLOW[2] } else { [150.0, 142.0, 164.0] };
        sh.ball(
            (c.0, y - 13.0 * k),
            12.0 * k,
            12.0 * k,
            [glass, WHITE, mix(glass, INK, 0.25)],
            2,
        );
        let tilt = 0.32 * (1.0 - u) + if on { 0.05 } else { 0.1 };
        shade(&mut sh, (c.0, y - 17.0 * k), k, on, tilt, t, pulled);
        sh.stamp(arr, s.pale);
        if on {
            rays(arr, (c.0, y - 8.0), 38.0 * k, GLOW[2], 0.0);
        }
    }

    /// The glass it knocks at.
    fn screen(&self, s: &Scene<'_>, arr: &mut Pix) {
        let Some(w) = self.won else { return };
        let t = s.f.t;
        let (_, f) = w.at(t);
        if t < f.tink[0] || t > f.click + 0.25 {
            return;
        }
        // where it touches: one sees that there is a glass
        let nose = (s.me_px().0, s.me_px().1 - 41.0 * NEAR * s.ball_r(s.me) / 22.0);
        for (i, q) in f.tink.iter().enumerate() {
            let age = t - q;
            if (0.0..0.4).contains(&age) {
                let r = 34.0 + 150.0 * age;
                for j in 0..14 {
                    let a = TAU * (f64::from(j) + 0.5 * i as f64) / 14.0;
                    let d = (dmath::cos(a), 0.85 * dmath::sin(a));
                    let l = 14.0 * (1.0 - age / 0.4);
                    let (p, q) = (
                        (nose.0 + r * d.0, nose.1 + r * d.1),
                        (nose.0 + (r + l) * d.0, nose.1 + (r + l) * d.1),
                    );
                    line(arr, p, q, 4.0, INK, 1.0);
                    line(arr, p, q, 2.0, WHITE, 1.0);
                }
            }
        }
        for (a, b, w) in [
            ((24.0, 236.0), (86.0, 168.0), 3.0),
            ((38.0, 246.0), (112.0, 164.0), 1.6),
            ((282.0, 432.0), (338.0, 370.0), 2.4),
        ] {
            line(arr, a, b, w, [236.0, 242.0, 255.0], 0.8);
        }
    }

    /// The phones in its eyes, on its head's sheet.
    pub(super) fn phones(&self, t: f64, sh: &mut Sheet, b: &Body) {
        let Some(w) = self.won else { return };
        let (_, f) = w.at(t);
        if t < f.sees || t > f.click + 0.1 {
            return;
        }
        let k = b.r / 22.0;
        let grown = ss(f.sees, f.sees + 0.12, t);
        for s in [-1.0, 1.0] {
            let c = (
                b.c.0 + k * (s * 6.0 + b.held.look.0),
                b.c.1 + k * (-41.0 + 6.0 * b.held.press + 1.6 + b.held.look.1),
            );
            let (x, y) = (1.7 * k * grown, 3.0 * k * grown);
            sh.poly(
                &[
                    (c.0 - x, c.1 - y),
                    (c.0 + x, c.1 - y),
                    (c.0 + x, c.1 + y),
                    (c.0 - x, c.1 + y),
                ],
                [206.0, 232.0, 255.0],
            );
        }
    }

    /// It comes down like a leaf, and is carried out.
    fn leaf(&self, s: &Scene<'_>, arr: &mut Pix) {
        let Some(l) = self.lost else { return };
        let t = s.f.t;
        if t > l.gone {
            return;
        }
        let k = ppu(s.cam(), self.at, 0.5) * R / 22.0;
        let floor = px(s.cam(), self.at, 0.0);
        let u = ((t - l.falls) / (l.lies - l.falls)).clamp(0.0, 1.0);
        let lift = {
            let v = ((t - l.lifts) / (l.gone - l.lifts)).clamp(0.0, 1.0);
            430.0 * v * v
        };
        // from side to side, less and less
        let swing = dmath::sin(TAU * 1.75 * u) * (1.0 - u);
        let c = (
            floor.0 + 40.0 * swing,
            floor.1 - 13.0 - 96.0 * (1.0 - u) - 9.0 * (dmath::cos(TAU * 3.5 * u) - 1.0).abs() * (1.0 - u) - lift,
        );
        let lies = t >= l.lies;
        let card = ((t - l.card) / 0.42).clamp(0.0, 1.0);
        let glass = ((t - l.glass) / 0.26).clamp(0.0, 1.0);
        shadow(
            arr,
            (floor.0 + 4.0, floor.1 + 2.0),
            (24.0 + 8.0 * card) * (1.0 - 0.7 * lift / 430.0),
            8.0,
            0.36 * (1.0 - 0.8 * lift / 430.0),
        );
        // the postcard: it slides in underneath
        if card > 0.0 {
            let v = 1.0 - (1.0 - card) * (1.0 - card);
            let x = floor.0 + 210.0 * (1.0 - v) * if floor.0 < 180.0 { -1.0 } else { 1.0 };
            let y = floor.1 - lift;
            let mut sh = Sheet::new((x, y), 60.0);
            let q = |a: f64, b: f64| (x + a + 0.35 * b, y + b);
            sh.solid(
                &[q(-42.0, -13.0), q(42.0, -13.0), q(42.0, 13.0), q(-42.0, 13.0)],
                [CREAM, WHITE, [206.0, 198.0, 190.0]],
                1,
            );
            sh.poly(
                &[q(-38.0, -10.0), q(38.0, -10.0), q(38.0, 9.0), q(-38.0, 9.0)],
                [44.0, 40.0, 96.0],
            );
            // the moon on it
            sh.oval(q(22.0, -1.0), 9.0, 6.6, MOON[0]);
            sh.oval(q(19.0, -2.5), 2.4, 1.7, MOON[2]);
            for (a, b) in [(-30.0, -5.0), (-22.0, 3.0), (4.0, -6.0), (33.0, 5.0)] {
                let p = q(a, b);
                sh.rect(p.0, p.1, 1, 1, WHITE);
            }
            sh.stamp(arr, s.pale);
        }
        let held = Held {
            feel: if t > l.card + 0.3 { 1.0 } else { -2.0 },
            look: if t > l.card + 0.3 {
                (2.6, 2.4)
            } else if lies {
                (0.0, 1.5)
            } else {
                (0.0, 0.0)
            },
            daze: u < 0.75,
            head: 0.5 * swing,
            rot: 0.85 * swing,
            open: [if lies { 0.62 + 0.05 * dmath::sin(3.0 * t) } else { 1.0 }; 2],
            ..Held::default()
        };
        let b = Body {
            c,
            r: 11.5 * k,
            held,
            lag: (-8.0 * swing, -6.0 * (1.0 - u)),
            torn: 2,
            scarf: 0,
            frizz: 0.0,
            shine: None,
        };
        b.back().stamp(arr, s.pale);
        let mut sh = Sheet::new(c, 22.0 * k);
        // without its ball it is only fluff
        sh.ball((c.0, c.1 - 1.0), 13.0 * k, 13.5 * k, FUR, 2);
        for i in 0..3 {
            let y = c.1 - 3.0 + 5.0 * f64::from(i);
            sh.line((c.0 - 6.0, y), (c.0 + 6.0, y), 1.0, FUR[2]);
        }
        sh.stamp(arr, s.pale);
        b.front(t).stamp(arr, s.pale);
        if glass > 0.0 {
            let y = floor.1 + 5.0 - lift - 330.0 * (1.0 - glass * glass);
            tumbler(arr, (floor.0, y), k);
        }
    }
}

/// A drinking glass upside down, its rim on the floor at `c`.
fn tumbler(arr: &mut Pix, c: P2, k: f64) {
    let (w0, w1, h) = (45.0 * k, 35.0 * k, 78.0 * k);
    let q = |x: f64, y: f64| (c.0 + x, c.1 - y);
    // it only lightens what is in it
    let body = [q(-w0, 0.0), q(w0, 0.0), q(w1, h), q(-w1, h)];
    super::kit::fill(arr, &body, [206.0, 226.0, 250.0], 0.2);
    let bottom = ring(q(0.0, h), w1, 8.0 * k, 0.0);
    super::kit::fill(arr, &bottom, [226.0, 240.0, 255.0], 0.5);
    let rim = ring(q(0.0, 0.0), w0, 10.0 * k, 0.0);
    for (w, col) in [(4.4, INK), (2.2, [232.0, 244.0, 255.0])] {
        line(arr, q(-w0, 0.0), q(-w1, h), w, col, 1.0);
        line(arr, q(w0, 0.0), q(w1, h), w, col, 1.0);
        for o in [&bottom, &rim] {
            for i in 0..o.len() {
                line(arr, o[i], o[(i + 1) % o.len()], w, col, 1.0);
            }
        }
    }
    line(
        arr,
        q(-w0 + 9.0 * k, 12.0 * k),
        q(-w1 + 7.0 * k, h - 14.0 * k),
        3.0,
        WHITE,
        0.9,
    );
    line(
        arr,
        q(-w0 + 15.0 * k, 12.0 * k),
        q(-w1 + 13.0 * k, h - 24.0 * k),
        1.4,
        WHITE,
        0.9,
    );
}

/// A scale off a wing: what a moth loses.
pub(super) fn scale(arr: &mut Pix, cam: &Cam, pos: V3, rot: f64, size: f64) {
    let p = cam.wp(&[pos]);
    let Some(c) = p.first().map(|q| (q.0, q.1)) else { return };
    let r = 7.0 * size.max(0.3);
    let d = (dmath::cos(rot), dmath::sin(rot));
    let pts = [
        (c.0 + r * d.0, c.1 + 0.8 * r * d.1),
        (c.0 - 0.5 * r * d.1, c.1 + 0.4 * r * d.0),
        (c.0 - r * d.0, c.1 - 0.8 * r * d.1),
        (c.0 + 0.5 * r * d.1, c.1 - 0.4 * r * d.0),
    ];
    super::kit::edge(arr, &pts, 1.6, INK, 1.0);
    super::kit::fill(arr, &pts, if size > 0.8 { SAGE[1] } else { SAGE[0] }, 1.0);
    if size > 0.9 {
        super::kit::round(c, 1.6, 1.6, |x, y, _| super::kit::put(arr, x, y, SPOT, 1.0));
    }
}
