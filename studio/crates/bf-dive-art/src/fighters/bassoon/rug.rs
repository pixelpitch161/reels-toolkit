//! The old carpet of Under the rug: it rolls out under somebody, stands up behind that one like a wall, comes down over it, runs
//! away with the lump under it, and rolls itself up again.

use super::super::prelude::*;

/// Its field, the border round it and the thread along that, how pale all of it is from below, and its fringe.
const FIELD: V3 = [214.0, 58.0, 46.0];
const BORDER: V3 = [24.0, 92.0, 116.0];
const THREAD: V3 = [255.0, 206.0, 96.0];
const PALE: V3 = [238.0, 190.0, 144.0];
const FRINGE: V3 = [255.0, 240.0, 204.0];

/// Half its width, half its depth, and how long its fringe is.
const WIDE: f64 = 48.0;
const DEEP: f64 = 46.0;
const LONG: f64 = 9.0;
/// How wide its border is, and the thread; half the width and the depth of the star in its middle.
const EDGE: f64 = 6.4;
const SEAM: f64 = 6.0;
const STAR: (f64, f64) = (28.0, 26.0);
/// How much of the star is its heart.
const HEART: f64 = 0.45;

/// Its colour `x` to the right of its middle and `y` before it.
fn woven(x: f64, y: f64) -> V3 {
    let edge = (WIDE - x.abs()).min(DEEP - y.abs());
    let star = x.abs() / STAR.0 + y.abs() / STAR.1;
    if edge < EDGE || star < HEART {
        BORDER
    } else if edge < EDGE + SEAM || star < 1.0 {
        THREAD
    } else {
        FIELD
    }
}

/// It lies on the boards round `at`, from `a` to `z` of its width (0 to 1 from the left): the rest of it is rolled up.
pub(super) fn lies(fx: &mut Fx, at: (f64, f64), a: f64, z: f64) {
    if z - a < 0.02 {
        return;
    }
    // where it stops, if that isn't at its own end
    let stop = |k: f64| WIDE * (2.0 * k - 1.0);
    let l = if a <= 0.0 { -1000.0 } else { stop(a) };
    let r = if z >= 1.0 { 1000.0 } else { stop(z) };
    let spot = |p: (f64, f64)| (at.0 + p.0, at.1 + p.1);
    let mut floor = fx.floor();
    let mut cloth = |x0: f64, x1: f64, d: f64, col: V3, k: f64| {
        let (x0, x1) = (x0.max(l), x1.min(r));
        if x1 > x0 {
            floor.poly(&[(x0, -d), (x1, -d), (x1, d), (x0, d)].map(spot), col, k);
        }
    };
    let out = WIDE + LONG;
    cloth(-out - 2.5, out + 2.5, DEEP + 1.0, INK, 0.8);
    cloth(-WIDE, WIDE, DEEP + 3.0, INK, 0.8);
    cloth(-WIDE, WIDE, DEEP, BORDER, 1.0);
    let (w, d) = (WIDE - EDGE, DEEP - EDGE);
    cloth(-w, w, d, THREAD, 1.0);
    cloth(SEAM - w, w - SEAM, d - SEAM, FIELD, 1.0);
    for (col, k) in [(THREAD, 1.0), (BORDER, HEART)] {
        let (w, d) = (k * STAR.0, k * STAR.1);
        let (x0, x1) = (l.max(-w), r.min(w));
        if x1 <= x0 {
            continue;
        }
        let half = |x: f64| d * (1.0 - x.abs() / w).max(0.0);
        let across = [x0, 0.0_f64.clamp(x0, x1), x1];
        let far = across.iter().map(|&x| (x, -half(x)));
        let near = across.iter().rev().map(|&x| (x, half(x)));
        let star: Vec<_> = far.chain(near).map(spot).collect();
        floor.poly(&star, col, 1.0);
    }
    for (side, is_out) in [(-1.0, a <= 0.0), (1.0, z >= 1.0)] {
        for i in (0..TASSELS).filter(|_| is_out) {
            let one = 2.0 * DEEP / TASSELS as f64;
            let y = one * i as f64 - DEEP + 0.15 * one;
            let (x0, x1) = (side * WIDE, side * out);
            let tassel = [(x0, y), (x1, y), (x1, y + 0.7 * one), (x0, y + 0.7 * one)];
            floor.poly(&tassel.map(spot), FRINGE, 1.0);
        }
    }
}

/// How many tassels its fringe has at each end.
const TASSELS: usize = 7;

/// What of it is rolled up: `r` thick, on the boards across it, at `x` of its width (0 to 1 from the left).
pub(super) fn roll(fx: &mut Fx, at: (f64, f64), x: f64, r: f64) {
    if r < 2.0 {
        return;
    }
    let x = at.0 + WIDE * (2.0 * x - 1.0);
    let mut t = Tool::new(Place::axis((x, at.1, r), (0.0, 1.0, 0.0)));
    t.rod((-DEEP, 0.0), (DEEP, 0.0), r, mix(PALE, FIELD, 0.35));
    for y in [-DEEP, DEEP - EDGE] {
        t.slab(
            &[(y, -r), (y + EDGE, -r), (y + EDGE, r), (y, r)],
            mix(PALE, BORDER, 0.6),
        );
    }
    fx.tool(t);
    // the end that looks at us, wound up like a snail
    let mut end = Tool::new(Place {
        at: (x, at.1 + DEEP + 2.0, r),
        x: (1.0, 0.0, 0.0),
        y: (0.0, 0.0, 1.0),
    });
    for (k, col) in [(1.0, PALE), (0.78, FIELD), (0.5, PALE), (0.26, FIELD)] {
        end.oval((0.0, 0.0), k * r, k * r, col).flat();
    }
    fx.tool(end);
}

/// How it stands, comes down and lies while somebody is busy with it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Loose {
    /// Where its middle is when it lies.
    pub at: (f64, f64),
    /// How far it stands up behind whoever is before it (0 to 1), how tall it is then, and how far it has come down over
    /// that one again (0 to 1).
    pub stands: f64,
    pub tall: f64,
    pub over: f64,
    /// How high the lump under it is.
    pub high: f64,
    /// Which way over the floor the lump runs with it, and how fast (0 to 1).
    pub runs: (f64, f64),
    /// The beat, for it is never quite still.
    pub b: f64,
}

/// How many pieces it is drawn in, from its far edge to its near one and from left to right. (A [`Tool`] can have no more
/// than 254 parts.)
const ROWS: usize = 14;
const COLS: usize = 16;
/// How far the lump under it reaches.
const LUMP: f64 = 43.0;

type Grid = Vec<Vec<P3>>;

impl Loose {
    /// The point `u` (-1 to 1) of its width and `v` (-1 to 1) of its depth when it lies: over the lump, and dragged along.
    fn lying(&self, u: f64, v: f64) -> P3 {
        let far = dmath::hypot(u * WIDE, v * DEEP) / LUMP;
        // round like what is under it
        let n = (far * far).min(1.0);
        let rise = self.high * (1.0 - n) * (1.0 + 0.8 * n);
        // the lump takes some of its width; what is behind trails after it, and flaps
        let tight = 1.0 - 0.0016 * self.high * far.min(1.0);
        let (co, si) = (dmath::cos(self.runs.0), dmath::sin(self.runs.0));
        let trails = (-(u * co + v * si)).max(0.0) * self.runs.1;
        let back = 9.0 * trails * far;
        let flaps = trails * (7.0 + 6.0 * wave(3.0 * self.b + 0.4 * (u + v))) * seg(far, 0.8, 1.2);
        (
            self.at.0 + u * WIDE * tight - co * back,
            self.at.1 + v * DEEP * tight - si * back,
            1.5 + rise + flaps,
        )
    }

    /// Its line from its far edge up, over and down as it stands and falls: how far to the front and how high.
    fn line(&self) -> Vec<(f64, f64)> {
        let rise = eo(self.stands);
        let long = lerp(2.0 * DEEP, self.tall, rise) / ROWS as f64;
        let mut line = vec![(-DEEP, 1.5)];
        let (mut y, mut h) = (-DEEP, 1.5);
        for i in 0..ROWS {
            let t = (i as f64 + 0.5) / ROWS as f64;
            // (its near end is the last to rise, and the first to come down)
            let up = (1.0 + 0.72 * bump(t)) * seg(rise, 0.0, 0.85 + 0.15 * t);
            let ripple = 0.14 * wave(1.4 * self.b - 1.3 * t) * rise * (1.0 - self.over);
            let down = seg(self.over, 0.0, 1.0 - 0.3 * t);
            let a = lerp(up + ripple, 1.2 * dmath::cos(dmath::PI * t), down);
            y += long * dmath::cos(a);
            h = (h + long * dmath::sin(a)).max(1.5);
            line.push((y, h));
        }
        line
    }

    fn grid(&self) -> Grid {
        let line = self.line();
        let loose = eo(self.stands) * (1.0 - self.over);
        let lies = 1.0 - loose_end(self.stands, self.over);
        line.iter()
            .enumerate()
            .map(|(i, &(y, h))| {
                let t = i as f64 / ROWS as f64;
                let row = |j: usize| {
                    let u = 2.0 * j as f64 / COLS as f64 - 1.0;
                    let flaps = 11.0 * wave(0.62 * u + 1.2 * self.b) * loose * t;
                    let stands = (
                        self.at.0 + u * (WIDE + 12.0 * loose * t),
                        self.at.1 + y + 0.4 * flaps,
                        h + flaps,
                    );
                    between(stands, self.lying(u, 2.0 * t - 1.0), lies)
                };
                (0..=COLS).map(row).collect()
            })
            .collect()
    }

    pub fn draw(&self, fx: &mut Fx) {
        let grid = self.grid();
        // what of it is behind whoever stands there, and what has come down before that one: it turns over where it is highest
        // on the screen
        let high = |i: usize| grid[i][COLS / 2].2 - grid[i][COLS / 2].1;
        let top = (0..=ROWS).fold(0, |m, i| if high(i) > high(m) { i } else { m });
        let parts = if self.over >= 1.0 {
            [(0, 0, 0.0), (0, ROWS, 24.0)]
        } else if self.over > 0.0 {
            [(0, top, 60.0), (top, ROWS, -46.0)]
        } else {
            [(0, ROWS, 60.0), (ROWS, ROWS, 0.0)]
        };
        for (from, to, by) in parts {
            if from < to {
                self.part(fx, &grid, (from, to), by);
            }
        }
    }

    /// Its rows `from` to `to`, drawn as if they were `by` farther away than its middle.
    fn part(&self, fx: &mut Fx, grid: &Grid, (from, to): (usize, usize), by: f64) {
        let mut t = Tool::new(Place::facing(behind(up(self.at, 60.0), by), 0.0));
        for i in from..to {
            let y = DEEP * (2.0 * (i as f64 + 0.5) / ROWS as f64 - 1.0);
            for j in 0..COLS {
                let x = WIDE * (2.0 * (j as f64 + 0.5) / COLS as f64 - 1.0);
                let quad = [grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]];
                t.side(&quad, lit(&quad, woven(x, y))).flat();
            }
            if i % 2 == 0 {
                for (j, inner) in [(0, 2), (COLS, COLS - 2)] {
                    let (p, q) = (grid[i][j], grid[i + 1][j]);
                    let q = between(p, q, 1.0 + 0.4);
                    let out = |c: P3| {
                        let (dx, dy, dh) = (p.0 - grid[i][inner].0, p.1 - grid[i][inner].1, p.2 - grid[i][inner].2);
                        let k = LONG / (dx * dx + dy * dy + dh * dh).sqrt().max(1e-6);
                        (c.0 + k * dx, c.1 + k * dy, (c.2 + k * dh).max(1.0))
                    };
                    t.side(&[p, q, out(q), out(p)], FRINGE).flat();
                }
            }
        }
        // the line of the lump against what lies behind it
        if self.over >= 1.0 && self.high > 12.0 {
            let ridge = |j: usize| {
                let high = |i: usize| grid[i][j].2 - grid[i][j].1;
                let top = (0..=ROWS).fold(0, |m, i| if high(i) > high(m) + 1e-6 { i } else { m });
                (top > 0).then(|| grid[top][j])
            };
            let ridge: Vec<P3> = (0..=COLS).filter_map(ridge).collect();
            let below = ridge.iter().rev().map(|p| (p.0, p.1, p.2 - 2.6));
            let line: Vec<P3> = ridge.iter().copied().chain(below).collect();
            if ridge.len() > 1 {
                t.side(&line, INK).flat();
            }
        }
        fx.tool(t);
    }
}

/// How much of its shape it still has from standing there: the last of its fall is a carpet over a lump.
fn loose_end(stands: f64, over: f64) -> f64 {
    if stands <= 0.0 {
        return 0.0;
    }
    let u = seg(over, 0.45, 1.0);
    1.0 - u * u * (3.0 - 2.0 * u)
}

/// `col` on the piece `quad` as the light falls on it: from the back left on its upper side, dim and pale from below.
fn lit(quad: &[P3; 4], col: V3) -> V3 {
    let way = |p: P3, q: P3| (q.0 - p.0, q.1 - p.1, q.2 - p.2);
    let (a, b) = (way(quad[0], quad[2]), way(quad[1], quad[3]));
    let n = (a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0);
    let l = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt().max(1e-9);
    let n = (n.0 / l, n.1 / l, n.2 / l);
    let steps = |v: f64| (v * 9.0).round() / 9.0;
    if n.1 + n.2 >= 0.0 {
        let light = -0.5 * n.0 - 0.3 * n.1 + 0.81 * n.2;
        col.map(|v| v * steps(0.5 + 0.62 * light))
    } else {
        let light = 0.3 * n.0 - 0.3 * n.1 - 0.7 * n.2;
        mix(col, PALE, 0.5).map(|v| v * steps(0.74 + 0.3 * light))
    }
}
