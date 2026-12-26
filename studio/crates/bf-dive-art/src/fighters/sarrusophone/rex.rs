//! The skeleton of a T. rex that comes round the Sarrusophone while it plays a move: the ball sits in its ribs. It is the
//! dinosaur of the Boxing ring (`bf-content/src/fighters/sarrusophone/rig.rs`): the same skull, the same tiny arms.
//!
//! It is seen from its side, always, and flipped when it looks the other way. Its points are on the page that faces the
//! viewer, counted from the middle of its ball: x ahead, y up. Every bone is put where a [`Rex`] says, so all that it does is
//! a few numbers that change.

use crate::fighters::prelude::*;

/// Bone in the light, and its three darker neighbours.
pub const BONE: V3 = [250.0, 236.0, 200.0];
pub const PALE: V3 = [255.0, 252.0, 236.0];
pub const SHADE: V3 = [214.0, 184.0, 138.0];
/// The far side of it.
pub const FAR: V3 = [196.0, 166.0, 130.0];
/// What is on the far side of its empty belly.
const BEHIND: V3 = [138.0, 108.0, 112.0];
/// The line round each bone, and what is dark in its skull.
pub const DARK: V3 = [58.0, 38.0, 46.0];
const EYE: V3 = [255.0, 176.0, 40.0];
const MOUTH: V3 = [196.0, 44.0, 52.0];
const TOOTH: V3 = [255.0, 255.0, 250.0];
const LINE: f64 = 2.4;

/// How far its ball is off the boards while it stands in there.
pub const LIFT: f64 = 40.0;
/// How a step up on the page goes over the floor and up.
pub const H: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// How big the skull is against its drawing.
const HS: f64 = 98.0;
/// The skull, from its joint with the neck; the jaw, from its hinge; the hinge; and the holes in it.
const SKULL: [(f64, f64); 15] = [
    (-0.05, 0.02),
    (-0.02, 0.19),
    (0.12, 0.25),
    (0.27, 0.29),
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
    (0.10, -0.15),
    (0.45, -0.13),
    (0.70, -0.12),
    (0.79, -0.04),
    (0.76, 0.03),
    (0.45, 0.0),
    (0.22, 0.06),
    (0.08, 0.05),
];
const HINGE: (f64, f64) = (0.05, -0.16);
const SOCKET: [(f64, f64); 6] = [
    (0.17, 0.15),
    (0.24, 0.20),
    (0.32, 0.16),
    (0.31, 0.06),
    (0.25, 0.0),
    (0.19, 0.06),
];
const WINDOW: [(f64, f64); 5] = [(0.40, 0.0), (0.44, 0.12), (0.56, 0.11), (0.60, 0.02), (0.50, -0.03)];
const TEMPLE: [(f64, f64); 5] = [(0.03, 0.12), (0.08, 0.15), (0.12, 0.10), (0.11, -0.05), (0.05, -0.06)];
const NOSE: [(f64, f64); 4] = [(0.73, 0.09), (0.79, 0.10), (0.82, 0.04), (0.75, 0.03)];

/// Its bones, as they come and go: each group flies by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Hips,
    Spine,
    Ribs,
    FarLeg,
    NearLeg,
    FarArm,
    NearArm,
    Tail,
    Neck,
    Skull,
}

/// How many there are.
pub const PARTS: usize = 10;
/// How many ribs there are on each side of its empty belly.
pub const CAGE: usize = 4;

/// What its tail does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tail {
    /// Curled up behind it, at home, swinging by so much.
    Home(f64),
    /// Straight as a bat, so long, at such an angle on the page (a quarter turn: straight up).
    Bat(f64, f64),
    /// None: it is drawn elsewhere.
    None,
}

/// The skeleton as it stands at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Rex {
    /// The middle of its ball.
    pub at: P3,
    /// Which way it looks: 1 to the right, -1 to the left, and between while it turns round.
    pub face: f64,
    /// How big it is, about its ball.
    pub size: f64,
    /// Its body tipped nose up about the ball, radians on the page.
    pub tilt: f64,
    /// The way it goes rises by this on the page (it runs to the back or to the front): all of it goes along.
    pub slope: f64,
    /// Where the skull is, beside where it is at rest; its nose up; how far the jaw is open (all radians but the first).
    pub head: (f64, f64),
    pub nose: f64,
    pub jaw: f64,
    /// How big the skull is against the usual.
    pub big: f64,
    /// Which way the skull looks against its body: 1 ahead, -1 back over its shoulder.
    pub look: f64,
    /// Upper arm and forearm of the near and the far one, radians over the level.
    pub arms: [(f64, f64); 2],
    /// How far they reach out.
    pub reach: f64,
    /// Where the near and the far foot are, beside where they are at rest.
    pub feet: [(f64, f64); 2],
    /// Its heels up: 1 on tiptoe.
    pub tiptoe: f64,
    pub tail: Tail,
    /// How far it is stretched out: 1 is an empty belly of two squares behind its ball.
    pub belly: f64,
    /// How far each part is from its place: 0 there, 1 out where it flies from.
    pub apart: [f64; PARTS],
    /// Where each part is held instead (from where it is at rest, turned by): what is put together wrong.
    pub wrong: [Option<((f64, f64), f64)>; PARTS],
    /// How far each rib of its belly swings from a knock.
    pub rings: [f64; CAGE],
}

impl Rex {
    /// Standing at rest round the ball at `at`.
    pub fn new(at: P3, face: f64) -> Rex {
        Rex {
            at,
            face,
            size: 1.0,
            tilt: 0.0,
            slope: 0.0,
            head: (0.0, 0.0),
            nose: 0.0,
            jaw: 0.10,
            big: 1.0,
            look: 1.0,
            arms: [(-0.7, 0.5), (-0.6, 0.6)],
            reach: 1.0,
            feet: [(0.0, 0.0); 2],
            tiptoe: 0.0,
            tail: Tail::Home(0.0),
            belly: 0.0,
            apart: [0.0; PARTS],
            wrong: [None; PARTS],
            rings: [0.0; CAGE],
        }
    }

    /// Where the boards are on its page, under its ball.
    fn floor(&self) -> f64 {
        -self.at.2 * H / self.size.max(0.05)
    }

    /// A point of part `part` on the page: tipped with the body, flown off, flipped.
    fn on(&self, part: Part, p: (f64, f64)) -> (f64, f64) {
        // (the legs hang straight down from the hips, wherever those are)
        let legs = matches!(part, Part::NearLeg | Part::FarLeg);
        let mut p = if legs { p } else { rot(p, self.tilt + self.slope) };
        let i = part as usize;
        if let Some((by, a)) = self.wrong[i] {
            let c = MIDDLES[i];
            let q = rot((p.0 - c.0, p.1 - c.1), a);
            p = (c.0 + q.0 + by.0, c.1 + q.1 + by.1);
        }
        let k = self.apart[i];
        if k != 0.0 {
            let (c, a) = (MIDDLES[i], AWAY[i]);
            let q = rot((p.0 - c.0, p.1 - c.1), a.2 * k);
            p = (c.0 + q.0 + a.0 * k, c.1 + q.1 + a.1 * k);
        }
        (self.size * self.face * p.0, self.size * p.1)
    }

    /// Point `p` of its body in the world.
    pub fn world(&self, p: (f64, f64)) -> P3 {
        let p = rot(p, self.tilt + self.slope);
        Place::facing(self.at, 0.0).point((self.size * self.face * p.0, self.size * p.1))
    }

    /// Where its tail begins, on its page.
    pub fn hips(&self) -> (f64, f64) {
        (-48.0 - 150.0 * self.belly, 2.0 - 8.0 * self.belly)
    }

    /// The end of its neck.
    fn joint(&self) -> (f64, f64) {
        (38.0 + self.head.0, 64.0 + self.head.1)
    }

    /// A point of the skull, or of the jaw, given as they are.
    fn skull(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (x, y) = rot((x * HS * self.big, y * HS * self.big), self.nose);
        let j = self.joint();
        // (it turns about its own middle)
        let turn = self.look * x + 0.32 * HS * self.big * (1.0 - self.look) * 0.5;
        (j.0 + turn, j.1 + y)
    }

    fn jaw_at(&self, p: (f64, f64)) -> (f64, f64) {
        let q = rot(p, -self.jaw);
        self.skull((HINGE.0 + q.0, HINGE.1 + q.1))
    }

    /// Where the middle of its open mouth is in the world.
    pub fn mouth(&self) -> P3 {
        let q = rot((0.52, 0.0), -0.5 * self.jaw);
        self.world(self.skull((HINGE.0 + q.0, HINGE.1 + q.1)))
    }

    /// Puts its tail on top of its skull, turned by `a` (`k` 1), or where a tail belongs (`k` 0).
    pub fn tail_on_head(&mut self, k: f64, a: f64) {
        let (c, hips, crown) = (MIDDLES[Part::Tail as usize], self.hips(), self.skull((0.17, 0.27)));
        let root = rot((hips.0 - c.0, hips.1 - c.1), a);
        let by = (crown.0 - c.0 - root.0, crown.1 - c.1 - root.1);
        self.wrong[Part::Tail as usize] = Some(((by.0 * k, by.1 * k), a * k));
    }

    /// Where the top of its skull is in the world.
    pub fn crown(&self) -> P3 {
        self.world(self.skull((0.27, 0.29)))
    }

    /// Draws it: what is behind its ball, and what is before it.
    pub fn draw(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        let mut far = Tool::new(Place::facing(behind(self.at, 22.0), 0.0));
        self.behind_it(&mut far);
        fx.tool(far);
        let mut near = Tool::new(Place::facing(behind(self.at, -10.0), 0.0));
        self.before_it(&mut near);
        fx.tool(near);
    }

    fn behind_it(&self, t: &mut Tool) {
        if self.wrong[Part::Tail as usize].is_none() {
            self.tail(t);
        }
        self.leg(t, Part::FarLeg, FAR);
        self.arm(t, Part::FarArm, mix(FAR, BONE, 0.45));
        self.cage(t, false);
        self.spine(t);
    }

    fn before_it(&self, t: &mut Tool) {
        self.ribs(t);
        self.cage(t, true);
        self.leg(t, Part::NearLeg, BONE);
        self.neck(t);
        if self.wrong[Part::Tail as usize].is_some() {
            self.tail(t);
        }
        self.head(t);
        self.arm(t, Part::NearArm, BONE);
    }

    /// Whether a part is there at all: it is not before it has set off, nor once it has got away.
    fn has(&self, part: Part) -> bool {
        self.apart[part as usize] < 1.0
    }

    /// A bone of `part` through these points.
    fn bone(&self, t: &mut Tool, part: Part, pts: &[(f64, f64)], r0: f64, r1: f64, col: V3) {
        if !self.has(part) {
            return;
        }
        let pts: Vec<(f64, f64)> = pts.iter().map(|&p| self.on(part, p)).collect();
        let k = self.size;
        t.taper(&pts, r0 * k + LINE, r1 * k + LINE, DARK).flat();
        t.taper(&pts, r0 * k, r1 * k, col);
    }

    fn knob(&self, t: &mut Tool, part: Part, p: (f64, f64), r: f64, col: V3) {
        if !self.has(part) {
            return;
        }
        let p = self.on(part, p);
        t.dot(p, r * self.size + LINE, DARK).flat();
        t.dot(p, r * self.size, col);
    }

    fn tail(&self, t: &mut Tool) {
        let hips = self.hips();
        let bones: Vec<((f64, f64), f64)> = match self.tail {
            Tail::None => return,
            Tail::Home(wag) => {
                let (mut p, mut a) = (hips, 3.25 + 0.2 * wag);
                (0..6)
                    .map(|i| {
                        let i = f64::from(i);
                        p = polar(p, a, 16.5 - 1.2 * i);
                        a -= 0.38 + 0.10 * wag * i;
                        (p, 10.5 - 1.15 * i)
                    })
                    .collect()
            }
            Tail::Bat(long, a) => (1..=9)
                .map(|i| {
                    let u = f64::from(i) / 9.0;
                    (polar(hips, a, long * u), 12.0 - 2.5 * u)
                })
                .collect(),
        };
        for &(p, r) in bones.iter().rev() {
            self.knob(t, Part::Tail, p, r, BONE);
        }
    }

    fn spine(&self, t: &mut Tool) {
        // round the back of its ball, and straight on over its empty belly
        let hips = self.hips();
        let k = self.belly;
        const N: u32 = 6;
        if k > 0.05 {
            const M: u32 = 7;
            let on = |u: f64| (lerp(hips.0, -34.0, u), lerp(hips.1 + 24.0, 42.0, u) + 10.0 * bump(u));
            self.bone(t, Part::Spine, &[on(0.0), on(0.3), on(0.6), on(1.0)], 5.0, 5.0, SHADE);
            for i in 0..M {
                let p = on(f64::from(i) / f64::from(M));
                self.vertebra(t, p, 0.5 * dmath::PI, 9.0);
            }
        }
        for i in 0..N {
            let u = f64::from(i) / f64::from(N - 1);
            let a = lerp(lerp(2.75, 2.1, k), 0.82, u);
            self.vertebra(t, polar((0.0, 0.0), a, 49.0), a, 8.6);
        }
        // the hips
        let h = [
            (-14.0, 10.0),
            (4.0, 22.0),
            (20.0, 12.0),
            (12.0, -8.0),
            (-4.0, -18.0),
            (-16.0, -6.0),
        ];
        let pts: Vec<(f64, f64)> = h.iter().map(|q| (hips.0 + q.0, hips.1 + q.1)).collect();
        self.plate(t, Part::Hips, &pts, BONE);
    }

    /// One bone of its back, with its thorn that looks the way `a`.
    fn vertebra(&self, t: &mut Tool, p: (f64, f64), a: f64, r: f64) {
        self.bone(t, Part::Spine, &[p, polar(p, a, 1.75 * r)], 0.42 * r, 0.3 * r, SHADE);
        self.knob(t, Part::Spine, p, r, BONE);
    }

    fn plate(&self, t: &mut Tool, part: Part, pts: &[(f64, f64)], col: V3) {
        if !self.has(part) {
            return;
        }
        let pts: Vec<(f64, f64)> = pts.iter().map(|&p| self.on(part, p)).collect();
        for i in 0..pts.len() {
            t.rod(pts[i], pts[(i + 1) % pts.len()], LINE, DARK).flat();
        }
        t.slab(&pts, col);
    }

    /// The ribs of its chest, claws that hold its ball from above.
    fn ribs(&self, t: &mut Tool) {
        for (a, ends) in [(2.35, (-31.0, -4.0)), (1.65, (0.0, 17.0)), (1.0, (31.0, 10.0))] {
            let top = polar((0.0, 0.0), a, 47.0);
            let mid = (0.5 * (top.0 + ends.0) - 3.0, 0.5 * (top.1 + ends.1) + 4.0);
            self.bone(t, Part::Ribs, &[top, mid, ends], 4.6, 2.6, BONE);
        }
    }

    /// Where rib `i` of its empty belly hangs from, ahead.
    pub fn rib(&self, i: usize) -> f64 {
        -50.0 - (16.0 + 33.0 * i as f64) * self.belly
    }

    /// The ribs of its empty belly on its near or its far side.
    fn cage(&self, t: &mut Tool, near: bool) {
        let k = seg(self.belly, 0.12, 0.5);
        if k <= 0.0 {
            return;
        }
        for i in 0..CAGE {
            let (x, rings) = (self.rib(i), self.rings[i]);
            // (the far ones are only a shadow, or nobody saw who is in there)
            let (x, col, thick) = if near { (x, BONE, 1.0) } else { (x + 15.0, BEHIND, 0.8) };
            let out = if near { -14.0 } else { 7.0 };
            let pts = [
                (x, 44.0),
                (x + out + 3.0 * rings, 24.0),
                (x + 1.15 * out + 7.0 * rings, -4.0 * k),
                (x + 0.8 * out + 8.0 * rings, -28.0 * k),
                (x + 6.0 + 5.0 * rings, -46.0 * k),
            ];
            let hot = 0.8 * rings.abs().min(1.0);
            let col = if near { mix(col, [255.0, 226.0, 90.0], hot) } else { col };
            self.bone(t, Part::Ribs, &pts, 4.4 * thick, 2.8 * thick, col);
        }
    }

    fn leg(&self, t: &mut Tool, part: Part, col: V3) {
        let near = part == Part::NearLeg;
        let (hx, hy) = self.hips();
        let step = self.feet[usize::from(!near)];
        let hip = if near {
            (hx + 4.0, hy - 7.0)
        } else {
            (hx + 14.0, hy - 3.0)
        };
        // (the boards under it rise as its way does)
        let rises = rot(hip, self.slope).1 - hip.1;
        let hip = rot(hip, self.tilt + self.slope);
        let floor = self.floor() + rises + if near { -1.0 } else { 7.0 };
        let toe = (
            hip.0 + step.0 + if near { 12.0 } else { 28.0 },
            floor + step.1 + 4.0 + 7.0 * self.tiptoe,
        );
        let ankle = (toe.0 - 13.0 + 5.0 * self.tiptoe, toe.1 + 17.0 + 6.0 * self.tiptoe);
        let (a, b) = (30.0, 27.0);
        let d = dist(hip, ankle).max(1.0);
        let (a, b) = if d > a + b {
            (a * d / (a + b), b * d / (a + b))
        } else {
            (a, b)
        };
        let along_it = ((a * a - b * b + d * d) / (2.0 * d)).clamp(-a, a);
        let out = (a * a - along_it * along_it).max(0.0).sqrt();
        let u = ((ankle.0 - hip.0) / d, (ankle.1 - hip.1) / d);
        // (its knee looks ahead)
        let knee = (hip.0 + u.0 * along_it - u.1 * out, hip.1 + u.1 * along_it + u.0 * out);
        for (dx, dy) in [(15.0, 5.0), (18.0, -1.0), (11.0, -6.0)] {
            let tip = (toe.0 + dx, toe.1 + dy - 4.0 * self.tiptoe.min(1.0) - 1.0);
            self.bone(t, part, &[toe, tip], 4.0, 2.2, col);
        }
        self.bone(t, part, &[ankle, toe], 5.0, 5.0, col);
        self.bone(t, part, &[knee, ankle], 6.4, 4.6, col);
        self.bone(t, part, &[hip, knee], 10.5, 7.0, col);
    }

    fn arm(&self, t: &mut Tool, part: Part, col: V3) {
        let near = part == Part::NearArm;
        let (up, fore) = self.arms[usize::from(!near)];
        let shoulder = if near { (42.0, -3.0) } else { (52.0, 6.0) };
        let elbow = polar(shoulder, up, 14.0 * self.reach);
        let hand = polar(elbow, fore, 13.0 * self.reach);
        // (two claws, spread)
        for a in [0.75, -0.65] {
            self.bone(t, part, &[hand, polar(hand, fore + a, 11.0)], 2.6, 1.4, PALE);
        }
        self.bone(t, part, &[elbow, hand], 4.2, 3.8, col);
        self.bone(t, part, &[shoulder, elbow], 5.6, 4.2, col);
    }

    fn neck(&self, t: &mut Tool) {
        let (a, z) = ((36.0, 34.0), self.joint());
        let far = dist(a, z);
        let mid = (0.5 * (a.0 + z.0) + 0.18 * far, 0.5 * (a.1 + z.1) - 0.04 * far);
        for i in 0..4 {
            let u = f64::from(i) / 3.0;
            let p = along(along(a, mid, u), along(mid, z, u), u);
            self.knob(t, Part::Neck, p, 8.4, BONE);
        }
    }

    fn head(&self, t: &mut Tool) {
        if !self.has(Part::Skull) {
            return;
        }
        let on = |p: (f64, f64)| self.on(Part::Skull, p);
        let put = |t: &mut Tool, pts: &[(f64, f64)], col: V3, line: bool| {
            if line {
                for i in 0..pts.len() {
                    t.rod(pts[i], pts[(i + 1) % pts.len()], LINE, DARK).flat();
                }
            }
            t.slab(pts, col);
        };
        let jaw = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|&p| on(self.jaw_at(p))).collect() };
        let skull = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|&p| on(self.skull(p))).collect() };
        // what one sees between the teeth
        if self.jaw > 0.2 {
            let red = [
                on(self.jaw_at((0.02, 0.02))),
                on(self.jaw_at((0.52, 0.0))),
                on(self.skull((0.55, -0.10))),
                on(self.skull((0.10, -0.10))),
            ];
            put(t, &red, MOUTH, true);
        }
        // the lower teeth are behind the upper ones
        for x in [0.71, 0.60, 0.49, 0.38] {
            let tooth = jaw(&[(x - 0.05, 0.0), (x + 0.045, 0.0), (x - 0.02, 0.125)]);
            put(t, &tooth, TOOTH, false);
            t.flat();
        }
        put(t, &jaw(&JAW), BONE, true);
        for x in [0.79, 0.68, 0.57, 0.46] {
            let z = if x > 0.7 { -0.08 } else { -0.10 };
            let tooth = skull(&[(x - 0.055, z), (x + 0.05, z), (x - 0.015, z - 0.15)]);
            put(t, &tooth, TOOTH, true);
            t.flat();
        }
        put(t, &skull(&SKULL), BONE, true);
        put(t, &skull(&TEMPLE), DARK, false);
        t.flat();
        put(t, &skull(&WINDOW), DARK, false);
        t.flat();
        put(t, &skull(&NOSE), DARK, false);
        t.flat();
        put(t, &skull(&SOCKET), DARK, false);
        t.flat();
        t.dot(on(self.skull((0.255, 0.10))), 3.4 * self.size * self.big, EYE)
            .flat();
    }
}

/// The middle of every part, on its page, and where it flies from: how far, and how it is turned there.
const MIDDLES: [(f64, f64); PARTS] = [
    (-46.0, 2.0),
    (0.0, 48.0),
    (0.0, 20.0),
    (-22.0, -30.0),
    (-30.0, -34.0),
    (56.0, 12.0),
    (50.0, 4.0),
    (-80.0, 16.0),
    (44.0, 50.0),
    (80.0, 68.0),
];
const AWAY: [(f64, f64, f64); PARTS] = [
    (-60.0, -30.0, 1.5),
    (-10.0, 70.0, 1.0),
    (0.0, 60.0, -0.6),
    (-30.0, -34.0, 2.0),
    (-70.0, -20.0, -2.4),
    (70.0, -10.0, 3.0),
    (80.0, -30.0, -3.0),
    (-90.0, 30.0, 2.6),
    (30.0, 70.0, -2.0),
    (60.0, 90.0, 1.2),
];

/// `p` turned by `a` about the origin.
pub fn rot(p: (f64, f64), a: f64) -> (f64, f64) {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

/// The tail let go: its bones lie over the boards from floor point `foot` at angle `way` in the world, `long` from there to its
/// tip, which lags behind by `lag` radians. From `high` over the boards at its root to a little over them at its tip.
pub fn long_tail(fx: &mut Fx, foot: (f64, f64), way: f64, long: f64, lag: f64, high: f64) {
    const N: u32 = 9;
    for i in 0..N {
        let u = f64::from(i) / f64::from(N - 1);
        let p = polar(foot, way - lag * u * u, lerp(34.0, long, u));
        let r = lerp(19.0, 9.0, u);
        let at = up(p, lerp(high, 26.0, eo(u)));
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.taper(&[(0.0, 0.0), (0.0, 1.5 * r)], 0.42 * r, 0.28 * r, SHADE);
        t.dot((0.0, 0.0), r + LINE, DARK).flat();
        t.dot((0.0, 0.0), r, BONE);
        fx.tool(t);
    }
}

/// One loose bone, 90 long, as a dog would like it: a rod with two knobs at each end, its middle at `at`, turned by `roll` on
/// the page.
pub fn loose_bone(fx: &mut Fx, at: P3, roll: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let knobs = [(-34.0, 8.0), (-34.0, -8.0), (34.0, 8.0), (34.0, -8.0)];
    for k in knobs {
        t.dot(k, 10.5 + LINE, DARK).flat();
    }
    t.rod((-32.0, 0.0), (32.0, 0.0), 8.5 + LINE, DARK).flat();
    for k in knobs {
        t.dot(k, 10.5, BONE);
    }
    t.rod((-32.0, 0.0), (32.0, 0.0), 8.5, BONE);
    fx.tool(t);
}
