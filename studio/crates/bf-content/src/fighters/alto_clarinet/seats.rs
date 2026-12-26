//! ALTO CLARINET's seats as models ([`super::mesh`]): a steel folding chair that folds either way, an office chair on
//! castors, a recliner with a footrest, a sofa somebody can get lost in, and the small things that come with them. Every
//! model stands on the floor at its own origin (y up), faces +z, and is a ball's size: the balls are 1.2 across.

use bf_core::dmath;
use bf_picture::camera::V3;

use super::mesh::{Kind, Mesh, add, cross, mul, sub, unit};

/// Club leather, and the steel's lacquer.
pub const LEATHER: V3 = [38.0, 128.0, 92.0];
const LIT: V3 = [50.0, 146.0, 106.0];
const SHADE: V3 = [26.0, 96.0, 70.0];
/// Brass: studs, tags.
pub const BRASS: V3 = [236.0, 186.0, 84.0];
/// Piping, stencils.
pub const CREAM: V3 = [244.0, 236.0, 208.0];
const STEEL: V3 = [255.0, 255.0, 255.0];
const RUBBER: V3 = [34.0, 32.0, 44.0];
const WOOD: V3 = [112.0, 70.0, 44.0];

/// How high a ball's bottom is when it sits on each seat (folding, office, recliner, sofa).
pub const SEAT_H: [f64; 4] = [1.05, 0.94, 0.70, 0.70];
/// The middle of each seat, for turning it about.
pub const MID: [V3; 4] = [[0.0, 1.0, 0.0], [0.0, 0.95, 0.0], [0.0, 0.72, 0.0], [0.0, 0.72, 0.0]];
/// How tall the folding chair is when it is folded flat.
pub const TALL: f64 = 2.05;

/// How a folding chair stands: `shut` 0 open to 1 folded flat; `trap`: the seat folds up against the back (on whoever
/// sits there) instead of down along the legs; `dents` in its back, 0 to 3; `bulge` 0 to 1: somebody is shut in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Folding {
    pub shut: f64,
    pub trap: bool,
    pub dents: u8,
    pub bulge: f64,
}

/// The steel folding chair: a bent chrome tube, a lacquered back with a hand hole, a seat on a hinge, crossed back legs.
pub fn folding(f: Folding) -> Mesh {
    let mut m = Mesh::new();
    let (tall, hw, r) = (2.12, 0.5, 0.062);
    let shut = f.shut.clamp(0.0, 1.0);
    let open = 1.0 - shut;
    let a = 31.0 * open * dmath::PI / 180.0;
    let up = [0.0, dmath::cos(a), -dmath::sin(a)];
    let nz = [0.0, dmath::sin(a), dmath::cos(a)];
    let foot = [0.0, 0.06, 0.52 * open];
    let at = |s: f64, x: f64| add(add(foot, mul(up, s)), [x, 0.0, 0.0]);
    // the main tube, up one side, over the top, down the other
    let bend = 0.2;
    let mut pts = vec![at(0.0, -hw)];
    for k in 0..5 {
        let t = dmath::PI / 2.0 * f64::from(k) / 4.0;
        pts.push(at(
            tall - bend + bend * dmath::sin(t),
            -hw + bend - bend * dmath::cos(t),
        ));
    }
    for k in 0..5 {
        let t = dmath::PI / 2.0 * f64::from(4 - k) / 4.0;
        pts.push(at(tall - bend + bend * dmath::sin(t), hw - bend + bend * dmath::cos(t)));
    }
    pts.push(at(0.0, hw));
    m.tube(&pts, r, STEEL, Kind::Chrome, 6);
    for x in [-hw, hw] {
        m.tube(&[at(0.11, x), at(-0.03, x)], r * 1.45, RUBBER, Kind::Flat, 6);
    }
    m.tube(&[at(0.36, -hw), at(0.36, hw)], r * 0.7, STEEL, Kind::Chrome, 5);
    // the back: three slabs, a little hollow, a hand hole in the middle one, a cream stripe across
    for (x0, x1, z0, z1) in [
        (-hw + 0.05, -0.17, 0.03, -0.03),
        (-0.17, 0.17, -0.03, -0.03),
        (0.17, hw - 0.05, -0.03, 0.03),
    ] {
        let c = add(
            add(at(1.70, 0.0), [0.5 * (x0 + x1), 0.0, 0.0]),
            mul(nz, 0.5 * (z0 + z1) + 0.02),
        );
        let dx = add([0.5 * (x1 - x0), 0.0, 0.0], mul(nz, 0.5 * (z1 - z0)));
        let slab = |m: &mut Mesh, s: f64, h: f64| {
            m.block(add(c, mul(up, s)), dx, mul(up, h), mul(nz, 0.03), LEATHER, Kind::Gloss);
        };
        if z0 == z1 {
            slab(&mut m, 0.165, 0.065);
            slab(&mut m, -0.09, 0.14);
        } else {
            slab(&mut m, 0.0, 0.23);
        }
        m.block(
            add(c, add(mul(up, -0.165), mul(nz, 0.0))),
            dx,
            mul(up, 0.025),
            mul(nz, 0.034),
            CREAM,
            Kind::Flat,
        );
    }
    // the dents somebody left in it, pushed out of its back
    for i in 0..f.dents.min(3) {
        let (x, s, rr) = [(0.02, 1.70, 0.27), (-0.28, 1.62, 0.17), (0.27, 1.80, 0.16)][usize::from(i)];
        m.dome(
            add(at(s, x), mul(nz, -0.01)),
            mul(nz, -1.0),
            rr,
            0.55,
            SHADE,
            Kind::Gloss,
            9,
        );
    }
    // the seat, on its hinge at the frame: level when open, down along the legs (or up against the back) when shut
    let piv = at(1.10, 0.0);
    let level = [0.0, 0.05, 1.0];
    let to = if f.trap { up } else { mul(up, -1.0) };
    let sd = unit(add(mul(level, open), mul(to, shut)));
    let mut sn = unit(cross(sd, [1.0, 0.0, 0.0]));
    if f.trap {
        // its top is what faces the back when it is folded up
        if sn[1] < 0.0 || (sn[1].abs() < 0.2 && sn[2] > 0.0) {
            sn = mul(sn, -1.0);
        }
    } else if sn[1] < 0.0 && shut < 0.98 {
        sn = mul(sn, -1.0);
    }
    let sl = 0.98;
    let gap = if f.trap { 0.13 + 0.16 * f.bulge } else { 0.10 };
    let hinge = add(piv, mul(nz, gap * shut));
    let c = add(hinge, mul(sd, sl / 2.0));
    m.block(
        c,
        [hw - 0.08, 0.0, 0.0],
        mul(sd, sl / 2.0),
        mul(sn, 0.05),
        LEATHER,
        Kind::Gloss,
    );
    m.block(
        add(c, mul(sn, 0.05)),
        [hw - 0.2, 0.0, 0.0],
        mul(sd, sl / 2.0 - 0.11),
        mul(sn, 0.012),
        LIT,
        Kind::Gloss,
    );
    if f.bulge > 0.02 {
        // the shape of whoever is in there
        let o = add(c, mul(sn, -0.05));
        m.dome(o, mul(sn, -1.0), 0.42, 0.9 * f.bulge, LEATHER, Kind::Gloss, 12);
        m.dome(
            add(at(1.62, 0.0), mul(nz, -0.02)),
            mul(nz, -1.0),
            0.42,
            0.7 * f.bulge,
            LEATHER,
            Kind::Gloss,
            12,
        );
    }
    // the back legs, from under the seat down behind; folded they lie along the frame
    let q0 = at(0.62, 0.0);
    let lo = unit([0.0, -0.80, -0.72]);
    let d = unit(add(mul(lo, open), mul(up, -shut)));
    for x in [-hw + 0.10, hw - 0.10] {
        let e = add(q0, [x, 0.0, 0.0]);
        let ln = ((e[1] - 0.06) / (-d[1]).max(0.2)).min(1.2);
        m.tube(
            &[add(e, mul(d, -0.42)), add(e, mul(d, ln))],
            r * 0.85,
            STEEL,
            Kind::Chrome,
            6,
        );
        m.tube(
            &[add(e, mul(d, ln - 0.10)), add(e, mul(d, ln + 0.03))],
            r * 1.4,
            RUBBER,
            Kind::Flat,
            6,
        );
        m.block(
            e,
            [0.03, 0.0, 0.0],
            [0.0, 0.05, 0.0],
            [0.0, 0.0, 0.05],
            BRASS,
            Kind::Chrome,
        );
    }
    let e = add(q0, mul(d, 0.38));
    m.tube(
        &[add(e, [-hw + 0.10, 0.0, 0.0]), add(e, [hw - 0.10, 0.0, 0.0])],
        r * 0.7,
        STEEL,
        Kind::Chrome,
        5,
    );
    m
}

/// The office chair: a star of five chrome legs on castors (turned `castors` degrees), a gas spring, a seat turned
/// `spin` degrees on it, a ribbed back, two arms.
pub fn office(spin: f64, castors: f64) -> Mesh {
    let mut m = Mesh::new();
    for k in 0..5 {
        let a = dmath::TAU * f64::from(k) / 5.0 + dmath::PI / 2.0 + castors * dmath::PI / 180.0;
        let e = [0.62 * dmath::cos(a), 0.17, 0.62 * dmath::sin(a)];
        m.tube(&[[0.0, 0.26, 0.0], e], 0.065, STEEL, Kind::Chrome, 5);
        m.brick(add(e, [0.0, -0.09, 0.0]), [0.12, 0.16, 0.16], RUBBER, Kind::Flat);
    }
    m.tube(
        &[[0.0, 0.2, 0.0], [0.0, 0.74, 0.0]],
        0.08,
        [170.0, 180.0, 196.0],
        Kind::Chrome,
        6,
    );
    let mut top = Mesh::new();
    top.cushion(
        [0.0, 0.84, 0.05],
        [0.56, 0.0, 0.0],
        [0.0, 0.12, 0.0],
        [0.0, 0.0, 0.52],
        0.06,
        LEATHER,
    );
    top.brick([0.0, 0.965, 0.05], [0.86, 0.02, 0.8], LIT, Kind::Gloss);
    top.tube(&[[0.0, 0.8, -0.42], [0.0, 1.15, -0.62]], 0.07, STEEL, Kind::Chrome, 5);
    let t: f64 = -12.0 * dmath::PI / 180.0;
    let up = [0.0, dmath::cos(t), dmath::sin(t)];
    let nz = cross([1.0, 0.0, 0.0], up);
    let c = [0.0, 1.52, -0.66];
    top.cushion(c, [0.50, 0.0, 0.0], mul(up, 0.52), mul(nz, 0.10), 0.07, LEATHER);
    for s in [-0.24, 0.0, 0.24] {
        top.block(
            add(add(c, mul(up, s)), mul(nz, 0.105)),
            [0.40, 0.0, 0.0],
            mul(up, 0.022),
            mul(nz, 0.01),
            SHADE,
            Kind::Flat,
        );
    }
    for x in [-0.6, 0.6] {
        top.tube(
            &[[x * 0.85, 0.80, -0.1], [x, 1.18, -0.15]],
            0.045,
            STEEL,
            Kind::Chrome,
            5,
        );
        top.brick([x, 1.2, 0.05], [0.15, 0.09, 0.64], RUBBER, Kind::Gloss);
    }
    let turn = super::mesh::Turn::about([0.0, 1.0, 0.0], spin);
    m.join(top.turned(turn));
    m
}

/// One padded arm of a club chair: a slab with a round top, a brass stud line down its front.
fn arm(m: &mut Mesh, x: f64, d: f64) {
    m.block(
        [x, 0.56, 0.05],
        [0.15, 0.0, 0.0],
        [0.0, 0.38, 0.0],
        [0.0, 0.0, d],
        SHADE,
        Kind::Gloss,
    );
    m.tube(
        &[[x, 0.95, -d + 0.08], [x, 0.95, d + 0.09]],
        0.20,
        LEATHER,
        Kind::Gloss,
        8,
    );
    // the scroll at the front, a stud in its middle, studs down the slab
    m.tube(&[[x, 0.95, d + 0.08], [x, 0.95, d + 0.11]], 0.13, LIT, Kind::Gloss, 8);
    m.brick([x, 0.95, d + 0.12], [0.07, 0.07, 0.03], BRASS, Kind::Flat);
    for y in [0.66, 0.50, 0.34] {
        m.brick([x, y, d + 0.055], [0.055, 0.055, 0.02], BRASS, Kind::Flat);
    }
}

/// A back cushion with cream piping round it and four buttons, `w` wide, standing at `c` and leaning back `lean`
/// degrees about its foot.
fn back(m: &mut Mesh, c: V3, w: f64, lean: f64) {
    let t = -lean * dmath::PI / 180.0;
    let up = [0.0, dmath::cos(t), dmath::sin(t)];
    let nz = cross([1.0, 0.0, 0.0], up);
    let mid = add(c, mul(up, 0.48));
    m.cushion(mid, [w / 2.0, 0.0, 0.0], mul(up, 0.48), mul(nz, 0.15), 0.08, LEATHER);
    m.block(
        add(mid, mul(nz, 0.152)),
        [w / 2.0 - 0.09, 0.0, 0.0],
        mul(up, 0.39),
        mul(nz, 0.012),
        LIT,
        Kind::Gloss,
    );
    m.block(
        add(mid, add(mul(nz, 0.10), mul(up, 0.455))),
        [w / 2.0 - 0.03, 0.0, 0.0],
        mul(up, 0.022),
        mul(nz, 0.06),
        CREAM,
        Kind::Flat,
    );
    for bx in [-0.21, 0.21] {
        for by in [-0.13, 0.17] {
            m.block(
                add(mid, add(add(mul(nz, 0.17), mul(up, by)), [bx * w / 0.9, 0.0, 0.0])),
                [0.032, 0.0, 0.0],
                mul(up, 0.032),
                mul(nz, 0.012),
                BRASS,
                Kind::Flat,
            );
        }
    }
}

/// The recliner: a club chair whose back lies down and whose footrest swings up and out, each 0 to 1.
pub fn recliner(lie: f64, foot: f64) -> Mesh {
    let mut m = Mesh::new();
    let (hw, d) = (0.98, 0.62);
    m.brick([0.0, 0.26, 0.0], [2.0 * hw - 0.1, 0.32, 2.0 * d], SHADE, Kind::Matte);
    for x in [-hw + 0.16, hw - 0.16] {
        arm(&mut m, x, d);
        for z in [-0.45, 0.45] {
            m.tube(&[[x, 0.12, z], [x, 0.0, z]], 0.07, WOOD, Kind::Matte, 5);
        }
    }
    let iw = 2.0 * hw - 0.64;
    m.cushion(
        [0.0, 0.58, 0.12 + 0.08 * lie],
        [iw / 2.0, 0.0, 0.0],
        [0.0, 0.13, 0.0],
        [0.0, 0.0, 0.54],
        0.06,
        LIT,
    );
    m.brick(
        [0.0, 0.60, 0.665 + 0.08 * lie],
        [iw - 0.06, 0.03, 0.02],
        CREAM,
        Kind::Flat,
    );
    back(&mut m, [0.0, 0.62, -0.42], iw + 0.06, 12.0 + 48.0 * lie);
    // the footrest: hangs under the seat's front, swings up on two chrome arms
    let a = (-80.0 + 84.0 * foot) * dmath::PI / 180.0;
    let dir = [0.0, dmath::sin(a), dmath::cos(a)];
    let n = cross(dir, [1.0, 0.0, 0.0]);
    let root = [0.0, 0.46, 0.70];
    let reach = 0.10 + 0.52 * foot;
    let c = add(root, mul(dir, reach + 0.20));
    for x in [-0.34, 0.34] {
        m.tube(
            &[
                add(root, [x, 0.0, -0.1]),
                add(add(root, mul(dir, reach)), [x, 0.0, 0.0]),
            ],
            0.045,
            STEEL,
            Kind::Chrome,
            5,
        );
    }
    m.cushion(c, [iw / 2.0, 0.0, 0.0], mul(dir, 0.24), mul(n, 0.09), 0.05, LEATHER);
    m.block(
        add(c, mul(n, 0.092)),
        [iw / 2.0 - 0.1, 0.0, 0.0],
        mul(dir, 0.16),
        mul(n, 0.01),
        LIT,
        Kind::Gloss,
    );
    m
}

/// How the sofa stands: `lump` is where somebody is inside it, from one armrest (-1) to the other (1), and how high
/// they push the cushions up (0: nobody); `part` 0 to 1: how far the cushions gape where they went in; `jolt`: how far
/// the armrest at the end `out` (1 or -1) is thrown open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sofa {
    pub lump: Option<(f64, f64)>,
    pub gape: f64,
    pub jolt: f64,
    pub out: f64,
}

/// Half the sofa's width.
pub const SOFA_HW: f64 = 1.5;

/// The sofa: three seats, buttoned, brass studs down its arms.
pub fn sofa(s: Sofa) -> Mesh {
    let mut m = Mesh::new();
    let (hw, d) = (SOFA_HW, 0.62);
    m.brick([0.0, 0.26, 0.0], [2.0 * hw - 0.1, 0.32, 2.0 * d], SHADE, Kind::Matte);
    m.brick([0.0, 0.80, -d + 0.05], [2.0 * hw - 0.3, 1.24, 0.22], SHADE, Kind::Matte);
    for sx in [-1.0, 1.0] {
        let x = sx * (hw - 0.16);
        let mut a = Mesh::new();
        arm(&mut a, 0.0, d);
        // thrown open: it swings out about its foot
        let open = if sx * s.out > 0.0 { s.jolt } else { 0.0 };
        let t = super::mesh::Turn::about([0.0, 0.0, 1.0], -sx * 38.0 * open);
        m.join(a.turned_about(t, [0.0, 0.2, 0.0]).moved([x, 0.0, 0.0]));
        for z in [-0.45, 0.45] {
            m.tube(&[[x, 0.12, z], [x, 0.0, z]], 0.07, WOOD, Kind::Matte, 5);
        }
    }
    let iw = 2.0 * hw - 0.64;
    let cw = iw / 3.0;
    for i in 0..3 {
        let x = -iw / 2.0 + cw * (f64::from(i) + 0.5);
        // a cushion rides up over the lump, tilted by the side it is on
        let (mut lift, mut tilt) = (0.0, 0.0);
        if let Some((at, high)) = s.lump {
            let q = (x - at * iw / 2.0 * 0.72) / cw;
            let near = (1.0 - q * q * 0.9).max(0.0);
            lift = 0.50 * high * near;
            tilt = -20.0 * high * q.clamp(-1.0, 1.0) * near.sqrt();
        }
        let a = tilt * dmath::PI / 180.0;
        let ax = [dmath::cos(a), dmath::sin(a), 0.0];
        let ay = [-dmath::sin(a), dmath::cos(a), 0.0];
        // parted cushions make room for whoever goes down between them
        let side = if s.gape > 0.0 && i != 1 {
            f64::from(i - 1) * 0.14 * s.gape
        } else {
            0.0
        };
        let w = cw / 2.0 - 0.015 - if i == 1 { 0.10 * s.gape } else { 0.0 };
        let c = [x + side, 0.58 + lift, 0.12];
        m.cushion(c, mul(ax, w), mul(ay, 0.13), [0.0, 0.0, 0.53], 0.06, LIT);
        m.block(
            add(c, [0.0, 0.02, 0.535]),
            mul(ax, w - 0.05),
            mul(ay, 0.016),
            [0.0, 0.0, 0.012],
            CREAM,
            Kind::Flat,
        );
        back(&mut m, [x, 0.62, -0.42], cw - 0.02, 13.0);
    }
    // and the cover stands up over their head
    if let Some((at, high)) = s.lump
        && high > 0.05
    {
        let c = [at * iw / 2.0 * 0.72, 0.62 + 0.38 * high, 0.14];
        m.dome(
            c,
            [0.0, 1.0, 0.0],
            0.50,
            1.25 * high,
            [64.0, 166.0, 122.0],
            Kind::Gloss,
            10,
        );
    }
    m
}

/// A coin, the TV remote, a lost sock: what comes out of a sofa.
pub fn coin() -> Mesh {
    let mut m = Mesh::new();
    m.tube(&[[0.0, 0.0, -0.02], [0.0, 0.0, 0.02]], 0.11, BRASS, Kind::Chrome, 9);
    m
}

pub fn remote() -> Mesh {
    let mut m = Mesh::new();
    m.brick([0.0; 3], [0.18, 0.07, 0.52], [44.0, 44.0, 58.0], Kind::Gloss);
    m.brick([0.0, 0.04, -0.19], [0.06, 0.02, 0.06], [226.0, 60.0, 60.0], Kind::Flat);
    for i in 0..6 {
        let (x, z) = (f64::from(i % 2) * 0.08 - 0.04, f64::from(i / 2) * 0.1 - 0.08);
        m.brick([x, 0.04, z], [0.045, 0.02, 0.05], CREAM, Kind::Flat);
    }
    m
}

/// A gym shoe, its toe toward +z.
pub fn shoe() -> Mesh {
    let mut m = Mesh::new();
    m.brick([0.0, 0.05, 0.05], [0.42, 0.10, 1.0], CREAM, Kind::Matte);
    m.cushion(
        [0.0, 0.20, 0.24],
        [0.19, 0.0, 0.0],
        [0.0, 0.12, 0.0],
        [0.0, 0.0, 0.30],
        0.05,
        LEATHER,
    );
    m.brick([0.0, 0.16, 0.50], [0.38, 0.16, 0.12], CREAM, Kind::Matte);
    m.cushion(
        [0.0, 0.30, -0.22],
        [0.18, 0.0, 0.0],
        [0.0, 0.24, 0.0],
        [0.0, 0.0, 0.22],
        0.05,
        LEATHER,
    );
    for z in [0.10, 0.22, 0.34] {
        m.brick([0.0, 0.33, z], [0.26, 0.02, 0.04], CREAM, Kind::Flat);
    }
    m.brick(
        [0.0, 0.57, -0.22],
        [0.30, 0.16, 0.36],
        [236.0, 236.0, 240.0],
        Kind::Matte,
    );
    m
}

/// Letters of the game's font as raised tiles on a flat of a model: `s` centred at `c`, its rows down along `-up`, its
/// columns along `right`, each dot `dot` wide.
pub fn letters(m: &mut Mesh, s: &str, c: V3, right: V3, up: V3, dot: f64, col: V3) {
    let n = s.chars().count() as f64;
    let out = unit(cross(right, up));
    let half = dot * 0.5;
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = bf_picture::font::glyph(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            // runs of dots in a row are one tile
            let mut x = 0;
            while x < 5 {
                if !row[x] {
                    x += 1;
                    continue;
                }
                let x0 = x;
                while x < 5 && row[x] {
                    x += 1;
                }
                let u0 = (i as f64 * 6.0 + x0 as f64 - (6.0 * n - 1.0) / 2.0) * dot;
                let u1 = (i as f64 * 6.0 + x as f64 - (6.0 * n - 1.0) / 2.0) * dot;
                let v = (3.0 - gy as f64) * dot;
                let mid = add(add(c, mul(right, (u0 + u1) / 2.0)), add(mul(up, v), mul(out, 0.01)));
                let (a, b) = (mul(right, (u1 - u0) / 2.0), mul(up, half));
                m.face(
                    &[
                        add(add(mid, a), b),
                        add(sub(mid, a), b),
                        sub(sub(mid, a), b),
                        add(mid, sub(a, b)),
                    ],
                    col,
                    Kind::Flat,
                    true,
                );
            }
        }
    }
}

/// Where the middle of a folding chair's back is, its way up and the way it faces, as `shut` as it is: for a stencil on
/// it.
pub fn back_of(shut: f64) -> (V3, V3, V3) {
    let open = 1.0 - shut.clamp(0.0, 1.0);
    let a = 31.0 * open * dmath::PI / 180.0;
    let up = [0.0, dmath::cos(a), -dmath::sin(a)];
    let nz = [0.0, dmath::sin(a), dmath::cos(a)];
    (add([0.0, 0.06, 0.52 * open], mul(up, 1.70)), up, nz)
}

/// The open folding chair as lines, for a chair that is not there: its frame, its seat, its back legs.
pub fn outline() -> Vec<Vec<V3>> {
    let (c, up, _) = back_of(0.0);
    let at = |s: f64, x: f64| add(add(c, mul(up, s - 1.70)), [x, 0.0, 0.0]);
    let (hw, piv) = (0.5, at(1.10, 0.0)[2]);
    let y = at(1.10, 0.0)[1];
    let leg = |x: f64| {
        vec![
            at(0.95, x),
            [x, 0.05, at(0.95, 0.0)[2] - 0.72 * at(0.95, 0.0)[1] / 0.80],
        ]
    };
    vec![
        vec![at(0.0, -hw), at(2.12, -hw), at(2.12, hw), at(0.0, hw)],
        vec![at(1.45, -hw), at(1.45, hw)],
        vec![
            [-hw, y, piv],
            [-hw, y + 0.05, piv + 0.98],
            [hw, y + 0.05, piv + 0.98],
            [hw, y, piv],
        ],
        leg(-hw + 0.1),
        leg(hw - 0.1),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighters::alto_clarinet::mesh::len;

    #[test]
    fn every_seat_stands_on_the_floor_and_is_a_balls_size() {
        let open = folding(Folding::default());
        let flat = folding(Folding {
            shut: 1.0,
            ..Folding::default()
        });
        for (name, m, wide) in [
            ("folding", &open, 1.3),
            ("flat", &flat, 1.3),
            ("office", &office(30.0, 10.0), 1.8),
            ("recliner", &recliner(0.0, 0.0), 2.1),
            ("lying", &recliner(1.0, 1.0), 2.1),
            ("sofa", &sofa(Sofa::default()), 3.2),
        ] {
            let low = m.corners().fold(f64::INFINITY, |a, p| a.min(p[1]));
            let high = m.corners().fold(0.0, |a: f64, p| a.max(p[1]));
            let side = m.corners().fold(0.0, |a: f64, p| a.max(p[0].abs()));
            assert!((-0.12..0.15).contains(&low), "{name} stands at {low}");
            assert!((1.0..2.4).contains(&high), "{name} is {high} tall");
            assert!(2.0 * side < wide, "{name} is {side} wide each way");
            assert!(m.sides() < 700, "{name}: {}", m.sides());
        }
        // folded flat it is thin
        let deep = flat.corners().fold(0.0, |a: f64, p| a.max(p[2].abs()));
        assert!(deep < 0.3, "{deep}");
        assert!(len(back_of(0.0).2) > 0.99);
    }
}
