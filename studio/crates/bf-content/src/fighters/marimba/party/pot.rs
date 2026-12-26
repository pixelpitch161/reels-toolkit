//! The big star: the clay pot in crepe paper with its seven paper cones, whole, cracked, and broken; and the ropes things
//! hang on.

use bf_core::dmath::{self, PI};

use super::can::{Can, PLAIN, Shade, tones, tri};
use super::kit::P2;
use super::props::Cone;

/// The pot's half width and half height.
pub(super) const POT: P2 = (42.0, 37.0);
/// How far the star's longest cone reaches from the pot's middle, tassel and all.
pub(super) const REACH: f64 = 93.0;

/// What is left of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Pot {
    #[default]
    Whole,
    Cracked,
    /// Its lower half is gone: we look inside.
    Broken,
}

impl Pot {
    /// By its number in `mbc_star`.
    pub(super) fn of(i: i64) -> Pot {
        match i {
            i if i <= 0 => Pot::Whole,
            1 => Pot::Cracked,
            _ => Pot::Broken,
        }
    }
}

/// The crack, and its branches; the torn edge of the broken one. All of it for a pot 84 pixels wide.
const CRACK: [P2; 7] = [
    (-6.0, -37.0),
    (-2.0, -27.0),
    (-9.0, -18.0),
    (1.0, -9.0),
    (-5.0, 0.0),
    (6.0, 8.0),
    (0.0, 16.0),
];
const BRANCHES: [&[P2]; 3] = [
    &[(1.0, -9.0), (17.0, -13.0), (24.0, -5.0)],
    &[(-5.0, 0.0), (-19.0, 5.0), (-27.0, 1.0), (-33.0, 9.0)],
    &[(6.0, 8.0), (18.0, 12.0), (23.0, 21.0)],
];
const RIM: [P2; 11] = [
    (-43.0, 4.0),
    (-35.0, -4.0),
    (-28.0, 9.0),
    (-20.0, -1.0),
    (-10.0, 12.0),
    (-1.0, 1.0),
    (8.0, 14.0),
    (17.0, 0.0),
    (26.0, 10.0),
    (35.0, -5.0),
    (43.0, 4.0),
];

/// Where the torn edge is at `x` pixels from the middle.
fn rim(x: f64) -> f64 {
    let i = RIM.partition_point(|p| p.0 <= x).clamp(1, RIM.len() - 1);
    let (a, b) = (RIM[i - 1], RIM[i]);
    a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// The pot, `k` times its size.
pub(super) fn pot(s: &mut Can, c: P2, k: f64, state: Pot) {
    let (rx, ry) = (POT.0 * k, POT.1 * k);
    let place = |x: f64, y: f64| ((x - c.0) / (rx + 0.4), (y - c.1) / (ry + 0.4));
    let m = s.mask(|x, y| {
        let (u, v) = place(x, y);
        u * u + v * v <= 1.0
    });
    let edge = |x: f64| rim((x - c.0) / k) * k;
    let mut paper = m.clone();
    if state == Pot::Broken {
        for (x, y, i) in s.spots() {
            if !m[i] || y - c.1 <= edge(x) {
                continue;
            }
            paper[i] = false;
            let (u, v) = place(x, y);
            let deep = (v + 0.10) / 0.98;
            // (it is dark at the bottom, and under the torn edge)
            let dark = u * u + deep * deep > 0.74 || y - c.1 < edge(x) + 6.0 * k;
            s.set(i, if dark { b'M' } else { b'm' });
        }
        let g = s.grow(&paper);
        for i in 0..m.len() {
            if g[i] && !paper[i] && m[i] {
                s.set(i, b'K');
            }
        }
    }
    // rows of paper that bend round the pot, each with a cut fringe
    const COLS: &[u8; 7] = b"pybypyo";
    let high = 9.0 * k;
    for (x, y, i) in s.spots() {
        if !paper[i] {
            continue;
        }
        let (u, v) = place(x, y);
        let h = (y - c.1) - rx * 0.17 * (1.0 - u * u) + ry + 2.2 * k * tri((x - c.0) / (5.0 * k));
        let row = (h / high).floor().clamp(0.0, 10.0) as usize;
        let u01 = (h / high).rem_euclid(1.0);
        let col = COLS[row % 7];
        let (l, d) = tones(col);
        let low = u * 0.62 + v * 0.72 > 0.56;
        let cut = u01 > 0.86 && (((x - c.0) / k) as i64).rem_euclid(5) == 2;
        s.set(
            i,
            match (u01 < 0.24, low) {
                _ if cut => d,
                (true, false) => l,
                (false, true) => d,
                _ => col,
            },
        );
    }
    match state {
        Pot::Whole => {}
        Pot::Cracked => {
            let at = |p: &P2| (c.0 + p.0 * k, c.1 + p.1 * k);
            for (w, col) in [(5.2, b'K'), (2.6, b'M')] {
                for (line, w) in std::iter::once((&CRACK[..], w)).chain(BRANCHES.iter().map(|b| (*b, w * 0.72))) {
                    for q in line.windows(2) {
                        let cap = s.cap(at(&q[0]), at(&q[1]), w * k);
                        for i in 0..m.len() {
                            if cap[i] && m[i] {
                                s.set(i, col);
                            }
                        }
                    }
                }
            }
        }
        Pot::Broken => {
            // the clay's edge
            let mut lip = paper.clone();
            for (x, y, i) in s.spots() {
                lip[i] = paper[i] && y - c.1 > edge(x) - 3.4 * k;
                if lip[i] {
                    s.set(i, if place(x, y).0 > 0.3 { b'd' } else { b'w' });
                }
            }
            let g = s.grow(&lip);
            for i in 0..m.len() {
                if g[i] && paper[i] && !lip[i] && s.at(i) != b'K' {
                    s.set(i, b'K');
                }
            }
        }
    }
}

/// The star's cones: where, and of which colour. The last three go with the lower half.
const CONES: [(f64, u8); 7] = [
    (-141.0, b'b'),
    (-39.0, b'o'),
    (180.0, b'p'),
    (0.0, b'g'),
    (141.0, b'y'),
    (39.0, b'b'),
    (90.0, b'p'),
];

/// The whole star with its pot at `c`, `k` times its size, turned by `th` (the pot itself stays upright), its tassels `sway`
/// pixels to one side. Its rope is not part of it.
pub(super) fn star(s: &mut Can, c: P2, k: f64, th: f64, sway: f64, state: Pot) {
    let all = if state == Pot::Broken { 4 } else { 7 };
    for &(a, col) in &CONES[..all] {
        Cone {
            foot: 36.0 * k,
            long: 45.0 * k,
            half: 17.0 * k,
            row: 6.0 * k.max(0.4),
            sway,
            ..Cone::new(c, a / 180.0 * PI + th, col)
        }
        .draw(s);
    }
    pot(s, c, k, state);
}

/// A paper the star fits on.
pub(super) fn paper(c: P2, k: f64) -> Can {
    Can::round(c, REACH * k + 4.0, REACH * k + 4.0)
}

/// A rope from `a` to `b`, `w` pixels thick, hanging `sag` pixels lower in its middle.
pub(super) fn rope(s: &mut Can, a: P2, b: P2, w: f64, sag: f64) {
    let n = if sag.abs() < 0.5 { 1 } else { 10 };
    let at = |i: i32| {
        let u = f64::from(i) / f64::from(n);
        (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u + 4.0 * sag * u * (1.0 - u))
    };
    let mut m = s.cap(at(0), at(1), w);
    for i in 1..n {
        for (a, b) in m.iter_mut().zip(s.cap(at(i), at(i + 1), w)) {
            *a |= b;
        }
    }
    s.part(
        &m,
        b'w',
        Shade {
            dark: i64::from(w > 4.0),
            ..PLAIN
        },
    );
    // its strands are laid round each other
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dmath::hypot(dx, dy).max(1.0);
    for (x, y, i) in s.spots() {
        if m[i] {
            let (along, across) = (
                ((x - a.0) * dx + (y - a.1) * dy) / l,
                (-(x - a.0) * dy + (y - a.1) * dx) / l,
            );
            if (along + across).floor().rem_euclid(5.0) < 1.5 {
                s.set(i, b'd');
            }
        }
    }
}
