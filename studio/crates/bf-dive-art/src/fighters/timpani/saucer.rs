//! The saucer the Timpani is: a flying kettledrum of copper, its own ball the dome on the drumskin, amber lamps round the
//! steel rim, two mallets for aerials, and a mint green light out of the hatch below.

use bf_picture::dive::air::Panes;

use super::super::prelude::*;

pub const COPPER: V3 = [234.0, 122.0, 48.0];
pub const COPPER_LIT: V3 = [255.0, 184.0, 104.0];
pub const COPPER_DARK: V3 = [158.0, 66.0, 42.0];
pub const STEEL: V3 = [184.0, 194.0, 216.0];
pub const STEEL_DARK: V3 = [116.0, 122.0, 152.0];
pub const DRUMSKIN: V3 = [253.0, 241.0, 208.0];
pub const AMBER: V3 = [255.0, 186.0, 32.0];
pub const MINT: V3 = [112.0, 250.0, 184.0];
pub const FELT: V3 = [252.0, 248.0, 240.0];
pub const STICK: V3 = [212.0, 152.0, 84.0];

/// How far below the middle of its ball the hatch is, on the page.
const HATCH: f64 = 98.0;

/// The hatch of the saucer whose ball has its middle at `at`, and that leans by `lean`.
pub fn hatch(at: P3, lean: f64) -> P3 {
    Place::facing(at, lean).point((0.0, -HATCH))
}

/// How it looks just now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// How much of the hull is out: 0 to 1, and more while it springs.
    pub out: f64,
    /// How far it leans to the right, radians.
    pub lean: f64,
    /// How much light comes out of its hatch, 0 to 1.
    pub open: f64,
    /// How far somebody in there kicks its belly out, 0 to 1, and on which side (-1 left, 1 right).
    pub kick: (f64, f64),
    /// How much of its two mallets is gone elsewhere, 0 to 1.
    pub bare: f64,
}

/// Where the mallets of the saucer at `at` that leans by `lean` stick in it.
pub fn roots(at: P3, lean: f64) -> [P3; 2] {
    [-1.0, 1.0].map(|side| Place::facing(at, lean).point((20.0 * side, 40.0)))
}

/// The saucer round the ball at `at`. Its lamps run with the beats `b`.
pub fn saucer(fx: &mut Fx, at: P3, look: Look, b: f64) {
    let Look {
        out: k,
        lean,
        open,
        kick,
        bare,
    } = look;
    if k < 0.06 {
        return;
    }
    let rim = |a: f64, r: f64| (r * dmath::cos(a), -16.0 + 0.33 * r * dmath::sin(a));
    let bowl = |k: f64, down: f64| -> Vec<(f64, f64)> {
        let at = |i: u32| {
            let a = dmath::PI * (1.0 + f64::from(i) / 20.0);
            let off = (a - (1.5 + 0.24 * kick.1) * dmath::PI) / 0.34;
            let far = 1.0 + 0.42 * kick.0 * dmath::exp(-off * off);
            (far * k * 80.0 * dmath::cos(a), -18.0 + far * down * dmath::sin(a))
        };
        (0..=20).map(at).collect()
    };
    // everything behind the ball: the aerials, the kettle, the rim and the skin (as far behind as if it stood on the floor, so
    // that whoever hangs below it is before it)
    let mut hull = Tool::sized(Place::facing(behind(at, 0.5 * at.2), lean), k);
    for side in [-1.0, 1.0].into_iter().filter(|_| bare < 0.02) {
        let sway = 5.0 * wave(0.5 * b + 0.1 * side);
        hull.taper(
            &[(14.0 * side, 26.0), (24.0 * side, 52.0), (40.0 * side + sway, 76.0)],
            4.6,
            4.0,
            STICK,
        )
        .dot((42.0 * side + sway, 80.0), 13.0, FELT);
    }
    hull.slab(&bowl(1.0, 82.0), COPPER_DARK)
        .slab(&bowl(0.97, 69.0), COPPER)
        .slab(
            &[
                (-72.0, -34.0),
                (-62.0, -56.0),
                (-36.0, -73.0),
                (-40.0, -60.0),
                (-54.0, -42.0),
            ],
            COPPER_LIT,
        );
    // the dark hatch, with the light in it
    hull.oval((0.0, -HATCH + 4.0), 27.0, 8.0, mix(INK, MINT, open.clamp(0.0, 1.0)));
    // the lugs that hold the skin
    for a in [1.2, 1.8] {
        let (x, y) = rim(a * dmath::PI, 84.0);
        hull.rod((x, y - 4.0), (0.9 * x, y - 25.0), 4.6, STEEL_DARK).metal();
    }
    let ring = |r: f64| -> Vec<(f64, f64)> { (0..24).map(|i| rim(f64::from(i) * dmath::TAU / 24.0, r)).collect() };
    let raised = |r: f64, by: f64| -> Vec<(f64, f64)> { ring(r).iter().map(|p| (p.0, p.1 + by)).collect() };
    hull.slab(&ring(89.0), STEEL_DARK)
        .slab(&raised(86.0, 5.0), STEEL)
        .slab(&raised(73.0, 4.0), DRUMSKIN);
    let lamp = |i: u32| {
        let a = (f64::from(i) + 0.5) * dmath::TAU / 8.0;
        let ((x, y), run) = (rim(a, 87.0), 0.5 + 0.5 * dmath::cos(a - dmath::PI * b));
        // (they run round and round, each of them bright for a moment)
        (dmath::sin(a), (x, y + 9.0), run * run)
    };
    let light = |tool: &mut Tool, p: (f64, f64), on: f64| {
        tool.dot(p, 9.5, mix([214.0, 128.0, 16.0], [255.0, 238.0, 130.0], on));
    };
    for (_, p, on) in (0..8).map(lamp).filter(|l| l.0 > 0.0) {
        light(&mut hull, p, on);
    }
    fx.tool(hull);
    let mut front = Tool::sized(Place::facing(behind(at, -46.0), lean), k);
    for (_, p, on) in (0..8).map(lamp).filter(|l| l.0 <= 0.0) {
        light(&mut front, p, on);
    }
    fx.tool(front);
    let place = Place::facing(at, lean);
    for (_, p, on) in (0..8).map(lamp) {
        fx.glow(place.point((k * p.0, k * p.1)), 24.0, AMBER, 0.5 * on * k);
    }
    if open > 0.0 {
        fx.glow(hatch(at, lean), 34.0, MINT, 0.7 * open);
    }
}

/// The light out of the hatch of the saucer at `at` that leans by `lean`: a cone down to a round of the floor at `to`, `r` in
/// radius, `a` strong, with rings that rise in it. Whoever hangs in it with its middle `high` over the floor is in the middle
/// of the light.
#[allow(clippy::too_many_arguments)]
pub fn light(fx: &mut Fx, at: P3, lean: f64, to: (f64, f64), r: f64, high: f64, a: f64, b: f64) {
    if a <= 0.0 {
        return;
    }
    let (from, page) = (hatch(at, lean), Place::facing(at, lean));
    let cone = |r: f64, top: f64| -> Vec<P3> {
        let floor = |i: u32| up(polar(to, dmath::PI * (1.0 - f64::from(i) / 10.0), r), 1.0);
        let mut pts = vec![page.point((-top, -HATCH))];
        pts.extend((0..=10).map(floor));
        pts.push(page.point((top, -HATCH)));
        pts
    };
    let mut panes = |at: P3, panes: Vec<(Vec<P3>, V3, f64)>, glint: f64| {
        let edge = Vec::new();
        fx.panes(at, Panes { edge, panes, glint });
    };
    let back = vec![
        (cone(r, 25.0), MINT, 0.5 * a),
        (cone(0.66 * r, 15.0), mix(MINT, WHITE, 0.55), 0.45 * a),
    ];
    panes(up((to.0, to.1 - 40.0), 20.0), back, 0.9);
    panes(
        up((to.0, to.1 + 40.0), high.max(84.0) + 10.0),
        vec![(cone(r, 25.0), MINT, 0.2 * a)],
        0.0,
    );
    for i in 0..3 {
        let u = (0.7 * b + f64::from(i) / 3.0).rem_euclid(1.0);
        let (x, y, h) = between(up(to, 4.0), from, u);
        let on = a * (1.0 - u) * seg(u, 0.0, 0.15);
        fx.arc3(
            (x, y, h),
            lerp(r, 25.0, u),
            0.1,
            dmath::PI - 0.1,
            9.0,
            mix(MINT, WHITE, 0.5),
            0.9 * on,
        );
    }
    if fx.over_boards(to) {
        let mut pen = fx.floor();
        pen.disc(to, r, mix(MINT, WHITE, 0.25), 0.55 * a);
        pen.ring(to, r, 6.0, mix(MINT, WHITE, 0.6), 0.9 * a);
        fx.light().disc(to, r, MINT, 0.4 * a);
    }
    fx.lit(up(to, 90.0), MINT, 1.3 * a, 1.6 * r);
}
