//! The harp seal, its pup and its fish, cut like crystals. Every point of them is `(ahead, right, up)` from the floor under the
//! middle of the body, at size 1: the seal is 130 long then, and its nose 112 high when it carries the ball.

use crate::fighters::prelude::*;
use crate::fighters::sousaphone::facets::{Cut, Pose, Stone};

const COAT: Stone = Stone([226.0, 231.0, 242.0], [176.0, 184.0, 204.0], [104.0, 112.0, 142.0]);
const BELLY: Stone = Stone([255.0, 252.0, 244.0], [240.0, 230.0, 210.0], [188.0, 172.0, 158.0]);
const HARP: Stone = Stone([92.0, 84.0, 112.0], [62.0, 54.0, 80.0], [40.0, 34.0, 56.0]);
const FLIPPER: Stone = Stone([172.0, 180.0, 202.0], [124.0, 132.0, 160.0], [82.0, 88.0, 116.0]);
const FUR: Stone = Stone([255.0, 255.0, 255.0], [236.0, 241.0, 250.0], [178.0, 192.0, 220.0]);
const STRING: V3 = [255.0, 210.0, 96.0];
const EYE: V3 = [24.0, 16.0, 30.0];
const SHINE: V3 = [255.0, 255.0, 255.0];
const NOSE: V3 = [38.0, 28.0, 38.0];
const MOUTH: V3 = [122.0, 30.0, 46.0];
const TONGUE: V3 = [232.0, 118.0, 122.0];
const WHISKER: V3 = [70.0, 60.0, 76.0];
const BLUSH: V3 = [255.0, 166.0, 184.0];
const FISH: Stone = Stone([240.0, 248.0, 252.0], [176.0, 200.0, 224.0], [112.0, 138.0, 172.0]);

type Ring = (P3, f64, f64);

/// Its body from the tail to the neck: flat on its belly, and with its chest up.
const FLAT: [Ring; 7] = [
    ((-80.0, 0.0, 9.0), 6.0, 5.0),
    ((-62.0, 0.0, 14.0), 16.0, 12.0),
    ((-40.0, 0.0, 21.0), 27.0, 20.0),
    ((-14.0, 0.0, 26.0), 34.0, 26.0),
    ((12.0, 0.0, 28.0), 33.0, 27.0),
    ((34.0, 0.0, 33.0), 26.0, 24.0),
    ((48.0, 0.0, 41.0), 20.0, 20.0),
];
const SAT: [Ring; 7] = [
    ((-74.0, 0.0, 9.0), 6.0, 5.0),
    ((-58.0, 0.0, 14.0), 16.0, 12.0),
    ((-38.0, 0.0, 22.0), 28.0, 21.0),
    ((-14.0, 0.0, 31.0), 35.0, 30.0),
    ((6.0, 0.0, 46.0), 32.0, 30.0),
    ((14.0, 0.0, 67.0), 25.0, 24.0),
    ((16.0, 0.0, 84.0), 20.0, 19.0),
];
/// Its head from behind to the nose, counted from its middle.
const SKULL: [Ring; 6] = [
    ((-20.0, 0.0, -2.0), 14.0, 14.0),
    ((-10.0, 0.0, 2.0), 23.0, 21.0),
    ((4.0, 0.0, 3.0), 25.0, 22.0),
    ((15.0, 0.0, -1.0), 19.0, 16.0),
    ((25.0, 0.0, -5.0), 14.0, 11.0),
    ((32.0, 0.0, -5.0), 8.0, 6.0),
];

/// How it holds itself.
#[derive(Clone, Copy, Debug)]
pub struct Seal {
    /// Its chest: 0 flat on the floor, 1 up.
    pub rise: f64,
    /// How far its nose points up (radians), and how far its head is turned to its right.
    pub nose: f64,
    pub look: f64,
    /// How far its tail is lifted (0..1).
    pub tail: f64,
    /// Its front flippers: 0 back along its body, 1 out to the sides, 2 together before its chest.
    pub arms: f64,
    /// How far its mouth is open (0..1).
    pub mouth: f64,
    /// Its eyes are shut, and it smiles.
    pub glad: bool,
}

impl Seal {
    /// With the ball on its nose.
    pub const CARRIES: Seal = Seal {
        rise: 1.0,
        nose: 1.15,
        look: 0.0,
        tail: 0.12,
        arms: 0.85,
        mouth: 0.0,
        glad: false,
    };
    /// Flat on its belly, at full speed.
    pub const SLIDES: Seal = Seal {
        rise: 0.0,
        nose: 0.12,
        look: 0.0,
        tail: 0.3,
        arms: 0.0,
        mouth: 0.0,
        glad: false,
    };

    /// `k` of the way to another way.
    pub fn to(self, o: Seal, k: f64) -> Seal {
        Seal {
            rise: lerp(self.rise, o.rise, k),
            nose: lerp(self.nose, o.nose, k),
            look: lerp(self.look, o.look, k),
            tail: lerp(self.tail, o.tail, k),
            arms: lerp(self.arms, o.arms, k),
            mouth: lerp(self.mouth, o.mouth, k),
            glad: if k < 0.5 { self.glad } else { o.glad },
        }
    }

    fn rings(&self) -> [Ring; 7] {
        std::array::from_fn(|i| {
            let ((p, w0, h0), (q, w1, h1)) = (FLAT[i], SAT[i]);
            let mut m = between(p, q, self.rise);
            // (the tail bends up like a banana's end)
            let k = self.tail * [1.0, 0.52, 0.14, 0.0, 0.0, 0.0, 0.0][i];
            m = moved(m, (16.0 * k, 0.0, 62.0 * k));
            (m, lerp(w0, w1, self.rise), lerp(h0, h1, self.rise))
        })
    }

    /// Its head, on the end of its neck.
    fn head(&self, at: &Pose) -> Pose {
        let neck = between((56.0, 0.0, 49.0), (19.0, 0.0, 96.0), self.rise);
        at.from(neck).turned(self.look).nosed(self.nose)
    }

    /// The tip of its nose in the world, where the ball is.
    pub fn tip(&self, at: &Pose) -> P3 {
        self.head(at).at((33.0, 0.0, -2.0))
    }

    /// Where its mouth is.
    pub fn mouth(&self, at: &Pose) -> P3 {
        self.head(at).at((26.0, 0.0, -13.0))
    }

    /// Draws it, sorted among the balls at `sorted`; what is lower than `floor` is under the ice.
    pub fn draw(&self, fx: &mut Fx, at: &Pose, sorted: P3, floor: Option<f64>) {
        let mut cut = Cut::new();
        let rings = self.rings();
        // The hind flippers: a fan.
        let end = at.from(rings[0].0).nosed(-0.9 * self.tail);
        for side in [-1.0, 1.0] {
            let fin = [
                (6.0, 0.0, 0.0),
                (2.0, 5.0 * side, 0.0),
                (-14.0, 25.0 * side, 3.0),
                (-29.0, 27.0 * side, 4.0),
                (-31.0, 13.0 * side, 3.0),
                (-20.0, 3.0 * side, 2.0),
            ];
            cut.part(3.2).sheet(&end, &fin, FLIPPER);
        }
        // Its body, with the dark harp on its back.
        cut.part(3.8).loft(at, &rings, 10, |i, up, _| match i {
            _ if up < -0.3 => BELLY,
            1..=3 if up > 0.3 && up < 0.8 => HARP,
            4 if up > 0.3 => HARP,
            _ => COAT,
        });
        let back = |i: usize, side: f64| {
            let (m, w, h) = rings[i];
            (m.0, m.1 + 0.5 * w * side, m.2 + 0.9 * h)
        };
        if Cut::seen(at, (-0.3 * self.rise, 0.0, 1.0)) {
            for i in 2..=3 {
                cut.rod(at, &[back(i, -1.0), back(i, 1.0)], 2.2, 2.2, STRING);
                let mid = |side| between(back(i, side), back(i + 1, side), 0.5);
                cut.rod(at, &[mid(-1.0), mid(1.0)], 2.2, 2.2, STRING);
            }
        }
        // Its front flippers.
        let shoulder = between((18.0, 27.0, 17.0), (10.0, 28.0, 38.0), self.rise);
        for side in [-1.0, 1.0] {
            let to = |x: f64, y: f64, z: f64| (x, y * side, z);
            let low = lerp(-13.0, -30.0, self.rise);
            let (back, out, clap) = (to(-44.0, 10.0, -8.0), to(-6.0, 42.0, low), to(30.0, -24.0, 4.0));
            let reach = if self.arms < 1.0 {
                between(back, out, self.arms)
            } else {
                between(out, clap, self.arms - 1.0)
            };
            let (wide, root) = (
                between((0.0, 0.0, 0.0), reach, 0.62),
                at.from(to(shoulder.0, shoulder.1, shoulder.2)),
            );
            let fin = [
                (9.0, 0.0, 2.0),
                (wide.0 + 11.0, wide.1, wide.2 + 2.0),
                (reach.0 + 3.0, reach.1, reach.2),
                (reach.0 - 7.0, reach.1, reach.2),
                (wide.0 - 9.0, wide.1, wide.2 + 1.0),
                (-7.0, 0.0, 2.0),
            ];
            cut.part(3.4).sheet(&root, &fin, FLIPPER);
        }
        // Its head: big wet eyes, a cream muzzle, a dark nose.
        let head = self.head(at);
        if self.mouth > 0.04 {
            let jaw = head.from((8.0, 0.0, -10.0)).nosed(-0.75 * self.mouth);
            cut.part(4.0).loft(
                &jaw,
                &[
                    ((0.0, 0.0, -2.0), 13.0, 5.0),
                    ((12.0, 0.0, -2.0), 11.0, 5.0),
                    ((20.0, 0.0, 0.0), 6.0, 3.0),
                ],
                6,
                |_, up, _| if up > 0.1 { Stone::plain(TONGUE) } else { BELLY },
            );
        }
        cut.part(3.8).loft(&head, &SKULL, 10, |i, up, _| match i {
            3.. => BELLY,
            _ if up < -0.3 => BELLY,
            _ => COAT,
        });
        cut.nearer(6.0);
        if self.mouth > 0.04 {
            let lip = [
                (20.0, 11.0, -13.0),
                (30.0, 5.0, -11.0),
                (30.0, -5.0, -11.0),
                (20.0, -11.0, -13.0),
            ];
            cut.patch(&head, &lip, MOUTH);
        }
        for side in [-1.0, 1.0] {
            let (p, n) = ((13.0, 17.0 * side, 9.0), (0.75, 0.75 * side, 0.35));
            if self.glad {
                let lid = [
                    (6.0, 22.0 * side, 4.0),
                    (9.0, 20.5 * side, 11.0),
                    (14.0, 17.5 * side, 13.0),
                    (19.0, 14.0 * side, 5.0),
                ];
                if Cut::seen(&head, n) {
                    cut.rod(&head, &lid, 2.6, 2.6, EYE);
                }
            } else {
                cut.dot(&head, p, n, 9.6, BELLY.0);
                cut.dot(&head, moved(p, (0.6, 0.4 * side, 0.2)), n, 8.0, EYE);
                cut.dot(&head, moved(p, (2.0, 1.0 * side, 4.2)), n, 2.9, SHINE);
                cut.dot(&head, moved(p, (3.4, -1.6 * side, -2.6)), n, 1.6, SHINE);
            }
            let cheek = (27.0, 9.0 * side, -5.0);
            for (a, z) in [(3.0, 1.0), (-3.0, -7.0)] {
                let hair = [cheek, moved(cheek, (a, 19.0 * side, z))];
                if Cut::seen(&head, (1.0, 0.5 * side, -0.1)) {
                    cut.rod(&head, &hair, 1.8, 1.0, WHISKER);
                }
            }
        }
        cut.dot(&head, (32.5, 0.0, -1.0), (1.0, 0.0, 0.45), 6.4, NOSE);
        cut.dot(&head, (33.5, -1.6, 2.0), (1.0, 0.0, 0.45), 2.0, [150.0, 134.0, 150.0]);
        cut.draw(fx, sorted, floor);
    }
}

/// What the pup does with its face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    /// Huge wet eyes.
    Sweet,
    /// Shut: somebody strokes it.
    Glad,
    /// Narrow, and the mouth full of teeth.
    Bad,
}

/// The pup: a ball of white fluff, 84 long and 66 high at size 1. `puffed` is how far it swells, `jaw` how far its mouth is open.
#[derive(Clone, Copy, Debug)]
pub struct Pup {
    pub face: Face,
    pub look: f64,
    pub nose: f64,
    pub tail: f64,
    pub flap: f64,
    pub jaw: f64,
}

impl Pup {
    pub const SITS: Pup = Pup {
        face: Face::Sweet,
        look: 0.0,
        nose: 0.32,
        tail: 0.2,
        flap: 0.0,
        jaw: 0.0,
    };

    fn head(&self, at: &Pose) -> Pose {
        at.from((24.0, 0.0, 41.0)).turned(self.look).nosed(self.nose)
    }

    /// The top of its head, where it likes to be stroked.
    pub fn crown(&self, at: &Pose) -> P3 {
        self.head(at).at((-17.0, 0.0, 30.0))
    }

    /// How far to the right its face looks: below 0 to the left.
    pub fn looks(&self, at: &Pose) -> f64 {
        self.head(at).way((1.0, 0.0, 0.0)).0
    }

    /// Between its teeth.
    pub fn teeth(&self, at: &Pose) -> P3 {
        self.head(at).at((27.0, 0.0, -9.0))
    }

    pub fn draw(&self, fx: &mut Fx, at: &Pose, sorted: P3, floor: Option<f64>) {
        let mut cut = Cut::new();
        let k = self.tail;
        let end = at.from((-40.0 + 6.0 * k, 0.0, 10.0 + 26.0 * k)).nosed(-0.8 * k);
        for side in [-1.0, 1.0] {
            let fin = [
                (6.0, 0.0, 0.0),
                (0.0, 5.0 * side, 0.0),
                (-12.0, 20.0 * side, 3.0),
                (-23.0, 18.0 * side, 4.0),
                (-20.0, 4.0 * side, 2.0),
            ];
            cut.part(3.0).sheet(&end, &fin, FLIPPER);
        }
        let body = [
            ((-42.0 + 6.0 * k, 0.0, 10.0 + 24.0 * k), 6.0, 5.0),
            ((-32.0 + 2.0 * k, 0.0, 18.0 + 9.0 * k), 21.0, 16.0),
            ((-12.0, 0.0, 26.0), 32.0, 25.0),
            ((8.0, 0.0, 28.0), 32.0, 27.0),
            ((22.0, 0.0, 33.0), 25.0, 23.0),
        ];
        cut.part(3.4).loft(at, &body, 9, |_, _, _| FUR);
        for side in [-1.0, 1.0] {
            let f = self.flap;
            let fin = [
                (20.0, 23.0 * side, 22.0),
                (17.0, 36.0 * side, 13.0 + 12.0 * f),
                (6.0, 45.0 * side, 6.0 + 20.0 * f),
                (-7.0, 44.0 * side, 5.0 + 20.0 * f),
                (-6.0, 34.0 * side, 9.0 + 12.0 * f),
                (3.0, 24.0 * side, 20.0),
            ];
            cut.part(3.0).sheet(at, &fin, FUR);
        }
        let head = self.head(at);
        let open = 1.15 * self.jaw;
        let hinge = (-4.0, 0.0, -9.0);
        if self.jaw > 0.04 {
            let jaw = head.from(hinge).nosed(-open);
            cut.part(4.0).loft(
                &jaw,
                &[
                    ((0.0, 0.0, -4.0), 21.0, 6.0),
                    ((20.0, 0.0, -4.0), 18.0, 6.0),
                    ((34.0, 0.0, -1.0), 10.0, 3.0),
                ],
                6,
                |_, up, _| if up > 0.1 { Stone::plain(TONGUE) } else { FUR },
            );
            // (what one sees in its mouth is painted on its head: that goes over it)
            cut.nearer(-60.0);
        }
        let skull = [
            ((-19.0, 0.0, 0.0), 15.0, 14.0),
            ((-10.0, 0.0, 3.0), 26.0, 24.0),
            ((4.0, 0.0, 3.0), 28.0, 25.0),
            ((15.0, 0.0, -2.0), 21.0, 17.0),
            ((23.0, 0.0, -5.0), 12.0, 9.0),
        ];
        cut.part(3.4).loft(&head, &skull, 10, |_, _, _| FUR);
        cut.nearer(6.0);
        if self.jaw > 0.04 {
            // the maw, from cheek to cheek, with teeth above and below
            let low = |x: f64, y: f64, z: f64| {
                let (c, s) = (dmath::cos(open), dmath::sin(open));
                (hinge.0 + x * c + z * s, y, hinge.2 - x * s + z * c)
            };
            let front = [
                (24.0, 11.0, -5.0),
                (24.0, -11.0, -5.0),
                low(33.0, -9.0, 1.0),
                low(33.0, 9.0, 1.0),
            ];
            cut.patch(&head, &front, MOUTH);
            let lick = |y: f64, k: f64| between((24.0, y, -5.0), low(33.0, y, 1.0), k);
            let tongue = [lick(3.5, 0.5), lick(-3.5, 0.5), lick(-6.5, 1.0), lick(6.5, 1.0)];
            cut.patch(&head, &tongue, TONGUE);
            for side in [-1.0, 1.0] {
                let mut inside = vec![
                    (0.0, 21.0 * side, -8.0),
                    (24.0, 11.0 * side, -5.0),
                    low(33.0, 9.0 * side, 1.0),
                    low(4.0, 20.0 * side, 1.0),
                ];
                if side < 0.0 {
                    inside.reverse();
                }
                cut.patch(&head, &inside, MOUTH);
                for (x, y) in [(8.0, 19.0), (18.0, 14.5)] {
                    let mut above = vec![
                        (x - 6.0, y * side + side, -7.0),
                        (x + 5.0, y * side - side, -6.0),
                        (x, y * side, -20.0),
                    ];
                    let mut below = vec![
                        low(x + 13.0, y * side - 2.0 * side, 1.0),
                        low(x + 2.0, y * side, 1.0),
                        low(x + 8.0, y * side, 14.0),
                    ];
                    if side < 0.0 {
                        above.reverse();
                        below.reverse();
                    }
                    cut.patch(&head, &above, SHINE).patch(&head, &below, SHINE);
                }
            }
            for y in [-7.0, 0.0, 7.0] {
                let above = [(25.0, y + 4.2, -5.0), (25.0, y - 4.2, -5.0), (25.0, y, -19.0)];
                let below = [low(34.0, y - 4.2, 1.0), low(34.0, y + 4.2, 1.0), low(34.0, y, 14.0)];
                cut.patch(&head, &above, SHINE).patch(&head, &below, SHINE);
            }
        }
        for side in [-1.0, 1.0] {
            let (p, n) = ((15.0, 15.5 * side, 6.0), (0.85, 0.6 * side, 0.3));
            match self.face {
                Face::Sweet => {
                    cut.dot(&head, p, n, 11.5, EYE);
                    cut.dot(&head, moved(p, (2.6, 1.0 * side, 5.0)), n, 4.2, SHINE);
                    cut.dot(&head, moved(p, (3.0, -3.0 * side, -4.0)), n, 2.2, [150.0, 190.0, 255.0]);
                }
                Face::Glad => {
                    // (two happy arcs, well apart, and pink cheeks under them)
                    let lid = [
                        (11.0, 25.0 * side, 3.0),
                        (14.0, 21.5 * side, 11.0),
                        (16.5, 16.0 * side, 13.0),
                        (18.5, 11.5 * side, 7.0),
                    ];
                    if Cut::seen(&head, n) {
                        cut.rod(&head, &lid, 2.5, 2.5, EYE);
                    }
                    cut.dot(&head, (15.0, 20.0 * side, -5.0), n, 5.2, BLUSH);
                }
                Face::Bad => {
                    // (two red eyes that slant to its nose, and a heavy brow over each)
                    if Cut::seen(&head, n) {
                        let brow = [(12.0, 24.0 * side, 17.0), (22.0, 5.0 * side, 5.5)];
                        cut.dot(&head, (15.0, 17.0 * side, 6.0), n, 9.4, EYE);
                        cut.dot(&head, (15.8, 16.5 * side, 5.4), n, 7.0, [255.0, 58.0, 48.0]);
                        cut.dot(&head, (17.2, 14.5 * side, 5.0), n, 2.8, [255.0, 238.0, 150.0]);
                        cut.rod(&head, &brow, 4.6, 3.6, EYE);
                    }
                }
            }
        }
        cut.dot(&head, (24.0, 0.0, -1.0), (1.0, 0.0, 0.45), 5.4, NOSE);
        cut.draw(fx, sorted, floor);
    }
}

/// A white hand with a thin dark arm that comes out of a ball at `from` round by `elbow`, its palm on `at`, leaning by `roll`,
/// at `size`.
pub fn hand(fx: &mut Fx, from: P3, elbow: P3, at: P3, roll: f64, size: f64) {
    const GLOVE: V3 = [255.0, 255.0, 255.0];
    const SHADE: V3 = [206.0, 214.0, 236.0];
    if size < 0.1 {
        return;
    }
    let to = moved(at, (0.0, 14.0, 14.0));
    let page = |p: P3| {
        let y = (p.2 - to.2 - p.1 + to.1) * std::f64::consts::FRAC_1_SQRT_2;
        (p.0 - to.0, y)
    };
    let (c, s) = (dmath::cos(roll), dmath::sin(roll));
    let on = |x: f64, y: f64| (size * (x * c + y * s), size * (y * c - x * s));
    // (the arm bends once, round like a hose)
    let (a, m, z) = (page(from), page(elbow), on(0.0, 20.0));
    let arm: Vec<(f64, f64)> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 8.0;
            along(along(a, m, u), along(m, z, u), u)
        })
        .collect();
    let mut t = Tool::new(Place::facing(to, 0.0));
    t.taper(&arm, 4.6 * size, 4.6 * size, EYE);
    // (its fingers hang down over what it strokes)
    for (x, long) in [(-13.0, 12.0), (-4.5, 17.0), (4.5, 17.0), (13.0, 12.0)] {
        t.rod(on(x, 0.0), on(1.15 * x, -long), 6.2 * size, GLOVE);
    }
    t.dot(on(0.0, 3.0), 17.5 * size, GLOVE)
        .oval(on(4.0, -1.0), 9.0 * size, 7.0 * size, SHADE)
        .flat()
        .rod(on(-11.0, 19.0), on(11.0, 19.0), 5.6 * size, GLOVE);
    fx.tool(t);
}

/// A silver fish, 46 long at size 1, its middle at `at`, that wags its tail; it hides what is less than `before` nearer.
pub fn fish(fx: &mut Fx, at: P3, dir: P3, size: f64, wag: f64, before: f64) {
    let pose = Pose::axis(at, dir, 0.0, size);
    let mut cut = Cut::new();
    let tail = pose.from((-14.0, 0.0, 0.0)).turned(0.5 * wag);
    cut.part(3.4).sheet(
        &tail,
        &[
            (0.0, 0.0, 0.0),
            (-16.0, 0.0, 12.0),
            (-11.0, 0.0, 0.0),
            (-16.0, 0.0, -12.0),
        ],
        FISH,
    );
    let body = [
        ((-16.0, 0.0, 0.0), 2.0, 3.0),
        ((-4.0, 0.0, 0.0), 6.0, 10.0),
        ((10.0, 0.0, 0.0), 7.0, 11.0),
        ((22.0, 0.0, 0.0), 3.0, 4.0),
    ];
    cut.part(4.0).loft(&pose, &body, 6, |_, _, _| FISH);
    for side in [-1.0, 1.0] {
        cut.dot(&pose, (15.0, 5.0 * side, 3.0), (0.2, side, 0.2), 2.8, EYE);
    }
    cut.draw(fx, moved(at, (0.0, before, before)), None);
}
