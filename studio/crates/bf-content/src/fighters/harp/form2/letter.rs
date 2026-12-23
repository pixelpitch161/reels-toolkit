//! SEALED in the picture (`u` = beats since it began, 0 to 12). The four corners of the canvas fold to the middle, and a square
//! with its corners folded in is the back of an envelope. Under the canvas is dark ice. Golden wax drops on it, the seal lands on
//! that belly first, and in the wax is a harp. The ropes shoot the letter out of the top of the video; a long dark shape swims
//! after it under the ice; it comes back with snow on it and a big bite out of one corner, and bursts.
//!
//! Three layers: `under` (the ice, on the floor), `flaps` (canvas and paper, over the ice, below the balls and the seal) and
//! `air` (the letter in flight and the scraps, over everything).

use bf_core::dmath::{self as dm, PI, TAU};

use super::canvas::{Canvas, P2, Rgb, mix};

pub(super) const INK: Rgb = [22, 18, 30];
pub(super) const SNOW: Rgb = [252, 254, 255];
const PAPER: [Rgb; 4] = [[150, 128, 104], [206, 186, 150], [232, 216, 182], [248, 238, 212]];
const WAX: [Rgb; 4] = [[136, 78, 16], [196, 124, 28], [236, 172, 48], [255, 226, 120]];
const WAX_INK: Rgb = [64, 34, 14];
const WAX_DEEP: Rgb = [76, 42, 10];
/// The ice below the canvas: its rim, its two bands, its scratches.
const DEEP: [Rgb; 4] = [[58, 94, 140], [76, 118, 164], [98, 144, 188], [134, 178, 212]];
/// The shape that swims below it: one side, the other, the two white patches by its eyes.
const BELOW: [Rgb; 3] = [[24, 40, 70], [18, 30, 56], [150, 184, 214]];

// ------------------------------------------------------------------ the beats

/// When the tail slaps the canvas and the corners twitch.
const TWITCH: f64 = 1.0;
/// When the first corner folds (one a beat: left, right, bottom, top) and how long one takes.
const FOLD: f64 = 2.0;
const TAKES: f64 = 0.72;
/// When all four are down.
const SHUT: f64 = FOLD + 3.0 + TAKES;
const DROP: f64 = 6.2;
const SPLAT: f64 = 7.0;
/// The ropes shoot it out; it is out of the picture; it shows again; it lands and bursts; the floor is flat again.
const SHOT: f64 = 8.5;
const LEFT: f64 = 9.2;
const BACK: f64 = 10.4;
const BURST: f64 = 11.0;
const FLAT: f64 = 12.0;

// ------------------------------------------------------------------ small sums the orca needs too

/// 0 before `a`, 1 after `b`, smooth between.
pub(super) fn go(u: f64, a: f64, b: f64) -> f64 {
    let v = ((u - a) / (b - a)).clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

/// 0 before `a`, 1 after `b`, straight between.
pub(super) fn part(u: f64, a: f64, b: f64) -> f64 {
    ((u - a) / (b - a)).clamp(0.0, 1.0)
}

pub(super) fn lerp(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

pub(super) fn add(a: P2, b: P2) -> P2 {
    (a.0 + b.0, a.1 + b.1)
}

/// A number from 0 to 1 that is always the same for the same `i` and `k`.
pub(super) fn dice(i: usize, k: u32) -> f64 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    f64::from(h ^ (h >> 15)) / f64::from(u32::MAX)
}

pub(super) fn dark(c: Rgb, k: f64) -> Rgb {
    c.map(|v| (f64::from(v) * k).round().clamp(0.0, 255.0) as u8)
}

/// Where the canvas lies on the picture this frame: its four corners, its middle, and how many pixels a unit of the ring is
/// across.
#[derive(Clone, Copy, Debug)]
pub(super) struct Floor {
    pub left: P2,
    pub right: P2,
    pub bottom: P2,
    pub top: P2,
    pub mid: P2,
    pub unit: f64,
}

impl Floor {
    /// The picture's scale: 1 when a unit is 36 pixels.
    pub fn scale(&self) -> f64 {
        self.unit / 36.0
    }

    /// 0 in the middle, 1 on the canvas's edge, more outside it.
    pub fn out(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.mid.0, y - self.mid.1);
        let w = if dx < 0.0 {
            self.mid.0 - self.left.0
        } else {
            self.right.0 - self.mid.0
        };
        let h = if dy < 0.0 {
            self.mid.1 - self.top.1
        } else {
            self.bottom.1 - self.mid.1
        };
        dx.abs() / w.max(1.0) + dy.abs() / h.max(1.0)
    }

    /// `p`, drawn towards the middle until it is no further out than `most`.
    pub fn within(&self, p: P2, most: f64) -> P2 {
        let d = self.out(p.0, p.1);
        if d <= most { p } else { lerp(self.mid, p, most / d) }
    }

    fn corners(&self) -> [P2; 4] {
        [self.left, self.right, self.bottom, self.top]
    }

    fn moved(&self, d: P2) -> Floor {
        Floor {
            left: add(self.left, d),
            right: add(self.right, d),
            bottom: add(self.bottom, d),
            top: add(self.top, d),
            mid: add(self.mid, d),
            unit: self.unit,
        }
    }
}

/// The ice's colour at a pixel: slanting bands of two tones, the darkest along the edge. `ramp` = edge, band, band.
pub(super) fn ice_hue(f: &Floor, x: f64, y: f64, d: f64, ramp: &[Rgb; 4]) -> Rgb {
    if d > 0.955 {
        return ramp[0];
    }
    let b = (((x - f.mid.0) * 0.7 - (y - f.mid.1)) / (34.0 * f.scale()) + 0.4).rem_euclid(4.0);
    if (0.5..1.35).contains(&b) || (2.2..2.5).contains(&b) {
        ramp[2]
    } else {
        ramp[1]
    }
}

/// The long scratches in the ice: only where the ice's two bands are drawn.
pub(super) fn scratches(c: &mut Canvas, f: &Floor, ramp: &[Rgb; 4]) {
    const AT: [(f64, f64, f64, f64); 8] = [
        (-105.0, -6.0, 22.0, -13.0),
        (-55.0, 54.0, 26.0, -15.0),
        (55.0, -46.0, 24.0, -14.0),
        (75.0, 44.0, 20.0, -12.0),
        (-25.0, -71.0, 18.0, -10.0),
        (10.0, 99.0, 16.0, -9.0),
        (115.0, -6.0, 14.0, -8.0),
        (25.0, 4.0, 14.0, -8.0),
    ];
    let k = f.scale();
    for (x, y, dx, dy) in AT {
        for (o, l) in [((0.0, 0.0), 1.0), ((5.0, 3.0), 0.5)] {
            let n = (dx * l * k).ceil() as i32;
            for i in 0..=n {
                let v = f64::from(i) / f64::from(n.max(1)) * l;
                let p = (
                    (f.mid.0 + (x + o.0 + dx * v) * k).round() as i32,
                    (f.mid.1 + (y + o.1 + dy * v) * k).round() as i32,
                );
                if c.get(p.0, p.1).is_some_and(|q| q == ramp[1] || q == ramp[2]) {
                    c.put(p.0, p.1, ramp[3]);
                }
            }
        }
    }
}

/// The orca seen through the ice: a flat dark shape round `at`, its nose towards `way` (radians, clockwise on the picture), its
/// tail beating by `beat` (-1 to 1). `cols` = one side, the other, the white patches; only inside the canvas.
pub(super) fn shape(c: &mut Canvas, f: &Floor, at: P2, way: f64, k: f64, beat: f64, cols: &[Rgb; 3]) {
    let (sn, cs) = (dm::sin(way), dm::cos(way));
    let r = 76.0 * k;
    c.fill(&[(at.0 - r, at.1 - r), (at.0 + r, at.1 + r)], 0.0, |x, y| {
        let (dx, dy) = (x - at.0, (y - at.1) / 0.86);
        let u = (dx * cs + dy * sn) / k;
        // the hind half swings from side to side
        let bend = if u < 0.0 { beat * u * u * 0.0024 } else { 0.0 };
        let v = (dy * cs - dx * sn) / k - bend;
        let a = v.abs();
        let wide = if u > 10.0 {
            21.0 * (1.0 - ((u - 10.0) / 58.0) * ((u - 10.0) / 58.0)).max(0.0).sqrt()
        } else {
            21.0 * (1.0 - (10.0 - u) / 78.0).max(0.0)
        };
        let body = a < wide;
        let flipper = a > 12.0 && a < 38.0 && (u - 22.0 + (a - 12.0) * 0.75).abs() < 8.0 - (a - 12.0) * 0.12;
        let fluke = a < 27.0 && (u + 66.0 + a * 0.42).abs() < 7.0 - a * 0.17;
        if !(body || flipper || fluke) || f.out(x, y) >= 0.955 {
            return None;
        }
        let (pu, pv) = ((u - 40.0) / 9.0, (a - 11.0) / 4.0);
        Some(if pu * pu + pv * pv <= 1.0 {
            cols[2]
        } else if body && v > 4.0 {
            cols[1]
        } else {
            cols[0]
        })
    });
}

// ------------------------------------------------------------------ the letter

/// One SEALED at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Letter {
    /// Beats since it began.
    pub u: f64,
    pub floor: Floor,
    /// The arena's floor colour: the canvas's upper side while a corner stands up.
    pub paint: Rgb,
    /// Where the enemy's ball was when the last corner closed over it (`hpc_in`); `None`: nobody is in it.
    pub inside: Option<P2>,
    /// 0 while it runs; 0 to 1 while it clears away after it was broken off (`u` then stands still).
    pub gone: f64,
}

impl Letter {
    /// The same, broken off at its `u` and `v` (0 to 1) of the way back to a plain floor. Give it under a beat.
    pub fn finish(mut self, v: f64) -> Letter {
        self.gone = v.clamp(0.0, 1.0);
        self
    }

    /// How far corner `i` (left, right, bottom, top) is folded: 0 flat, pi closed.
    fn angle(&self, i: usize) -> f64 {
        let u = self.u;
        let from = FOLD + i as f64;
        let a = if u < from {
            let v = part(u, TWITCH, TWITCH + 0.7);
            0.85 * (dm::sin(TAU * 1.5 * v) * (1.0 - v)).abs()
        } else if u < BURST + 0.12 {
            let v = u - from;
            if v < TAKES {
                PI * dm::pow(v / TAKES, 1.6)
            } else {
                // it bounces once
                PI - 0.2 * dm::sin(PI * part(v, TAKES, TAKES + 0.24))
            }
        } else {
            let v = part(u, BURST + 0.12 + 0.05 * i as f64, FLAT - 0.16);
            PI * (1.0 - v * v)
        };
        a * (1.0 - go(self.gone, 0.0, 0.9))
    }

    /// How much of each corner moves: only its tip while the seal pulls the canvas tight, then all of it.
    fn reach(&self) -> f64 {
        if self.u < FOLD { 0.36 } else { 1.0 }
    }

    /// Whether the canvas is gone altogether: it is the letter, and the letter is away.
    fn away(&self) -> bool {
        (SHOT..BURST).contains(&self.u)
    }

    /// Whether it lies there as an envelope.
    fn shut(&self) -> bool {
        self.gone <= 0.0 && ((SHUT..SHOT).contains(&self.u) || (BURST..BURST + 0.12).contains(&self.u))
    }

    /// The closed envelope gives a little under the seal, and is drawn back before the ropes shoot it off.
    fn give(&self) -> f64 {
        let k = self.floor.scale();
        let hit = part(self.u, SPLAT, SPLAT + 0.6);
        let bounce = if hit > 0.0 {
            5.0 * (1.0 - hit) * dm::sin(TAU * 1.6 * hit).abs()
        } else {
            0.0
        };
        let back = if self.u < LEFT {
            9.0 * go(self.u, SHOT - 0.4, SHOT - 0.05)
        } else {
            0.0
        };
        (bounce + back) * k
    }

    /// The middle of the enemy's ball while it is in it: the bump in the paper, then the letter itself.
    pub fn bump(&self) -> P2 {
        let f = &self.floor;
        if self.u >= BURST {
            return f.mid;
        }
        let k = f.scale();
        // round and round the middle, never under the wax, turning back every other beat
        let v = self.u - SHUT;
        let a = 0.7 + 2.3 * dm::sin(TAU * v / 1.9) + 0.9 * v;
        let run = add(f.mid, (51.0 * k * dm::cos(a), 37.0 * k * dm::sin(a) + self.give()));
        let from = self.inside.unwrap_or(run);
        let lies = lerp(from, run, go(self.u, SHUT - 0.3, SHUT + 0.35));
        if self.u < SHOT {
            return lies;
        }
        // in the air it is the letter
        let flies = self.flight().map_or((f.mid.0, -90.0), |l| l.at);
        lerp(lies, flies, go(self.u, SHOT, SHOT + 0.2))
    }

    // -------------------------------------------------------------- the ice below

    /// The dark ice wherever the canvas has been lifted off, what swims below it, and the letter's shadow on it.
    pub fn under(&self, c: &mut Canvas) {
        let f = &self.floor;
        let whole = self.away();
        // each corner that is up lays its own triangle bare: what is further out than its hinge
        let up: [bool; 4] = std::array::from_fn(|i| self.angle(i) > 0.03);
        if !whole && !up.iter().any(|v| *v) {
            return;
        }
        // when it is broken off while the letter is away, the canvas comes back in from the ropes
        let far = if whole { 1.0 - go(self.gone, 0.0, 1.0) } else { 1.0 };
        let r = 0.5 * self.reach();
        let half = [
            f.left.0 + (f.mid.0 - f.left.0) * r,
            f.right.0 + (f.mid.0 - f.right.0) * r,
            f.bottom.1 + (f.mid.1 - f.bottom.1) * r,
            f.top.1 + (f.mid.1 - f.top.1) * r,
        ];
        let shade = self.shadow();
        c.fill(&f.corners(), 0.0, |x, y| {
            let d = f.out(x, y);
            if d > far {
                return None;
            }
            let bare = whole
                || (up[0] && x < half[0])
                || (up[1] && x > half[1])
                || (up[2] && y > half[2])
                || (up[3] && y < half[3]);
            if !bare {
                return None;
            }
            let h = if d > far - 0.03 && far < 1.0 {
                DEEP[3]
            } else {
                ice_hue(f, x, y, d, &DEEP)
            };
            Some(match shade {
                Some((q, rx, ry)) => {
                    let (a, b) = ((x - q.0) / rx, (y - q.1) / ry);
                    if a * a + b * b <= 1.0 { dark(h, 0.55) } else { h }
                }
                None => h,
            })
        });
        scratches(c, f, &DEEP);
        let v = part(self.u, 8.9, 10.25);
        if whole && v > 0.0 && v < 1.0 && self.gone <= 0.0 {
            let k = 1.12 * f.scale();
            let a = lerp(add(f.bottom, (0.0, 70.0 * k)), add(f.top, (0.0, -76.0 * k)), v);
            let sway = dm::sin(TAU * v * 0.9);
            let at = (a.0 + 13.0 * k * sway, a.1);
            let way = -0.5 * PI + 0.24 * dm::cos(TAU * v * 0.9);
            shape(c, f, at, way, k, dm::sin(TAU * self.u * 1.4), &BELOW);
        }
    }

    /// The shadow of the letter in the air: its middle and half sizes.
    fn shadow(&self) -> Option<(P2, f64, f64)> {
        let (u, k) = (self.u, self.floor.scale());
        let near = if u < LEFT {
            1.0 - part(u, SHOT, LEFT - 0.1)
        } else {
            go(u, 10.0, BURST)
        } - part(self.gone, 0.0, 0.6);
        let q = add(self.floor.mid, (0.0, 14.0 * k));
        (self.away() && near > 0.02).then_some((q, (16.0 + 60.0 * near) * k, (9.0 + 33.0 * near) * k))
    }

    // -------------------------------------------------------------- canvas and paper

    /// The corners on their way, the envelope with its bump, the wax and what the seal leaves in it, and the burst.
    pub fn flaps(&self, c: &mut Canvas) {
        if self.away() {
            return;
        }
        if self.shut() {
            self.envelope(c);
        } else {
            for i in 0..4 {
                flap(c, &self.floor, i, self.angle(i), self.reach(), self.paint);
            }
            if (BURST..FLAT).contains(&self.u) && self.gone <= 0.0 {
                self.pop(c);
            }
        }
    }

    fn envelope(&self, c: &mut Canvas) {
        let (u, k) = (self.u, self.floor.scale());
        let f = self.floor.moved((0.0, self.give()));
        let b = hinges(&f);
        let ends = [b[0].0, b[1].0, b[1].1, b[0].1];
        c.poly(&ends, PAPER[1]);
        for i in 0..3 {
            flap(c, &f, i, PI, 1.0, self.paint);
        }
        // the top corner reaches a little further and lies on the others: that makes it an envelope
        let tip = add(f.mid, (0.0, 11.0 * k));
        c.poly(&[b[3].0, b[3].1, tip], PAPER[0]);
        flap(
            c,
            &f,
            3,
            PI - 0.2 * dm::sin(PI * part(u, SHUT, SHUT + 0.24)),
            1.0,
            self.paint,
        );
        for i in 0..4 {
            c.line(ends[i], ends[(i + 1) % 4], 1.0, INK);
        }
        if self.inside.is_some() && u < BURST {
            bump(c, self.bump(), part(u, SPLAT, SPLAT + 0.5), u, k);
        }
        if u >= BURST {
            bite(c, &f, k);
        }
        self.wax(c, f.mid, k);
    }

    /// The drop of gold, the splash round the seal's belly, and the harp it leaves.
    fn wax(&self, c: &mut Canvas, mid: P2, k: f64) {
        let u = self.u;
        if u < DROP - 0.35 {
            return;
        }
        if u < DROP {
            let v = part(u, DROP - 0.35, DROP);
            let y = mid.1 - (1.0 - v * v) * 210.0 * k;
            c.rod((mid.0, y - 17.0 * k), (mid.0, y - 5.0 * k), 1.5 * k, 8.0 * k, WAX_INK);
            c.disc((mid.0, y - 5.0 * k), 9.0 * k, WAX_INK);
            c.rod((mid.0, y - 14.0 * k), (mid.0, y - 5.0 * k), 0.8 * k, 7.0 * k, WAX[2]);
            c.disc((mid.0, y - 5.0 * k), 7.8 * k, WAX[2]);
            c.disc((mid.0 - 2.5 * k, y - 8.0 * k), 2.5 * k, WAX[3]);
            return;
        }
        if u < SPLAT {
            // it spreads, a little too far, and settles
            let v = part(u, DROP, DROP + 0.5);
            let r = 1.0 - (1.0 - v) * (1.0 - v) + 0.16 * dm::sin(PI * v);
            blob(c, mid, (9.0 + 17.0 * r) * k, (7.0 + 15.0 * r) * k, false, k);
            return;
        }
        // flat under the seal, then drawn together again as it slides off
        let v = go(u, SPLAT + 0.4, SPLAT + 0.85);
        let wide = go(u, SPLAT - 0.02, SPLAT + 0.1);
        let r = |a: f64, b: f64, z: f64| (a + (b - a) * wide) * (1.0 - v) + z * v;
        let hit = part(u, SPLAT, SPLAT + 0.42);
        if hit < 1.0 {
            for i in 0..6 {
                let a = [-2.75, -2.25, -1.8, -1.34, -0.89, -0.39][i];
                let (sn, cs) = (dm::sin(a), dm::cos(a));
                let ray = |d: f64| add(mid, ((66.0 + 44.0 * d) * k * cs, (-6.0 + (44.0 + 34.0 * d) * sn) * k));
                c.line(ray(hit * hit), ray(1.0 - (1.0 - hit) * (1.0 - hit)), 3.0 * k, SNOW);
            }
        }
        blob(c, mid, r(26.0, 62.0, 32.0) * k, r(22.0, 34.0, 29.0) * k, v > 0.35, k);
    }

    /// The burst: a star, puffs of snow, two halves of the wax.
    fn pop(&self, c: &mut Canvas) {
        let (f, k) = (&self.floor, self.floor.scale());
        let v = part(self.u, BURST + 0.12, BURST + 0.95);
        for i in 0..12 {
            let a = TAU * (i as f64 + 0.4 * dice(i, 1)) / 12.0;
            let r = (24.0 + (52.0 + 26.0 * dice(i, 2)) * (1.0 - (1.0 - v) * (1.0 - v))) * k;
            let q = add(f.mid, (r * dm::cos(a), 0.8 * r * dm::sin(a)));
            let z = (10.0 + 4.0 * dice(i, 3)) * (1.0 - v) * k;
            if z > 1.2 {
                c.disc((q.0 + 0.8, q.1 + 1.4), z, PAPER[1]);
                c.disc(q, z, SNOW);
            }
        }
        let v = part(self.u, BURST + 0.1, BURST + 0.36);
        if v < 1.0 {
            let star: Vec<P2> = (0..20)
                .map(|i| {
                    let r = if i % 2 == 0 { 78.0 - 14.0 * v } else { 40.0 - 32.0 * v } * k;
                    let t = TAU * f64::from(i) / 20.0;
                    add(f.mid, (r * dm::cos(t), 0.85 * r * dm::sin(t)))
                })
                .collect();
            let mut t = Canvas::round(f.mid, (82.0 * k) as i32, (70.0 * k) as i32);
            t.poly(&star, [255, 246, 206]);
            t.outline(INK);
            c.stamp(&t);
        }
    }

    // -------------------------------------------------------------- the letter in flight

    /// Where the letter is while it flies.
    fn flight(&self) -> Option<Flight> {
        let (u, f) = (self.u, &self.floor);
        let k = f.scale();
        let top = -100.0 * k;
        if (SHOT..LEFT).contains(&u) {
            let v = part(u, SHOT, LEFT);
            let from = f.mid.1 + self.give();
            Some(Flight {
                at: (f.mid.0 + 10.0 * v * k, from + (top - from) * dm::pow(v, 1.5)),
                turn: 0.5 * v * v,
                half: ((80.0 - 2.0 * v) * k, (65.0 - 9.0 * v) * k),
                back: false,
            })
        } else if (BACK..BURST).contains(&u) {
            let v = part(u, BACK, BURST);
            let w = 1.0 - v;
            Some(Flight {
                at: (f.mid.0 + 34.0 * w * k, top + (f.mid.1 - top) * dm::pow(v, 1.35)),
                turn: -0.62 * w,
                half: (
                    (80.0 - 2.0 * w) * k,
                    (65.0 - 11.0 * dm::sin(PI * v.min(0.5)) * w.min(0.5) * 2.0) * k,
                ),
                back: true,
            })
        } else {
            None
        }
    }

    /// The letter flying out and coming back, snow falling after it, and the scraps of the burst.
    pub fn air(&self, c: &mut Canvas) {
        let k = self.floor.scale();
        if let Some(l) = self.flight() {
            // broken off, it shrinks away where it is
            let s = 1.0 - part(self.gone, 0.0, 0.6);
            if s > 0.12 {
                Flight {
                    half: (l.half.0 * s, l.half.1 * s),
                    ..l
                }
                .draw(c, k * s);
            }
            return;
        }
        if self.gone > 0.0 || !(BURST + 0.1..FLAT).contains(&self.u) {
            return;
        }
        let v = part(self.u, BURST + 0.1, FLAT);
        for i in 0..11 {
            let a = -PI * (0.06 + 0.88 * (i as f64 + dice(i, 4)) / 11.0);
            let r = (70.0 + 60.0 * dice(i, 5)) * k * v;
            let up = (90.0 + 70.0 * dice(i, 6)) * v - 190.0 * v * v;
            let q = add(self.floor.mid, (r * dm::cos(a), 0.5 * r * dm::sin(a) - up * k));
            let t = 3.0 * v + 6.0 * dice(i, 7);
            let z = (4.0 + 3.5 * dice(i, 8)) * k * (1.0 - part(v, 0.75, 1.0));
            if z < 1.5 {
                continue;
            }
            let p: Vec<P2> = (0..4)
                .map(|j| {
                    let b = t * 2.0 + TAU * f64::from(j) / 4.0 + if j % 2 == 0 { 0.0 } else { 0.5 };
                    add(
                        q,
                        (z * dm::cos(b), z * dm::sin(b) * (0.35 + 0.65 * dm::cos(5.0 * t).abs())),
                    )
                })
                .collect();
            let (ink, hue) = if i % 5 == 2 {
                (WAX_INK, WAX[2])
            } else {
                (PAPER[0], PAPER[2 + i % 2])
            };
            c.poly(&p, hue);
            for j in 0..4 {
                c.line(p[j], p[(j + 1) % 4], 1.0, ink);
            }
        }
    }
}

/// The two ends of each corner's hinge, in the order left, right, bottom, top.
fn hinges(f: &Floor) -> [(P2, P2); 4] {
    let m = |a: P2, b: P2| lerp(a, b, 0.5);
    let (tl, tr) = (m(f.top, f.left), m(f.top, f.right));
    let (br, bl) = (m(f.bottom, f.right), m(f.bottom, f.left));
    [(tl, bl), (tr, br), (bl, br), (tl, tr)]
}

/// Corner `i`, folded by `th` (0 flat: nothing to draw; pi closed); `reach` of it (1 all of it, less only its tip).
fn flap(c: &mut Canvas, f: &Floor, i: usize, th: f64, reach: f64, paint: Rgb) {
    if th <= 0.03 {
        return;
    }
    let k = f.scale();
    let p = f.corners()[i];
    let (a, b) = hinges(f)[i];
    let (a, b) = (lerp(p, a, reach), lerp(p, b, reach));
    let h = lerp(a, b, 0.5);
    let (sn, cs) = (dm::sin(th), dm::cos(th));
    let long = if i == 3 { 1.0 + 0.06 * (0.5 - 0.5 * cs) } else { 1.0 };
    let ground = add(h, ((p.0 - h.0) * cs * long, (p.1 - h.1) * cs * long));
    let tip = (ground.0, ground.1 - 40.0 * reach * sn * k);
    let turn = |t: P2| (b.0 - a.0) * (t.1 - a.1) - (b.1 - a.1) * (t.0 - a.0);
    let over = turn(tip) * turn(p) < 0.0;
    // its shadow, on the canvas inside
    if th > 0.5 * PI && th < 3.0 {
        let q = add(ground, (4.0 * k, 6.0 * k));
        c.fill(&[a, b, q], 1.0, |x, y| {
            super::canvas::near(&[a, b, q], x, y, 0.35).then(|| dark(paint, 0.6))
        });
    }
    let tri = [a, b, tip];
    if over {
        // the canvas's underside: cream, lightest at the top; a lighter strip along its edges
        let tone = [2, 1, 2, 3][i];
        let tone = if th < 2.5 { tone - 1 } else { tone };
        let (body, rim) = (PAPER[tone], PAPER[(tone + 1).min(3)]);
        let into = |q: P2, z: f64| lerp(q, lerp(h, tip, 0.33), z);
        let inner = [into(a, 0.09), into(b, 0.09), into(tip, 0.09)];
        c.poly(&tri, rim);
        c.poly(&inner, body);
        c.fill(&inner, 0.0, |x, y| {
            let (sx, sy) = ((x - f.mid.0).floor() as i64, (y - f.mid.1).floor() as i64);
            let speck = (sx.wrapping_mul(7919) ^ sy.wrapping_mul(10_473)).rem_euclid(71) == 0;
            (speck && super::canvas::near(&inner, x, y, 0.0)).then_some(PAPER[tone.saturating_sub(1)])
        });
    } else {
        let lit = [0.88, 1.08, 1.14, 0.8][i];
        c.poly(&tri, dark(paint, 1.0 + (lit - 1.0) * sn));
    }
    c.line(a, tip, 1.0, INK);
    c.line(tip, b, 1.0, INK);
}

/// The enemy under the paper: a round hill with creases; `flat` 0 to 1 while the blow has squashed it.
fn bump(c: &mut Canvas, at: P2, flat: f64, u: f64, k: f64) {
    let hit = if flat > 0.0 && flat < 1.0 {
        dm::sin(PI * flat)
    } else {
        0.0
    };
    let step = 0.07 * dm::sin(TAU * 2.0 * u);
    let (rx, ry) = (
        25.0 * k * (1.0 + 0.2 * hit + step),
        21.0 * k * (1.0 - 0.45 * hit - step),
    );
    for (i, (a, l)) in [
        (-2.8, 12.0),
        (-0.45, 13.0),
        (0.62, 12.0),
        (2.55, 12.0),
        (-1.7, 9.0),
        (1.4, 9.0),
    ]
    .iter()
    .enumerate()
    {
        let a = a + 0.12 * dm::sin(TAU * u + i as f64);
        let (sn, cs) = (dm::sin(a), dm::cos(a));
        let ray = |d: f64| add(at, ((rx + d * k) * cs, (ry + d * k) * sn));
        c.line(ray(1.0), ray(*l), 2.0 * k, PAPER[0]);
        c.line(add(ray(1.0), (-1.0, -1.0)), add(ray(*l), (-1.0, -1.0)), 1.0, PAPER[3]);
    }
    c.fill(&[(at.0 - rx, at.1 - ry), (at.0 + rx, at.1 + ry)], 1.0, |x, y| {
        let (a, b) = ((x - at.0) / rx, (y - at.1) / ry);
        let q = a * a + b * b;
        let lit = -0.52 * a - 0.62 * b + 0.58 * (1.0 - q).max(0.0).sqrt();
        (q <= 1.0).then(|| {
            if q > 0.84 && lit < -0.1 {
                PAPER[0]
            } else if lit > 0.62 {
                PAPER[3]
            } else if lit > 0.12 {
                PAPER[2]
            } else {
                PAPER[1]
            }
        })
    });
}

/// Golden wax round `at`, with the harp pressed into it or without.
fn blob(c: &mut Canvas, at: P2, rx: f64, ry: f64, harp: bool, k: f64) {
    // how far out the edge is, once for 64 ways round, straight between two of them
    let table: [f64; 65] = std::array::from_fn(|i| {
        let t = TAU * i as f64 / 64.0 - PI;
        1.0 + 0.07 * dm::sin(5.0 * t + 0.7) + 0.04 * dm::sin(9.0 * t + 2.0)
    });
    let round = |x: f64, y: f64| {
        let (a, b) = ((x - at.0) / rx, (y - at.1) / ry);
        let r = (a * a + b * b).sqrt();
        if r > 1.25 {
            return None;
        }
        // well inside nobody asks where the edge is
        let lim = if r < 0.58 {
            1.0
        } else {
            let v = (dm::atan2(b, a) + PI) / TAU * 64.0;
            let i = (v.max(0.0) as usize).min(63);
            table[i] + (table[i + 1] - table[i]) * (v - i as f64)
        };
        Some((r / lim, a / r.max(1e-6), b / r.max(1e-6)))
    };
    let px = 1.6 / rx.min(ry);
    let hue = |x: f64, y: f64| {
        let (r, a, b) = round(x, y)?;
        let lit = -(0.64 * a + 0.77 * b);
        if r > 1.0 + px {
            return None;
        }
        Some(if r > 1.0 {
            WAX_INK
        } else if r > 0.74 {
            if lit > 0.45 {
                WAX[3]
            } else if lit < -0.45 {
                WAX[0]
            } else {
                WAX[2]
            }
        } else if r > 0.67 {
            if lit > 0.1 { WAX[0] } else { WAX[2] }
        } else {
            WAX[1]
        })
    };
    let ends = [(at.0 - 1.2 * rx, at.1 - 1.2 * ry), (at.0 + 1.2 * rx, at.1 + 1.2 * ry)];
    // its shadow on the paper
    let low = [(at.0 - 1.1 * rx, at.1), add(ends[1], (2.0, 3.0))];
    c.fill(&low, 1.0, |x, y| {
        round(x - 2.0, y - 3.0).filter(|r| r.0 <= 1.0).map(|_| PAPER[0])
    });
    c.fill(&ends, 1.0, hue);
    if harp {
        pressed(c, at, k * rx.min(ry) / (29.0 * k));
    }
}

/// The harp in the wax: a deep frame with light on its lower edge, and three bright strings.
fn pressed(c: &mut Canvas, at: P2, k: f64) {
    let p = |x: f64, y: f64| add(at, (x * k, y * k));
    let frame = |c: &mut Canvas, o: f64, col: Rgb| {
        let q = |x: f64, y: f64| add(p(x, y), (o, o));
        c.line(q(-11.0, -11.0), q(-11.0, 12.0), 4.0 * k, col);
        c.line(q(-11.0, 12.0), q(-7.0, 15.0), 4.0 * k, col);
        c.line(q(-7.0, 15.0), q(12.0, -14.0), 5.0 * k, col);
        c.line(q(-11.0, -11.0), q(-5.0, -15.0), 4.0 * k, col);
        c.line(q(-5.0, -15.0), q(2.0, -11.0), 4.0 * k, col);
        c.line(q(2.0, -11.0), q(12.0, -15.0), 4.0 * k, col);
    };
    frame(c, 1.3, WAX[3]);
    for (x, a, b) in [(-6.0, -11.0, 10.0), (-1.0, -9.0, 6.0), (4.0, -9.0, 0.0)] {
        c.line(p(x, a), p(x, b), 2.0 * k, WAX[3]);
    }
    frame(c, 0.0, WAX_DEEP);
}

/// The wax seal with its harp, lying on the floor round `at` (64 by 58 pixels at `s` = 1).
pub(super) fn print(c: &mut Canvas, at: P2, s: f64) {
    if s > 0.1 {
        blob(c, at, 32.0 * s, 29.0 * s, s > 0.4, s);
    }
}

/// The bite's torn edge on the letter as it lies there for a moment before it bursts: snow along the top, the corner dark.
fn bite(c: &mut Canvas, f: &Floor, k: f64) {
    let b = hinges(f);
    let (tl, tr, br) = (b[0].0, b[1].0, b[1].1);
    c.fill(&[(br.0 - 52.0 * k, br.1 - 52.0 * k), br], 1.0, |x, y| {
        let (dx, dy) = ((x - br.0) / k, (y - br.1) / k);
        let d = (dx * dx + dy * dy).sqrt() + 3.0 * dm::sin(9.0 * dm::atan2(dy, dx)).abs();
        (dx < 1.0 && dy < 1.0 && d < 50.0).then_some(if d < 46.0 { DEEP[1] } else { SNOW })
    });
    let n = (tr.0 - tl.0).round() as i32;
    for i in 0..=n {
        let x = f64::from(i);
        let h = (9.0 + 4.0 * dm::sin(0.21 * x) + 2.0 * dm::sin(0.47 * x)) * k;
        c.line((tl.0 + x, tl.1 - 3.0 * k), (tl.0 + x, tl.1 + h - 3.0), 1.0, SNOW);
    }
    c.line((tl.0, tl.1 - 3.0 * k - 1.0), (tr.0, tl.1 - 3.0 * k - 1.0), 1.0, INK);
}

// ------------------------------------------------------------------ the letter as a thing of its own

/// The letter in the air: its middle, how it is turned, half its width and height, and whether it is on its way back.
#[derive(Clone, Copy, Debug)]
struct Flight {
    at: P2,
    turn: f64,
    half: P2,
    back: bool,
}

impl Flight {
    /// Whether a point of it (from its middle, turned with it) is there: the corner may be bitten off.
    fn there(&self, x: f64, y: f64, k: f64, more: f64) -> bool {
        let (hw, hh) = self.half;
        if x.abs() > hw || y.abs() > hh {
            return false;
        }
        if !self.back {
            return true;
        }
        let (dx, dy) = ((x - hw) / k - 4.0, (y - hh) / k - 4.0);
        let q = dx * dx + dy * dy;
        if q > (54.0 + more) * (54.0 + more) {
            return true;
        }
        if q <= (46.0 + more) * (46.0 + more) {
            return false;
        }
        // seven teeth along the edge of the bite
        !(0..7).any(|i| {
            let a = PI * (1.02 + 0.46 * f64::from(i) / 6.0);
            let (ex, ey) = (dx - 45.0 * dm::cos(a), dy - 45.0 * dm::sin(a));
            ex * ex + ey * ey <= (6.0 + more) * (6.0 + more)
        })
    }

    fn draw(&self, c: &mut Canvas, k: f64) {
        let (hw, hh) = self.half;
        let (sn, cs) = (dm::sin(self.turn), dm::cos(self.turn));
        let r = (hw * hw + hh * hh).sqrt().ceil() as i32 + 12;
        let mut p = Canvas::round(self.at, r, r);
        let ends = [
            (self.at.0 - hw - 40.0, self.at.1 - hh - 44.0),
            (self.at.0 + hw + 40.0, self.at.1 + hh + 44.0),
        ];
        p.fill(&ends, 0.0, |sx, sy| {
            let (dx, dy) = (sx - self.at.0, sy - self.at.1);
            let (x, y) = (dx * cs + dy * sn, dy * cs - dx * sn);
            if !self.there(x, y, k, 0.0) {
                return None;
            }
            if self.back && !self.there(x, y, k, 3.0) && x > 0.0 && y > -hh + 4.0 {
                return Some(SNOW);
            }
            if self.back && !self.there(x, y, k, 4.2) && x > 0.0 && y > -hh + 4.0 {
                return Some(PAPER[0]);
            }
            // the four corners' edges
            let slope = 1.0 - x.abs() / hw;
            let (t, b) = (-hh + slope * hh * 1.12, hh - slope * hh * 0.92);
            Some(
                if (y - t).abs() < 0.8 || (y > t && (y - b).abs() < 0.8) || y > hh - 3.0 {
                    PAPER[0]
                } else if y < -hh + 2.0 {
                    SNOW
                } else if y < t {
                    PAPER[3]
                } else if y > b || x < 0.0 {
                    PAPER[2]
                } else {
                    PAPER[1]
                },
            )
        });
        p.outline(INK);
        let wax = add(self.at, (-6.0 * k * sn, 6.0 * k * cs));
        blob(&mut p, wax, 23.0 * k, 21.0 * k, true, k);
        if self.back {
            snow(&mut p, k);
            for i in 0..22 {
                let (a, b) = (dice(i, 11), dice(i, 12));
                let q = add(self.at, ((a - 0.5) * 190.0 * k, (-0.9 * b - 0.05) * 150.0 * k));
                c.disc(q, (0.9 + 0.7 * dice(i, 13)) * k, SNOW);
            }
        } else {
            // three streaks after it
            for i in 0..3 {
                let x = self.at.0 + (f64::from(i) - 1.0) * 46.0 * k;
                let y = self.at.1 + hh + (14.0 + 8.0 * f64::from(i % 2)) * k;
                c.line((x, y), (x, y + 34.0 * k), 3.0 * k, SNOW);
            }
        }
        c.stamp(&p);
    }
}

/// Snow on whatever edge of the thing in `p` is on top.
fn snow(p: &mut Canvas, k: f64) {
    for x in p.x0..p.x0 + p.w {
        let Some(top) = (p.y0..p.y0 + p.h).find(|y| p.get(x, *y).is_some()) else {
            continue;
        };
        let v = f64::from(x - p.x0) / k;
        let deep = ((9.0 + 4.0 * dm::sin(0.21 * v) + 2.0 * dm::sin(0.47 * v)) * k).round() as i32;
        for y in top - 3..top + deep {
            let blue = y >= top + deep - 3 && p.get(x, y).is_some();
            if y < top + 1 || p.get(x, y).is_some() {
                p.put(x, y, if blue { mix(SNOW, DEEP[3], 0.5) } else { SNOW });
            }
        }
        p.put(x, top - 4, INK);
    }
}
