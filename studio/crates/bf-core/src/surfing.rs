//! The UKULELE's waves (its second form), as plain functions of the time: the shape of a wave and the way it is ridden. The
//! engine moves both fighters along them (`bf-sim`, `brain::ukulele`) and the picture draws the same water under them
//! (`bf-content`, `fighters/ukulele/form2`), so they live here, below both.
//!
//! A wave comes in under an upper rope and runs to the rope opposite. `w` is how far it has come (its crest, in ring units
//! from the ring's middle), `v` lies along the crest. It breaks from one end of the crest to the other: behind its **curl**
//! it is white water, at the curl the lip is thrown over the hollow, ahead of it the face is steep, then smooth and lower.
//!
//! Times are in beats from the moment its foot reaches the enemy.

use crate::dmath;

/// A point on the ring's floor.
pub type V2 = [f64; 2];

fn clamp(x: f64, a: f64, b: f64) -> f64 {
    x.max(a).min(b)
}

/// Pixels a unit of height, about, and pixels a unit across: a wave's height is given in pixels.
pub const UP: f64 = 18.0;
/// The ring's half, to the ropes.
pub const A: f64 = 3.0;
/// How far in front of its crest a wave's foot reaches the enemy.
pub const FOOT: f64 = 0.85;
/// Beats a wave stands up before its foot is there.
pub const STANDS: f64 = 1.0;
/// Units a beat: a swell on its way, a wave that has stood up, and a big one that has caught the enemy.
const SWELL: f64 = 2.2;
const RUNS: f64 = 1.5;
const HEAVES: f64 = 0.5;
/// How high a swell is before it stands up (pixels).
const HUMP: f64 = 9.0;

/// Its three rides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// Past the enemy, a cutback, and the board's nose.
    #[default]
    Nose,
    /// Off the lip into the air, and down on it nose first.
    Axe,
    /// The enemy goes up the face and over the falls, the Ukulele through the barrel.
    Falls,
}

impl Kind {
    /// The kind of the `n`th wave of a set.
    pub fn of(n: i64) -> Kind {
        match n {
            0 => Kind::Nose,
            1 => Kind::Axe,
            _ => Kind::Falls,
        }
    }

    /// Its number in the events.
    pub fn code(self) -> i64 {
        match self {
            Kind::Nose => 0,
            Kind::Axe => 1,
            Kind::Falls => 2,
        }
    }

    /// How high it stands, in pixels.
    pub fn tall(self) -> f64 {
        [44.0, 62.0, 84.0][self.code() as usize]
    }

    /// Beats after the catch that the blow falls, and that the ride is over.
    pub fn blow(self) -> f64 {
        if self == Kind::Nose { 0.5 } else { 2.0 }
    }

    pub fn over(self) -> f64 {
        if self == Kind::Nose { 1.6 } else { 2.5 }
    }
}

/// A wave.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wave {
    pub kind: Kind,
    /// The rope it comes from: 0 the picture's upper left, 1 its upper right.
    pub side: i64,
    /// When its foot is there, and seconds a beat.
    pub ta: f64,
    pub beat: f64,
    /// Where the enemy was when it was aimed (ring frame).
    pub aim: V2,
    /// The enemy stands too near the end of the crest for the nose to pass it: it is rammed from behind.
    pub ram: bool,
    /// When it fell down because its rider did.
    pub fell: Option<f64>,
    /// A swell that never breaks, so many pixels high, whatever its kind: `ta` is when its crest is at `aim`. Nobody rides it;
    /// it is what the sea does when the fight is over.
    pub calm: Option<f64>,
}

/// Its cross-section at one place along the crest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cut {
    /// Pixels high; 0 a smooth shoulder, 1 steep, 2 thrown over, 3 broken.
    pub h: f64,
    pub stage: f64,
}

/// The rider on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rider {
    /// On the floor (ring frame), and how high the deck is, in pixels.
    pub p: V2,
    pub z: f64,
    /// The board: which way its nose points on the picture (degrees, 0 right, 90 down), nose up, leaning into the wave.
    pub nose: f64,
    pub pitch: f64,
    pub roll: f64,
    /// Pixels between the deck and the ball.
    pub legs: f64,
}

/// `(beat, along the crest from the enemy, ahead of the curl, height on the face, in front of the crest (or NAN: on the
/// water), nose, pitch, roll, legs)`.
type Key = [f64; 9];
const ON: f64 = f64::NAN;

const NOSE: [Key; 7] = [
    [-1.0, -1.0, 1.7, 0.95, ON, -13.0, -10.0, 0.0, 8.0],
    [-0.5, 0.5, 2.3, 0.45, ON, -40.0, 0.0, 15.0, 9.0],
    [0.0, 1.9, 3.1, 0.85, ON, -138.0, 15.0, 40.0, 6.0],
    [0.5, 1.35, 2.0, 0.4, ON, -248.0, -15.0, 25.0, 8.0],
    [1.0, 1.0, 1.1, 0.5, ON, -133.0, 10.0, -35.0, 5.0],
    [1.6, 1.8, 1.3, 0.35, ON, -40.0, 0.0, 15.0, 9.0],
    [2.2, 2.6, 1.6, 0.6, ON, -60.0, 10.0, 10.0, 9.0],
];
const RAM: [Key; 7] = [
    [-1.0, -2.2, 1.7, 0.95, ON, -13.0, -10.0, 0.0, 8.0],
    [-0.5, -1.9, 1.9, 0.45, ON, -10.0, 0.0, 15.0, 9.0],
    [0.0, -1.8, 1.9, 0.75, ON, -30.0, 10.0, 25.0, 6.0],
    [0.5, -1.35, 1.8, 0.45, ON, -36.0, -15.0, 20.0, 8.0],
    [1.0, -1.5, 1.5, 0.5, ON, -5.0, 10.0, -20.0, 5.0],
    [1.6, -1.2, 1.4, 0.35, ON, -20.0, 0.0, 15.0, 9.0],
    [2.2, -0.9, 1.4, 0.6, ON, -30.0, 10.0, 10.0, 9.0],
];
const AXE: [Key; 9] = [
    [-1.0, -2.6, 0.9, 0.95, ON, 0.0, -15.0, 0.0, 8.0],
    [-0.5, -2.1, 0.8, 0.45, ON, 43.0, -30.0, 10.0, 9.0],
    [0.0, -1.6, 0.7, 0.0, 1.35, -50.0, 0.0, 50.0, 4.0],
    [0.5, -1.0, 0.75, 1.0, ON, -107.0, 45.0, 20.0, 10.0],
    [1.0, -0.42, 0.9, 1.72, 0.45, -32.0, -10.0, 0.0, 12.0],
    [1.55, -0.3, 0.7, 1.9, 0.7, -10.0, -20.0, 0.0, 12.0],
    [2.0, -0.3, 0.2, 0.95, 1.0, 72.0, -75.0, 0.0, 6.0],
    [2.5, 0.9, 1.1, 0.3, 0.7, -43.0, 5.0, 10.0, 9.0],
    [3.0, 1.9, 1.6, 0.6, ON, -60.0, 10.0, 10.0, 9.0],
];
const FALLS: [Key; 9] = [
    [-1.0, -2.3, 1.2, 0.95, ON, 103.0, -15.0, 0.0, 8.0],
    [-0.5, -1.9, 1.0, 0.45, ON, 67.0, -30.0, 10.0, 9.0],
    [0.0, -1.5, 0.7, 0.0, 1.8, 129.0, 0.0, 50.0, 4.0],
    [0.5, -0.3, 1.15, 0.0, 1.5, 158.0, 0.0, 45.0, 5.0],
    [1.0, 0.75, 1.3, 0.1, ON, 139.0, 0.0, 15.0, 4.0],
    [1.6, 1.0, 1.3, 0.12, ON, 136.0, 0.0, 12.0, 4.0],
    [2.0, 1.75, 1.7, 0.2, ON, 132.0, 5.0, 10.0, 5.0],
    [2.5, 2.7, 1.8, 0.1, 1.0, 97.0, 10.0, -20.0, 12.0],
    [3.0, 3.3, 1.8, 0.1, 1.0, 97.0, 10.0, -20.0, 10.0],
];

/// The enemy going over the falls: `(beat, along the crest, in front of it, pixels up, degrees turned)`.
const OVER: [[f64; 5]; 11] = [
    [0.0, 0.0, 0.8, 0.0, 0.0],
    [0.25, 0.0, 0.4, 18.0, 35.0],
    [0.5, -0.1, 0.0, 50.0, 80.0],
    [0.75, -0.15, 0.05, 76.0, 135.0],
    [1.0, -0.2, 0.15, 90.0, 176.0],
    [1.3, -0.2, 0.2, 93.0, 182.0],
    [1.6, -0.22, 0.35, 93.0, 188.0],
    [1.78, -0.25, 0.75, 82.0, 215.0],
    [2.0, -0.3, 1.2, 0.0, 300.0],
    [2.5, -0.3, 1.25, 7.0, 450.0],
    [3.0, -0.3, 1.25, 0.0, 720.0],
];

/// A smooth line through `keys` at `b` (the first number of each is its time), flat at both ends.
fn along<const M: usize>(keys: &[[f64; M]], b: f64) -> [f64; M] {
    let last = keys.len() - 1;
    if b <= keys[0][0] {
        return keys[0];
    }
    if b >= keys[last][0] {
        return keys[last];
    }
    let i = keys.partition_point(|k| k[0] <= b) - 1;
    let (p, q) = (&keys[i], &keys[i + 1]);
    let (d, u) = (q[0] - p[0], (b - p[0]) / (q[0] - p[0]));
    let slope = |j: usize, c: usize| -> f64 {
        // (the slopes of the two sides, evened out, and none at a turning point: nothing overshoots its keys)
        if j == 0 || j == last {
            return 0.0;
        }
        let l = (keys[j][c] - keys[j - 1][c]) / (keys[j][0] - keys[j - 1][0]);
        let r = (keys[j + 1][c] - keys[j][c]) / (keys[j + 1][0] - keys[j][0]);
        if l * r <= 0.0 { 0.0 } else { 2.0 * l * r / (l + r) }
    };
    std::array::from_fn(|c| {
        if c == 0 {
            return b;
        }
        let (u2, u3) = (u * u, u * u * u);
        (2.0 * u3 - 3.0 * u2 + 1.0) * p[c]
            + (u3 - 2.0 * u2 + u) * d * slope(i, c)
            + (3.0 * u2 - 2.0 * u3) * q[c]
            + (u3 - u2) * d * slope(i + 1, c)
    })
}

// ------------------------------------------------------------------ the cross-section

/// Points on each of the four parts of a cross-section: its back, the lip's upper side, its under side, the face.
pub const N: usize = 14;

/// The four stages' parts: `(ahead of the crest in widths, height in parts of its own)`.
type Part = &'static [(f64, f64)];
const STAGES: [[Part; 4]; 4] = [
    // a smooth shoulder
    [
        &[(-0.8, 0.0), (-0.5, 0.2), (-0.25, 0.7), (0.0, 1.0)],
        &[(0.0, 1.0), (0.02, 0.99)],
        &[(0.02, 0.99), (0.02, 0.99)],
        &[(0.02, 0.99), (0.4, 0.72), (0.8, 0.2), (1.1, 0.0)],
    ],
    // steep
    [
        &[(-0.75, 0.0), (-0.5, 0.2), (-0.2, 0.75), (0.0, 1.0)],
        &[(0.0, 1.0), (0.12, 0.98)],
        &[(0.12, 0.98), (0.06, 0.9)],
        &[(0.06, 0.9), (0.0, 0.6), (0.12, 0.28), (0.45, 0.06), (1.05, 0.0)],
    ],
    // thrown over
    [
        &[(-0.8, 0.0), (-0.6, 0.2), (-0.4, 0.7), (-0.15, 0.97)],
        &[
            (-0.15, 0.97),
            (0.2, 1.04),
            (0.6, 0.96),
            (0.95, 0.7),
            (1.12, 0.3),
            (1.14, 0.05),
        ],
        &[(1.14, 0.05), (1.0, 0.32), (0.82, 0.62), (0.5, 0.82), (0.15, 0.82)],
        &[
            (0.15, 0.82),
            (-0.12, 0.6),
            (-0.14, 0.3),
            (0.1, 0.08),
            (0.5, 0.0),
            (1.1, 0.0),
        ],
    ],
    // broken
    [
        &[(-0.7, 0.0), (-0.5, 0.24), (-0.2, 0.44)],
        &[(-0.2, 0.44), (0.3, 0.5), (0.8, 0.36), (1.1, 0.0)],
        &[(1.1, 0.0), (1.1, 0.0)],
        &[(1.1, 0.0), (1.2, 0.0)],
    ],
];

fn spaced(part: Part) -> [(f64, f64); N] {
    let far: Vec<f64> = part
        .windows(2)
        .scan(0.0, |s, w| {
            *s += dmath::hypot(w[1].0 - w[0].0, w[1].1 - w[0].1);
            Some(*s)
        })
        .collect();
    let all = far.last().copied().unwrap_or(0.0);
    std::array::from_fn(|i| {
        let want = all * i as f64 / (N - 1) as f64;
        let j = far.partition_point(|&f| f < want - 1e-12).min(far.len() - 1);
        let was = if j == 0 { 0.0 } else { far[j - 1] };
        let u = if far[j] > was {
            (want - was) / (far[j] - was)
        } else {
            0.0
        };
        let (p, q) = (part[j], part[j + 1]);
        (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u)
    })
}

/// A cross-section: its back, its top, its lip and its face, each as [`N`] points.
pub type Section = [[(f64, f64); N]; 4];

/// The cross-section at a stage (0 to 3), its four parts one after the other.
pub fn section(stage: f64) -> Section {
    static ALL: std::sync::OnceLock<[Section; 4]> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| std::array::from_fn(|s| std::array::from_fn(|p| spaced(STAGES[s][p]))));
    let s = clamp(stage, 0.0, 3.0);
    let i = (s.floor() as usize).min(2);
    let u = s - i as f64;
    std::array::from_fn(|p| {
        std::array::from_fn(|n| {
            let (a, b) = (all[i][p][n], all[i + 1][p][n]);
            (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
        })
    })
}

/// How wide a cross-section `h` pixels high is: ring units for one of its widths.
pub fn width(h: f64) -> f64 {
    1.25 * (0.5 + 0.5 * (h / 62.0).min(1.15))
}

/// How far in front of the crest (ring units) the face is at height `u` (0 its foot, 1 its top).
fn on_face(c: Cut, u: f64) -> f64 {
    let face = section(c.stage.min(2.0))[3];
    let top = face.iter().map(|p| p.1).fold(0.0, f64::max);
    let want = clamp(u, 0.0, 1.0) * top;
    let mut at = face[N - 1].0;
    for p in face.iter().rev() {
        if p.1 >= want {
            at = p.0;
            break;
        }
    }
    at * width(c.h)
}

// ------------------------------------------------------------------ the wave

fn ramp(a: f64, b: f64, x: f64) -> f64 {
    let u = clamp((x - a) / (b - a), 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Wave {
    /// Beats from its catch.
    pub fn b(&self, t: f64) -> f64 {
        (t - self.ta) / self.beat
    }

    /// The ring point at `w` (the way it runs) and `v` (along its crest).
    pub fn at(&self, w: f64, v: f64) -> V2 {
        if self.side == 0 { [w, v] } else { [v, w] }
    }

    /// `(w, v)` of a ring point.
    pub fn split(&self, p: V2) -> (f64, f64) {
        if self.side == 0 { (p[0], p[1]) } else { (p[1], p[0]) }
    }

    /// Which way along `v` it breaks: the two small ones up the picture, the big one down it, so that one looks into its barrel.
    pub fn way(&self) -> f64 {
        if self.kind == Kind::Falls { 1.0 } else { -1.0 }
    }

    /// Where its crest is at `t`.
    pub fn crest(&self, t: f64) -> f64 {
        let b = self.b(t);
        if self.calm.is_some() {
            return self.split(self.aim).0 + RUNS * b;
        }
        let at = self.split(self.aim).0 - FOOT;
        if b < -STANDS {
            return (at - RUNS * STANDS + SWELL * (b + STANDS)).max(-A - 1.2);
        }
        if b < 0.0 {
            return at + RUNS * b;
        }
        let blow = if self.kind == Kind::Nose { 0.0 } else { self.kind.blow() };
        at + HEAVES * b.min(blow) + RUNS * (b - blow).max(0.0)
    }

    /// Where its curl is, along `v`, at `t`.
    pub fn curl(&self, t: f64) -> f64 {
        let b = self.b(t);
        let k = self.key(b);
        // (before the ride and after it, it goes on breaking)
        let (first, last) = self.ends();
        let on = 1.3 * ((b - first).min(0.0) + (b - last).max(0.0));
        self.split(self.aim).1 + self.way() * (k[1] - k[2] + on)
    }

    fn ends(&self) -> (f64, f64) {
        let k = self.keys();
        (k[0][0], k[k.len() - 1][0])
    }

    fn keys(&self) -> &'static [Key] {
        match self.kind {
            Kind::Nose if self.ram => &RAM,
            Kind::Nose => &NOSE,
            Kind::Axe => &AXE,
            Kind::Falls => &FALLS,
        }
    }

    fn key(&self, b: f64) -> Key {
        along(self.keys(), b)
    }

    /// How far in front of the crest the rider is at `b`: on the face at its height, or where the keys say, and from the one
    /// to the other between two keys.
    fn front(&self, b: f64, c: Cut, u: f64) -> f64 {
        let keys = self.keys();
        let of = |k: &Key| if k[4].is_nan() { on_face(c, u) } else { k[4] };
        let i = keys.partition_point(|k| k[0] <= b);
        if i == 0 {
            return of(&keys[0]);
        }
        if i == keys.len() {
            return of(&keys[i - 1]);
        }
        let (p, q) = (&keys[i - 1], &keys[i]);
        let x = ramp(p[0], q[0], b);
        of(p) * (1.0 - x) + of(q) * x
    }

    /// How high it stands at `t`, in pixels, where it is highest: a hump, then a wall, then foam that runs out.
    pub fn tall(&self, t: f64) -> f64 {
        if let Some(high) = self.calm {
            return high;
        }
        let b = self.b(t);
        let full = self.kind.tall();
        let up = HUMP + (full - HUMP) * ramp(-STANDS, -0.15, b);
        let end = self.kind.blow() + if self.kind == Kind::Nose { 0.9 } else { 0.35 };
        let left = 1.0 - ramp(end, end + 1.6, b);
        let fell = self.fell.map_or(1.0, |f| 1.0 - ramp(0.0, 1.5, (t - f) / self.beat));
        up * left * fell
    }

    /// How much of it is broken water at `t` whatever its place (0..1): the blow brings it all down.
    pub fn broken(&self, t: f64) -> f64 {
        if self.calm.is_some() {
            return 0.0;
        }
        let b = self.b(t);
        let end = self.kind.blow() + if self.kind == Kind::Nose { 0.9 } else { 0.15 };
        let down = ramp(end, end + 0.9, b);
        down.max(self.fell.map_or(0.0, |f| ramp(0.0, 0.5, (t - f) / self.beat)))
    }

    /// When it can be seen first, and when it has run out.
    pub fn from(&self) -> f64 {
        self.ta - 3.2 * self.beat
    }

    pub fn until(&self) -> f64 {
        if self.calm.is_some() {
            return self.ta + (A + 1.2 - self.split(self.aim).0) / RUNS * self.beat;
        }
        let all = self.kind.blow() + 2.6;
        let t = self.ta + all * self.beat;
        self.fell.map_or(t, |f| t.min(f + 1.6 * self.beat))
    }

    /// Its cross-section at `v` along the crest.
    pub fn cut(&self, t: f64, v: f64) -> Cut {
        if let Some(h) = self.calm {
            return Cut { h, stage: 0.0 };
        }
        let b = self.b(t);
        let tall = self.tall(t);
        // ahead of the curl
        let x = (v - self.curl(t)) * self.way();
        let stage = if x < -1.7 {
            3.0
        } else if x < -1.3 {
            2.0 + (-1.3 - x) / 0.4
        } else if x < 0.0 {
            2.0
        } else if x < 0.7 {
            2.0 - x / 0.7
        } else if x < 1.9 {
            1.0 - (x - 0.7) / 1.2
        } else {
            0.0
        };
        // a swell is a smooth hump all along
        let rise = ramp(-STANDS, -0.25, b);
        let stage = stage * rise;
        let stage = stage + (3.0 - stage) * self.broken(t);
        let far = clamp(1.0 - (x - 0.9).max(0.0) * 0.17, 0.0, 1.0);
        let far = 1.0 + (far - 1.0) * rise;
        Cut { h: tall * far, stage }
    }

    /// How high the water is over the floor point `p`, in pixels.
    pub fn over(&self, t: f64, p: V2) -> f64 {
        let (w, v) = self.split(p);
        let c = self.cut(t, v);
        if c.h < 1.0 {
            return 0.0;
        }
        let u = (w - self.crest(t)) / width(c.h);
        let s = section(c.stage.min(1.0));
        // (its back, its top and its face; before it breaks its top is no lip yet, and nothing rests on a lip)
        let mut best = 0.0f64;
        for part in [&s[0], &s[1], &s[3]] {
            for q in part.windows(2) {
                let (a, b) = (q[0], q[1]);
                if (a.0 - u) * (b.0 - u) <= 0.0 && (b.0 - a.0).abs() > 1e-9 {
                    best = best.max(a.1 + (b.1 - a.1) * (u - a.0) / (b.0 - a.0));
                }
            }
        }
        best * c.h
    }

    /// The rider at `t`.
    pub fn rider(&self, t: f64) -> Rider {
        let b = self.b(t);
        let k = self.key(b);
        let v = self.split(self.aim).1 + self.way() * k[1];
        let c = self.cut(t, v);
        let front = self.front(b, c, k[3]);
        // (no board leaves the ring)
        let lim = A - 0.55;
        let w = clamp(self.crest(t) + front, -lim, lim);
        let v = clamp(v, -lim, lim);
        let tall = if k[3] > 1.0 { self.kind.tall() } else { c.h };
        let nose = if self.side == 0 { k[5] } else { 180.0 - k[5] };
        Rider {
            p: self.at(w, v),
            z: k[3] * tall,
            nose,
            pitch: k[6],
            roll: k[7],
            legs: k[8],
        }
    }

    /// The enemy that it takes over the falls, `t`: where, pixels up, degrees turned. `v` is where along the crest it stood.
    pub fn sucked(&self, t: f64, v: f64, lim: f64) -> (V2, f64, f64) {
        let k = along(&OVER, self.b(t));
        let w = clamp(self.crest(t) + k[2], -lim, lim);
        let v = clamp(v + self.way() * k[1], -lim, lim);
        (self.at(w, v), k[3], k[4])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(kind: Kind) -> Wave {
        Wave {
            kind,
            ta: 4.0,
            beat: 0.4,
            ..Wave::default()
        }
    }

    #[test]
    fn a_wave_comes_in_stands_there_on_its_beat_and_runs_out() {
        for kind in [Kind::Nose, Kind::Axe, Kind::Falls] {
            let w = wave(kind);
            assert!(w.tall(w.from()) < 12.0, "a swell first");
            assert!((w.tall(w.ta) - kind.tall()).abs() < 1.0, "a wall when it is there");
            assert!(w.tall(w.until()) < 1.0, "and gone");
            // its foot is at the enemy on the beat
            assert!((w.crest(w.ta) + FOOT).abs() < 1e-9);
            // it only ever comes nearer
            let mut last = f64::MIN;
            let mut t = w.from();
            while t < w.until() {
                assert!(w.crest(t) >= last - 1e-9);
                last = w.crest(t);
                t += 0.01;
            }
        }
    }

    #[test]
    fn its_cross_section_goes_smoothly_from_a_swell_to_foam() {
        let mut s = 0.0;
        while s <= 2.99 {
            let (a, b) = (section(s), section(s + 0.01));
            for (p, q) in a.iter().flatten().zip(b.iter().flatten()) {
                assert!(
                    (p.0 - q.0).abs() < 0.05 && (p.1 - q.1).abs() < 0.05,
                    "a jump at stage {s}"
                );
            }
            s += 0.01;
        }
    }

    #[test]
    fn the_rider_never_jumps_and_never_leaves_the_ring() {
        for kind in [Kind::Nose, Kind::Axe, Kind::Falls] {
            for aim in [[0.0, 0.0], [2.2, -2.2], [-1.4, 2.0]] {
                for side in 0..2 {
                    let w = Wave {
                        side,
                        aim,
                        ..wave(kind)
                    };
                    let mut was = w.rider(w.ta - w.beat);
                    let mut t = w.ta - w.beat;
                    while t < w.ta + kind.over() * w.beat {
                        t += 0.01;
                        let r = w.rider(t);
                        let far = dmath::hypot(r.p[0] - was.p[0], r.p[1] - was.p[1]);
                        assert!(far < 0.25 && (r.z - was.z).abs() < 16.0, "{kind:?}: {far} at {t}");
                        assert!(r.p[0].abs() < A && r.p[1].abs() < A);
                        was = r;
                    }
                }
            }
        }
    }

    #[test]
    fn a_calm_swell_passes_under_everything_and_breaks_nowhere() {
        let w = Wave {
            calm: Some(30.0),
            ..wave(Kind::Nose)
        };
        assert!(w.crest(w.from()) < -A - 1.0 && w.crest(w.until()) > A + 1.0);
        assert!((w.over(w.ta, [0.0, 0.0]) - 30.0).abs() < 1.5);
        assert!(w.over(w.ta, [2.5, 0.0]) < 1.0);
        assert!((0..60).all(|i| w.cut(w.from() + f64::from(i) * 0.05, 1.0).stage == 0.0));
    }
}
