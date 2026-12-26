//! Bass Trombone, the stone guest: everything it brings is hewn of old grey stone, and it bows before it does it.

mod fist;
mod guest;
mod march;
mod wreath;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

/// Its marble in the light, its stone, that in the shade, what is cut deep into it, and black: black never lies on the night
/// floor without a pale rim. (Marble as white as it is burns out under the lamps and looks like paper: only edges have it.)
const MARBLE: V3 = [242.0, 239.0, 232.0];
const STONE: V3 = [176.0, 179.0, 188.0];
const SHADE: V3 = [126.0, 131.0, 148.0];
const SLATE: V3 = [74.0, 80.0, 98.0];
const BLACK: V3 = [34.0, 30.0, 48.0];
/// What grows on old stone.
const MOSS: V3 = [104.0, 146.0, 78.0];

/// A block hewn of stone in the colour `col`: its face with these corners (convex), and round it an edge `bevel` wide that is
/// pale where it looks up to the light and dark where it looks down.
fn hewn(t: &mut Tool, pts: &[P3], bevel: f64, col: V3) {
    // (what the camera sees of a point: right, and up the screen)
    let seen = |p: P3| (p.0, std::f64::consts::FRAC_1_SQRT_2 * (p.2 - p.1));
    let n = pts.len() as f64;
    // (what lies under the flat faces casts its shadow)
    t.side(pts, col);
    let mid = pts
        .iter()
        .fold((0.0, 0.0, 0.0), |m, p| moved(m, (p.0 / n, p.1 / n, p.2 / n)));
    let inner: Vec<P3> = pts
        .iter()
        .map(|&p| {
            let (a, b) = (seen(p), seen(mid));
            between(p, mid, (bevel / dist(a, b).max(0.1)).min(0.8))
        })
        .collect();
    for (i, &p) in pts.iter().enumerate() {
        let j = (i + 1) % pts.len();
        let ((ax, ay), (bx, by), (mx, my)) = (seen(p), seen(pts[j]), seen(mid));
        let long = dist((ax, ay), (bx, by)).max(0.1);
        let (nx, ny) = ((by - ay) / long, (ax - bx) / long);
        let out = if nx * (0.5 * (ax + bx) - mx) + ny * (0.5 * (ay + by) - my) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let light = out * (0.9 * ny - 0.42 * nx);
        let edge = if light > 0.0 {
            mix(col, MARBLE, 0.95 * light)
        } else {
            mix(col, SLATE, -0.85 * light)
        };
        t.side(&[p, pts[j], inner[j], inner[i]], edge).flat();
    }
    t.side(&inner, col).flat();
}

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => wreath::condolences(fx, s, p, b),
        Slot::Lv2 => fist::paper_beats_rock(fx, s, p, b),
        Slot::Lv3 => march::funeral_march(fx, s, p, b),
        Slot::Low => guest::slab(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "wreath" => wreath::lies(fx, s, it, b),
        "coffin" => march::waits(fx, s, it, b),
        "guest" => guest::stands(fx, s, it, b),
        _ => {}
    }
}

/// It bows to the one it is about to bury.
fn bow(s: &Scene, p: &Played, b: f64) -> Body {
    let Some(foe) = p.foe() else { return Body::SAME };
    let side = if s.foot(foe).0 >= s.foot(p.who).0 { 1.0 } else { -1.0 };
    let k = eo(seg(b, -3.9, -3.55)) * (1.0 - seg(b, -3.2, -2.9));
    Body {
        roll: 30.0 * side * k,
        squash: (1.0 + 0.05 * k, 1.0 - 0.08 * k),
        ..Body::SAME
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return bow(s, p, b);
    }
    match p.slot {
        Slot::Ability => wreath::body(s, p, b, who),
        Slot::Lv2 => fist::body(s, p, b, who),
        Slot::Lv3 => march::body(s, p, b, who),
        Slot::Low => guest::body(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "wreath" => wreath::held(s, it, b, who),
        "coffin" => march::held(s, it, b, who),
        "guest" => guest::held(s, it, b, who),
        _ => Body::SAME,
    }
}
