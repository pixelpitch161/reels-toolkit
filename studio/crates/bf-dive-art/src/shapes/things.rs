//! Things made of blocks: numbers that lie, stand, tumble and break ([`number`]), any other chunky sign ([`sign`]),
//! and the pieces that a [`Plate`] breaks into.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::dive::fx::{angle, dist, ei, eo, polar, seg};
use bf_picture::dive::moves::Scene;

use super::{Plate, dice};

/// The ten digits, three cells wide and five high.
const DIGITS: [[&str; 5]; 10] = [
    ["###", "#.#", "#.#", "#.#", "###"],
    ["##.", ".#.", ".#.", ".#.", "###"],
    ["###", "..#", "###", "#..", "###"],
    ["###", "..#", ".##", "..#", "###"],
    ["#.#", "#.#", "###", "..#", "..#"],
    ["###", "#..", "###", "..#", "###"],
    ["###", "#..", "###", "#.#", "###"],
    ["###", "..#", "..#", "..#", "..#"],
    ["###", "#.#", "###", "#.#", "###"],
    ["###", "#.#", "###", "..#", "###"],
];

/// The number `n` as solid white blocks with a dark edge: a [`Plate`] for each digit, lying on the floor side by side
/// round `at`, `high` from top to foot (70: two of them fill a square). Then they move as every plate does:
/// `.stood(1.0)` puts one on its feet, `.stood(0.5)` shows it to the viewer, `.turned(a)`, `.up(h)`, and
/// [`Plate::shattered`] breaks it.
///
/// ```ignore
/// for (i, d) in number(s, 47, s.at(q), 70.0).into_iter().enumerate() {
///     d.up(20.0 * hop(b, -1.0, -0.5)).turned(0.1 * wave(b + 0.5 * i as f64)).draw(fx);
/// }
/// ```
pub fn number(s: &Scene, n: u32, at: (f64, f64), high: f64) -> Vec<Plate> {
    let digits: Vec<usize> = n.to_string().bytes().map(|b| usize::from(b - b'0')).collect();
    let (cell, many) = (high / 5.0, digits.len() as f64);
    let step = 3.75 * cell;
    (digits.iter().enumerate())
        .map(|(i, &d)| {
            let x = at.0 + step * (i as f64 - (many - 1.0) / 2.0);
            sign(s, &DIGITS[d], (x, at.1), cell, [252.0, 250.0, 255.0])
        })
        .collect()
}

/// A chunky sign as one solid block of the colour `col`, lying on the floor round `at`: each line of it from the back
/// to the front, `#` for every cell that is there, each `cell` big. `sign(s, &[".#.", "###", ".#."], at, 14.0, RED)`
/// is a cross.
pub fn sign(s: &Scene, lines: &[&str], at: (f64, f64), cell: f64, col: V3) -> Plate {
    let wide = lines.iter().map(|l| l.len()).max().unwrap_or(0) as f64;
    let corner = (at.0 - 0.5 * wide * cell, at.1 - 0.5 * lines.len() as f64 * cell);
    let cells: Vec<(i32, i32)> = (lines.iter().enumerate())
        .flat_map(|(r, l)| {
            (l.bytes().enumerate())
                .filter(|&(_, b)| b == b'#')
                .map(move |(c, _)| (c as i32, r as i32))
        })
        .collect();
    let thick = 1.3 * cell;
    Plate::blocks(s, &cells, corner, cell, col)
        .thick(thick)
        .sides(col.map(|v| 0.36 * v))
        .lined(col.map(|v| 0.5 * v))
        .up(thick)
}

impl Plate {
    /// Stood up on its front edge, `k` of the way: 0 lies, 0.5 leans so that the viewer sees it best, 1 is upright.
    pub fn stood(self, k: f64) -> Plate {
        let (m, front) = (self.mid(), self.front());
        let foot = self.at((m.0, front, -self.depth()));
        self.hinged(foot, -dmath::PI / 2.0, k * dmath::PI / 2.0)
    }

    /// Turned to glass, `k` of the way (0 to 1): clear and pale blue, with light in it from below.
    pub fn glass(self, k: f64) -> Plate {
        const CLEAR: V3 = [96.0, 150.0, 178.0];
        if k <= 0.0 {
            return self;
        }
        let own = |v: f64| v * k;
        self.painted(CLEAR, 0.75 * k)
            .glowing([60.0, 150.0, 190.0].map(own), 0.26)
            .sides([110.0, 170.0, 196.0])
            .lined([70.0, 120.0, 150.0])
    }

    /// It has broken into about `n` splinters round its middle; as it lies, nothing has moved yet.
    pub fn splinters(&self, n: u32, seed: u32) -> Vec<Plate> {
        const FAR: f64 = 4000.0;
        let m = self.mid();
        let n = n.max(4);
        let at = |i: u32| {
            let i = i % n;
            (f64::from(i) + 0.6 * dice(seed, 900 + u64::from(i))) * dmath::TAU / f64::from(n)
        };
        // (not all from one point: a little off the middle)
        let r = 0.12 * dist(m, (m.0, self.front()));
        let c = polar(m, dmath::TAU * dice(seed, 899), r);
        (0..n)
            .map(|i| self.clone().only(&[c, polar(c, at(i), FAR), polar(c, at(i + 1), FAR)]))
            .filter(|p| !p.is_empty())
            .collect()
    }

    /// The same splinters on their way as `u` goes from 0 to 1: `far` out from its middle, tumbling, down to the
    /// boards, and smaller and smaller at the end. `for p in lid.shattered(u, 90.0, 7, seed) { p.draw(fx) }`
    pub fn shattered(&self, u: f64, far: f64, n: u32, seed: u32) -> Vec<Plate> {
        let m = self.mid();
        let start = self.at((m.0, m.1, 0.0)).2;
        (self.splinters(n, seed).into_iter().enumerate())
            .map(|(i, p)| {
                let d = |k: u64| dice(seed, 920 + 10 * i as u64 + k);
                let way = angle(m, p.mid()) + 0.5 * (d(0) - 0.5);
                let out = polar((0.0, 0.0), way, far * eo(u) * (0.6 + 0.6 * d(1)));
                let high = 4.0 * (30.0 + 0.45 * far * d(2)) * u * (1.0 - u) - (start - 6.0).max(0.0) * u * u;
                let left = 1.0 - ei(seg(u, 0.65, 1.0));
                p.turned((d(3) - 0.5) * 5.0 * u)
                    .tipped(way, (0.8 + 2.4 * d(4)) * u * if d(5) < 0.5 { -1.0 } else { 1.0 })
                    .moved((out.0, out.1, high))
                    .sized(left.max(0.01))
            })
            .collect()
    }
}
