//! The bull: a real one, black, with a head a third too big, white eyes that look at things, pink ears, a brown forelock and a tail that
//! is never still. [`Bull`] says how it stands, runs, sits or lies; [`Bull::body`] builds it ([`super::body`]).

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::scene::to_world;

use super::body::{Body, F3, Form, Paint, Place, Shot};
use super::draw::{BLACK_EDGE, GOLD, HORN, INK, P2, PINK, W2, lerp, ss};

/// Its hide, dark to light; its muzzle, its forelock, its hooves.
const HIDE: [V3; 6] = [
    [12.0, 9.0, 18.0],
    [18.0, 14.0, 26.0],
    [26.0, 21.0, 36.0],
    [38.0, 31.0, 52.0],
    [60.0, 51.0, 80.0],
    [104.0, 94.0, 134.0],
];
const MUZZLE: [V3; 4] = [
    [96.0, 74.0, 84.0],
    [140.0, 110.0, 116.0],
    [182.0, 150.0, 150.0],
    [214.0, 186.0, 182.0],
];
const LIP: [V3; 3] = [[84.0, 60.0, 72.0], [124.0, 94.0, 102.0], [160.0, 128.0, 130.0]];
const LOCK: [V3; 3] = [[60.0, 36.0, 30.0], [96.0, 58.0, 44.0], [140.0, 92.0, 66.0]];
const HOOF: [V3; 2] = [[40.0, 32.0, 36.0], [74.0, 62.0, 64.0]];
const TONGUE: [V3; 4] = [
    [168.0, 52.0, 88.0],
    [222.0, 88.0, 118.0],
    [246.0, 128.0, 148.0],
    [255.0, 190.0, 200.0],
];
const RING: [V3; 3] = [GOLD[1], GOLD[2], GOLD[4]];

/// How much bigger its head is than a bull's, and its horns.
const HEAD: f32 = 1.5;
const HORNS: f32 = 1.3;
/// How big it is: world units to one of its own (it is some three and a half of them long).
pub(super) const SIZE: f64 = 0.94;

/// How far its middle is before its shoulders' (its units): it is told where its middle is, muzzle to tail.
const MIDDLE: f64 = 0.28;

/// The groups of its pieces: ink goes between them.
const TRUNK: u16 = 1;
const LEGS: u16 = 10;
const SKULL: u16 = 20;

/// How it stands there. Angles in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bull {
    /// Where its middle is (ring frame), how high its hooves are, which way its nose points (ring frame).
    pub(super) at: W2,
    pub(super) z: f64,
    pub(super) th: f64,
    /// Its gallop: how far (radians), and how much of it (0 stands, 1 flat out).
    pub(super) step: f64,
    pub(super) gallop: f64,
    /// Its whole body: nose up, over to its left, flattened (0) and pulled to the left at its rump (a wiggle, its units).
    pub(super) pitch: f64,
    pub(super) roll: f64,
    pub(super) flat: f64,
    pub(super) rump: f64,
    /// Its head: turned to its left, up, and stretched forward (its units).
    pub(super) turn: f64,
    pub(super) nod: f64,
    pub(super) reach: f64,
    /// Where its eyes look, from its head: to its left, up; and how far the lids hang (-1 wide open, 1 shut).
    pub(super) look: P2,
    pub(super) lid: f64,
    /// Each ear: 0 hangs, 0.5 out, 1 up.
    pub(super) ears: P2,
    /// Its tail: to its left (radians), and up (0 hangs, 1 stands).
    pub(super) tail: f64,
    pub(super) flag: f64,
    /// How far its mouth is open (0 to 1), and how far the jaw has slid to its left (chewing).
    pub(super) mouth: f64,
    pub(super) chew: f64,
    /// Its tongue: where its tip is, in its own frame (forward, left, up from the floor), if it is out.
    pub(super) tongue: Option<F3>,
    /// How hard it brakes: its legs stiff before it (0 to 1).
    pub(super) brace: f64,
    /// How far it sits, how far it lies (0 to 1).
    pub(super) sit: f64,
    pub(super) lie: f64,
}

impl Bull {
    /// It stands at `at`, its nose along `th`, and looks straight on.
    pub(super) fn stands(at: W2, th: f64) -> Bull {
        Bull {
            at,
            z: 0.0,
            th,
            step: 0.0,
            gallop: 0.0,
            pitch: 0.0,
            roll: 0.0,
            flat: 0.0,
            rump: 0.0,
            turn: 0.0,
            nod: 0.0,
            reach: 0.0,
            look: (0.0, 0.45),
            lid: -1.0,
            ears: (0.5, 0.5),
            tail: 0.0,
            flag: 0.15,
            mouth: 0.0,
            chew: 0.0,
            tongue: None,
            brace: 0.0,
            sit: 0.0,
            lie: 0.0,
        }
    }

    /// The floor under it.
    fn root(&self) -> Place {
        let d = super::draw::dirv(self.th);
        let back = MIDDLE * SIZE;
        Place::on([self.at[0] - d[0] * back, self.at[1] - d[1] * back], self.z, self.th)
    }

    /// The place `q` on the floor (ring frame), `h` high, as it has it itself: forward, left, up.
    pub(super) fn sees(&self, q: W2, h: f64) -> F3 {
        self.root()
            .finds(to_world(q[0], q[1], h).map(|v| v as f32), SIZE as f32)
    }

    /// Its frames: the floor under it, its trunk, its head.
    fn frames(&self) -> [Place; 3] {
        let k = SIZE as f32;
        let root = self.root();
        let hop = 0.13 * self.gallop * dmath::sin(self.step * 1.0 + 0.6).abs();
        let rock = 0.13 * self.gallop * dmath::sin(self.step + 0.4);
        // (sitting, its rump goes down and its shoulders stay up; lying, all of it goes down)
        let mid = [
            lerp(0.0, 0.05, self.sit) as f32,
            self.rump as f32 * 0.4,
            (lerp(lerp(1.0, 0.98, self.sit), 0.50, self.lie) + hop - 0.12 * self.flat - 0.10 * self.brace) as f32,
        ];
        let trunk = root.sub(
            mid,
            k,
            -0.35 * self.rump,
            self.pitch + rock + 0.62 * self.sit + 0.16 * self.brace - 0.05 * self.lie,
            self.roll,
        );
        // the head carries itself level, whatever the trunk does
        let up = -(self.pitch + rock) * 0.6 - 0.55 * self.sit;
        let head = trunk.sub(
            [
                (1.34 + self.reach) as f32,
                (0.20 * self.turn) as f32,
                (0.16 + 0.35 * self.nod.min(0.0) + 0.10 * self.lie) as f32,
            ],
            k,
            self.turn,
            up + self.nod,
            -0.25 * self.roll,
        );
        [root, trunk, head]
    }

    /// Builds it.
    pub(super) fn body(&self) -> Body {
        let mut b = Body::new(SIZE);
        let k = b.k;
        let frames = self.frames();
        let [root, trunk, _] = frames;
        for f in frames {
            b.frame(f);
        }
        let hide = Paint::Tones(&HIDE);
        let fat = (1.0 - 0.16 * self.flat) as f32;
        let wide = (1.0 + 0.10 * self.flat) as f32;
        let blob = |c: F3, r: F3| Form::Blob([c[0], c[1], c[2] * fat], [r[0], r[1] * wide, r[2] * fat]);
        // the trunk: chest, hump, belly, rump, neck
        for (soft, c, r) in [
            (0.22, [0.32, 0.0, 0.10], [0.70, 0.70, 0.66]),
            (0.22, [0.26, 0.0, 0.58], [0.46, 0.42, 0.44]),
            (0.22, [-0.35, 0.0, -0.02], [0.72, 0.54, 0.50]),
            (0.16, [-0.82, 0.0, 0.04], [0.42, 0.50, 0.48]),
            (0.25, [0.92 + 0.3 * self.reach as f32, 0.0, 0.20], [0.48, 0.44, 0.46]),
        ] {
            b.add(1, TRUNK, soft, hide, blob(c, r));
        }
        if self.sit > 0.0 {
            // its haunches spread
            for s in [-1.0, 1.0] {
                let out = 0.30 * self.sit as f32;
                b.add(1, TRUNK, 0.18, hide, blob([-0.74, s * out, -0.08], [0.48, 0.40, 0.46]));
            }
        }
        // the legs: each hip where the trunk has it, each hoof where the step has it
        let on_floor = |p: F3| -> F3 { root.finds(trunk.at(p, k), k) };
        for (i, (sx, side, ph)) in [
            (0.60, 1.0, 0.0),
            (0.60, -1.0, 0.7),
            (-0.86, 1.0, PI + 0.3),
            (-0.86, -1.0, PI + 1.0),
        ]
        .into_iter()
        .enumerate()
        {
            let front = sx > 0.0;
            let s = side as f32;
            let hip = on_floor([sx as f32, s * 0.36, -0.28]);
            let ph = self.step + ph;
            let g = self.gallop;
            let mut hoof = [
                sx + 0.62 * g * dmath::sin(ph),
                side * 0.36,
                0.05 + 0.42 * g * dmath::cos(ph).max(0.0),
            ];
            // in the air it tucks them up
            let up = ss(0.0, 0.5, self.z) * (1.0 - g).max(0.3);
            hoof[2] += 0.25 * up;
            hoof[0] += if front { 0.30 } else { -0.30 } * up;
            hoof[0] += if front { 0.52 } else { 0.30 } * self.brace;
            // sitting: the front ones stand, the hind ones point out in front
            let sat = if front {
                [0.95, side * 0.34, 0.05]
            } else {
                [-0.10, side * 0.86, 0.08]
            };
            let laid = if front {
                [1.30, side * 0.42, 0.10]
            } else {
                [-0.55, side * 0.72, 0.10]
            };
            for c in 0..3 {
                hoof[c] = lerp(lerp(hoof[c], sat[c], self.sit), laid[c], self.lie);
            }
            let hoof = hoof.map(|v| v as f32);
            let knee = knee(
                hip,
                hoof,
                if front { 0.45 } else { 0.47 },
                if front { 0.35 } else { -0.8 },
                s,
            );
            let grp = LEGS + 2 * i as u16;
            b.add(0, grp, 0.10, hide, Form::Rod(hip, knee, 0.25, 0.17));
            b.add(
                0,
                grp,
                0.06,
                hide,
                Form::Rod(knee, [hoof[0], hoof[1], hoof[2] + 0.08], 0.17, 0.14),
            );
            b.add(
                0,
                grp + 1,
                0.0,
                Paint::Tones(&HOOF),
                Form::Rod(
                    [hoof[0] - 0.01, hoof[1], hoof[2] + 0.07],
                    [hoof[0] + 0.05, hoof[1], hoof[2] + 0.02],
                    0.155,
                    0.17,
                ),
            );
        }
        self.tail(&mut b, hide);
        self.head(&mut b, hide);
        b
    }

    /// Four rods that hang and swing, the last one a brush.
    fn tail(&self, b: &mut Body, hide: Paint) {
        let mut p: F3 = [-1.18, 0.0, 0.26];
        let up = lerp(-1.15, 0.85, self.flag.clamp(0.0, 1.0));
        for i in 0..3 {
            let far = f64::from(i) + 1.0;
            let (yaw, pitch) = (self.tail * 0.55 * far, up - 0.10 * far * (1.0 - self.flag));
            let c = dmath::cos(pitch);
            let l = 0.27;
            let q = [
                p[0] - (l * c * dmath::cos(yaw)) as f32,
                p[1] + (l * c.max(0.35) * dmath::sin(yaw)) as f32,
                p[2] + (l * dmath::sin(pitch)) as f32,
            ];
            b.add(1, 30, 0.03, hide, Form::Rod(p, q, 0.075, 0.06));
            p = q;
        }
        let r = 0.12;
        let d = [
            -(0.13 * dmath::cos(up)) as f32,
            (0.10 * dmath::sin(self.tail * 1.6)) as f32,
            (0.16 * dmath::sin(up)) as f32,
        ];
        b.add(
            1,
            30,
            0.04,
            hide,
            Form::Rod(p, [p[0] + d[0], p[1] + d[1], p[2] + d[2]], r, 0.05),
        );
    }

    fn head(&self, b: &mut Body, hide: Paint) {
        let h = |x: f32, y: f32, z: f32| [x * HEAD, y * HEAD, z * HEAD];
        const F: usize = 2;
        b.add(F, SKULL, 0.1, hide, Form::Blob([0.0; 3], [0.50, 0.45, 0.42]));
        let open = self.mouth as f32;
        let slid = self.chew as f32;
        b.add(
            F,
            SKULL + 1,
            0.0,
            Paint::Tones(&LIP),
            Form::Blob(
                h(0.24, 0.06 * slid, -0.33 - 0.17 * open),
                [0.31, 0.27, 0.13 + 0.03 * open],
            ),
        );
        b.add(
            F,
            SKULL + 2,
            0.0,
            Paint::Tones(&MUZZLE),
            Form::Blob(h(0.28, 0.0, -0.13), [0.36, 0.37, 0.25]),
        );
        for q in [-0.14f32, 0.0, 0.14] {
            b.add(
                F,
                SKULL + 3,
                0.06,
                Paint::Tones(&LOCK),
                Form::Blob(
                    h(0.0 + 0.07 * f32::from(u8::from(q == 0.0)), q, 0.33),
                    [0.18, 0.16, 0.13],
                ),
            );
        }
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let g = SKULL + 4 + 8 * i as u16;
            let c = |x: f32, y: f32, z: f32| [x * HORNS, s * (y * HORNS + 0.05), z * HORNS + 0.07];
            b.add(
                F,
                g,
                0.03,
                Paint::Tones(&HORN),
                Form::Rod(c(-0.10, 0.20, 0.22), c(-0.08, 0.60, 0.27), 0.18, 0.16),
            );
            b.add(
                F,
                g,
                0.06,
                Paint::Tipped(&HORN, 0.80, [70.0, 50.0, 44.0]),
                Form::Rod(c(-0.08, 0.60, 0.27), c(0.06, 0.88, 0.70), 0.16, 0.04),
            );
            let ear = if i == 0 { self.ears.0 } else { self.ears.1 };
            let a = (ear - 0.62) * 1.7;
            let (co, si) = (dmath::cos(a) as f32, dmath::sin(a) as f32);
            let root = h(0.02, s * 0.30, -0.02);
            let at = |l: f32, x: f32, z: f32| [root[0] + x, root[1] + s * (l * co - z * si), root[2] + l * si + z * co];
            b.add(
                F,
                g + 1,
                0.05,
                Paint::Tones(&EAR),
                Form::Rod(at(0.05, 0.0, 0.0), at(0.36, 0.0, 0.0), 0.12, 0.21),
            );
            b.add(
                F,
                g + 1,
                0.05,
                Paint::Tones(&EAR),
                Form::Rod(at(0.36, 0.0, 0.0), at(0.70, 0.0, 0.02), 0.21, 0.05),
            );
            b.add(
                F,
                g + 2,
                0.03,
                Paint::Tones(&PINK),
                Form::Rod(at(0.26, 0.13, 0.05), at(0.60, 0.07, 0.05), 0.12, 0.05),
            );
            // (both eyes look at the same thing: a little wall-eyed, like every bull)
            let (yaw, up) = (self.look.0 + 0.10 * f64::from(s), self.look.1);
            let look = [
                (dmath::cos(yaw) * dmath::cos(up)) as f32,
                (dmath::sin(yaw) * dmath::cos(up)) as f32,
                dmath::sin(up) as f32,
            ];
            b.add(
                F,
                g + 3,
                0.0,
                Paint::Eye(look, 0.80, self.lid as f32, &LID),
                Form::Blob(h(0.24, s * 0.165, 0.155), [0.18, 0.185, 0.20]),
            );
            b.add(
                F,
                g + 4,
                0.0,
                Paint::Tones(&DARK),
                Form::Blob(h(0.475, s * 0.12, -0.07), [0.06, 0.09, 0.075]),
            );
        }
        b.add(
            F,
            SKULL + 20,
            0.0,
            Paint::Tones(&RING),
            Form::Rod(h(0.55, 0.06, -0.22), h(0.55, -0.06, -0.22), 0.05, 0.05),
        );
        if let Some(tip) = self.tongue {
            self.lick(b, tip);
        }
    }

    /// The tongue: out of its mouth, down, and up again at the tip, in the floor's frame.
    fn lick(&self, b: &mut Body, tip: F3) {
        let [root, _, head] = self.frames();
        let p0 = root.finds(head.at([0.42, 0.0, -0.40], b.k), b.k);
        let p1 = [
            p0[0] + (tip[0] - p0[0]) * 0.55,
            p0[1] + (tip[1] - p0[1]) * 0.35,
            p0[2].min(tip[2]) - 0.42,
        ];
        let at = |u: f32| -> F3 {
            std::array::from_fn(|c| (1.0 - u) * (1.0 - u) * p0[c] + 2.0 * u * (1.0 - u) * p1[c] + u * u * tip[c])
        };
        const N: usize = 5;
        for i in 0..N {
            let (u, v) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
            let r = |u: f32| 0.15 + 0.06 * u;
            b.add(0, 60, 0.05, Paint::Tones(&TONGUE), Form::Rod(at(u), at(v), r(u), r(v)));
        }
    }

    /// Where the point `p` of its head (its units) is in the world.
    pub(super) fn head_at(&self, p: F3) -> V3 {
        self.frames()[2].at(p, SIZE as f32).map(f64::from)
    }

    /// Where its eye on the side `s` (1: its left) is in the world.
    pub(super) fn eye_at(&self, s: f32) -> V3 {
        self.head_at([0.24 * HEAD, s * 0.165 * HEAD, 0.155 * HEAD])
    }

    /// It, as the camera sees it.
    pub(super) fn shoot(&self, cam: &Cam) -> Option<Shot> {
        self.body().shoot(cam)
    }

    /// The line round it on a dark floor.
    pub(super) fn edge(dark: f64) -> Option<(V3, f64)> {
        (dark > 0.0).then_some((BLACK_EDGE, dark.min(1.0)))
    }
}

const EAR: [V3; 5] = [HIDE[1], HIDE[2], HIDE[3], HIDE[4], HIDE[5]];
const DARK: [V3; 1] = [INK];
/// The lid of an eye.
const LID: [V3; 3] = [[46.0, 38.0, 62.0], [84.0, 74.0, 110.0], [134.0, 122.0, 164.0]];

/// The knee between a hip and a hoof, each half `l` long: it goes `way` forward (or back), a little out to its side `s`.
fn knee(a: F3, b: F3, l: f32, way: f32, s: f32) -> F3 {
    let m: F3 = std::array::from_fn(|i| (a[i] + b[i]) / 2.0);
    let d: F3 = std::array::from_fn(|i| (b[i] - a[i]) / 2.0);
    let half2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    let out = (l * l - half2).max(0.0).sqrt();
    // (square to the leg, in the plane of its walk)
    let n = [-d[2] * way.signum(), 0.0, d[0] * way.signum()];
    let n = if n[0] * way < 0.0 { n.map(|v| -v) } else { n };
    let nl = (n[0] * n[0] + n[2] * n[2]).sqrt().max(1e-6);
    let out = out.min(0.5) * way.abs().min(1.0);
    [
        m[0] + n[0] / nl * out,
        m[1] + s * 0.06 * out.min(1.0),
        (m[2] + n[2] / nl * out).max(0.12),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighters::baritone_horn::look::form2::draw::dirv;
    use bf_core::dmath::TAU;

    fn cam() -> Cam {
        Cam::new([0.12, 0.25, 0.0], 27.5, 0.0, 58.0, 36.0, Some(288.0), 0.0, 0.1)
    }

    /// The box round it on the picture.
    fn size(b: &Bull) -> (i64, i64) {
        let shot = b.shoot(&cam()).unwrap();
        let on = |x: i64, y: i64| shot.depth(x, y).is_some();
        let xs: Vec<i64> = (0..360).filter(|&x| (0..640).any(|y| on(x, y))).collect();
        let ys: Vec<i64> = (0..640).filter(|&y| (0..360).any(|x| on(x, y))).collect();
        (xs[xs.len() - 1] - xs[0] + 1, ys[ys.len() - 1] - ys[0] + 1)
    }

    #[test]
    fn it_is_some_three_balls_long() {
        // across the picture, and along the way the camera looks
        let (w, h) = size(&Bull::stands([0.0; 2], -PI / 4.0));
        assert!((115..=145).contains(&w) && (75..=105).contains(&h), "{w} x {h}");
        let (w, h) = size(&Bull::stands([0.0; 2], PI / 4.0));
        assert!((75..=105).contains(&w) && (95..=125).contains(&h), "{w} x {h}");
    }

    #[test]
    fn its_middle_is_where_it_is_told_to_be() {
        for i in 0..8 {
            let th = TAU * f64::from(i) / 8.0;
            let b = Bull::stands([0.7, -0.4], th);
            let d = dirv(th);
            // its muzzle before that, on the way it looks
            let nose = b.head_at([0.9, 0.0, 0.0]);
            let mid = to_world(0.7, -0.4, 0.0);
            let way = to_world(d[0], d[1], 0.0);
            let ahead = (nose[0] - mid[0]) * way[0] + (nose[2] - mid[2]) * way[2];
            assert!(ahead > 1.2 && ahead < 2.6, "{ahead}");
        }
    }
}
