//! The ballerina's body: a ball in a stiff tutu on one leg. Everything is drawn from joints ([`Body`]), at any angle, in
//! every frame: a [`Leg`] has a thigh, a knee, a calf that bulges on its own side, a thin ankle with crossed ribbons and an
//! arched satin shoe; the [`Tutu`] is a frilled plate with layers, whose pleats turn with the whirl and which tips towards
//! the kicking side.
//!
//! Its coordinates: rig pixels round the middle of the ball, x to the right of the picture and y down, for a ball of
//! [`RIG_R`] pixels. A move takes one of the poses here (or mixes two), changes what it wants, and hands it to the look.
//!
//! Its free leg reaches a place on the picture by itself ([`Body::reach`]): the knee bends for a near one.

use bf_core::dmath::{self, PI, TAU};

use super::lay::{Board, Lay, P2, Rgb, Tone, bow};
use super::pen::{lerp, lerp_p, pop};

/// The ball's radius the rig is drawn for (without its health ring, which reaches to 29).
pub(in super::super) const RIG_R: f64 = 22.0;
/// How high the middle of the ball is over the floor, in rig pixels: on the toe; on the way; in the plié; bowed down; sitting
/// in the split.
pub(in super::super) const UP_TOE: f64 = 78.0;
pub(in super::super) const UP_WALK: f64 = 60.0;
pub(in super::super) const UP_PLIE: f64 = 62.0;
pub(in super::super) const UP_CURTSEY: f64 = 50.0;
pub(in super::super) const UP_SPLIT: f64 = 42.0;

const TIGHTS: Tone = Tone::new([238, 242, 252], [168, 182, 216]);
const SHOE: Tone = Tone::new([255, 92, 150], [184, 44, 108]).lit([255, 180, 206]);
const RIBBON: Rgb = [255, 92, 150];
const PEG: Rgb = [206, 214, 230];
/// The tutu: its top sheet and the shade of its pleats, its under layers, light and dark, their stars.
const TULLE: Tone = Tone::new([214, 228, 250], [160, 182, 224]).lit([250, 252, 255]);
const PLEAT: Rgb = [160, 182, 224];
pub(in super::super) const UNDER: [Rgb; 2] = [[110, 132, 170], [62, 78, 120]];
const STAR: Rgb = [230, 236, 250];
const SILVER: Tone = Tone::new([226, 234, 250], [150, 166, 206]).lit([255, 255, 255]);

/// The lengths of its leg: hip to knee, knee to ankle, ankle to toe.
const LIMB: [f64; 3] = [28.0, 26.0, 20.0];

/// One leg, by its joints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Leg {
    pub hip: P2,
    pub knee: P2,
    pub ankle: P2,
    pub toe: P2,
    /// Which side of the shin the calf is on (1 or -1).
    pub calf: f64,
    /// How thick it is (nearer to us: more), and how much thicker its foot is on top of that.
    pub g: f64,
    pub foot: f64,
    /// How far the floor peg sticks out of the shoe's tip.
    pub peg: f64,
}

impl Leg {
    pub fn new(hip: P2, knee: P2, ankle: P2, toe: P2, calf: f64) -> Leg {
        Leg {
            hip,
            knee,
            ankle,
            toe,
            calf,
            g: 1.0,
            foot: 1.0,
            peg: 0.0,
        }
    }

    pub fn thick(self, g: f64) -> Leg {
        Leg { g, ..self }
    }

    /// With the peg out of its toe.
    pub fn on_peg(self) -> Leg {
        Leg { peg: 7.0, ..self }
    }

    /// A leg from `hip` with its toe at `toe`: it stretches a little for a far one, and for a near one its knee comes up.
    pub fn to(hip: P2, toe: P2) -> Leg {
        Leg::of(LIMB, hip, toe)
    }

    /// The same, but nearly straight however near its toe is: it goes away from us or comes towards us, and is seen short.
    pub fn straight(hip: P2, toe: P2) -> Leg {
        let far = dmath::hypot(toe.0 - hip.0, toe.1 - hip.1);
        let k = (0.52 * (far - 17.0) / LIMB[0]).clamp(0.3, 1.0);
        Leg::of([LIMB[0] * k, LIMB[1] * k, lerp(17.0, LIMB[2], k)], hip, toe)
    }

    fn of(limb: [f64; 3], hip: P2, toe: P2) -> Leg {
        let (dx, dy) = (toe.0 - hip.0, toe.1 - hip.1);
        let far = dmath::hypot(dx, dy).max(1.0);
        let full = limb[0] + limb[1] + limb[2];
        let k = (far / (0.985 * full)).max(1.0);
        let [a, b, c] = limb.map(|l| l * k);
        // the foot points along the leg; the nearer the toe, the more it hangs down from the ankle
        let along = (dx / far, dy / far);
        let near = (1.0 - far / full).clamp(0.0, 0.8);
        let foot = (along.0 * (1.0 - 0.4 * near), along.1 + 0.9 * near);
        let l = dmath::hypot(foot.0, foot.1).max(1e-6);
        let ankle = (toe.0 - foot.0 / l * c, toe.1 - foot.1 / l * c);
        // two bones from the hip to the ankle: the knee on the side that is higher on the picture
        let (ex, ey) = (ankle.0 - hip.0, ankle.1 - hip.1);
        let d = dmath::hypot(ex, ey).clamp((a - b).abs() + 0.5, a + b - 0.01);
        let e = dmath::hypot(ex, ey).max(1e-6);
        let u = (ex / e, ey / e);
        let s = (d * d + a * a - b * b) / (2.0 * d);
        let h = (a * a - s * s).max(0.0).sqrt();
        let side = if u.0 >= 0.0 { 1.0 } else { -1.0 };
        let knee = (hip.0 + u.0 * s + u.1 * h * side, hip.1 + u.1 * s - u.0 * h * side);
        Leg::new(hip, knee, ankle, toe, side)
    }

    fn mix(a: &Leg, b: &Leg, u: f64) -> Leg {
        Leg {
            hip: lerp_p(a.hip, b.hip, u),
            knee: lerp_p(a.knee, b.knee, u),
            ankle: lerp_p(a.ankle, b.ankle, u),
            toe: lerp_p(a.toe, b.toe, u),
            calf: lerp(a.calf, b.calf, u),
            g: lerp(a.g, b.g, u),
            foot: lerp(a.foot, b.foot, u),
            peg: lerp(a.peg, b.peg, u),
        }
    }

    /// The whole of it moved.
    pub fn moved(self, d: P2) -> Leg {
        let m = |p: P2| (p.0 + d.0, p.1 + d.1);
        Leg {
            hip: m(self.hip),
            knee: m(self.knee),
            ankle: m(self.ankle),
            toe: m(self.toe),
            ..self
        }
    }

    pub fn draw(&self, l: &mut Lay, b: &Board) {
        let (k, a, g) = (self.knee, self.ankle, self.g);
        let (dx, dy) = (a.0 - k.0, a.1 - k.1);
        let len = dmath::hypot(dx, dy).max(1e-6);
        // (to the calf's side of the shin)
        let n = (-dy / len * self.calf, dx / len * self.calf);
        let out = |p: P2, m: f64| (p.0 + n.0 * m, p.1 + n.1 * m);
        let shin = |u: f64| lerp_p(k, a, u);
        let leg = l.cut(b, TIGHTS, |c| {
            c.tube(&[
                (self.hip, 15.0 * g),
                (lerp_p(self.hip, k, 0.55), 12.5 * g),
                (k, 9.0 * g),
                (out(shin(0.32), 2.4 * g), 11.5 * g),
                (shin(0.7), 7.5 * g),
                (a, 5.5 * g * self.foot),
            ]);
        });
        let w = 5.0 * g;
        for (u, v) in [(0.62, 0.80), (0.80, 0.62), (0.84, 0.99)] {
            l.cut_on(b, &leg, Tone::flat(RIBBON), |c| {
                c.rod(out(shin(u), w), out(shin(v), -w), 1.7, 1.7);
            });
        }
        self.draw_shoe(l, b);
    }

    pub fn draw_shoe(&self, l: &mut Lay, b: &Board) {
        let (a, t, g) = (self.ankle, self.toe, self.g * self.foot);
        let (dx, dy) = (a.0 - self.knee.0, a.1 - self.knee.1);
        let len = dmath::hypot(dx, dy).max(1e-6);
        let n = (dy / len * self.calf, -dx / len * self.calf);
        let (fx, fy) = (t.0 - a.0, t.1 - a.1);
        let f = dmath::hypot(fx, fy).max(1e-6);
        if self.peg > 0.5 {
            l.cut(b, Tone::flat(PEG), |c| {
                let tip = (t.0 + fx / f * self.peg, t.1 + fy / f * self.peg);
                c.rod(t, tip, 4.0, 2.2);
            });
        }
        // the arch is on the shin's front side
        let mid = lerp_p(a, t, 0.45);
        let mid = (mid.0 + n.0 * 1.8 * g, mid.1 + n.1 * 1.8 * g);
        l.cut(b, SHOE, |c| {
            c.tube(&[(lerp_p(self.knee, a, 0.96), 6.5 * g), (mid, 8.6 * g), (t, 4.6 * g)]);
        });
    }
}

/// Its skirt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Tutu {
    /// The middle of the plate; its half-axes with one layer (more layers are wider).
    pub at: P2,
    pub rx: f64,
    pub ry: f64,
    /// How far it is tipped (radians; plus: its right side is down).
    pub roll: f64,
    /// How far its rim hangs down at the sides (minus: it stands up).
    pub droop: f64,
    /// How many layers it has; a part of one is a layer that is just being sewn on.
    pub layers: f64,
    /// How far its pleats are turned round (in pleats).
    pub turn: f64,
    /// From 0 to 1: it has flipped up over the ball.
    pub over: f64,
    /// How far it is open (0: it is not there).
    pub open: f64,
}

/// How many pleats it has.
const PLEATS: usize = 24;

impl Tutu {
    pub fn plate(layers: f64) -> Tutu {
        Tutu {
            at: (0.0, 24.0),
            rx: 52.0,
            ry: 16.0,
            roll: 0.0,
            droop: 0.0,
            layers,
            turn: 0.0,
            over: 0.0,
            open: 1.0,
        }
    }

    /// Its half width with all its layers.
    pub fn wide(&self) -> f64 {
        (self.rx + 4.0 * (self.layers - 1.0).max(0.0)) * self.open
    }

    fn mix(a: &Tutu, b: &Tutu, u: f64) -> Tutu {
        Tutu {
            at: lerp_p(a.at, b.at, u),
            rx: lerp(a.rx, b.rx, u),
            ry: lerp(a.ry, b.ry, u),
            roll: lerp(a.roll, b.roll, u),
            droop: lerp(a.droop, b.droop, u),
            layers: lerp(a.layers, b.layers, u),
            turn: lerp(a.turn, b.turn, u),
            over: lerp(a.over, b.over, u),
            open: lerp(a.open, b.open, u),
        }
    }

    /// Whether the ball sits in it (else it stands behind the ball like a fan).
    fn seats(&self) -> bool {
        self.at.1 > 13.0
    }

    /// Whether the rig's point `q` belongs to its front half, which is before the ball.
    fn before(&self, q: P2) -> bool {
        let (x, y) = (q.0 - self.at.0, q.1 - (self.at.1 - 10.0));
        let seat = if x.abs() < 27.0 {
            11.0 * (1.0 - x * x / 729.0).sqrt()
        } else {
            0.0
        };
        y > seat
    }

    fn point(&self, x: f64, y: f64) -> P2 {
        let (c, s) = (dmath::cos(self.roll), dmath::sin(self.roll));
        (self.at.0 + x * c - y * s, self.at.1 + x * s + y * c)
    }

    /// The frilled edge of one sheet: `q` of the plate's size, `down` pixels under the top one.
    fn edge(&self, q: f64, down: f64, turn: f64) -> Vec<P2> {
        let (rx, ry) = (self.wide(), self.ry * self.open.max(0.15));
        (0..2 * PLEATS)
            .map(|j| {
                let a = (j as f64 + turn) * PI / PLEATS as f64;
                let (z, k) = if j % 2 == 1 { (1.2, q + 0.035) } else { (-1.2, q - 0.03) };
                let (c, s) = (dmath::cos(a), dmath::sin(a));
                let hang = self.droop * c.abs() * c * c;
                self.point(rx * k * c, ry * k * s + down + z + hang)
            })
            .collect()
    }

    pub fn draw(&self, l: &mut Lay, b: &Board) {
        if self.open <= 0.05 {
            return;
        }
        if self.over > 0.02 {
            return self.draw_over(l, b);
        }
        let (rx, ry) = (self.wide(), self.ry * self.open.max(0.15));
        let sheets = self.layers.ceil().clamp(1.0, 6.0) as i32;
        for i in (1..=sheets).rev() {
            // (the one that is being sewn on unfolds)
            let new = pop((self.layers - f64::from(i - 1)).clamp(0.0, 1.0));
            let q = (1.0 - 0.05 * f64::from(i - 1)) * lerp(0.75, 1.0, new);
            let down = 5.0 * f64::from(i) * new;
            let turn = self.turn + 0.6 * f64::from(i);
            let sheet = l.cut(b, Tone::flat(UNDER[(i % 2) as usize]), |c| {
                c.poly(&self.edge(q, down, turn));
            });
            for j in 0..5 {
                let a = (28.0 + 31.0 * f64::from(j) + 11.0 * f64::from(i)).to_radians();
                let p = self.point(rx * q * 0.95 * dmath::cos(a), ry * 0.93 * dmath::sin(a) + down - 1.0);
                l.cut_on(b, &sheet, Tone::flat(STAR), |c| {
                    c.rod((p.0 - 1.0, p.1), (p.0 + 1.0, p.1), 1.6, 1.6);
                });
            }
        }
        let top = l.cut(b, TULLE, |c| {
            c.poly(&self.edge(1.0, 0.0, self.turn));
        });
        for j in 0..PLEATS {
            let a = (2.0 * j as f64 + self.turn) * PI / PLEATS as f64;
            let at = |q: f64| {
                let c = dmath::cos(a);
                let hang = self.droop * c.abs() * c * c * q * q;
                self.point(rx * q * c, ry * q * dmath::sin(a) + hang)
            };
            l.cut_on(b, &top, Tone::flat(PLEAT), |c| {
                c.rod(at(0.62), at(0.95), 0.9, 1.5);
            });
        }
        l.cut_on(b, &top, Tone::flat(PLEAT), |c| {
            let p: Vec<P2> = (0..36)
                .map(|i| {
                    let a = f64::from(i) * TAU / 36.0;
                    self.point(0.6 * rx * dmath::cos(a), 0.62 * ry * dmath::sin(a))
                })
                .collect();
            c.poly(&p);
        });
    }

    /// Flipped up like an umbrella in the wind: a cup of its dark under layers round the ball, the pale frill on top.
    fn draw_over(&self, l: &mut Lay, b: &Board) {
        let u = self.over.clamp(0.0, 1.2);
        // the rim goes from where it lies, wide, up over the ball, narrow
        let (rx, ry) = (lerp(self.wide(), 37.0, u), lerp(self.ry, 11.0, u));
        let top = lerp(self.at.1, -30.0, u);
        let foot = self.at.1 + 6.0;
        let rim = |q: f64, a: f64, up: f64| {
            let c = dmath::cos(a);
            (rx * q * c, top + up + ry * q * dmath::sin(a))
        };
        let cup = l.cut(b, Tone::new(UNDER[0], UNDER[1]).deep(4), |c| {
            let mut p = vec![(-13.0, foot), (-30.0, lerp(foot, 10.0, u))];
            p.extend((0..=16).map(|i| rim(0.97, PI + PI * f64::from(i) / 16.0, 0.0)));
            p.extend([(30.0, lerp(foot, 10.0, u)), (13.0, foot)]);
            c.poly(&p);
            c.oval((0.0, top), 0.97 * rx, ry);
        });
        for j in 0..9 {
            // the folds run down to the waist
            let x = -0.9 + 0.225 * f64::from(j);
            l.cut_on(b, &cup, Tone::flat(UNDER[1]), |c| {
                let a = (x * rx, top + ry * (1.0 - x * x).max(0.0).sqrt());
                c.rod(a, (13.0 * x, foot), 1.8, 1.0);
            });
            let p = (0.8 * x * rx, lerp(top, foot, 0.42 + 0.22 * f64::from(j % 3)));
            l.cut_on(b, &cup, Tone::flat(STAR), |c| {
                c.rod((p.0 - 1.0, p.1), (p.0 + 1.0, p.1), 1.6, 1.6);
            });
        }
        let frill = |q: f64| -> Vec<P2> {
            (0..2 * PLEATS)
                .map(|j| {
                    let a = (j as f64 + self.turn) * PI / PLEATS as f64;
                    let k = if j % 2 == 1 { 1.08 } else { 0.98 };
                    rim(q * k, a, 0.0)
                })
                .collect()
        };
        l.cut(b, TULLE, |c| {
            c.poly(&frill(1.0));
        });
        l.cut(b, Tone::flat(UNDER[1]).bare(), |c| {
            c.poly(&frill(0.72));
        });
    }
}

/// An arm in a long white glove, from the ball's side by way of its elbow to its hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Arm {
    pub from: P2,
    pub by: P2,
    pub hand: P2,
}

impl Arm {
    pub fn new(from: P2, by: P2, hand: P2) -> Arm {
        Arm { from, by, hand }
    }

    fn mix(a: &Arm, b: &Arm, u: f64) -> Arm {
        Arm {
            from: lerp_p(a.from, b.from, u),
            by: lerp_p(a.by, b.by, u),
            hand: lerp_p(a.hand, b.hand, u),
        }
    }

    /// `k`: how far it has grown out of the ball.
    pub fn draw(&self, l: &mut Lay, b: &Board, k: f64) {
        if k <= 0.05 {
            return;
        }
        let p = bow(
            self.from,
            lerp_p(self.from, self.by, k),
            lerp_p(self.from, self.hand, k),
            10,
        );
        l.cut(b, TIGHTS, |c| {
            for (i, w) in p.windows(2).enumerate() {
                let t = 5.5 - 0.14 * i as f64;
                c.rod(w[0], w[1], t, t - 0.14);
            }
            c.disc(p[10], 3.1);
        });
    }
}

/// Its tiara: how it sits on the ball: moved, turned (radians), how big.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Tiara {
    pub off: P2,
    pub turn: f64,
    pub k: f64,
}

impl Tiara {
    pub const ON: Tiara = Tiara {
        off: (0.0, 0.0),
        turn: 0.0,
        k: 1.0,
    };

    pub fn draw(&self, l: &mut Lay, b: &Board) {
        if self.k <= 0.05 {
            return;
        }
        let b = b.onto(self.off, self.turn, self.k);
        l.cut(&b, SILVER, |c| {
            c.poly(&[
                (-14.0, -23.0),
                (-15.0, -30.0),
                (-9.0, -29.0),
                (-7.0, -35.0),
                (-3.0, -31.0),
                (0.0, -41.0),
                (3.0, -31.0),
                (7.0, -35.0),
                (9.0, -29.0),
                (15.0, -30.0),
                (14.0, -23.0),
                (7.0, -26.0),
                (0.0, -27.0),
                (-7.0, -26.0),
            ]);
        });
        l.cut(&b, Tone::flat(RIBBON).bare(), |c| {
            c.disc((0.0, -31.0), 2.4);
        });
    }
}

/// The whole of it at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Body {
    /// How high the middle of the ball is over the place it stands on (rig pixels).
    pub up: f64,
    /// How far its axis leans on the picture, round the tip of its toe (radians, plus: to the right).
    pub lean: f64,
    /// How much further its ball and its skirt are turned than that, over the straight standing leg: it bows (radians).
    pub bend: f64,
    pub tutu: Tutu,
    pub stand: Leg,
    pub free: Leg,
    /// Whether the free leg goes behind the skirt and the ball (it points up the picture).
    pub behind: bool,
    /// Whether it goes up in front of the skirt instead, which it folds up (it bows, and we see it from beside).
    pub high: bool,
    /// Its arms, and how far they are out (0: there are none).
    pub arms: [Arm; 2],
    pub reach: f64,
    pub tiara: Tiara,
    /// How wide and how tall its ball is squashed.
    pub sx: f64,
    pub sy: f64,
}

/// Which part of it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Part {
    /// What is behind the ball: arms, legs, the skirt.
    Back,
    /// What is before the ball: the skirt's front half, the tiara.
    Front,
    /// The free leg's shoe alone, for on top of whom it meets.
    Shoe,
}

/// Its arms: in a hoop over its head; out to both sides, the hands `down` pixels lower.
pub(in super::super) fn hoop() -> [Arm; 2] {
    [
        Arm::new((-22.0, -10.0), (-44.0, -44.0), (-6.0, -52.0)),
        Arm::new((22.0, -10.0), (44.0, -44.0), (6.0, -52.0)),
    ]
}

pub(in super::super) fn wide(down: f64) -> [Arm; 2] {
    [
        Arm::new((-24.0, -4.0), (-44.0, -16.0 + down), (-60.0, -4.0 + down)),
        Arm::new((24.0, -4.0), (44.0, -16.0 + down), (60.0, -4.0 + down)),
    ]
}

/// One over its head and one out to the side, the way it turns: `side` is where the leg goes.
pub(in super::super) fn fourth(side: f64) -> [Arm; 2] {
    let out = Arm::new((-22.0 * side, -8.0), (-42.0 * side, -20.0), (-58.0 * side, -10.0));
    let high = Arm::new((20.0 * side, -12.0), (30.0 * side, -34.0), (10.0 * side, -46.0));
    if side > 0.0 { [out, high] } else { [high, out] }
}

impl Body {
    /// On one toe, the other foot at its knee, the arms in a hoop.
    pub fn stand(layers: f64) -> Body {
        Body {
            up: UP_TOE,
            lean: 0.0,
            bend: 0.0,
            tutu: Tutu::plate(layers),
            stand: Leg::new((-2.0, 36.0), (-2.0, 50.0), (0.0, 60.0), (1.0, 71.0), -1.0).on_peg(),
            free: Leg::new((8.0, 38.0), (24.0, 50.0), (9.0, 59.0), (2.0, 68.0), 1.0),
            behind: false,
            high: false,
            arms: hoop(),
            reach: 1.0,
            tiara: Tiara::ON,
            sx: 1.0,
            sy: 1.0,
        }
    }

    /// On its way on both toes in tiny steps, `step` of them so far.
    pub fn tiptoe(layers: f64, step: f64) -> Body {
        let lift = |half: f64| 6.0 * dmath::sin(TAU * (0.5 * step + half)).max(0.0);
        let (a, b) = (lift(0.0), lift(0.5));
        let leg = |x: f64, up: f64| {
            Leg::new(
                (7.0 * x, 34.0),
                (9.5 * x, 41.0 - 0.4 * up),
                (8.0 * x, 47.0 - up),
                (6.5 * x, 58.0 - up),
                x,
            )
            .thick(0.92)
        };
        Body {
            up: UP_WALK + 0.8 * dmath::cos(2.0 * TAU * step).abs(),
            stand: leg(-1.0, a),
            free: leg(1.0, b),
            arms: wide(6.0),
            ..Body::stand(layers)
        }
    }

    /// Both knees out, the skirt rising like a soufflé, wound up for what comes.
    pub fn plie(layers: f64) -> Body {
        let leg = |x: f64| Leg::new((8.0 * x, 34.0), (35.0 * x, 43.0), (13.0 * x, 50.0), (5.0 * x, 60.0), x);
        let mut b = Body::stand(layers);
        b.up = UP_PLIE;
        b.stand = leg(-1.0);
        b.free = leg(1.0);
        b.arms = wide(14.0);
        b.tutu.rx = 56.0;
        b.tutu.ry = 14.0;
        b.tutu.at.1 = 25.0;
        b.tutu.droop = -7.0;
        b.sx = 1.06;
        b.sy = 0.94;
        b
    }

    /// In the air, both legs straight out; `side` 1: it flies to the right.
    pub fn leap(layers: f64, side: f64) -> Body {
        let mut b = Body::stand(layers);
        b.up = 58.0;
        let s = side;
        b.stand = Leg::new(
            (-8.0 * s, 40.0),
            (-36.0 * s, 46.0),
            (-60.0 * s, 42.0),
            (-80.0 * s, 33.0),
            s,
        )
        .thick(1.1);
        b.free = Leg::new((8.0 * s, 40.0), (36.0 * s, 46.0), (62.0 * s, 46.0), (84.0 * s, 49.0), s).thick(1.1);
        let back = Arm::new((-22.0 * s, -10.0), (-40.0 * s, -24.0), (-58.0 * s, -16.0));
        let ahead = Arm::new((22.0 * s, -10.0), (40.0 * s, -30.0), (60.0 * s, -32.0));
        b.arms = if s > 0.0 { [back, ahead] } else { [ahead, back] };
        b.tutu.at.1 = 18.0;
        b.tutu.rx = 54.0;
        b.tutu.ry = 12.0;
        b.tutu.droop = -7.0;
        b
    }

    /// Bowed forward, politely, with one leg up behind it on the side `side`.
    pub fn arabesque(layers: f64, side: f64) -> Body {
        let mut b = Body::stand(layers);
        let s = side;
        b.free = Leg::new((8.0 * s, 26.0), (36.0 * s, 16.0), (60.0 * s, 2.0), (77.0 * s, -10.0), s);
        b.stand = Leg::new((0.0, 38.0), (-1.0, 50.0), (0.0, 60.0), (0.0, 71.0), -1.0).on_peg();
        let ahead = Arm::new((-22.0 * s, 0.0), (-42.0 * s, -10.0), (-62.0 * s, -4.0));
        let back = Arm::new((18.0 * s, -16.0), (32.0 * s, -36.0), (50.0 * s, -38.0));
        b.arms = if s > 0.0 { [ahead, back] } else { [back, ahead] };
        b.tutu.roll = -17f64.to_radians() * s;
        b.tutu.ry = 14.0;
        b.tiara.turn = -0.12 * s;
        b
    }

    /// Bowed right down: the skirt stands up behind the ball like a fan, one shoe slides out in front.
    pub fn curtsey(layers: f64) -> Body {
        let mut b = Body::stand(layers);
        b.up = UP_CURTSEY - 16.0;
        b.tutu.at = (0.0, -12.0);
        b.tutu.rx = 56.0;
        b.tutu.ry = 34.0;
        b.stand = Leg::new((-8.0, 14.0), (-30.0, 14.0), (-41.0, 22.0), (-50.0, 30.0), -1.0);
        b.free = Leg::new((10.0, 14.0), (32.0, 18.0), (51.0, 24.0), (69.0, 30.0), 1.0).thick(1.1);
        b.arms = [
            Arm::new((-22.0, -8.0), (-54.0, -32.0), (-74.0, -14.0)),
            Arm::new((22.0, -8.0), (54.0, -32.0), (74.0, -14.0)),
        ];
        b.tiara.off = (0.0, 9.0);
        b.sx = 1.04;
        b.sy = 0.97;
        b
    }

    /// Sitting on the floor in the split.
    pub fn split(layers: f64) -> Body {
        let mut b = Body::leap(layers, 1.0);
        b.up = UP_SPLIT;
        b.stand = Leg::new((-8.0, 34.0), (-36.0, 36.0), (-60.0, 36.0), (-81.0, 39.0), 1.0).thick(1.1);
        b.free = Leg::new((8.0, 34.0), (36.0, 36.0), (60.0, 36.0), (81.0, 39.0), 1.0).thick(1.1);
        b.arms = wide(-10.0);
        b.tutu.at.1 = 21.0;
        b.tutu.ry = 15.0;
        b.tutu.droop = 3.0;
        b
    }

    /// Lying on its back, one leg straight up.
    pub fn lying(layers: f64) -> Body {
        let mut b = Body::stand(layers);
        b.up = 30.0;
        b.tutu.at = (0.0, 2.0);
        b.tutu.rx = 44.0;
        b.tutu.ry = 38.0;
        b.stand = Leg::new((18.0, 18.0), (42.0, 24.0), (62.0, 22.0), (80.0, 25.0), 1.0);
        b.free = Leg::new((20.0, -6.0), (26.0, -32.0), (24.0, -56.0), (27.0, -76.0), 1.0);
        b.arms = [
            Arm::new((-18.0, -16.0), (-44.0, -34.0), (-62.0, -14.0)),
            Arm::new((20.0, 12.0), (34.0, 22.0), (48.0, 16.0)),
        ];
        b.tiara = Tiara {
            off: (-8.0, 4.0),
            turn: -0.66,
            k: 1.0,
        };
        b
    }

    /// From `a` to `b`, `u` of the way (over 1: past it).
    pub fn mix(a: &Body, b: &Body, u: f64) -> Body {
        Body {
            up: lerp(a.up, b.up, u),
            lean: lerp(a.lean, b.lean, u),
            bend: lerp(a.bend, b.bend, u),
            tutu: Tutu::mix(&a.tutu, &b.tutu, u),
            stand: Leg::mix(&a.stand, &b.stand, u),
            free: Leg::mix(&a.free, &b.free, u),
            behind: if u < 0.5 { a.behind } else { b.behind },
            high: if u < 0.5 { a.high } else { b.high },
            arms: std::array::from_fn(|i| Arm::mix(&a.arms[i], &b.arms[i], u)),
            reach: lerp(a.reach, b.reach, u),
            tiara: Tiara {
                off: lerp_p(a.tiara.off, b.tiara.off, u),
                turn: lerp(a.tiara.turn, b.tiara.turn, u),
                k: lerp(a.tiara.k, b.tiara.k, u),
            },
            sx: lerp(a.sx, b.sx, u),
            sy: lerp(a.sy, b.sy, u),
        }
    }

    /// Its free leg stretched `out` of the way (0: the foot at the knee) to the place `toe` (rig pixels), which lies `way`
    /// radians round it on the picture (0 to the right, down is plus). The skirt tips up over the leg.
    pub fn reach(&mut self, toe: P2, way: f64, out: f64) {
        let (c, s) = (dmath::cos(way), dmath::sin(way));
        let out = out.clamp(0.0, 1.15);
        self.behind = s < -0.25;
        let hip = if self.behind {
            (8.0 * c, 22.0)
        } else {
            (8.0 * c, 42.0 - 2.0 * s.abs())
        };
        // foot at the knee, on the side the leg points to
        let tuck = (9.0 * c + 3.0, 64.0);
        let mut leg = Leg::to(hip, lerp_p(tuck, toe, out));
        // what comes towards us is bigger, what goes away smaller
        leg.g = 1.06 + 0.12 * s * out;
        leg.foot = 1.05 + (0.22 * s * out).max(-0.05);
        self.free = leg;
        self.tutu.roll = -19f64.to_radians() * c * out;
        self.tutu.ry = 16.0 + (3.0 * s - 1.5 * c.abs()) * out;
    }

    /// Bowed aside to the side `-x` of the picture, `u` of the way, its free leg going up behind it to the place `toe` (a pixel
    /// of the picture; its foot stands at the pixel `foot`), `out` of the way: the leg folds the skirt up. The higher the
    /// place, the deeper it bows, out of the way.
    pub fn bow(&mut self, foot: P2, toe: P2, k: f64, x: f64, u: f64, out: f64) {
        let high = ((foot.1 - toe.1 - 22.0) / 34.0).clamp(0.0, 1.0) * (1.0 - ((toe.0 - foot.0).abs() / 60.0).min(1.0));
        self.up = lerp(self.up, 64.0 - 8.0 * high, u);
        self.lean -= (0.42 + 0.54 * high) * x * u;
        self.bend -= (0.70 - 0.26 * high) * x * u;
        self.tutu.roll = lerp(self.tutu.roll, -(0.12 + 0.30 * high) * x, u);
        self.tutu.rx = lerp(self.tutu.rx, 42.0, u);
        self.tutu.ry = lerp(self.tutu.ry, 15.0, u);
        self.tutu.at.1 = lerp(self.tutu.at.1, 25.0, u);
        let b = self.board(foot, k);
        let hip = (3.0 * x, 34.0);
        // folded in front of its standing leg until it goes
        let tuck = (10.0 * x, 62.0);
        let mut leg = Leg::straight(hip, lerp_p(tuck, b.back(toe), out.clamp(0.0, 1.15)));
        leg.g = 0.95;
        leg.foot = 1.08;
        self.free = leg;
        self.behind = false;
        self.high = u > 0.5;
    }

    /// The board it is drawn on: its foot at the pixel `foot`, `k` picture pixels to a rig pixel.
    pub fn board(&self, foot: P2, k: f64) -> Board {
        let (s, c) = (dmath::sin(self.lean), dmath::cos(self.lean));
        let at = (foot.0 + self.up * k * s, foot.1 - self.up * k * c);
        Board::new(at, k, self.lean + self.bend, false)
    }

    /// Its standing leg: when it bows, its hip goes with the body and its foot stays where it stands.
    fn standing(&self) -> Leg {
        if self.bend.abs() < 1e-3 {
            return self.stand;
        }
        let (s, c) = (dmath::sin(self.bend), dmath::cos(self.bend));
        let turned = |p: P2| {
            // (round the middle of the ball: the leg as it would hang without the bow)
            (p.0 * c + p.1 * s, -p.0 * s + p.1 * c)
        };
        let leg = &self.stand;
        let (ankle, toe) = (turned(leg.ankle), turned(leg.toe));
        Leg {
            knee: lerp_p(lerp_p(leg.hip, ankle, 0.52), turned(leg.knee), 0.4),
            ankle,
            toe,
            ..*leg
        }
    }

    pub fn draw(&self, b: &Board, part: Part) -> Lay {
        let mut l = Lay::new();
        let stand = self.standing();
        match part {
            Part::Back => {
                for a in &self.arms {
                    a.draw(&mut l, b, self.reach);
                }
                if self.behind {
                    self.free.draw(&mut l, b);
                }
                stand.draw(&mut l, b);
                if !self.behind && !self.high {
                    self.free.draw(&mut l, b);
                }
                if self.tutu.over < 0.3 {
                    self.tutu.draw(&mut l, b);
                }
            }
            Part::Front => {
                if self.tutu.over >= 0.3 {
                    self.tutu.draw(&mut l, b);
                    // (only its tiara looks out at the top)
                    self.tiara.draw(&mut l, b);
                    return l;
                }
                if self.tutu.seats() {
                    self.tutu.draw(&mut l, b);
                    l.keep(|x, y| self.tutu.before(b.back((f64::from(x) + 0.5, f64::from(y) + 0.5))));
                }
                if self.high {
                    self.free.draw(&mut l, b);
                }
                self.tiara.draw(&mut l, b);
            }
            Part::Shoe => self.free.draw_shoe(&mut l, b),
        }
        l
    }
}

/// A rose lying or flying: its head and a stalk with a leaf, turned by `turn`, `k` times its size (14 pixels).
pub(in super::super) fn rose(l: &mut Lay, at: P2, turn: f64, k: f64) {
    if k <= 0.1 {
        return;
    }
    let b = Board::new(at, k, turn, false);
    l.cut(&b, Tone::flat([44, 140, 84]), |c| {
        c.rod((0.0, 0.0), (11.0, 1.0), 2.0, 1.6);
        c.poly(&[(5.0, 1.0), (8.0, 5.0), (10.0, 1.0)]);
    });
    l.cut(&b, Tone::new([226, 40, 72], [150, 16, 58]).lit([255, 128, 140]), |c| {
        c.disc((-1.0, 0.0), 4.2);
    });
    l.cut(&b, Tone::flat([150, 16, 58]).bare(), |c| {
        c.rod((-3.0, 0.0), (0.5, 0.8), 1.2, 1.2);
    });
}
