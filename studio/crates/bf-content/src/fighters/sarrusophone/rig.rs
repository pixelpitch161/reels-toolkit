//! SARRUSOPHONE's T. rex: a jointed skeleton in space, drawn as flat pixel art. Every bone is a tapered rod between
//! two joints (three tones, a one-pixel outline); the skull and the jaw are cut-out profiles given a thickness. The
//! joints are posed ([`Pose`]), turned with the body and drawn far to near, so it can face, stride, bite, swing its
//! tail and run in every direction, with the glass ball in its ribs. Its living skin is the same joints, thicker and
//! green, and grows over the bones part by part ([`Skin`]).
//!
//! Space: x to the right of the screen, y away from the viewer, z up, in ring units, the ball's middle the origin. It
//! is seen from a little above ([`px`]), flatter than the floor is: a creature seen as steeply as the ring's camera
//! sees the floor is all back and no legs. Planted feet are given where the floor is on the screen ([`floor_z`]).

use bf_core::dmath;

use super::canvas::{Canvas, Rgb, mix};

/// A point in the rig's space.
pub(super) type P3 = [f64; 3];

/// Pixels a unit, for a ball of the usual size.
pub(super) const P: f64 = 36.0;
/// The rig's eye: 30 degrees above the floor (its cosine and sine).
const C: f64 = 0.866_025_403_784_438_6;
const S: f64 = 0.5;

/// The outline; bone, lit from above.
pub(super) const OUT: Rgb = [44, 28, 38];
pub(super) const BONE: [Rgb; 3] = [[255, 250, 232], [246, 234, 206], [190, 160, 128]];
/// The living skin: its back, its side (the fighter's own green), its belly and stripes.
pub(super) const SKIN: [Rgb; 3] = [[176, 214, 72], [92, 134, 0], [48, 76, 8]];
/// The eye's amber, the mouth's red, a tooth.
pub(super) const EYE: Rgb = [255, 170, 28];
const MOUTH: Rgb = [150, 40, 48];
const TOOTH: Rgb = [255, 255, 250];
/// The swallowed fire.
pub(super) const EMBER: Rgb = [255, 150, 28];

/// How big the skull is against the drawing it is cut from.
const HS: f64 = 1.26;
/// The skull's profile (x forward, z up, from the joint with the neck), the jaw's (from its hinge), the jaw's hinge.
const SKULL: [(f64, f64); 15] = [
    (-0.05, 0.02),
    (-0.02, 0.19),
    (0.12, 0.25),
    (0.27, 0.28),
    (0.35, 0.21),
    (0.60, 0.19),
    (0.77, 0.15),
    (0.87, 0.06),
    (0.88, -0.05),
    (0.83, -0.11),
    (0.60, -0.14),
    (0.38, -0.09),
    (0.27, -0.08),
    (0.19, -0.17),
    (0.05, -0.17),
];
const JAW: [(f64, f64); 10] = [
    (-0.05, 0.03),
    (-0.05, -0.10),
    (0.10, -0.14),
    (0.45, -0.11),
    (0.70, -0.10),
    (0.78, -0.03),
    (0.76, 0.03),
    (0.45, 0.0),
    (0.22, 0.06),
    (0.08, 0.05),
];
const HINGE: (f64, f64) = (0.05, -0.16);
/// The holes in the near side of the skull: the eye, the window in the snout, the temple, the nostril.
const HOLES: [&[(f64, f64)]; 4] = [
    &[
        (0.20, 0.16),
        (0.25, 0.18),
        (0.30, 0.15),
        (0.29, 0.08),
        (0.25, 0.02),
        (0.22, 0.08),
    ],
    &[(0.37, 0.0), (0.42, 0.12), (0.54, 0.11), (0.58, 0.02), (0.48, -0.02)],
    &[(0.04, 0.12), (0.09, 0.15), (0.13, 0.10), (0.12, -0.04), (0.06, -0.05)],
    &[(0.74, 0.09), (0.79, 0.10), (0.82, 0.05), (0.76, 0.05)],
];
const UPPER_TEETH: [f64; 6] = [0.80, 0.72, 0.64, 0.56, 0.48, 0.41];
const LOWER_TEETH: [f64; 5] = [0.72, 0.62, 0.52, 0.42, 0.33];

/// The spine's joints, hips to neck (the tail grows from the first, the neck from the last).
const SPINE: [P3; 4] = [
    [-0.72, 0.0, 0.18],
    [-0.52, 0.0, 0.50],
    [-0.12, 0.0, 0.71],
    [0.30, 0.0, 0.66],
];
const NECK: [f64; 3] = [0.21, 0.18, 0.14];
/// The left hip (the right one is its mirror), and the thigh's, the shin's and the foot's lengths.
pub(super) const HIP: P3 = [-0.62, 0.24, 0.02];
const THIGH: f64 = 0.50;
const SHIN: f64 = 0.47;
const FOOT: f64 = 0.32;
const SHOULDER: P3 = [0.52, 0.34, 0.12];
const UPPER_ARM: f64 = 0.18;
const FOREARM: f64 = 0.16;
/// A tail bone's length, and the most there are.
pub(super) const TAIL_BONE: f64 = 0.19;
pub(super) const TAIL_MAX: usize = 8;

pub(super) fn rad(a: f64) -> f64 {
    a * (dmath::PI / 180.0)
}

pub(super) fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn mul(a: P3, k: f64) -> P3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len(a: P3) -> f64 {
    dot(a, a).sqrt()
}

/// Turned `a` radians to the left about the upright.
pub(super) fn yawed(v: P3, a: f64) -> P3 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]]
}

/// Tipped `a` radians nose up.
fn pitched(v: P3, a: f64) -> P3 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    [v[0] * c - v[2] * s, v[1], v[0] * s + v[2] * c]
}

/// Where the point is on the screen, in pixels from the ball's middle at `s` times the usual size, and how far away.
pub(super) fn px(v: P3, s: f64) -> ((f64, f64), f64) {
    ((v[0] * P * s, -(v[2] * C + v[1] * S) * P * s), v[1] * C - v[2] * S)
}

/// The rig height at which a point `y` away is drawn `down` pixels under the ball's middle: where a floor point that the
/// ring's camera shows there is, for a foot planted on it.
pub(super) fn floor_z(y: f64, down: f64) -> f64 {
    -(down / P + y * S) / C
}

/// A pose of the body; angles in degrees. Feet are planted apart from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    /// The body's middle, forward and up of where it stands, and how far it is tipped nose up about the hips.
    pub dx: f64,
    pub dz: f64,
    pub pitch: f64,
    /// The three neck bones' angles above the horizon, and the neck's turn to the left.
    pub neck: [f64; 3],
    pub nyaw: f64,
    /// The skull: nose up, turned left of the body; how far the jaw is open.
    pub skull: [f64; 2],
    pub jaw: f64,
    /// The arms: the upper arm's and the forearm's angles above the horizon, and how far the elbows stand out.
    pub arm: [f64; 2],
    pub elbow: f64,
    /// The tail: its first bone's angle above the horizon and how much more each bone after it, then the same for its
    /// turn to its right.
    pub tail: [f64; 4],
    /// The left and right foot's angle, the heel up from under the ankle.
    pub heel: [f64; 2],
}

/// Standing easy.
pub(super) const IDLE: Pose = Pose {
    dx: 0.0,
    dz: 0.0,
    pitch: 0.0,
    neck: [40.0, 65.0, 20.0],
    nyaw: 0.0,
    skull: [-4.0, 0.0],
    jaw: 6.0,
    arm: [-50.0, 20.0],
    elbow: 0.06,
    tail: [4.0, 3.0, 0.0, 0.0],
    heel: [25.0, 25.0],
};

impl Pose {
    /// `u` of the way from `self` to `b`.
    pub fn to(&self, b: &Pose, u: f64) -> Pose {
        let f = |x: f64, y: f64| x + (y - x) * u;
        Pose {
            dx: f(self.dx, b.dx),
            dz: f(self.dz, b.dz),
            pitch: f(self.pitch, b.pitch),
            neck: std::array::from_fn(|i| f(self.neck[i], b.neck[i])),
            nyaw: f(self.nyaw, b.nyaw),
            skull: std::array::from_fn(|i| f(self.skull[i], b.skull[i])),
            jaw: f(self.jaw, b.jaw),
            arm: std::array::from_fn(|i| f(self.arm[i], b.arm[i])),
            elbow: f(self.elbow, b.elbow),
            tail: std::array::from_fn(|i| f(self.tail[i], b.tail[i])),
            heel: std::array::from_fn(|i| f(self.heel[i], b.heel[i])),
        }
    }

    /// Body point `v` in the pose, in the body's own frame, from where the ball would stand upright.
    fn body(&self, v: P3) -> P3 {
        let piv = [HIP[0], 0.0, HIP[2]];
        add(
            pitched(sub(v, piv), rad(self.pitch)),
            [piv[0] + self.dx, 0.0, piv[2] + self.dz],
        )
    }

    /// Where the ball's middle is in this pose (forward, up), from where it would stand upright.
    pub fn ball(&self) -> (f64, f64) {
        let b = self.body([0.0; 3]);
        (b[0], b[2])
    }
}

/// How far the skin has grown over each part, 0 bone to 1 alive: hips and spine, legs, tail, neck, skull, arms.
pub(super) type Skin = [f64; 6];

/// A creature at a moment: its pose, which way it faces, where its feet are, and what it is made of.
#[derive(Clone, Debug)]
pub(super) struct Stand {
    pub pose: Pose,
    /// Which way the body faces and which way the skull does (radians, 0 to the right of the screen, a quarter turn
    /// away from the viewer).
    pub yaw: f64,
    pub skull_yaw: f64,
    /// Which way each tail bone would point if the pose did not turn it (the body's back, a moment ago).
    pub tail_yaw: [f64; TAIL_MAX],
    /// The toe joints of the left and the right foot, in the rig's space.
    pub feet: [P3; 2],
    /// Tail bones it has (a bone that is growing on counts in part).
    pub bones: f64,
    /// Whether the skull is on.
    pub head: bool,
    /// Where the end of the neck is pulled to, and how much.
    pub reach: Option<(P3, f64)>,
    pub skin: Skin,
    /// The glow of swallowed fire in each neck bone.
    pub fire: [f64; 3],
    /// What it holds in its teeth: a burning rock of this radius (0: nothing).
    pub rock: f64,
    /// White for a moment: it was hit.
    pub flash: f64,
    /// The eye's light: 1 as ever, more when it glares.
    pub glare: f64,
    /// How big its skull is for its body (1 grown up).
    pub big: f64,
}

impl Stand {
    /// Standing easy, facing the right.
    pub fn new() -> Stand {
        Stand {
            pose: IDLE,
            yaw: 0.0,
            skull_yaw: 0.0,
            tail_yaw: [dmath::PI; TAIL_MAX],
            feet: [[-0.37, 0.16, -0.94], [-0.62, -0.16, -0.94]],
            bones: 3.0,
            head: true,
            reach: None,
            skin: [0.0; 6],
            fire: [0.0; 3],
            rock: 0.0,
            flash: 0.0,
            glare: 1.0,
            big: 1.0,
        }
    }
}

/// One shape to draw.
#[derive(Clone, Debug)]
enum Shape {
    Rod {
        a: (f64, f64),
        b: (f64, f64),
        ra: f64,
        rb: f64,
        knob: f64,
        tone: [Rgb; 3],
    },
    Poly {
        p: Vec<(f64, f64)>,
        col: Rgb,
        out: bool,
    },
    Rock {
        c: (f64, f64),
        r: f64,
    },
}

/// The parts of the body that are sorted on their own among the balls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Body,
    Tail,
    Head,
}

/// The creature built: its shapes with how far away each is, and where some of it ended up (rig space).
#[derive(Clone, Debug)]
pub(super) struct Built {
    shapes: Vec<(f64, Part, Shape)>,
    s: f64,
    /// Each tail joint, root to tip.
    pub tail: Vec<P3>,
    /// The end of the neck, the middle of the mouth, the snout's tip.
    pub neck: P3,
    pub mouth: P3,
    pub snout: P3,
    flash: f64,
}

/// Blends the bone's tones toward the skin's; new skin is light for a moment.
fn tones(u: f64, band: bool) -> [Rgb; 3] {
    if u <= 0.0 {
        return BONE;
    }
    let base = if band { [SKIN[0], SKIN[2], SKIN[2]] } else { SKIN };
    let fresh = (1.0 - u).clamp(0.0, 1.0);
    std::array::from_fn(|i| mix(base[i], [226, 255, 150], fresh))
}

fn grown(bone: f64, skin: f64, u: f64) -> f64 {
    // it swells a little past its size and settles
    let u = u.clamp(0.0, 1.0);
    let e = u + 0.35 * dmath::sin(dmath::PI * u) * (1.0 - u) * 2.0;
    bone + (skin - bone) * e
}

impl Built {
    /// Where a point of its is, in pixels from the ball's middle, and how far away.
    pub fn on_screen(&self, v: P3) -> ((f64, f64), f64) {
        px(v, self.s)
    }

    #[allow(clippy::too_many_arguments)]
    fn rod(&mut self, part: Part, a: P3, b: P3, ra: f64, rb: f64, tone: [Rgb; 3], knob: f64, bias: f64) {
        let ((pa, za), (pb, zb)) = (px(a, self.s), px(b, self.s));
        let k = P * self.s;
        self.shapes.push((
            0.5 * (za + zb) + bias,
            part,
            Shape::Rod {
                a: pa,
                b: pb,
                ra: ra * k,
                rb: rb * k,
                knob: knob * k,
                tone,
            },
        ));
    }

    fn poly(&mut self, part: Part, p: &[P3], col: Rgb, out: bool, z: f64) {
        let p = p.iter().map(|&v| px(v, self.s).0).collect();
        self.shapes.push((z, part, Shape::Poly { p, col, out }));
    }

    /// Builds creature `st` at `s` times the usual size.
    pub fn new(st: &Stand, s: f64) -> Built {
        let mut m = Built {
            shapes: Vec::with_capacity(160),
            s,
            tail: Vec::new(),
            neck: [0.0; 3],
            mouth: [0.0; 3],
            snout: [0.0; 3],
            flash: st.flash,
        };
        let ps = &st.pose;
        let c0 = ps.body([0.0; 3]);
        // a body point, posed, turned, from the ball's middle
        let at = |v: P3| yawed(sub(ps.body(v), c0), st.yaw);
        let (ku, lu, tu, nu, su, au) = (st.skin[0], st.skin[1], st.skin[2], st.skin[3], st.skin[4], st.skin[5]);
        // which side of the body is the near one
        let near = if dmath::cos(st.yaw) >= 0.0 { -1.0 } else { 1.0 };
        // the spine, and the bar of the hips
        for i in 0..3 {
            let (a, b) = (SPINE[i], SPINE[i + 1]);
            let ra = grown([0.085, 0.075, 0.07][i], [0.24, 0.20, 0.18][i], ku);
            let rb = grown([0.075, 0.07, 0.075][i], [0.20, 0.18, 0.18][i], ku);
            let knob = if ku > 0.0 { 0.0 } else { 0.05 };
            m.rod(Part::Body, at(a), at(b), ra, rb, tones(ku, false), knob, -0.05);
            if ku > 0.6 {
                let f = |u: f64| -> P3 { std::array::from_fn(|j| a[j] + (b[j] - a[j]) * u) };
                m.rod(
                    Part::Body,
                    at(f(0.5)),
                    at(f(0.72)),
                    ra + 0.01,
                    rb + 0.01,
                    [SKIN[2]; 3],
                    0.0,
                    -0.07,
                );
            }
        }
        let bar = grown(0.10, 0.16, ku);
        m.rod(
            Part::Body,
            at([HIP[0], -HIP[1], HIP[2]]),
            at(HIP),
            bar,
            bar,
            tones(ku, false),
            0.0,
            0.0,
        );
        // the ribs: two hooks a side round the glass; they sink into the skin
        if ku < 0.5 {
            for x0 in [-0.22, 0.14] {
                let rr = (0.66f64 * 0.66 - x0 * x0).sqrt();
                for sd in [1.0, -1.0] {
                    let pts: Vec<P3> = [12.0, 30.0, 46.0, 60.0]
                        .iter()
                        .map(|&v| {
                            let t = rad(v);
                            [x0 + 0.05 * dmath::sin(t), sd * rr * dmath::sin(t), rr * dmath::cos(t)]
                        })
                        .collect();
                    let k = 1.0 - ku * 2.0;
                    for (i, w) in pts.windows(2).enumerate() {
                        let i = i as f64;
                        m.rod(
                            Part::Body,
                            at(w[0]),
                            at(w[1]),
                            (0.055 - 0.008 * i) * k,
                            (0.047 - 0.01 * i) * k,
                            tones(0.0, false),
                            0.0,
                            if sd == near { -0.35 } else { 0.0 },
                        );
                    }
                }
            }
        }
        // the legs, from the hips to the planted toes
        let fwd = yawed([1.0, 0.0, 0.0], st.yaw);
        for (i, sd) in [(0, 1.0), (1, -1.0)] {
            let hip = at([HIP[0], sd * HIP[1], HIP[2]]);
            let out = yawed([0.0, sd, 0.0], st.yaw);
            let mut toe = st.feet[i];
            let a = rad(ps.heel[i]);
            let up = add(mul(fwd, -dmath::sin(a) * FOOT), [0.0, 0.0, dmath::cos(a) * FOOT]);
            let mut ankle = add(add(toe, up), mul(out, 0.05));
            let d = sub(ankle, hip);
            let l = len(d).max(1e-6);
            let most = (THIGH + SHIN) * 0.995;
            if l > most * 1.18 {
                // too far to reach: the foot comes off the floor
                let back = mul(d, (most * 1.18 - l) / l);
                ankle = add(ankle, back);
                toe = add(toe, back);
            }
            let d = sub(ankle, hip);
            let l = len(d).max(1e-6);
            let k = (l / most).max(1.0);
            let (th, sh) = (THIGH * k, SHIN * k);
            let u = mul(d, 1.0 / l);
            let along = ((th * th - sh * sh + l * l) / (2.0 * l)).clamp(-th, th);
            let h = (th * th - along * along).max(0.0).sqrt();
            let pole = add(add(fwd, mul(out, 0.55)), [0.0, 0.0, 0.15]);
            let pole = sub(pole, mul(u, dot(pole, u)));
            let pole = mul(pole, 1.0 / len(pole).max(1e-6));
            let knee = add(add(hip, mul(u, along)), mul(pole, h));
            let bias = if sd == near { -0.25 } else { 0.1 };
            let tone = tones(lu, false);
            let kn = if lu > 0.0 { 0.0 } else { 1.0 };
            let g = |b: f64, s: f64| grown(b, s, lu);
            m.rod(
                Part::Body,
                hip,
                knee,
                g(0.095, 0.24),
                g(0.075, 0.13),
                tone,
                0.07 * kn,
                bias,
            );
            m.rod(
                Part::Body,
                knee,
                ankle,
                g(0.07, 0.13),
                g(0.055, 0.07),
                tone,
                0.06 * kn,
                bias,
            );
            m.rod(Part::Body, ankle, toe, g(0.055, 0.07), g(0.06, 0.08), tone, 0.0, bias);
            for ty in [-0.13, 0.0, 0.13] {
                let tip = add(
                    toe,
                    add(
                        mul(fwd, 0.20 - f64::abs(ty) * 0.3),
                        add(mul(yawed([0.0, 1.0, 0.0], st.yaw), ty), [0.0, 0.0, -0.01]),
                    ),
                );
                m.rod(Part::Body, toe, tip, 0.05, 0.03, tone, 0.0, bias - 0.02);
            }
            // the tiny arm
            let s0 = [SHOULDER[0], sd * SHOULDER[1], SHOULDER[2]];
            let (sa, ea) = (rad(ps.arm[0]), rad(ps.arm[1]));
            // arms are held against the horizon, whatever the body does
            let s0 = ps.body(s0);
            let el = add(
                s0,
                [dmath::cos(sa) * UPPER_ARM, sd * ps.elbow, dmath::sin(sa) * UPPER_ARM],
            );
            let ha = add(el, [dmath::cos(ea) * FOREARM, -sd * 0.02, dmath::sin(ea) * FOREARM]);
            let v = |q: P3| yawed(sub(q, c0), st.yaw);
            let tone = tones(au, false);
            m.rod(Part::Body, v(s0), v(el), 0.05, 0.04, tone, 0.0, bias);
            m.rod(Part::Body, v(el), v(ha), 0.04, 0.035, tone, 0.0, bias);
            for dz in [0.05, -0.04] {
                m.rod(
                    Part::Body,
                    v(ha),
                    v(add(ha, [0.08, 0.0, dz])),
                    0.02,
                    0.012,
                    [[255; 3]; 3],
                    0.0,
                    bias,
                );
            }
        }
        // the tail
        let mut q = at(SPINE[0]);
        m.tail.push(q);
        let n = st.bones.max(tu * TAIL_MAX as f64).min(TAIL_MAX as f64);
        for i in 0..TAIL_MAX {
            let part = (n - i as f64).clamp(0.0, 1.0);
            if part <= 0.0 {
                break;
            }
            let e = rad(ps.tail[0] + ps.tail[1] * i as f64);
            let a = st.tail_yaw[i] + rad(ps.tail[2] + ps.tail[3] * i as f64);
            let l = TAIL_BONE * part;
            let d = [
                dmath::cos(a) * dmath::cos(e) * l,
                dmath::sin(a) * dmath::cos(e) * l,
                dmath::sin(e) * l,
            ];
            let to = add(q, d);
            let k = i as f64;
            if tu > 0.0 {
                let r0 = grown(0.10 - 0.008 * k, 0.22 - 0.024 * k, tu);
                m.rod(Part::Tail, q, to, r0, r0 - 0.02, tones(tu, i % 2 == 1), 0.0, 0.02 * k);
            } else {
                let r0 = 0.10 - 0.008 * k;
                m.rod(Part::Tail, add(q, mul(d, 0.14)), to, r0, r0 * 0.7, BONE, 0.04, 0.0);
            }
            q = to;
            m.tail.push(q);
        }
        // the neck
        let mut pts = vec![at(SPINE[3])];
        for i in 0..3 {
            let a = rad(ps.neck[i]);
            let v = yawed(
                [dmath::cos(a) * NECK[i], 0.0, dmath::sin(a) * NECK[i]],
                st.yaw + rad(ps.nyaw),
            );
            pts.push(add(pts[i], v));
        }
        if let Some((to, w)) = st.reach {
            let d = mul(sub(to, pts[3]), w);
            for (i, p) in pts.iter_mut().enumerate() {
                *p = add(*p, mul(d, i as f64 / 3.0));
            }
        }
        m.neck = pts[3];
        if st.head {
            for i in 0..3 {
                let g = st.fire[i].clamp(0.0, 1.0);
                let r = grown(0.075, 0.20, nu) + 0.05 * g;
                let tone = tones(nu, i == 1).map(|c| mix(c, EMBER, 0.85 * g));
                let knob = if nu > 0.0 { 0.0 } else { 0.04 };
                m.rod(Part::Head, pts[i], pts[i + 1], r, r - 0.01, tone, knob, -0.1);
            }
            m.skull(pts[3], st, su);
        }
        m
    }

    /// The skull and the jaw, hung on the end of the neck at `root`.
    fn skull(&mut self, root: P3, st: &Stand, su: f64) {
        let (sp, sy) = (rad(st.pose.skull[0]), st.skull_yaw);
        let jaw = st.pose.jaw;
        let s = |v: P3| add(root, yawed(pitched(mul(v, HS * st.big), sp), sy));
        let j = |v: P3| s(add([HINGE.0, 0.0, HINGE.1], pitched(v, -rad(jaw))));
        self.snout = s([0.88, 0.0, 0.0]);
        self.mouth = s(add([HINGE.0, 0.0, HINGE.1], pitched([0.62, 0.0, 0.0], -rad(jaw * 0.5))));
        let base = px(s([0.4, 0.0, 0.05]), 1.0).1 - 0.6;
        // the side of it that shows
        let near = if dmath::cos(sy) >= 0.0 { -1.0 } else { 1.0 };
        let [cl, cm, cs] = tones(su, false);
        let skull_w = |x: f64| {
            if x < 0.30 {
                0.17
            } else {
                0.17 - (x - 0.30) * (0.08 / 0.58)
            }
        };
        let jaw_w = |x: f64| {
            if x < 0.25 {
                0.15
            } else {
                0.15 - (x - 0.25) * (0.07 / 0.53)
            }
        };
        self.solid(&JAW, &jaw_w, &j, base + 0.1, near, [cl, cm, cs]);
        for x in LOWER_TEETH {
            for sd in [-near, near] {
                let z = base + if sd == near { 0.105 } else { 0.13 };
                self.tooth(x, 0.01, 0.09, sd, &jaw_w, &j, z);
            }
        }
        if jaw > 20.0 {
            let floor = [
                [0.05, -0.10, 0.02],
                [0.70, -0.07, 0.02],
                [0.70, 0.07, 0.02],
                [0.05, 0.10, 0.02],
            ]
            .map(j);
            self.poly(Part::Head, &floor, MOUTH, false, base + 0.104);
        }
        self.solid(&SKULL, &skull_w, &s, base, near, [cl, cm, cs]);
        for x in UPPER_TEETH {
            let z0 = if x > 0.7 || x <= 0.5 { -0.10 } else { -0.13 };
            self.tooth(x, z0, -0.10, near, &skull_w, &s, base + 0.005);
        }
        for (i, h) in HOLES.iter().enumerate() {
            // skin closes the window in the snout and the temple
            if su > 0.3 && (i == 1 || i == 2) {
                continue;
            }
            let p: Vec<P3> = h.iter().map(|&(x, z)| s([x, near * skull_w(x), z])).collect();
            self.poly(Part::Head, &p, OUT, false, base);
        }
        let (e, _) = px(s([0.25, near * skull_w(0.25), 0.11]), self.s);
        let k = self.s;
        let (w, h) = if su > 0.5 { (1.9, 1.5) } else { (1.1, 1.1) };
        let g = st.glare.max(0.0);
        if g > 0.05 {
            let col = mix(EYE, [255, 240, 170], g - 1.0);
            let (w, h) = (w * k * g.sqrt(), h * k * g.sqrt());
            self.shapes.push((
                base - 0.01,
                Part::Head,
                Shape::Poly {
                    p: vec![
                        (e.0 - w, e.1 - h),
                        (e.0 + w * 0.6, e.1 - h),
                        (e.0 + w * 0.6, e.1 + h * 0.6),
                        (e.0 - w, e.1 + h * 0.6),
                    ],
                    col,
                    out: false,
                },
            ));
        }
        if st.rock > 0.0 {
            // the rock sits in the jaws: over the lower one, behind the upper
            let c = add(
                self.mouth,
                yawed(pitched([st.rock * 0.62, 0.0, 0.0], sp - rad(jaw * 0.5)), sy),
            );
            self.shapes.push((
                base + 0.08,
                Part::Head,
                Shape::Rock {
                    c: px(c, self.s).0,
                    r: st.rock * P * self.s,
                },
            ));
        }
    }

    /// A cut-out profile given a thickness: one outline round all of it, its far side, its edge (lit where it looks
    /// up), its near side.
    fn solid(
        &mut self,
        prof: &[(f64, f64)],
        w: &dyn Fn(f64) -> f64,
        f: &dyn Fn(P3) -> P3,
        z: f64,
        near: f64,
        tone: [Rgb; 3],
    ) {
        let n = prof.len();
        let quad = |i: usize| {
            let ((x0, z0), (x1, z1)) = (prof[i], prof[(i + 1) % n]);
            [
                f([x0, -w(x0), z0]),
                f([x1, -w(x1), z1]),
                f([x1, w(x1), z1]),
                f([x0, w(x0), z0]),
            ]
        };
        let side = |sd: f64| -> Vec<P3> { prof.iter().map(|&(x, zz)| f([x, sd * w(x), zz])).collect() };
        for i in 0..n {
            self.poly(Part::Head, &quad(i), tone[2], true, z + 0.06);
        }
        self.poly(Part::Head, &side(near), tone[1], true, z + 0.055);
        self.poly(Part::Head, &side(-near), tone[2], false, z + 0.05);
        for i in 0..n {
            let up = prof[(i + 1) % n].0 > prof[i].0;
            let (col, dz) = if up { (tone[0], 0.02) } else { (tone[2], 0.04) };
            self.poly(Part::Head, &quad(i), col, false, z + dz);
        }
        self.poly(Part::Head, &side(near), tone[1], false, z + 0.01);
    }

    #[allow(clippy::too_many_arguments)]
    fn tooth(&mut self, x: f64, z: f64, h: f64, sd: f64, w: &dyn Fn(f64) -> f64, f: &dyn Fn(P3) -> P3, dep: f64) {
        let t = 0.075;
        let p = [
            f([x - t / 2.0, sd * w(x), z]),
            f([x + t / 2.0, sd * w(x + t / 2.0), z]),
            f([x - t * 0.35, sd * w(x), z + h]),
        ];
        self.poly(Part::Head, &p, TOOTH, false, dep);
    }

    /// Draws the shapes of `part` that are behind (`Some(true)`) or in front of (`Some(false)`) the ball's middle, or
    /// all of them, onto `cv`, the ball's middle at frame point `c`; `t` is the flames' clock.
    pub fn draw(&self, cv: &mut Canvas, c: (f64, f64), part: Part, behind: Option<bool>, t: f64) {
        let mut list: Vec<&(f64, Part, Shape)> = self
            .shapes
            .iter()
            .filter(|(z, p, _)| *p == part && behind.is_none_or(|b| b == (*z > 0.0)))
            .collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        let o = |p: (f64, f64)| (p.0 + c.0, p.1 + c.1);
        for (_, _, s) in list {
            match s {
                Shape::Rod {
                    a,
                    b,
                    ra,
                    rb,
                    knob,
                    tone,
                } => cv.rod(o(*a), o(*b), *ra, *rb, *knob, *tone, OUT),
                Shape::Poly { p, col, out } => {
                    let p: Vec<_> = p.iter().map(|&q| o(q)).collect();
                    cv.poly(&p, *col, out.then_some(OUT));
                }
                Shape::Rock { c, r } => rock(cv, o(*c), *r, t, 1.0),
            }
        }
        if self.flash > 0.0 {
            let k = self.flash;
            cv.recolour(|_, _, c| mix(c, [255; 3], k));
        }
    }
}

/// The skull alone, its joint with the neck at frame point `c`: `yaw` round, tipped `pitch` radians nose up, the jaw
/// `jaw` degrees open, `su` alive.
pub(super) fn draw_skull(cv: &mut Canvas, c: (f64, f64), s: f64, yaw: f64, pitch: f64, jaw: f64, su: f64) {
    let mut st = Stand::new();
    st.pose.skull = [pitch * (180.0 / dmath::PI), 0.0];
    st.pose.jaw = jaw;
    st.skull_yaw = yaw;
    let mut m = Built {
        shapes: Vec::with_capacity(90),
        s,
        tail: Vec::new(),
        neck: [0.0; 3],
        mouth: [0.0; 3],
        snout: [0.0; 3],
        flash: 0.0,
    };
    m.skull([0.0; 3], &st, su);
    m.draw(cv, c, Part::Head, None, 0.0);
}

/// The burning meteor, radius `r` px: a lumpy brown rock with glowing cracks, in a crown of flame (`fire` 0 to 1).
pub(super) fn rock(cv: &mut Canvas, c: (f64, f64), r: f64, t: f64, fire: f64) {
    let m = (r * 1.75 + 4.0).ceil() as i32;
    let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
    let tick = (t * 12.0).floor();
    for y in cy - m..=cy + m {
        for x in cx - m..=cx + m {
            let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
            let d = (dx * dx + dy * dy).sqrt();
            let a = dmath::atan2(dy, dx);
            let lump = r * (1.0 + 0.10 * dmath::sin(a * 5.0 + 1.0) + 0.06 * dmath::sin(a * 9.0));
            let lick = 0.5 + 0.5 * dmath::sin(a * 7.0 + tick * 1.7) * dmath::sin(a * 3.0 - tick * 2.3);
            // flames stand up more than down
            let up = 0.55 + 0.45 * (-dmath::sin(a));
            let flame = r * (1.06 + 0.5 * lick * up * fire);
            if d <= lump {
                let edge = d > lump - 1.4;
                let vein = dmath::sin(dx * 0.42 + 2.1 * dmath::sin(dy * 0.23)) * dmath::cos(dy * 0.37 + 0.8);
                let col = if edge {
                    OUT
                } else if vein.abs() < 0.13 {
                    mix([255, 120, 30], [255, 214, 90], lick)
                } else if dy < -r * 0.15 {
                    [168, 84, 60]
                } else {
                    [112, 52, 48]
                };
                cv.put(x, y, col);
            } else if fire > 0.02 && d <= flame + 2.0 {
                let col = if d > flame {
                    [255, 72, 28]
                } else if d < lump + 0.35 * (flame - lump) {
                    [255, 224, 110]
                } else {
                    [255, 160, 36]
                };
                cv.put(x, y, col);
            }
        }
    }
}
