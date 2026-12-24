//! The Organ's silver pipes: the front of them that stands up behind it when it plays, and the single one with its ghost in it.

use super::super::prelude::*;

type P2 = (f64, f64);

pub const SILVER: V3 = [198.0, 208.0, 234.0];
pub const SILVER_LIT: V3 = [248.0, 251.0, 255.0];
pub const SILVER_DARK: V3 = [116.0, 122.0, 164.0];
pub const GILT: V3 = [246.0, 190.0, 66.0];
/// The dark in a pipe, and in the eyes of its ghosts.
pub const NIGHT: V3 = [26.0, 16.0, 44.0];
/// The light in the eyes that look out of it.
pub const EYES: V3 = [206.0, 255.0, 92.0];

/// A pipe on the page of `tool`, its foot at `(x, y)`, `r` in half its width and `high`; returns where its mouth is.
pub fn one(tool: &mut Tool, (x, y): P2, r: f64, high: f64) -> P2 {
    let foot = y + (0.95 * r).min(high);
    let top = y + high;
    let strip = |tool: &mut Tool, a: f64, z: f64, col: V3| {
        tool.slab(
            &[(x + a * r, foot), (x + z * r, foot), (x + z * r, top), (x + a * r, top)],
            col,
        );
    };
    tool.slab(
        &[(x - 0.34 * r, y), (x + 0.34 * r, y), (x + r, foot), (x - r, foot)],
        SILVER_DARK,
    );
    strip(tool, -1.0, 1.0, SILVER);
    strip(tool, 0.4, 1.0, SILVER_DARK);
    strip(tool, -0.78, -0.4, SILVER_LIT);
    tool.oval((x, top), r, 0.3 * r, SILVER_LIT)
        .oval((x, top), 0.74 * r, 0.18 * r, NIGHT);
    (x, foot + 0.72 * r)
}

/// The front of an organ: five pipes behind the ball of the one at floor point `foot`, `size` as high as usual, `k` of them
/// out, the middle one first. `loud` (0 to 1) shakes them.
pub fn front(fx: &mut Fx, foot: P2, size: f64, k: f64, loud: f64, b: f64) {
    if k <= 0.02 {
        return;
    }
    let mut tool = Tool::new(Place::facing((foot.0, foot.1 - 22.0, 0.0), 0.0));
    for (i, x, r, high) in [
        (2.0, -64.0, 13.0, 96.0),
        (2.0, 64.0, 13.0, 96.0),
        (1.0, -37.0, 15.0, 124.0),
        (1.0, 37.0, 15.0, 124.0),
        (0.0, 0.0, 19.0, 148.0),
    ] {
        let out = size * spring(seg(k, 0.16 * i, 0.68 + 0.16 * i));
        if out <= 0.05 {
            continue;
        }
        let shakes = 2.6 * loud * wave(7.0 * b + 0.3 * i);
        let (mx, my) = one(&mut tool, (x + shakes, 0.0), r, high * out);
        if high * out > 3.0 * r {
            tool.oval((mx, my), 0.62 * r, 0.5 * r, GILT)
                .oval((mx, my - 0.04 * r), 0.42 * r, 0.32 * r, NIGHT);
        }
    }
    fx.tool(tool);
}

/// How the eyes in a pipe look just now.
#[derive(Clone, Copy, Debug)]
pub struct Peeps {
    /// How far they are open, 0 to 1 (below 0: nobody is in there).
    pub open: f64,
    /// Where they look, each part -1 to 1: to the right, and up.
    pub at: P2,
}

/// How high the haunted pipe is, on its page.
pub const HIGH: f64 = 142.0;

/// How high the haunted pipe on floor point `at` is at most, against its full height: at the back of the stage it is shorter,
/// so that one sees the ghost over it before it dives in.
pub fn tall(s: &Scene, at: P2) -> f64 {
    let room = headroom(s, up(at, 0.0)) - 64.0;
    (room / (HIGH * std::f64::consts::SQRT_2)).clamp(0.68, 1.0)
}

/// The haunted pipe on floor point `at`, `k` of it out of the boards. It leans by `lean`, and `peeps` look out of its mouth.
pub fn haunted(fx: &mut Fx, at: P2, k: f64, lean: f64, peeps: Peeps) {
    if k <= 0.03 {
        return;
    }
    const R: f64 = 27.0;
    // (the hole that it comes out of)
    if fx.over_boards(at) {
        let mut pen = fx.floor();
        pen.disc(at, 36.0 * k.min(1.0), NIGHT, 0.75);
        pen.ring(at, 37.0 * k.min(1.0), 5.0, SILVER_DARK, 0.8);
    }
    let mut tool = Tool::new(Place::facing((at.0, at.1 - 4.0, 0.0), lean));
    let high = HIGH * k;
    let (x, y) = one(&mut tool, (0.0, 0.0), R, high);
    if high > 2.6 * R {
        let y = y + 4.0;
        tool.slab(
            &[
                (x - 0.86 * R, high - 24.0),
                (x + R, high - 24.0),
                (x + R, high - 15.0),
                (x - R, high - 15.0),
                (x - R, high - 24.0),
            ],
            GILT,
        )
        .oval((x, y), 0.93 * R, 0.82 * R, SILVER_DARK)
        .oval((x, y - 1.0), 0.8 * R, 0.68 * R, NIGHT);
        if peeps.open > 0.0 {
            for side in [-1.0, 1.0] {
                let e = (x + 9.6 * side + 1.5 * peeps.at.0, y + 1.5 * peeps.at.1);
                let open = peeps.open.clamp(0.16, 1.0);
                tool.oval(e, 7.2, 9.4 * open, EYES).flat();
                if open > 0.4 {
                    tool.dot((e.0 + 2.4 * peeps.at.0, e.1 + 2.6 * peeps.at.1), 3.3, NIGHT)
                        .flat();
                }
            }
        }
    }
    fx.tool(tool);
    if peeps.open > 0.2 && high > 2.6 * R {
        fx.glow((at.0, at.1, 1.414 * y), 40.0, EYES, 0.16 * peeps.open);
    }
}
