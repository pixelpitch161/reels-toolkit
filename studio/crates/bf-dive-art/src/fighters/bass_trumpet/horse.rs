//! The winged horse of VALKYRIE RIDE, cut like a crystal: white, with a grey nose, a red bridle, gold hooves, a mane and a tail
//! that burn, and two wings that grow out of its shoulders. Every point of it is `(ahead, right, up)` from the floor under its
//! middle, at size 1: it is 170 long then, and one sits [`Horse::BACK`] high on it.

use crate::fighters::prelude::*;
use crate::fighters::sousaphone::facets::{Cut, Pose, Stone};

const COAT: Stone = Stone([255.0, 255.0, 255.0], [206.0, 204.0, 234.0], [128.0, 126.0, 178.0]);
const MUZZLE: Stone = Stone([214.0, 196.0, 212.0], [180.0, 160.0, 184.0], [120.0, 104.0, 136.0]);
const HOOF: Stone = Stone([255.0, 226.0, 120.0], [236.0, 172.0, 46.0], [156.0, 96.0, 26.0]);
const FLAME: Stone = Stone([255.0, 128.0, 40.0], [250.0, 84.0, 24.0], [184.0, 44.0, 20.0]);
const EMBER: Stone = Stone([255.0, 226.0, 120.0], [255.0, 190.0, 66.0], [240.0, 138.0, 34.0]);
const GOLD: Stone = Stone([255.0, 230.0, 124.0], [255.0, 196.0, 58.0], [196.0, 126.0, 34.0]);
const FEATHER: Stone = Stone([255.0, 252.0, 236.0], [255.0, 232.0, 164.0], [226.0, 172.0, 84.0]);
const BRIDLE: V3 = [206.0, 34.0, 48.0];
const EYE: V3 = [26.0, 18.0, 36.0];
const SHINE: V3 = [255.0, 255.0, 255.0];

/// How much more of its side than of its back is seen.
const SHOWN: f64 = 0.26;
/// The dark line round each part.
const LINE: f64 = 2.6;
/// How far before its rider its middle is.
const AHEAD: f64 = 13.0;

type Ring = (P3, f64, f64);

/// How it holds itself.
#[derive(Clone, Copy, Debug)]
pub struct Horse {
    /// How far it is through its gallop, in strides, and how much it gallops: 0 stands, 1 flies along.
    pub run: f64,
    pub much: f64,
    /// Its wings: 1 up, -1 down.
    pub flap: f64,
    /// The beat, for whatever flickers and blinks.
    pub b: f64,
}

/// A way over the floor as this horse shows it: one always sees it more or less from the side, and not only its rump or its
/// nose. `side` (1 right, -1 left) is where it turns if it goes straight to the front or to the back.
pub fn shows(way: f64, side: f64) -> f64 {
    let (c, s) = (dmath::cos(way), dmath::sin(way));
    let c = c + side * (1.0 - c.abs());
    dmath::atan2(s * if s < 0.0 { 0.34 } else { 0.6 }, c)
}

impl Horse {
    /// How high one sits on it.
    pub const BACK: f64 = 80.0;

    /// Draws it with the floor under its rider at `at`, looking `way`, `size` big. Its neck is before its rider, all the
    /// rest behind.
    pub fn draw(&self, fx: &mut Fx, at: P3, way: f64, size: f64) {
        if size < 0.05 {
            return;
        }
        let (dx, dy) = polar((0.0, 0.0), way, AHEAD * size);
        let pose = Pose::new(moved(at, (dx, dy, 0.0)), way, size).shown(SHOWN);
        // its shadow on the boards: the higher it flies, the fainter and wider
        let high = seg(at.2, 0.0, 260.0);
        let mid = moved(at, (dx, dy, 0.0));
        for (k, a) in [(1.0, 0.16), (0.74, 0.20)] {
            let k = k * size * lerp(1.0, 1.4, high);
            let line: Vec<(f64, f64)> = (0..16)
                .map(|i| {
                    let r = f64::from(i) * dmath::TAU / 16.0;
                    let p = polar((mid.0, mid.1), way, 72.0 * k * dmath::cos(r));
                    polar(p, way + 0.5 * dmath::PI, 27.0 * k * dmath::sin(r))
                })
                .collect();
            fx.floor().poly(&line, INK, a * (1.0 - high));
        }
        // (its side that one sees: 1 its right one. A thing has room for 250 pieces: it is made of four)
        let near = if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
        let mut far = Cut::new();
        self.wing(&mut far, &pose, -near, false);
        self.tail(&mut far, &pose);
        far.draw(fx, behind(at, 4.0), None);
        self.trunk(fx, &pose, at, near);
        let mut wing = Cut::new();
        self.wing(&mut wing, &pose, near, true);
        wing.draw(fx, behind(at, -4.0), None);
        // (nearer to us than its rider, but not than whoever stands in the row before them)
        self.neck(fx, &pose, behind(at, -0.72 * Horse::BACK * size));
    }

    /// Up and down as it gallops.
    fn bob(&self) -> f64 {
        3.0 * self.much * wave(self.run)
    }

    /// Its legs and its body.
    fn trunk(&self, fx: &mut Fx, pose: &Pose, at: P3, near: f64) {
        let mut cut = Cut::new();
        let up = self.bob();
        // legs: the pair behind and the pair in front, a gallop's: stretched out, and gathered under it
        for (hip, sign) in [(-34.0, -1.0), (30.0, 1.0)] {
            for side in [-1.0, 1.0] {
                let u = self.run + 0.10 * side + if sign < 0.0 { 0.06 } else { 0.0 };
                let out = wave(u);
                let (step, lift) = (
                    self.much * sign * 32.0 * out,
                    self.much * (6.0 + 13.0 * (1.0 - out) * 0.5),
                );
                let foot = (hip + step + 2.0 * sign, side * 10.0, lift);
                // (the front knee bends ahead, the hock behind back)
                let bend = 4.0 + 9.0 * self.much * (1.0 - out) * 0.5;
                let knee = (
                    hip + 0.55 * step + sign * bend,
                    side * 10.5,
                    lerp(28.0, 34.0, self.much),
                );
                let top = (hip, side * 8.0, 54.0 + up);
                let away = if sign * step < 0.0 { 0.0 } else { 0.35 * step };
                let ankle = (foot.0 - 0.2 * away, foot.1, foot.2 + 10.0);
                let far = if side == near { 0.0 } else { -20.0 };
                cut.part(LINE);
                cut.loft(
                    pose,
                    &[
                        (top, 9.0, 13.0),
                        (between(top, knee, 0.55), 7.0, 9.0),
                        (knee, 5.0, 5.4),
                        (between(knee, ankle, 0.5), 4.0, 4.2),
                        (ankle, 4.8, 5.0),
                    ],
                    6,
                    |_, _, _| COAT,
                );
                cut.nearer(-16.0 + far);
                cut.part(LINE);
                let toe = (foot.0 + 2.0 + 0.2 * away, foot.1, foot.2);
                cut.loft(pose, &[(ankle, 5.0, 5.2), (toe, 7.6, 9.0)], 6, |_, _, _| HOOF);
                cut.nearer(-10.0 + far);
            }
        }
        // its trunk from the rump to the shoulders
        cut.part(LINE);
        let trunk: [Ring; 7] = [
            ((-53.0, 0.0, 58.0 + up), 6.0, 7.0),
            ((-45.0, 0.0, 57.0 + up), 14.0, 15.0),
            ((-28.0, 0.0, 56.0 + up), 18.0, 18.0),
            ((0.0, 0.0, 52.0 + up), 17.0, 16.5),
            ((24.0, 0.0, 54.0 + up), 17.5, 18.5),
            ((38.0, 0.0, 58.0 + up), 13.0, 16.0),
            ((44.0, 0.0, 60.0 + up), 6.0, 8.0),
        ];
        cut.loft(pose, &trunk, 8, |_, _, _| COAT);
        cut.draw(fx, at, None);
    }

    /// Its tail is a flame too: it streams out behind it, or hangs and swings.
    fn tail(&self, cut: &mut Cut, pose: &Pose) {
        let sway = 7.0 * wave(0.5 * self.b);
        // its outline as it hangs and as it streams, from its root round its tips and back
        const HANGS: [(f64, f64); 10] = [
            (-44.0, 72.0),
            (-60.0, 80.0),
            (-74.0, 70.0),
            (-84.0, 44.0),
            (-85.0, 12.0),
            (-75.0, 28.0),
            (-70.0, 6.0),
            (-64.0, 34.0),
            (-57.0, 24.0),
            (-48.0, 58.0),
        ];
        const FLIES: [(f64, f64); 10] = [
            (-44.0, 72.0),
            (-70.0, 90.0),
            (-100.0, 94.0),
            (-128.0, 86.0),
            (-152.0, 90.0),
            (-126.0, 72.0),
            (-136.0, 60.0),
            (-104.0, 64.0),
            (-108.0, 50.0),
            (-48.0, 58.0),
        ];
        let line = |k: f64| -> Vec<P3> {
            (0..HANGS.len())
                .map(|i| {
                    let (p, q) = (HANGS[i], FLIES[i]);
                    let (a, u) = (lerp(p.0, q.0, self.much), lerp(p.1, q.1, self.much));
                    let far = seg(-a, 44.0, 130.0);
                    let lick = 9.0 * far * wave(1.5 * self.b - 0.5 * far);
                    // (`k` of it, about its root)
                    let (a, u) = (lerp(-48.0, a, k), lerp(66.0, u + lick * self.much, k));
                    (a, sway * far * (1.0 - self.much), u + self.bob())
                })
                .collect()
        };
        cut.part(LINE);
        cut.sheet(pose, &line(1.0), FLAME);
        cut.nearer(200.0);
        cut.part(0.0);
        cut.sheet(pose, &line(0.62), EMBER);
        cut.nearer(205.0);
    }

    fn neck(&self, fx: &mut Fx, pose: &Pose, at: P3) {
        let mut cut = Cut::new();
        let (k, up) = (self.much, self.bob());
        // stretched out ahead as it gallops, and nodding with its strides
        let nod = 0.07 * wave(0.5 * self.b) + 0.10 * k * wave(self.run + 0.25);
        let chest = (36.0, 0.0, 61.0 + up);
        let poll = moved(between((64.0, 0.0, 119.0), (80.0, 0.0, 108.0), k), (0.0, 0.0, up));
        let arch = between((48.0, 0.0, 88.0 + up), (56.0, 0.0, 85.0 + up), k);
        let high = moved(between(arch, poll, 0.6), (2.0 - 3.0 * k, 0.0, 1.0));
        // (its shoulder is round, where the rider's ball begins)
        let neck: [Ring; 6] = [
            ((14.0, 0.0, 47.0 + up), 5.0, 6.0),
            ((22.0, 0.0, 52.0 + up), 13.0, 15.0),
            (chest, 15.0, 20.0),
            (arch, 11.0, 15.5),
            (high, 8.5, 11.5),
            (poll, 7.0, 9.5),
        ];
        cut.part(LINE);
        cut.loft(pose, &neck, 8, |_, _, _| COAT);
        self.mane(&mut cut, pose, [chest, arch, high, poll]);
        // its ears
        for side in [-1.0, 1.0] {
            let p = moved(poll, (4.0, side * 6.0, 9.0));
            let twitch = 3.0 * hop(self.b.rem_euclid(3.0), 1.0 + 0.4 * side, 1.3 + 0.4 * side);
            let tip = moved(p, (-3.0 - 10.0 * k, side * (4.0 + twitch), 23.0 - 6.0 * k));
            cut.part(LINE);
            cut.loft(
                pose,
                &[(p, 4.6, 5.0), (between(p, tip, 0.45), 4.4, 4.8), (tip, 0.4, 0.4)],
                4,
                |_, _, _| COAT,
            );
            cut.nearer(4.0);
        }
        // and its head, long, with a grey nose
        let head = pose
            .from(moved(poll, (5.0, 0.0, 0.0)))
            .nosed(-lerp(0.72, 0.42, k) + nod);
        let skull: [Ring; 7] = [
            ((-10.0, 0.0, 1.0), 6.0, 7.0),
            ((-2.0, 0.0, 0.0), 11.0, 13.5),
            ((11.0, 0.0, -1.0), 11.0, 13.0),
            ((25.0, 0.0, -0.5), 7.6, 9.4),
            ((36.0, 0.0, -0.5), 6.8, 8.0),
            ((45.0, 0.0, -1.0), 7.4, 8.4),
            ((51.0, 0.0, -2.0), 5.0, 5.4),
        ];
        cut.part(LINE);
        cut.loft(&head, &skull, 8, |i, _, _| if i >= 4 { MUZZLE } else { COAT });
        cut.nearer(14.0);
        for side in [-1.0, 1.0] {
            let n = (0.0, side, 0.0);
            if !Cut::seen(&head, n) {
                continue;
            }
            // its bridle: round its nose and up its cheek
            let at = |a: f64, r: f64, u: f64| (a, side * r, u);
            let round = [at(31.0, 7.0, 8.0), at(29.0, 8.0, 0.0), at(31.0, 7.0, -8.0)];
            cut.rod(&head, &round, 2.0, 2.0, BRIDLE);
            cut.rod(&head, &[at(29.0, 8.0, -1.0), at(1.0, 11.8, -6.0)], 1.8, 1.8, BRIDLE);
            // eye, nostril, mouth
            if (self.b + 1.1).rem_euclid(4.3) < 0.16 {
                cut.rod(&head, &[at(5.0, 11.6, 4.0), at(14.0, 11.0, 3.0)], 1.5, 1.5, EYE);
            } else {
                cut.dot(&head, at(10.0, 11.0, 4.0), n, 5.4, EYE);
                cut.dot(&head, at(11.0, 11.4, 5.8), n, 2.0, SHINE);
            }
            cut.dot(&head, at(46.0, 7.0, 2.6), n, 2.1, EYE);
            cut.rod(&head, &[at(50.0, 5.0, -4.6), at(39.0, 7.0, -4.4)], 1.0, 1.0, EYE);
        }
        cut.draw(fx, at, None);
    }

    /// Its mane: one flame with a few big licks from its shoulders up to its forelock.
    fn mane(&self, cut: &mut Cut, pose: &Pose, [chest, arch, high, poll]: [P3; 4]) {
        let k = self.much;
        // `far` behind point `p` of a line that goes on to `q`
        let back = |p: P3, q: P3, far: f64| {
            let (a, h) = (q.0 - p.0, q.2 - p.2);
            let l = dmath::hypot(a, h).max(1e-6);
            (p.0 - h / l * far, 0.0, p.2 + a / l * far)
        };
        let crest = [
            back(between(chest, arch, 0.45), arch, 17.0),
            back(arch, poll, 14.0),
            back(high, poll, 11.0),
            back(poll, moved(poll, (8.0, 0.0, 8.0)), 8.0),
            moved(poll, (13.0, 0.0, 14.0)),
        ];
        let on = |u: f64| {
            let u = (u * 4.0).clamp(0.0, 3.999);
            let i = u.floor() as usize;
            between(crest[i], crest[i + 1], u - i as f64)
        };
        const LICKS: u32 = 4;
        for (stone, size, near) in [(FLAME, 1.0, -12.0), (EMBER, 0.5, -10.0)] {
            // down inside its neck, and up again from tip to tip
            let mut line = vec![
                on(1.0),
                moved(on(0.7), (12.0, 0.0, -12.0)),
                moved(on(0.0), (12.0, 0.0, -8.0)),
            ];
            for i in 0..LICKS {
                let u = f64::from(i) / f64::from(LICKS);
                let lick = wave(1.5 * self.b - 0.23 * f64::from(i));
                let far = size * (lerp(17.0, 32.0, u) + 4.0 * lick + 6.0 * k);
                let rise = size * (lerp(10.0, 18.0, u) + 4.0 * lick - 10.0 * k);
                line.push(on(u + 0.01));
                line.push(moved(on(u + 0.08), (-far, 0.0, rise)));
            }
            cut.part(if size == 1.0 { LINE } else { 0.0 });
            cut.sheet(pose, &line, stone);
            cut.nearer(near);
        }
    }

    /// The wing on its `side`, the one we see on its flank or the one behind it: they lean apart, so that one sees both.
    fn wing(&self, cut: &mut Cut, pose: &Pose, side: f64, near: bool) {
        // longer than its feathers' numbers
        let size = lerp(1.1, 1.22, self.much);
        // from level to upright
        let turn = lerp(0.12, 1.34, 0.5 * (self.flap + 1.0));
        // along the wing, and across it to its back edge
        // (standing they are up side by side over its rider, so that they hide no neighbour)
        let leans = lerp(
            if near { 0.44 } else { -0.24 },
            if near { 0.74 } else { 0.18 },
            self.much,
        );
        let (cs, sn) = (dmath::cos(leans), dmath::sin(leans));
        let s = (-sn, side * cs * dmath::cos(turn), cs * dmath::sin(turn));
        // (level, its feathers hang down a little as one sees them from the side: so one never sees only their edge)
        let (x, y, _) = pose.way((1.0, 0.0, 0.0));
        let hangs = 0.62 * dmath::cos(turn) * x.abs() / dmath::hypot(x, y).max(1e-6);
        let c = (-cs, -sn * side * dmath::cos(turn), -sn * dmath::sin(turn) - hangs);
        let long = (c.0 * c.0 + c.1 * c.1 + c.2 * c.2).sqrt();
        let c = (c.0 / long, c.1 / long, c.2 / long);
        // (points of it: how far out, how far back)
        // (its rider hides where they begin: standing that is higher than its shoulders, or one saw no more than their tips)
        let root = (
            lerp(-9.0, 12.0, self.much),
            side * 13.0,
            lerp(108.0, 66.0, self.much) + self.bob(),
        );
        let p = |(u, v): (f64, f64)| {
            let (u, v) = (size * u, size * v);
            (
                root.0 + s.0 * u + c.0 * v,
                root.1 + s.1 * u + c.1 * v,
                root.2 + s.2 * u + c.2 * v,
            )
        };
        let near = if near { 60.0 } else { -60.0 };
        // long feathers, from the tip in: where they grow, which way (0 out, 1 back), how long
        const PLUMES: [(f64, f64, f64, f64); 6] = [
            (96.0, 2.0, 0.08, 36.0),
            (90.0, 4.0, 0.36, 48.0),
            (78.0, 4.0, 0.58, 54.0),
            (62.0, 3.0, 0.76, 55.0),
            (44.0, 2.0, 0.90, 51.0),
            (24.0, 2.0, 1.00, 43.0),
        ];
        for (i, &(u, v, back, long)) in PLUMES.iter().enumerate() {
            let a = back * dmath::PI / 2.0;
            let (co, si) = (dmath::cos(a), dmath::sin(a));
            let f = |l: f64, w: f64| p((u + co * l * long - si * w, v + si * l * long + co * w));
            cut.part(2.2);
            cut.sheet(
                pose,
                &[f(0.0, -8.0), f(0.62, -10.0), f(1.0, 0.0), f(0.70, 9.0), f(0.0, 8.0)],
                FEATHER,
            );
            cut.nearer(near - i as f64);
        }
        // the short gold ones over them, and its strong front edge
        const EDGE: [(f64, f64); 10] = [
            (0.0, -7.0),
            (34.0, -15.0),
            (72.0, -10.0),
            (106.0, 0.0),
            (92.0, 13.0),
            (74.0, 24.0),
            (58.0, 17.0),
            (42.0, 26.0),
            (26.0, 18.0),
            (6.0, 24.0),
        ];
        cut.part(LINE);
        cut.sheet(pose, &EDGE.map(p), GOLD);
        cut.nearer(near + 30.0);
        const ARM: [(f64, f64); 7] = [
            (0.0, -7.0),
            (34.0, -15.0),
            (72.0, -10.0),
            (106.0, 0.0),
            (72.0, -1.0),
            (34.0, -5.0),
            (0.0, 4.0),
        ];
        cut.part(0.0);
        cut.sheet(pose, &ARM.map(p), HOOF);
        cut.nearer(near + 34.0);
    }
}
