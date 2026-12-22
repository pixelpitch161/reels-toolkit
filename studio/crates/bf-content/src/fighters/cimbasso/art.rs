//! The paint on the CIMBASSO's scenery: six house fronts, each taller than the last (cottage, town house, saloon,
//! tenement, castle, palace), and the rooms on their backs. Poster colours, thick ink; the open window is the one
//! clean square hole in each. By night their other windows are lit.
//!
//! A back is wallpaper, wainscot and frames with nothing in them that has a right way up, because a front that falls toward
//! the camera lands showing it.

use bf_core::dmath;
use bf_picture::camera::V3;

use super::flat::{Art, INK, P2, WOOD, mix, quad, round, scale};
use super::nums::{HOLE_H, HOLE_W, KINDS};

pub(super) const CREAM: V3 = [255.0, 240.0, 206.0];
pub(super) const GOLD: V3 = [255.0, 204.0, 78.0];
/// A window with the light on, and with it off.
const LAMP: V3 = [255.0, 222.0, 110.0];
const PANE: V3 = [86.0, 126.0, 170.0];

/// A house front: its painted side, the room on its back, its shutters' colour and its tiles'.
#[derive(Clone, Debug)]
pub(super) struct House {
    pub(super) front: Art,
    pub(super) back: Art,
    pub(super) shutter: V3,
    pub(super) tile: V3,
    pub(super) wall: V3,
}

/// What a house is painted with.
struct Dress {
    wall: V3,
    line: V3,
    trim: V3,
    shutter: V3,
    tile: V3,
    paper: [V3; 2],
}

/// The six houses' colours, in the order of [`KINDS`].
fn dress(kind: usize) -> Dress {
    let d = |wall: [i32; 3], line: [i32; 3], trim: [i32; 3], shutter: [i32; 3], tile: [i32; 3], p: [[i32; 3]; 2]| {
        let c = |x: [i32; 3]| x.map(f64::from);
        Dress {
            wall: c(wall),
            line: c(line),
            trim: c(trim),
            shutter: c(shutter),
            tile: c(tile),
            paper: [c(p[0]), c(p[1])],
        }
    };
    match kind {
        // cottage: butter yellow under a red roof
        0 => d(
            [252, 214, 118],
            [226, 172, 78],
            [255, 250, 232],
            [46, 150, 120],
            [214, 66, 56],
            [[236, 128, 132], [246, 160, 156]],
        ),
        // town house: raspberry with a stepped gable
        1 => d(
            [234, 92, 116],
            [196, 62, 92],
            [255, 240, 206],
            [30, 140, 140],
            [255, 210, 96],
            [[84, 160, 132], [118, 190, 156]],
        ),
        // saloon: sun-bleached orange boards
        2 => d(
            [240, 150, 70],
            [198, 108, 42],
            [255, 236, 190],
            [150, 40, 52],
            [60, 126, 150],
            [[146, 36, 52], [178, 56, 66]],
        ),
        // tenement: blue brick
        3 => d(
            [78, 128, 200],
            [54, 94, 162],
            [230, 236, 248],
            [250, 170, 70],
            [120, 70, 60],
            [[236, 196, 96], [246, 214, 130]],
        ),
        // castle: violet stone
        4 => d(
            [160, 150, 190],
            [118, 106, 154],
            [214, 206, 232],
            [214, 54, 70],
            [92, 80, 128],
            [[70, 96, 150], [92, 120, 176]],
        ),
        // palace: white and rose under a blue dome
        _ => d(
            [255, 236, 226],
            [234, 184, 186],
            [255, 206, 90],
            [212, 70, 110],
            [54, 110, 200],
            [[112, 60, 150], [140, 84, 178]],
        ),
    }
}

/// Paints house `kind` with its window's middle at `hole`; its shutters open beside the window, or gone (blown off).
pub(super) fn house(kind: usize, hole: P2, night: bool) -> House {
    let (w, h) = (KINDS[kind].half, KINDS[kind].tall);
    let d = dress(kind);
    let mut f = Art::new(-w - 0.35, -0.02, w + 0.35, h + 0.12);
    let hole_box = (
        hole[0] - HOLE_W - 0.44,
        hole[1] - HOLE_H - 0.3,
        hole[0] + HOLE_W + 0.44,
        hole[1] + HOLE_H + 0.18,
    );
    // whether a feature would touch the window or its shutters
    let clear =
        |a0: f64, v0: f64, a1: f64, v1: f64| a1 < hole_box.0 || a0 > hole_box.2 || v1 < hole_box.1 || v0 > hole_box.3;
    match kind {
        0 => cottage(&mut f, w, h, &d),
        1 => town(&mut f, w, h, &d),
        2 => saloon(&mut f, w, h, &d),
        3 => tenement(&mut f, w, h, &d),
        4 => castle(&mut f, w, h, &d),
        _ => palace(&mut f, w, h, &d),
    }
    // the small windows, a door, where the big window leaves room
    let rows: &[f64] = match kind {
        0 | 2 => &[1.75],
        1 => &[1.85],
        3 => &[1.55, 2.6, 3.62],
        4 => &[1.8, 2.95],
        _ => &[1.75, 2.8],
    };
    for (r, &v) in rows.iter().enumerate() {
        for i in 0..5 {
            let a = -w + 0.42 + (2.0 * w - 0.84) * f64::from(i) / 4.0;
            let (hw, hh) = if kind == 4 { (0.14, 0.36) } else { (0.25, 0.36) };
            if clear(a - hw - 0.1, v - 0.1, a + hw + 0.1, v + 2.0 * hh + 0.1) && fits(kind, a, v + 2.0 * hh, w, h) {
                let on = night && !(i as usize + r + kind).is_multiple_of(3);
                pane(&mut f, [a, v + hh], hw, hh, on, &d);
            }
        }
    }
    let side = if hole[0] > 0.05 { -1.0 } else { 1.0 };
    let da = side * (w - 0.5);
    if clear(da - 0.38, 0.0, da + 0.38, 1.35) {
        doorway(&mut f, da, &d, kind == 4);
    }
    // the open window: its frame, its sill with flowers, its shutters
    let (a0, a1) = (hole[0] - HOLE_W, hole[0] + HOLE_W);
    let (v0, v1) = (hole[1] - HOLE_H, hole[1] + HOLE_H);
    f.rect(a0 - 0.17, v0 - 0.17, a1 + 0.17, v1 + 0.17, INK);
    f.rect(a0 - 0.12, v0 - 0.12, a1 + 0.12, v1 + 0.12, d.trim);
    f.rect(a0 - 0.26, v0 - 0.24, a1 + 0.26, v0 - 0.08, INK);
    f.rect(a0 - 0.21, v0 - 0.2, a1 + 0.21, v0 - 0.1, d.trim);
    f.rect(a0 - 0.05, v0 - 0.05, a1 + 0.05, v1 + 0.05, scale(d.trim, 0.72));
    f.cut(&quad(a0, v0, a1, v1));
    // the back: the room
    let back = room(&f, w, h, &d, night);
    House {
        front: f,
        back,
        shutter: d.shutter,
        tile: d.tile,
        wall: d.wall,
    }
}

/// Whether a window whose top is at `(a, v)` stays under the roof line.
fn fits(kind: usize, a: f64, v: f64, w: f64, h: f64) -> bool {
    let roof = match kind {
        0 => 0.95,
        1 | 2 => 1.0,
        5 => 1.35,
        _ => 0.55,
    };
    v < h - roof && a.abs() < w
}

/// A small window: frame, glass (or lamp light), its cross.
fn pane(f: &mut Art, c: P2, hw: f64, hh: f64, on: bool, d: &Dress) {
    f.rect(c[0] - hw - 0.1, c[1] - hh - 0.1, c[0] + hw + 0.1, c[1] + hh + 0.1, INK);
    f.rect(
        c[0] - hw - 0.05,
        c[1] - hh - 0.05,
        c[0] + hw + 0.05,
        c[1] + hh + 0.05,
        d.trim,
    );
    if on {
        f.lit(&quad(c[0] - hw, c[1] - hh, c[0] + hw, c[1] + hh), LAMP);
    } else {
        f.rect(c[0] - hw, c[1] - hh, c[0] + hw, c[1] + hh, PANE);
        f.poly(
            &[
                [c[0] - hw, c[1] + 0.1],
                [c[0] + hw * 0.2, c[1] + hh],
                [c[0] - hw, c[1] + hh],
            ],
            mix(PANE, [255.0; 3], 0.45),
        );
    }
    f.rect(c[0] - 0.025, c[1] - hh, c[0] + 0.025, c[1] + hh, d.trim);
    f.rect(c[0] - hw, c[1] - 0.025, c[0] + hw, c[1] + 0.025, d.trim);
}

/// A front door with a step and a knob; `arch` a castle's gate.
fn doorway(f: &mut Art, a: f64, d: &Dress, arch: bool) {
    if arch {
        f.poly(&round([a, 0.8], 0.42, 0.52, 18), INK);
        f.rect(a - 0.42, 0.0, a + 0.42, 0.8, INK);
        f.poly(&round([a, 0.8], 0.34, 0.44, 18), [120.0, 72.0, 44.0]);
        f.rect(a - 0.34, 0.0, a + 0.34, 0.8, [120.0, 72.0, 44.0]);
        for i in -1..=1 {
            f.rect(
                a + 0.2 * f64::from(i) - 0.02,
                0.0,
                a + 0.2 * f64::from(i) + 0.02,
                1.15,
                INK,
            );
        }
        return;
    }
    f.rect(a - 0.38, 0.0, a + 0.38, 1.4, INK);
    f.rect(a - 0.33, 0.0, a + 0.33, 1.35, d.trim);
    f.rect(a - 0.26, 0.0, a + 0.26, 1.28, d.shutter);
    f.rect(a - 0.18, 0.62, a + 0.18, 1.18, scale(d.shutter, 0.7));
    f.rect(a - 0.18, 0.12, a + 0.18, 0.5, scale(d.shutter, 0.7));
    f.disc([a + 0.19, 0.57], 0.05, GOLD);
    f.rect(a - 0.44, 0.0, a + 0.44, 0.1, INK);
}

/// The wall `out` in the house's colour, its outline inked.
fn wall(f: &mut Art, out: &[P2], col: V3) {
    f.poly(out, INK);
    // (the ink is what is left round the paint)
    let n = out.len() as f64;
    let c = out.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
    let shrink: Vec<P2> = out
        .iter()
        .map(|p| {
            let s = |x: f64, m: f64| x - (x - m).signum() * 0.045;
            [s(p[0], c[0]), s(p[1], c[1])]
        })
        .collect();
    f.poly(&shrink, col);
}

fn cottage(f: &mut Art, w: f64, h: f64, d: &Dress) {
    let eave = h - 0.62;
    // the chimney, behind the roof
    f.rect(w - 0.85, eave, w - 0.4, h + 0.08, INK);
    f.rect(w - 0.8, eave, w - 0.45, h + 0.03, [206.0, 120.0, 96.0]);
    f.rect(w - 0.88, h - 0.08, w - 0.37, h + 0.08, INK);
    f.rect(w - 0.84, h - 0.04, w - 0.41, h + 0.04, d.trim);
    wall(f, &quad(-w, 0.0, w, eave + 0.05), d.wall);
    // timber frame, stones along the foot
    for a in [-w + 0.1, w - 0.1] {
        f.rect(a - 0.08, 0.3, a + 0.08, eave, [150.0, 96.0, 60.0]);
    }
    f.rect(-w, 0.0, w, 0.34, INK);
    for i in 0..9 {
        let a = -w + 0.04 + f64::from(i) * 2.0 * w / 9.0;
        let c = if i % 2 == 0 {
            [168.0, 158.0, 170.0]
        } else {
            [142.0, 132.0, 150.0]
        };
        f.rect(a, 0.04, a + 2.0 * w / 9.0 - 0.06, 0.29, c);
    }
    // the red roof, in rows of tiles
    let roof = [
        [-w - 0.3, eave - 0.1],
        [w + 0.3, eave - 0.1],
        [w * 0.55, h],
        [-w * 0.55, h],
    ];
    f.poly(&roof, INK);
    let inner = [
        [-w - 0.2, eave - 0.05],
        [w + 0.2, eave - 0.05],
        [w * 0.55 - 0.05, h - 0.05],
        [-w * 0.55 + 0.05, h - 0.05],
    ];
    f.poly(&inner, d.tile);
    for r in 0..4 {
        let v = eave + 0.02 + f64::from(r) * 0.17;
        let t = (v - eave + 0.1) / (h - eave + 0.1);
        let hw = (w + 0.26) + (w * 0.55 - w - 0.26) * t;
        f.rect(-hw, v, hw, v + 0.045, scale(d.tile, 0.68));
        for i in 0..14 {
            let a = -hw + (f64::from(i) + if r % 2 == 0 { 0.5 } else { 1.0 }) * 2.0 * hw / 14.5;
            if a < hw - 0.05 {
                f.rect(a, v, a + 0.04, v + 0.17, scale(d.tile, 0.68));
            }
        }
    }
}

fn town(f: &mut Art, w: f64, h: f64, d: &Dress) {
    let e = h - 0.98;
    let steps = [
        [-w, 0.0],
        [w, 0.0],
        [w, e],
        [w * 0.68, e],
        [w * 0.68, e + 0.33],
        [w * 0.4, e + 0.33],
        [w * 0.4, e + 0.66],
        [w * 0.16, e + 0.66],
        [w * 0.16, h],
        [-w * 0.16, h],
        [-w * 0.16, e + 0.66],
        [-w * 0.4, e + 0.66],
        [-w * 0.4, e + 0.33],
        [-w * 0.68, e + 0.33],
        [-w * 0.68, e],
        [-w, e],
    ];
    f.poly(&steps, INK);
    let g = 0.05;
    f.rect(-w + g, 0.0, w - g, e - g, d.wall);
    f.rect(-w * 0.68 + g, e - 0.2, w * 0.68 - g, e + 0.33 - g, d.wall);
    f.rect(-w * 0.4 + g, e, w * 0.4 - g, e + 0.66 - g, d.wall);
    f.rect(-w * 0.16 + g, e, w * 0.16 - g, h - g, d.wall);
    bricks(f, w, e, 0.34, d.line);
    // white caps on the steps
    for (a, v) in [(1.0, e), (0.68, e + 0.33), (0.4, e + 0.66), (0.16, h)] {
        let a = a * w;
        for s in [-1.0, 1.0] {
            let (p, q) = (s * a - s * 0.42, s * a + s * 0.05);
            f.rect(p.min(q), v - 0.13, p.max(q), v, INK);
            f.rect(p.min(q) + 0.04, v - 0.09, p.max(q) - 0.04, v - 0.01, d.trim);
        }
    }
    // a round clock in the gable
    f.disc([0.0, e + 0.3], 0.27, INK);
    f.disc([0.0, e + 0.3], 0.22, CREAM);
    f.bar([0.0, e + 0.3], [0.0, e + 0.46], 0.05, INK);
    f.bar([0.0, e + 0.3], [0.11, e + 0.24], 0.05, INK);
    f.rect(-w, 0.0, w, 0.3, INK);
    f.rect(-w + g, 0.03, w - g, 0.26, [122.0, 60.0, 84.0]);
}

/// Courses of bricks up a wall.
fn bricks(f: &mut Art, w: f64, top: f64, step: f64, col: V3) {
    let mut v = 0.3;
    let mut r = 0;
    while v < top - 0.05 {
        f.rect(-w + 0.05, v, w - 0.05, v + 0.035, col);
        let mut a = -w + if r % 2 == 0 { 0.3 } else { 0.62 };
        while a < w - 0.1 {
            f.rect(a, v, a + 0.035, (v + step).min(top - 0.05), col);
            a += 0.64;
        }
        v += step;
        r += 1;
    }
}

fn saloon(f: &mut Art, w: f64, h: f64, d: &Dress) {
    let e = h - 0.92;
    f.rect(-w, 0.0, w, e, INK);
    f.rect(-w + 0.05, 0.0, w - 0.05, e, d.wall);
    let mut v = 0.2;
    while v < e {
        f.rect(-w + 0.05, v, w - 0.05, v + 0.04, d.line);
        v += 0.27;
    }
    // the tall false front with the sign on it
    let out = [
        [-w - 0.12, e - 0.1],
        [w + 0.12, e - 0.1],
        [w + 0.12, h - 0.26],
        [w * 0.6, h - 0.26],
        [w * 0.45, h],
        [-w * 0.45, h],
        [-w * 0.6, h - 0.26],
        [-w - 0.12, h - 0.26],
    ];
    f.poly(&out, INK);
    f.rect(-w - 0.07, e - 0.05, w + 0.07, h - 0.31, d.tile);
    f.poly(
        &[
            [-w * 0.57, h - 0.33],
            [w * 0.57, h - 0.33],
            [w * 0.43, h - 0.05],
            [-w * 0.43, h - 0.05],
        ],
        d.tile,
    );
    f.rect(-w + 0.18, e + 0.03, w - 0.18, h - 0.36, scale(d.tile, 0.66));
    f.words("SALOON", [0.0, e + 0.3], 0.44, CREAM);
    // porch posts
    for a in [-w + 0.12, w - 0.12] {
        f.rect(a - 0.1, 0.0, a + 0.1, e, INK);
        f.rect(a - 0.055, 0.0, a + 0.055, e - 0.05, d.trim);
    }
}

fn tenement(f: &mut Art, w: f64, h: f64, d: &Dress) {
    let e = h - 0.42;
    // a water tank on the roof
    f.rect(-w, 0.0, w, e, INK);
    f.rect(-w + 0.05, 0.0, w - 0.05, e, d.wall);
    bricks(f, w, e, 0.27, d.line);
    f.rect(-w - 0.2, e - 0.06, w + 0.2, h - 0.02, INK);
    f.rect(-w - 0.15, e, w + 0.15, h - 0.07, d.trim);
    for i in 0..12 {
        let a = -w - 0.05 + f64::from(i) * (2.0 * w + 0.1) / 11.5;
        f.rect(a, e, a + 0.13, e + 0.2, scale(d.trim, 0.68));
    }
    f.rect(-w, 0.0, w, 0.24, INK);
    f.rect(-w + 0.05, 0.03, w - 0.05, 0.2, scale(d.wall, 0.5));
    // the fire escape: its landings and ladders down one side
    let a = w - 0.32;
    for i in 0..4 {
        let v = 1.12 + f64::from(i) * 1.02;
        if v < e - 0.2 {
            f.rect(a - 0.42, v, a + 0.34, v + 0.07, INK);
            f.bar([a - 0.3, v], [a + 0.24, (v - 0.98).max(0.25)], 0.06, INK);
        }
    }
}

fn castle(f: &mut Art, w: f64, h: f64, d: &Dress) {
    let e = h - 0.36;
    f.rect(-w, 0.0, w, e, INK);
    f.rect(-w + 0.05, 0.0, w - 0.05, e - 0.05, d.wall);
    // battlements
    for i in 0..5 {
        let a = -w + f64::from(i) * 2.0 * w / 4.62;
        f.rect(a, e - 0.1, a + 0.56, h, INK);
        f.rect(a + 0.05, e - 0.1, a + 0.51, h - 0.05, d.wall);
    }
    // big stones here and there, and the string course under the battlements
    let mut v = 0.12;
    let mut r = 0u64;
    while v < e - 0.6 {
        for i in 0..6 {
            if (r * 7 + i * 5) % 4 != 1 {
                let a = -w + 0.12 + i as f64 * 0.66 + if r.is_multiple_of(2) { 0.0 } else { 0.3 };
                if a + 0.5 < w - 0.05 {
                    f.rect(
                        a,
                        v,
                        a + 0.5,
                        v + 0.24,
                        mix(d.wall, d.line, 0.4 + 0.3 * ((r + i) % 2) as f64),
                    );
                }
            }
        }
        v += 0.36;
        r += 1;
    }
    f.rect(-w, e - 0.46, w, e - 0.3, INK);
    f.rect(-w + 0.05, e - 0.43, w - 0.05, e - 0.33, d.trim);
    // red banners at both ends
    for s in [-1.0, 1.0] {
        let a = s * (w - 0.3);
        f.poly(
            &[
                [a - 0.2, e - 0.44],
                [a + 0.2, e - 0.44],
                [a + 0.2, e - 1.35],
                [a, e - 1.15],
                [a - 0.2, e - 1.35],
            ],
            INK,
        );
        f.poly(
            &[
                [a - 0.15, e - 0.48],
                [a + 0.15, e - 0.48],
                [a + 0.15, e - 1.24],
                [a, e - 1.08],
                [a - 0.15, e - 1.24],
            ],
            d.shutter,
        );
        f.disc([a, e - 0.76], 0.09, GOLD);
    }
}

fn palace(f: &mut Art, w: f64, h: f64, d: &Dress) {
    let e = h - 1.2;
    // the dome and its gold ball, two little domes at the ends
    for (a, r, rv) in [(0.0, 0.95, 0.92), (-w + 0.42, 0.42, 0.5), (w - 0.42, 0.42, 0.5)] {
        f.poly(&round([a, e], r + 0.05, rv + 0.05, 26), INK);
        f.poly(&round([a, e], r, rv, 26), d.tile);
        f.poly(
            &round([a - r * 0.32, e + rv * 0.2], r * 0.22, rv * 0.5, 14),
            mix(d.tile, [255.0; 3], 0.4),
        );
        f.rect(a - 0.04, e + rv, a + 0.04, e + rv + 0.2, INK);
        f.disc([a, e + rv + 0.12], 0.13, INK);
        f.disc([a, e + rv + 0.12], 0.085, GOLD);
    }
    f.rect(-w, 0.0, w, e, INK);
    f.rect(-w + 0.05, 0.0, w - 0.05, e - 0.05, d.wall);
    // gold bands and rose columns
    for (v, t) in [(e - 0.28, 0.22), (1.42, 0.14), (0.0, 0.2)] {
        f.rect(-w - 0.08, v, w + 0.08, v + t + 0.06, INK);
        f.rect(-w - 0.04, v + 0.03, w + 0.04, v + t + 0.02, d.trim);
    }
    for i in 0..6 {
        let a = -w + 0.2 + f64::from(i) * (2.0 * w - 0.4) / 5.0;
        for (v0, v1) in [(0.28, 1.4), (1.64, e - 0.3)] {
            f.rect(a - 0.12, v0, a + 0.12, v1, d.line);
            f.rect(a - 0.12, v0, a - 0.05, v1, mix(d.line, [255.0; 3], 0.5));
            f.rect(a - 0.16, v1 - 0.1, a + 0.16, v1, GOLD);
        }
    }
}

/// The room on the back: striped wallpaper in a wooden frame, round mirrors and a border, seen through the same window.
fn room(front: &Art, w: f64, h: f64, d: &Dress, night: bool) -> Art {
    let (a0, v0, a1, v1) = front.extent();
    let mut b = Art::new(a0, v0, a1, v1);
    b.poly(&quad(a0, v0, a1, v1), WOOD);
    let paper = if night { d.paper.map(|c| scale(c, 0.8)) } else { d.paper };
    b.rect(-w + 0.16, 0.16, w - 0.16, h - 0.2, INK);
    b.rect(-w + 0.21, 0.21, w - 0.21, h - 0.25, paper[0]);
    let n = 9;
    let step = (2.0 * w - 0.42) / f64::from(n);
    for i in (0..n).step_by(2) {
        let a = -w + 0.21 + f64::from(i) * step;
        b.rect(a, 0.21, a + step, h - 0.25, paper[1]);
    }
    // little diamonds between the stripes
    for i in 0..n {
        let a = -w + 0.21 + (f64::from(i) + 0.5) * step;
        let mut v = 0.55 + if i % 2 == 0 { 0.0 } else { 0.4 };
        while v < h - 0.4 {
            b.poly(
                &[[a - 0.07, v], [a, v - 0.1], [a + 0.07, v], [a, v + 0.1]],
                mix(paper[1], CREAM, 0.6),
            );
            v += 0.8;
        }
    }
    // two gilt mirrors
    for (a, v) in [(-w + 0.62, h - 0.85), (w - 0.62, 0.8)] {
        b.disc([a, v], 0.36, INK);
        b.disc([a, v], 0.31, GOLD);
        b.disc([a, v], 0.21, [150.0, 200.0, 220.0]);
        b.poly(
            &[
                [a - 0.12, v - 0.08],
                [a + 0.02, v + 0.14],
                [a + 0.09, v + 0.12],
                [a - 0.05, v - 0.12],
            ],
            [235.0, 250.0, 255.0],
        );
    }
    // the braces of a stage flat, across the corners
    for (p, q) in [
        ([-w + 0.1, 0.9], [-w + 0.9, 0.1]),
        ([w - 0.1, h - 0.95], [w - 0.9, h - 0.15]),
    ] {
        b.bar(p, q, 0.24, INK);
        b.bar(p, q, 0.15, mix(WOOD, [255.0; 3], 0.2));
    }
    // the window's casing
    b.within(front);
    let mut out = b;
    frame_holes(&mut out);
    out
}

/// A pale casing round every hole that is not the board's own outline (the window).
fn frame_holes(b: &mut Art) {
    let copy = b.clone();
    let (a0, v0, a1, v1) = copy.extent();
    b.tint(|a, v, c| {
        for (da, dv) in [
            (0.13, 0.0),
            (-0.13, 0.0),
            (0.0, 0.13),
            (0.0, -0.13),
            (0.1, 0.1),
            (-0.1, 0.1),
            (0.1, -0.1),
            (-0.1, -0.1),
        ] {
            let (x, y) = (a + da, v + dv);
            if copy.at(x, y)[3] == 0 && x > a0 + 0.36 && x < a1 - 0.36 && y > v0 + 0.1 && y < v1 - 0.75 {
                return CREAM;
            }
        }
        c
    });
}

/// A shutter: slats in the house's colour. Its own frame: `a` from the hinge, `v` from its foot.
pub(super) fn shutter(col: V3) -> Art {
    let (w, h) = (HOLE_W, 2.0 * HOLE_H);
    let mut s = Art::new(0.0, 0.0, w, h);
    s.rect(0.0, 0.0, w, h, INK);
    s.rect(0.05, 0.05, w - 0.05, h - 0.05, col);
    let mut v = 0.2;
    while v < h - 0.2 {
        s.rect(0.16, v, w - 0.16, v + 0.1, scale(col, 0.6));
        v += 0.2;
    }
    s
}

/// How far from the middle a ragged hole's edge is at the angle `th`: the ball's own size, in splinters.
pub(super) fn ragged(th: f64, seed: u64) -> f64 {
    let n = 11.0;
    let x = (th / dmath::TAU).rem_euclid(1.0) * n;
    let (i, u) = (x.floor(), x.fract());
    let r = |j: f64| {
        let j = j.rem_euclid(n) as u64;
        let k = ((j * 7 + seed * 13 + 3) % 10) as f64 / 10.0;
        if j.is_multiple_of(2) {
            0.66 + 0.12 * k
        } else {
            0.92 + 0.26 * k
        }
    };
    r(i) + (r(i + 1.0) - r(i)) * u
}
