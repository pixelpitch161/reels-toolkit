//! The counter's boards: varnished mahogany laid along the bar, with its grain, dark streaks, seams with a light lip,
//! and the wet rings glasses left in the varnish. The strips of it that show behind the page and before it are worked
//! out once for the whole program, a sample each of the place's lengths; the rest, beside the page, which hardly ever
//! shows, where it is looked at.

use std::sync::LazyLock;

use super::{BACK, FRONT, Rgb, hx, mix, times};
use crate::config::ss;
use crate::page::lit::{hash2, vnoise};

/// The wood's tones, dark to light.
const TONES: [Rgb; 5] = [
    hx(0x2C_0F_18),
    hx(0x4A_1A_1C),
    hx(0x6E_2A_20),
    hx(0x96_42_1F),
    hx(0xC0_6A_2C),
];
/// A board's width and its length.
const BOARD: (f64, f64) = (62.0, 520.0);
/// How wide the dark seam between two boards is, and the light lip beside it.
const SEAM: (f64, f64) = (2.0, 2.0);
/// The wet rings: how many, how wide their line is, their colour and how strong they show.
const RINGS: u32 = 26;
const RING_LINE: f64 = 1.7;
const RING: (Rgb, f64) = ([214.0, 168.0, 140.0], 0.30);
/// Which rows the strips hold: behind the page, and before it (the sheets under it end that far in).
const STRIPS: [(f64, f64); 2] = [(BACK, 28.0), (756.0, FRONT)];
/// Which columns they hold; the grain runs on from the last ones.
const ACROSS: (f64, f64) = (-240.0, 1680.0);

/// A point of the wood: its colour before light, and how much of the lamp's sheen and of the neon the varnish holds
/// there, each 0 to 1.
#[derive(Clone, Copy)]
pub(super) struct Grain {
    pub alb: Rgb,
    pub sheen: f64,
    pub streak: f64,
}

/// A strip of the wood, row by row: the colour, the sheen and the streak of each sample as bytes.
struct Strip {
    top: f64,
    rows: usize,
    px: Vec<[u8; 5]>,
}

const COLS: usize = (ACROSS.1 - ACROSS.0) as usize;

static WOOD: LazyLock<[Strip; 2]> = LazyLock::new(|| {
    STRIPS.map(|(top, foot)| {
        let rows = (foot - top) as usize;
        let px = (0..rows)
            .flat_map(|j| (0..COLS).map(move |i| (i, j)))
            .map(|(i, j)| {
                let g = grown(ACROSS.0 + i as f64 + 0.5, top + j as f64 + 0.5);
                let byte = |v: f64| (v + 0.5).clamp(0.0, 255.0) as u8;
                let [r, gr, b] = g.alb.map(byte);
                [r, gr, b, byte(255.0 * g.sheen), byte(255.0 * g.streak)]
            })
            .collect();
        Strip { top, rows, px }
    })
});

/// The wood at the counter's point (`x`, `y`), the mean of the `tall` of it that a pixel spans.
pub(super) fn at(x: f64, y: f64, tall: f64) -> Grain {
    let Some(strip) = WOOD.iter().find(|s| y >= s.top && y < s.top + s.rows as f64) else {
        return grown(x, y);
    };
    let u = (x - ACROSS.0 - 0.5).clamp(0.0, (COLS - 2) as f64);
    let (i, fx) = (u as usize, u - (u as usize) as f64);
    let mut sum = [0.0; 5];
    for off in [-0.25, 0.25] {
        let v = (y + off * tall - strip.top - 0.5).clamp(0.0, (strip.rows - 2) as f64);
        let (j, fy) = (v as usize, v - (v as usize) as f64);
        let row = j * COLS + i;
        let (a, b) = (&strip.px[row], &strip.px[row + 1]);
        let (c, d) = (&strip.px[row + COLS], &strip.px[row + COLS + 1]);
        for (k, s) in sum.iter_mut().enumerate() {
            let top = f64::from(a[k]) * (1.0 - fx) + f64::from(b[k]) * fx;
            let foot = f64::from(c[k]) * (1.0 - fx) + f64::from(d[k]) * fx;
            *s += 0.5 * (top * (1.0 - fy) + foot * fy);
        }
    }
    Grain {
        alb: [sum[0], sum[1], sum[2]],
        sheen: sum[3] / 255.0,
        streak: sum[4] / 255.0,
    }
}

/// The wood as it grew at the point (`x`, `y`).
fn grown(x: f64, y: f64) -> Grain {
    let (wide, long) = BOARD;
    let j = (y / wide).floor();
    let row = j as i64;
    let along = (x + hash2(row, 3, 17) * 400.0) / long;
    let i = along.floor();
    let warp = 5.0 * vnoise(x * 0.004 + j * 7.0, y * 0.03, 3);
    let g = 0.50 * vnoise(x * 0.006 + warp, y * 0.16 + j * 3.0, 5)
        + 0.32 * vnoise(x * 0.02, y * 0.55 + warp, 9)
        + 0.18 * vnoise(x * 0.07, y * 1.4, 11);
    let v = (0.10 + 0.62 * g + 0.24 * (hash2(i as i64, row, 23) - 0.5)).clamp(0.0, 1.0) * 4.0;
    let k = (v as usize).min(3);
    let mut alb = mix(TONES[k], TONES[k + 1], v - k as f64);
    if vnoise(x * 0.012 + j * 11.0, y * 0.9, 31) > 0.80 {
        alb = times(alb, 0.74);
    }
    alb = mix(alb, RING.0, ring(x, y));
    let (down, over) = (y - j * wide, (along - i) * long);
    if down < SEAM.0 || over < SEAM.0 {
        alb = times(alb, 0.22);
    } else if down < SEAM.0 + SEAM.1 {
        alb = alb.map(|c| c * 1.5 + 10.0);
    }
    Grain {
        alb,
        sheen: vnoise(x * 0.008, y * 0.25, 77),
        streak: ss(0.52, 0.80, vnoise(x * 0.010, y * 0.20 + 3.0, 91)) * 0.62
            + ss(0.60, 0.72, vnoise(x * 0.016, y * 0.42, 95)) * 0.38,
    }
}

/// How strongly a wet ring shows at the point: lighter circles, broken where the wood drank them.
fn ring(x: f64, y: f64) -> f64 {
    let mut a = 0.0_f64;
    for k in 0..RINGS {
        let dice = |n: i64| hash2(i64::from(k), n, 0x21A6);
        let cx = -240.0 + 1920.0 * dice(1);
        let cy = if k % 2 == 0 {
            -64.0 + 54.0 * dice(2)
        } else {
            800.0 + 72.0 * dice(2)
        };
        let r = 34.0 + 14.0 * dice(3);
        let (dx, dy) = (x - cx, y - cy);
        if dx.abs() > r + RING_LINE || dy.abs() > r + RING_LINE {
            continue;
        }
        let off = ((dx * dx + dy * dy).sqrt() - r).abs();
        if off < RING_LINE && vnoise(x * 0.03 + f64::from(k), y * 0.03, u64::from(k) + 40) > 0.36 {
            a = a.max(RING.1);
        }
    }
    a
}
