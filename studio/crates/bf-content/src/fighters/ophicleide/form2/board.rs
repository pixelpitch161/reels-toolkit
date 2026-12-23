//! SNAKE: the ring as a board of 5 x 5 squares, the snake as a block that fills one square after another, and its cube of a head.
//!
//! A [`Grid`] says where the board lies on the screen. Square (u, v) is `u` steps along one rope and `v` along the other from the
//! grid's corner, and that may be any of the ring's four corners: the drawing turns the grid so that its first corner is the back
//! one before it decides which side of a block we see and what stands in front of what.

use super::body::Key;
use super::canvas::{
    BRASS, Canvas, EMERALD, EMERALD_HI, FANG, K, MOUTH, PUPIL, Pt, Rgb, TEAR, TEAR_EDGE, THROAT, TONGUE, WHITE, blend,
    whole,
};

/// Squares along one side.
pub(super) const SIDE: i32 = 5;
/// A square, or a step from one to the next.
pub(super) type Sq = (i32, i32);

/// How much of a square stays green on each side of the snake.
const LANE: f64 = 0.18;
/// The height of a block, in pixels on the usual board. More would hide the green behind it.
const HIGH: f64 = 5.0;
/// Half the width of a square on the usual board.
const USUAL: f64 = 30.0;
/// The cube: half of it is this much of a square; its height on the usual board.
const CUBE: f64 = 0.4;
const TALL: f64 = 34.0;
/// How many steps the brass takes from the dark first square to the light last one.
const SHADES: i32 = 24;
const GREEN: [Rgb; 5] = [[18, 32, 24], [36, 78, 46], [50, 104, 58], [62, 124, 68], [128, 192, 98]];

/// Where the board lies: the screen place of the corner that square (0, 0) touches, and the steps from one square to the next along
/// `u` and along `v`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Grid {
    pub back: (f64, f64),
    pub u: (f64, f64),
    pub v: (f64, f64),
}

impl Grid {
    /// The board of a full ring, seen as usual, counted from the back corner.
    pub const USUAL: Grid = Grid {
        back: (177.0, 177.0),
        u: (30.0, 23.0),
        v: (-30.0, 23.0),
    };

    /// The screen place `u`, `v` steps from the corner (parts of a step are fine), `h` pixels over the floor. The corner is rounded
    /// for itself, so that a shaking board moves as one piece.
    pub fn at(&self, u: f64, v: f64, h: i32) -> Pt {
        let (x, y) = (self.u.0 * u + self.v.0 * v, self.u.1 * u + self.v.1 * v);
        (whole(self.back.0) + whole(x), whole(self.back.1) + whole(y) - h)
    }

    /// The middle of a square.
    pub fn centre(&self, (u, v): Sq) -> Pt {
        self.at(f64::from(u) + 0.5, f64::from(v) + 0.5, 0)
    }

    /// How big its squares are; 1 on the usual board.
    pub fn scale(&self) -> f64 {
        (self.u.0.abs() + self.v.0.abs()) / (2.0 * USUAL)
    }

    /// Four corners on the screen: back, right, front, left (of a grid that is counted from the back corner).
    fn quad(&self, (u0, v0): (f64, f64), (u1, v1): (f64, f64), h: i32) -> [Pt; 4] {
        [
            self.at(u0, v0, h),
            self.at(u1, v0, h),
            self.at(u1, v1, h),
            self.at(u0, v1, h),
        ]
    }

    /// The same board counted from the back corner, `u` running to the lower right and `v` to the lower left.
    fn turned(&self) -> Turned {
        let mut t = Turned {
            grid: *self,
            flip_u: self.u.1 < 0.0,
            flip_v: self.v.1 < 0.0,
            swap: false,
        };
        let all = f64::from(SIDE);
        if t.flip_u {
            t.grid.back = (t.grid.back.0 + all * self.u.0, t.grid.back.1 + all * self.u.1);
            t.grid.u = (-self.u.0, -self.u.1);
        }
        if t.flip_v {
            t.grid.back = (t.grid.back.0 + all * self.v.0, t.grid.back.1 + all * self.v.1);
            t.grid.v = (-self.v.0, -self.v.1);
        }
        if t.grid.u.0 < t.grid.v.0 {
            t.swap = true;
            std::mem::swap(&mut t.grid.u, &mut t.grid.v);
        }
        t
    }
}

/// A grid counted from the back corner, and how squares and steps are renamed for it.
struct Turned {
    grid: Grid,
    flip_u: bool,
    flip_v: bool,
    swap: bool,
}

impl Turned {
    fn square(&self, (u, v): Sq) -> Sq {
        let u = if self.flip_u { SIDE - 1 - u } else { u };
        let v = if self.flip_v { SIDE - 1 - v } else { v };
        if self.swap { (v, u) } else { (u, v) }
    }

    fn step(&self, (u, v): Sq) -> Sq {
        let u = if self.flip_u { -u } else { u };
        let v = if self.flip_v { -v } else { v };
        if self.swap { (v, u) } else { (u, v) }
    }
}

/// The empty board. `hot`: the last free square, lit. `sunk` says for each square how many pixels it lies below its place (0 in
/// place), or nothing if it is not there: that is how the board clicks in and drops away.
pub(super) fn floor(c: &mut Canvas, g: &Grid, hot: Option<Sq>, sunk: impl Fn(Sq) -> Option<i32>) {
    let t = g.turned();
    let (hot, end) = (hot.map(|s| t.square(s)), f64::from(SIDE));
    let all = || (0..SIDE).flat_map(|u| (0..SIDE).map(move |v| (u, v)));
    let place = |s: Sq| all().find(|&q| t.square(q) == s).and_then(&sunk);
    if all().all(|s| place(s) == Some(0)) {
        c.poly(&t.grid.quad((-0.06, -0.06), (end + 0.06, end + 0.06), 0), GREEN[0]);
    }
    for (u, v) in all() {
        let Some(down) = place((u, v)) else { continue };
        let (a, b) = (f64::from(u), f64::from(v));
        if down != 0 {
            c.poly(
                &t.grid.quad((a - 0.03, b - 0.03), (a + 1.03, b + 1.03), -down),
                GREEN[0],
            );
        }
        let col = if hot == Some((u, v)) {
            GREEN[4]
        } else {
            GREEN[2 + (u + v) as usize % 2]
        };
        c.poly(&t.grid.quad((a + 0.03, b + 0.03), (a + 0.97, b + 0.97), -down), col);
    }
}

/// The snake on the squares `route[..n]`; `route[0]` is the ball's. `key` tells the state of the key on each square by its place in
/// the route (`Lit` when it has just clapped, `Open` when the bite goes wrong).
pub(super) fn body(c: &mut Canvas, g: &Grid, route: &[Sq], n: usize, key: impl Fn(usize) -> Key) {
    let t = g.turned();
    let route: Vec<Sq> = route.iter().take(n).map(|&s| t.square(s)).collect();
    let mut order: Vec<usize> = (0..route.len()).collect();
    order.sort_by_key(|&i| (route[i].0 + route[i].1, route[i].0));
    for i in order {
        block(c, &t.grid, &route, i);
        if i > 0 && i + 1 < route.len() {
            let (u, v) = route[i];
            let high = whole(HIGH * g.scale());
            flat_key(
                c,
                t.grid.at(f64::from(u) + 0.5, f64::from(v) + 0.5, high),
                g.scale(),
                key(i),
                i as i32,
            );
        }
    }
}

/// One square of it, joined to the one before and the one after.
fn block(c: &mut Canvas, g: &Grid, route: &[Sq], i: usize) {
    let ((u, v), high) = (route[i], whole(HIGH * g.scale()));
    let (a, b) = (f64::from(u), f64::from(v));
    let (mut lo, mut hi) = ((a + LANE, b + LANE), (a + 1.0 - LANE, b + 1.0 - LANE));
    let mut to: Vec<Sq> = Vec::with_capacity(2);
    for j in [i.checked_sub(1), Some(i + 1)].into_iter().flatten() {
        let Some(q) = route.get(j) else { continue };
        let d = (q.0 - u, q.1 - v);
        to.push(d);
        match d {
            (1.., _) => hi.0 = a + 1.0,
            (..=-1, _) => lo.0 = a,
            (_, 1..) => hi.1 = b + 1.0,
            (_, ..=-1) => lo.1 = b,
            _ => {}
        }
    }
    let shade = |dark: Rgb, light: Rgb| blend(dark, light, i as i32, SHADES);
    let (q, t) = (g.quad(lo, hi, 0), g.quad(lo, hi, high));
    c.poly(&[q[3], q[2], t[2], t[3]], shade([58, 46, 0], [128, 100, 12]));
    c.poly(&[q[1], q[2], t[2], t[1]], shade([38, 30, 0], [90, 70, 6]));
    c.poly(&t, shade([124, 102, 14], [214, 174, 52]));
    for &(du, dv) in &to {
        // half a dark saddle on every joint
        let part = |d: i32| if d > 0 { (0.93, 1.0) } else { (0.0, 0.07) };
        let (p, q) = if du != 0 {
            (part(du), (LANE, 1.0 - LANE))
        } else {
            ((LANE, 1.0 - LANE), part(dv))
        };
        c.poly(
            &g.quad((a + p.0, b + q.0), (a + p.1, b + q.1), high),
            shade([66, 54, 0], [120, 94, 10]),
        );
    }
    let free = |d: Sq| !to.contains(&d);
    let edge = shade([186, 158, 48], [255, 236, 150]);
    if free((0, -1)) {
        c.line(t[0], t[1], edge, 2);
    }
    if free((-1, 0)) {
        c.line(t[0], t[3], edge, 2);
    }
    if free((0, 1)) {
        c.line(t[3], t[2], K, 1);
        c.line(q[3], q[2], K, 1);
    }
    if free((1, 0)) {
        c.line(t[1], t[2], K, 1);
        c.line(q[1], q[2], K, 1);
    }
    for (one, other, k) in [((0, 1), (1, 0), 2), ((0, 1), (-1, 0), 3), ((1, 0), (0, -1), 1)] {
        if free(one) && free(other) {
            c.line(t[k], q[k], K, 1);
        }
    }
}

/// A key lying flush in the brass, 21 x 15 px: no dome and no shadow, or it is a toy brick. Open: a black hole, its cup over it.
fn flat_key(c: &mut Canvas, (x, y): Pt, scale: f64, state: Key, i: i32) {
    let r = |v: f64| whole(v * scale).max(1);
    let shade = |dark: Rgb, light: Rgb| blend(dark, light, i, SHADES);
    let (lit, face) = (state == Key::Lit, shade([206, 170, 56], BRASS[6]));
    c.oval(x, y, r(10.0), 74, K);
    if state == Key::Open {
        c.oval(x, y, r(8.0), 74, [6, 4, 2]);
        c.line((x - r(7.0), y), (x - r(4.0), y - r(9.0)), K, 3);
        c.oval(x, y - r(11.0), r(9.0), 60, K);
        c.oval(x, y - r(11.0), r(8.0), 60, face);
        c.oval(x, y - r(10.0), r(5.0), 60, [228, 216, 190]);
        return;
    }
    c.oval(x, y, r(9.0), 74, if lit { BRASS[7] } else { face });
    c.oval(
        x,
        y,
        r(5.0),
        74,
        if lit {
            WHITE
        } else {
            shade([140, 114, 18], [196, 158, 46])
        },
    );
    c.line((x - r(6.0), y - r(4.0)), (x - r(2.0), y - r(6.0)), BRASS[7], 1);
}

// ---- the cube ----------------------------------------------------------------------------------------------------------------

/// A square eye, 15 x 15 px, its middle at (`x`, `y`). Lids as in [`super::head::Head`].
fn block_eye(c: &mut Canvas, x: i32, y: i32, lid: u8, pupil: Pt) {
    c.rect(x - 7, y - 7, x + 7, y + 7, K);
    c.rect(x - 6, y - 6, x + 6, y + 6, EMERALD);
    c.rect(x - 6, y - 6, x + 2, y + 1, EMERALD_HI);
    let (a, b) = (x + pupil.0, y + pupil.1);
    c.rect(
        (a - 1).max(x - 5),
        (b - 4).max(y - 5),
        (a + 2).min(x + 5),
        (b + 4).min(y + 5),
        PUPIL,
    );
    c.rect(x - 5, y - 5, x - 3, y - 3, WHITE);
    let n = [0, 3, 7, 13][usize::from(lid.min(3))];
    if n > 0 {
        c.rect(x - 6, y - 6, x + 6, y - 7 + n, BRASS[5]);
        c.rect(x - 7, y - 7 + n, x + 7, y - 6 + n, K);
    }
}

/// The head while it runs, on the middle `at` of its square: `way` is the step it takes (in the grid's own squares), `open` how far
/// its mouth is open (0 shut to 2), `lid` as in [`super::head::Head`]. 50 x 72 px on the usual board.
pub(super) fn cube_run(c: &mut Canvas, g: &Grid, at: Pt, way: Sq, open: usize, lid: u8, tongue: bool) {
    let (t, (x, y)) = (g.turned(), at);
    let (way, g, h) = (t.step(way), t.grid, whole(TALL * g.scale()));
    let corner = |a: f64, b: f64| {
        (
            whole((a * g.u.0 + b * g.v.0) * CUBE),
            whole((a * g.u.1 + b * g.v.1) * CUBE),
        )
    };
    let low = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ]
    .map(|(a, b)| (x + a, y + b));
    let top = low.map(|(a, b)| (a, b - h));
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let round = [top[0], top[1], low[1], low[2], low[3], top[3]].map(|(a, b)| (a + dx, b + dy));
        c.poly(&round, K);
    }
    c.poly(&[low[3], low[2], top[2], top[3]], BRASS[4]);
    c.poly(&[low[1], low[2], top[2], top[1]], BRASS[3]);
    c.poly(&top, BRASS[5]);
    c.line(top[3], top[0], BRASS[7], 2);
    c.line(top[0], top[1], BRASS[7], 2);
    c.line(top[3], top[2], K, 1);
    c.line(top[2], top[1], K, 1);
    c.line(top[2], low[2], K, 1);
    if way.0 + way.1 < 0 {
        // it runs away from us: only its eyes stick up over the back edge
        let side = if way.0 < 0 { -1 } else { 1 };
        let pupil = ((way.0 - way.1) * 3, -3);
        block_eye(c, x + side * whole(13.0 * g.scale()), y - h - 9, lid, pupil);
        block_eye(c, x, y - h - 17, lid, pupil);
        return;
    }
    // its face is on the side it runs to; `a` and `b` are percent along that side and down it
    let (s, from) = if way.1 > 0 { (-1, top[3]) } else { (1, top[1]) };
    let (wide, deep) = ((from.0 - top[2].0).abs(), top[2].1 - from.1);
    let on = |a: i32, b: i32| {
        let part = |v: i32, n: i32| (v * n).div_euclid(100);
        (
            top[2].0 + s * (wide - part(wide, a)),
            from.1 + part(deep, a) + part(h, b),
        )
    };
    if open == 0 {
        c.line(on(8, 66), on(92, 66), K, 2);
    } else {
        let brim = if open == 1 { 44 } else { 34 };
        let frame = |c: &mut Canvas, a: i32, b: i32, d: i32, col: Rgb| {
            c.poly(&[on(a, b), on(100 - a, b), on(100 - a, d), on(a, d)], col);
        };
        frame(c, 5, brim, 96, K);
        frame(c, 12, brim + 6, 90, MOUTH);
        frame(c, 26, brim + 10, 80, THROAT);
        for a in [14, 66] {
            c.poly(&[on(a, brim + 2), on(a + 20, brim + 2), on(a + 10, brim + 36)], FANG);
        }
    }
    if tongue {
        let p = [on(50, 74), on(56, 112), on(40, 128), on(56, 112), on(74, 124)];
        c.path(&p, K, 4);
        c.path(&p, TONGUE, 2);
    }
    for a in [20, 80] {
        let (x, y) = on(a, -6);
        block_eye(c, x, y - 2, lid, (s * 2, 2));
    }
}

/// The cube's mouth during THE LOOK and after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum CubeLips {
    #[default]
    Line,
    /// One corner up.
    Smirk,
    Open,
    /// Stuffed.
    Cheeks,
    Whistle,
}

/// THE LOOK: the cube turns square to us and rises `lift` px (16) on its neck, on the middle `at` of its square. Only pupils and
/// lids move: the pupils at an enemy on the lower right (3, 3), at its own ball on the left (-4, -2), at YOU (0, 0). 43 x 68 px.
pub(super) fn cube_look(c: &mut Canvas, at: Pt, lid: u8, pupil: Pt, lips: CubeLips, lift: i32, tears: bool) {
    let ((x, y), n) = (at, lift);
    c.mass(
        &[
            (x - 13, y - n - 2),
            (x + 13, y - n - 2),
            (x + 13, y + 3),
            (x - 13, y + 3),
        ],
        BRASS[3],
        K,
    );
    c.rect(x - 12, y - n + 2, x - 8, y + 3, BRASS[5]);
    c.line((x - 13, y - n / 2), (x + 13, y - n / 2), BRASS[1], 2);
    let y = y - n;
    c.mass(
        &[(x - 20, y - 30), (x + 20, y - 30), (x + 20, y + 4), (x - 20, y + 4)],
        BRASS[4],
        K,
    );
    c.mass(
        &[(x - 20, y - 46), (x + 20, y - 46), (x + 20, y - 31), (x - 20, y - 31)],
        BRASS[5],
        K,
    );
    c.rect(x - 20, y - 46, x + 20, y - 45, BRASS[7]);
    c.rect(x - 20, y - 30, x - 18, y + 4, BRASS[5]);
    c.rect(x + 15, y - 30, x + 20, y + 4, BRASS[3]);
    c.rect(x - 20, y + 1, x + 20, y + 4, BRASS[2]);
    match lips {
        CubeLips::Line => c.rect(x - 13, y - 7, x + 13, y - 6, K),
        CubeLips::Smirk => c.path(&[(x - 13, y - 6), (x + 7, y - 6), (x + 14, y - 12)], K, 2),
        CubeLips::Whistle => {
            c.disc(x, y - 7, 5, K);
            c.disc(x, y - 7, 3, THROAT);
        }
        CubeLips::Cheeks => {
            for s in [-1, 1] {
                let bag = [(18, -18), (30, -14), (30, 1), (18, 4)].map(|(a, b)| (x + s * a, y + b));
                c.mass(&bag, BRASS[4], K);
                c.rect(
                    (x + s * 21).min(x + s * 25),
                    y - 13,
                    (x + s * 21).max(x + s * 25),
                    y - 10,
                    BRASS[6],
                );
            }
            c.rect(x - 10, y - 7, x + 10, y - 6, K);
        }
        CubeLips::Open => {
            c.rect(x - 17, y - 20, x + 17, y + 3, K);
            c.rect(x - 15, y - 18, x + 15, y + 1, MOUTH);
            c.rect(x - 10, y - 15, x + 10, y - 3, THROAT);
            for s in [-1, 1] {
                c.poly(&[(x + s * 13, y - 19), (x + s * 6, y - 19), (x + s * 10, y - 7)], FANG);
            }
        }
    }
    for s in [-1, 1] {
        block_eye(c, x + s * 11, y - 30, lid, pupil);
    }
    if tears {
        for s in [-1, 1] {
            let x = x + s * 11;
            c.rect(x - 3, y - 22, x + 3, y - 13, TEAR_EDGE);
            c.rect(x - 2, y - 21, x + 2, y - 14, TEAR);
            c.rect(x - 2, y - 21, x - 1, y - 19, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_corner_gives_the_same_board() {
        // the same three squares, counted from the back corner and from the front one
        let front = Grid {
            back: (177.0, 407.0),
            u: (-30.0, -23.0),
            v: (30.0, -23.0),
        };
        let mut a = Canvas::screen();
        let mut b = Canvas::screen();
        body(&mut a, &Grid::USUAL, &[(1, 1), (2, 1), (3, 1)], 3, |_| Key::Shut);
        body(&mut b, &front, &[(3, 3), (2, 3), (1, 3)], 3, |_| Key::Shut);
        assert_eq!(a.bounds(), b.bounds());
        let mut different = 0;
        a.each(|x, y, col, _| different += i32::from(b.get(x, y) != Some(col)));
        assert_eq!(different, 0);
    }
}
