//! SNOW GLOBE: tink, and the picture zooms out: all of the stage stands in a snow globe. It is shaken.
//!
//! The little stage is the real one: its boards as one [`Plate`], small and near the camera, with the real balls on it. A table and a
//! night stand between it and the stage behind, so that nothing of that one is seen.

use bf_picture::dive::air::{Panes, What};

use super::super::prelude::*;
use super::{GOLDEN, LINE, SKY, mallet, tinkles};

/// The tap on the glass, the way out and back in, and the three swings before the big beat.
const TINK: f64 = -3.0;
const OUT: (f64, f64) = (-2.72, -2.15);
const IN: (f64, f64) = (0.5, 0.98);
const SWINGS: [(f64, f64); 6] = [
    (-1.22, 0.0),
    (-1.0, -1.0),
    (-0.667, 1.0),
    (-0.333, -1.0),
    (0.0, 0.0),
    (0.12, 0.0),
];
const TILT: f64 = 0.36;

/// Pixels of the picture: the middle of the glass, how wide it is, and how far below it its foot stands.
const MIDDLE: (f64, f64) = (180.0, 322.0);
const GLASS: f64 = 142.0;
const FOOT: f64 = 176.0;
/// How big the stage in it is against the real one, and how far below the middle the point is that the camera looks at.
const SMALL: f64 = 0.56;
const LOW: f64 = 22.0;
/// How far before that point these are, toward the camera: the room, the night in the glass, the little stage, and the glass.
const ROOM: f64 = 380.0;
const NIGHT: f64 = 410.0;
const STAGE: f64 = 520.0;
const FRONT: f64 = 640.0;

const SNOW: V3 = [238.0, 246.0, 255.0];
const BLUE_SNOW: V3 = [186.0, 206.0, 240.0];
const H: f64 = std::f64::consts::FRAC_1_SQRT_2;

struct Globe {
    /// The floor point the camera looks at, where that is in the picture, how many pixels a unit is there, and how far off it is.
    aim: (f64, f64),
    aimed: (f64, f64),
    unit: f64,
    far: f64,
    /// How big all of it is now, where its middle is in the picture, and how far it leans to the right.
    size: f64,
    mid: (f64, f64),
    lean: f64,
}

impl Globe {
    /// None while the real stage is seen.
    fn now(s: &Scene, b: f64) -> Option<Globe> {
        if !(OUT.0..IN.1).contains(&b) {
            return None;
        }
        let small = eo(seg(b, OUT.0, OUT.1)) * (1.0 - ei(seg(b, IN.0, IN.1)));
        let (x, y, _) = s.geo.whole();
        let view = s.geo.view((x, y, 1.0), (0.0, 0.0));
        let aimed = view.to_screen(x, y, 0.0);
        let wide = |d: f64| view.to_screen(x + 50.0, y + H * d, H * d).0 - view.to_screen(x - 50.0, y + H * d, H * d).0;
        let (one, near) = (wide(0.0), wide(300.0));
        let size = lerp(1.0 / SMALL, 1.0, small);
        let start = (aimed.0, aimed.1 - size * LOW);
        Some(Globe {
            aim: (x, y),
            aimed,
            unit: one / 100.0,
            far: 300.0 / (1.0 - one / near),
            size,
            mid: along(start, MIDDLE, small),
            lean: TILT * swings(b),
        })
    }

    /// Pixels a unit has `d` before the point the camera looks at.
    fn units(&self, d: f64) -> f64 {
        self.unit * self.far / (self.far - d)
    }

    /// The world point that is seen at `p` of the globe (pixels from the middle of its glass, y down), `d` before that point.
    fn at(&self, p: (f64, f64), d: f64) -> P3 {
        let (sn, cs) = (dmath::sin(self.lean), dmath::cos(self.lean));
        let q = (p.0, p.1 - FOOT);
        let q = (q.0 * cs - q.1 * sn, q.0 * sn + q.1 * cs + FOOT);
        self.seen((self.mid.0 + self.size * q.0, self.mid.1 + self.size * q.1), d)
    }

    /// The world point that is seen at `p` of the picture.
    fn seen(&self, p: (f64, f64), d: f64) -> P3 {
        let m = self.units(d);
        let (dx, dy) = ((p.0 - self.aimed.0) / m, (p.1 - self.aimed.1) / m);
        (self.aim.0 + dx, self.aim.1 + H * d + H * dy, H * d - H * dy)
    }

    /// A page `d` before that point on which a unit is a pixel of the globe, its middle that of the glass, y up.
    fn page(&self, d: f64) -> Tool {
        Tool::sized(
            Place::facing(self.at((0.0, 0.0), d), self.lean),
            self.size / self.units(d),
        )
    }

    /// The little stage, with the rings of all who stand on it.
    fn stage(&self, s: &Scene, p: &Played, b: f64) -> Plate {
        let all: Vec<Sq> = (s.geo.squares()).map(|(c, r)| Sq { c: c as i8, r: r as i8 }).collect();
        let mut plate = Plate::of(s, &all).thick(34.0).sides([40.0, 210.0, 220.0]);
        for v in (0..8).filter(|&v| s.there(v)) {
            plate = plate.ring(s, v, stands(s, p, v, b));
        }
        let k = SMALL * self.size * self.unit / self.units(STAGE);
        let m = plate.mid();
        let c = self.at((0.0, LOW), STAGE);
        plate
            .sized(k)
            .to((c.0 + k * (m.0 - self.aim.0), c.1 + k * (m.1 - self.aim.1), c.2))
            .tipped(dmath::PI, self.lean)
    }
}

/// The floor point `who` stands on while the globe is seen: the one from before the picture zooms out, as from then on the balls
/// are on the little stage. The one whose move it is may still walk.
fn stands(s: &Scene, p: &Played, who: usize, b: f64) -> (f64, f64) {
    if who != p.who || p.steps.is_empty() {
        return s.foot_at(who, p.one + (OUT.0 - 0.02) * s.beat);
    }
    let goes = |at, &((from, to), sq): &((f64, f64), Sq)| along(at, s.at(sq), seg(b, from, to));
    p.steps.iter().fold(s.at(p.from), goes)
}

/// How far it leans to the right, -1 to 1: left, right, left in triplets, and back on its foot.
fn swings(b: f64) -> f64 {
    for w in SWINGS.windows(2) {
        if b < w[1].0 {
            let u = seg(b, w[0].0, w[1].0);
            return lerp(
                w[0].1,
                w[1].1,
                if w[1].0 == 0.0 { ei(u) } else { u * u * (3.0 - 2.0 * u) },
            );
        }
    }
    0.0
}

/// How much it whirls in there.
fn whirls(b: f64) -> f64 {
    seg(b, -1.2, -0.8) * (1.0 - 0.75 * seg(b, 0.2, 1.2))
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let mut own = Body::SAME;
    if who == p.who && b < OUT.0 {
        // it looks up, and hops
        own.by.2 = 26.0 * hop(b, TINK - 0.35, TINK + 0.25);
        own.squash = (0.96, 1.05);
        return own;
    }
    let hit = p.told("shaken").is_some_and(|t| t.who.contains(&who));
    let Some(globe) = Globe::now(s, b) else {
        if hit && b >= IN.1 {
            // up to its head in the snow, shivering
            own.by.0 = 2.0 * wave(8.0 * b) * (1.0 - seg(b, 2.4, 3.0));
        }
        return own;
    };
    let stage = globe.stage(s, p, b);
    let rest = stands(s, p, who, b);
    own = stage.rides(s, who, rest);
    own.bar = 0.0;
    let k = own.scale;
    if hit {
        // thrown about under the glass: along with every swing, and round and round
        let much = there(b, -1.15, 0.1, 0.15);
        let d = |n: u64| dice(p.sn as u32 * 9 + who as u32, n) - 0.5;
        let flies = 1.0 - (3.0 * b).rem_euclid(1.0) * 2.0;
        let high = (1.0 - flies * flies) * (120.0 + 90.0 * d(1));
        let (cx, cy) = (rest.0 - globe.aim.0, rest.1 - globe.aim.1);
        let side = swings(b + 0.12);
        own.by.0 += k * much * (170.0 * side - 0.35 * cx + 60.0 * d(2));
        own.by.1 += k * much * (-0.4 * cy + 70.0 * d(3) * wave(1.5 * b));
        own.by.2 += k * much * high.max(0.0);
        own.roll += much * 540.0 * (b + 1.15) * if d(4) > 0.0 { 1.0 } else { -1.0 };
        let flat = (1.0 - spring(seg(b, 0.0, 0.5))) * f64::from(b >= 0.0);
        own.squash = (1.0 + 0.5 * flat, 1.0 - 0.55 * flat);
    } else {
        // its own side holds on
        own.by.0 += k * 14.0 * swings(b);
        own.by.2 += k * 22.0 * hop(b, 0.0, 0.35);
    }
    own
}

pub fn snow_globe(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    tink(fx, s, p, b);
    if let Some(globe) = Globe::now(s, b) {
        room(fx, &globe);
        let stage = globe.stage(s, p, b);
        set(fx, s, &globe, &stage, b);
        stage.draw(fx);
        flakes(fx, &globe, b, p.sn);
        glass(fx, &globe);
        foot(fx, &globe);
        if b >= 0.0 {
            // clonk: back on its foot
            let u = seg(b, 0.0, 0.5);
            for side in [-1.0, 1.0] {
                for i in 0..4 {
                    let q = (
                        side * (112.0 + 60.0 * eo(u) + 10.0 * f64::from(i)),
                        FOOT - 6.0 - 12.0 * f64::from(i) * u,
                    );
                    fx.puff(
                        globe.at(q, FRONT),
                        22.0 / globe.units(FRONT),
                        SMOKE,
                        0.1 + 0.9 * u,
                        u64::from(p.sn) + i as u64,
                    );
                }
            }
            fx.blow(
                globe.at((0.0, FOOT - 26.0), FRONT),
                None,
                SKY,
                1.3,
                b * s.beat,
                p.sn.into(),
            );
        }
    }
    comes_down(fx, s, p, b);
    our_flake(fx, s, b);
}

/// A tiny mallet comes up to the picture and taps on it, from inside.
fn tink(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(TINK - 0.9..OUT.0).contains(&b) {
        return;
    }
    let Some(view) = Globe::now(s, OUT.0) else { return };
    let from = s.top(p.who);
    let to = view.seen((206.0, 300.0), 470.0);
    let u = eo(seg(b, TINK - 0.9, TINK - 0.25));
    let taps = 26.0 * (there(b, TINK - 0.4, TINK, 0.18) + 0.7 * there(b, TINK + 0.02, OUT.0 + 0.4, 0.12));
    let at = (
        lerp(from.0, to.0, u) + taps,
        lerp(from.1, to.1, u),
        lerp(from.2, to.2, u) + 0.4 * taps + 60.0 * bump(u),
    );
    mallet(fx, at, 0.9 + 0.012 * taps, lerp(0.4, 1.5, u));
    let glass = (to.0 - 14.0, to.1 + 12.0, to.2 + 12.0);
    tinkles(fx, glass, b - TINK);
    if let Some(u) = after(b, TINK, 0.3) {
        fx.flash(glass, WHITE, 1.0, 160.0, u * 0.3 * s.beat);
    }
}

/// The room around it: a dark wall, the light of a lamp, and a table.
fn room(fx: &mut Fx, globe: &Globe) {
    let m = globe.units(ROOM);
    let at = globe.seen((180.0, 320.0), ROOM);
    // (it stands still while the globe shrinks away from the picture: only the table comes up a little)
    let table = -(MIDDLE.1 + 112.0 - 320.0) - 160.0 * (globe.size - 1.0);
    let mut t = Tool::sized(Place::facing(at, 0.0), 1.0 / m);
    t.slab(
        &[(-260.0, 420.0), (260.0, 420.0), (260.0, -420.0), (-260.0, -420.0)],
        [34.0, 26.0, 62.0],
    )
    .flat();
    for (r, col) in [
        (250.0, [48.0, 34.0, 76.0]),
        (205.0, [70.0, 46.0, 88.0]),
        (170.0, [98.0, 62.0, 96.0]),
    ] {
        t.oval((0.0, 20.0), r, r * 0.95, col).flat();
    }
    t.slab(
        &[(-260.0, table), (260.0, table), (260.0, -420.0), (-260.0, -420.0)],
        [120.0, 66.0, 40.0],
    )
    .flat();
    t.slab(
        &[
            (-260.0, table),
            (260.0, table),
            (260.0, table - 7.0),
            (-260.0, table - 7.0),
        ],
        [176.0, 104.0, 62.0],
    )
    .flat();
    for i in 0..5 {
        let y = table - 26.0 - 30.0 * f64::from(i);
        t.rod((-260.0, y), (260.0, y), 1.6, [92.0, 48.0, 32.0]).flat();
    }
    let falls = 60.0 * globe.lean;
    t.oval((falls, table - 74.0), 150.0 / globe.size, 20.0, [78.0, 40.0, 30.0])
        .flat();
    fx.tool(t);
}

/// Its foot: turned wood round the lower end of the glass, with a golden ring, wide below.
fn foot(fx: &mut Fx, globe: &Globe) {
    let mut t = globe.page(FRONT + 12.0);
    let bow = |wide: f64, top: f64, low: f64, sinks: f64| -> Vec<(f64, f64)> {
        let mut line: Vec<(f64, f64)> = (0..=10)
            .map(|i| {
                let u = f64::from(i) / 5.0 - 1.0;
                (wide * u, top - sinks * (1.0 - u * u).max(0.0).sqrt())
            })
            .collect();
        line.push((wide + 10.0, low));
        line.push((-wide - 10.0, low));
        line
    };
    t.slab(
        &[(-124.0, -150.0), (124.0, -150.0), (134.0, -FOOT), (-134.0, -FOOT)],
        [112.0, 58.0, 34.0],
    );
    t.rod((-124.0, -150.0), (124.0, -150.0), 5.0, [198.0, 122.0, 70.0]);
    t.slab(&bow(98.0, -102.0, -148.0, 14.0), [156.0, 88.0, 48.0]);
    let ring: Vec<(f64, f64)> = bow(98.0, -102.0, -148.0, 14.0)[..11].to_vec();
    t.taper(&ring, 4.5, 4.5, GOLDEN).metal();
    t.oval((0.0, -133.0), 26.0, 8.0, GOLDEN).metal();
    fx.tool(t);
}

/// What stands round the little stage: the night in the glass, the LED wall, and its posts with their lamps.
fn set(fx: &mut Fx, s: &Scene, globe: &Globe, stage: &Plate, b: f64) {
    let mut t = globe.page(NIGHT);
    t.dot((0.0, 0.0), GLASS + 3.5, LINE).flat();
    t.dot((0.0, 0.0), GLASS, [30.0, 34.0, 92.0]).flat();
    t.dot((0.0, 14.0), GLASS - 18.0, [42.0, 50.0, 124.0]).flat();
    t.dot((0.0, 30.0), GLASS - 46.0, [60.0, 74.0, 160.0]).flat();
    fx.tool(t);
    let w = s.geo.wall();
    let mut t = Tool::new(Place::facing(stage.at((0.5 * (w.x0 + w.x1), w.y, 40.0)), 0.0));
    let on = |x: f64, y: f64, h: f64| stage.at((x, y, h));
    let k = globe.size * SMALL * globe.unit / globe.units(STAGE);
    let high = 150.0;
    t.side(
        &[
            on(w.x0, w.y, 0.0),
            on(w.x0, w.y, high),
            on(w.x1, w.y, high),
            on(w.x1, w.y, 0.0),
        ],
        [214.0, 70.0, 26.0],
    );
    for i in 0..12 {
        let x = lerp(w.x0, w.x1, (f64::from(i) + 0.5) / 12.0);
        let up_now = 30.0 + 80.0 * (0.5 + 0.5 * wave(1.0 * b + 0.37 * f64::from(i)));
        t.side(
            &[
                on(x - 13.0, w.y + 3.0, 10.0),
                on(x - 13.0, w.y + 3.0, up_now),
                on(x + 13.0, w.y + 3.0, up_now),
                on(x + 13.0, w.y + 3.0, 10.0),
            ],
            [255.0, 196.0, 60.0],
        )
        .flat();
    }
    fx.tool(t);
    for x in [w.x0 - 14.0, w.x1 + 14.0] {
        let (a, z) = (on(x, w.y + 10.0, 0.0), on(x, w.y + 10.0, 200.0));
        fx.pipe(&[(a, 9.0 * k), (z, 9.0 * k)], [96.0, 92.0, 140.0], 0.3);
        fx.glow((z.0, z.1 + 4.0, z.2 + 4.0), 60.0 * k, GOLDEN, 0.8);
    }
}

/// The snow in the glass: it lies below at first, and then it is everywhere.
fn flakes(fx: &mut Fx, globe: &Globe, b: f64, seed: u32) {
    let k = whirls(b);
    // what still lies there: a white drift along the bottom of the glass
    let mut t = globe.page(FRONT - 14.0);
    let deep = lerp(1.0, 0.55, k);
    let a0 = 0.86;
    let mut drift: Vec<(f64, f64)> = (0..=14)
        .map(|i| {
            polar(
                (0.0, 0.0),
                lerp(dmath::PI / 2.0 - a0, dmath::PI / 2.0 + a0, f64::from(i) / 14.0),
                GLASS - 2.0,
            )
        })
        .map(|q| (q.0, -q.1))
        .collect();
    let (l, r) = (drift[14], drift[0]);
    for i in 1..8 {
        let u = f64::from(i) / 8.0;
        let (x, y) = along(l, r, u);
        drift.push((x, y - 26.0 * bump(u) * (1.0 - deep) + 7.0 * wave(1.3 * u + 0.2)));
    }
    t.slab(&drift, SNOW);
    fx.tool(t);
    for (layer, d) in [(0_u32, NIGHT + 14.0), (1, FRONT - 8.0)] {
        let mut t = globe.page(d);
        let n = if layer == 0 { 22 } else { 26 };
        for i in 0..n {
            let q = |m: u64| dice(seed * 3 + layer * 100 + i, m);
            // round and round with the glass, each on its own way
            let way = dmath::TAU
                * (q(1) + (0.5 + 0.5 * q(2)) * 0.8 * (b + 1.2).max(0.0) * if q(3) > 0.4 { 1.0 } else { -1.0 });
            let out = (GLASS - 14.0) * q(4).sqrt();
            let lies = polar(
                (0.0, 0.0),
                dmath::PI / 2.0 + 1.5 * (q(5) - 0.5),
                GLASS - 12.0 - 16.0 * q(6),
            );
            let flies = polar((0.0, 0.0), way, out);
            let at = along(lies, flies, (k * (0.8 + 0.4 * q(7))).min(1.0));
            t.dot((at.0, -at.1), (0.7 + 0.3 * k) * (3.6 + 3.4 * q(8)), WHITE);
        }
        fx.tool(t);
    }
}

/// The glass: a thin bright round, a wide shine on its shoulder, a small one below.
fn glass(fx: &mut Fx, globe: &Globe) {
    let ring: Vec<P3> = (0..40)
        .map(|i| {
            let (x, y) = polar((0.0, 0.0), dmath::TAU * f64::from(i) / 40.0, GLASS);
            globe.at((x, y), FRONT)
        })
        .collect();
    let arc = |a0: f64, a1: f64, r0: f64, r1: f64| -> Vec<P3> {
        let one = |i: usize, r: f64| polar((0.0, 0.0), lerp(a0, a1, i as f64 / 12.0), r);
        let outer = (0..=12).map(|i| one(i, r0));
        let inner = (0..=12).rev().map(|i| one(i, r0 - (r0 - r1) * bump(i as f64 / 12.0)));
        outer.chain(inner).map(|q| globe.at(q, FRONT)).collect()
    };
    fx.air(
        globe.at((0.0, 0.0), FRONT),
        What::Panes(Panes {
            edge: ring.clone(),
            panes: vec![
                (ring, [170.0, 214.0, 255.0], 0.1),
                (arc(3.35, 4.45, GLASS - 10.0, GLASS - 34.0), WHITE, 0.72),
                (arc(0.25, 0.95, GLASS - 8.0, GLASS - 18.0), WHITE, 0.4),
            ],
            glint: 0.7,
        }),
    );
}

/// Back on the stage it still comes down, and the first of it comes at the viewer.
fn comes_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(IN.1 - 0.05..3.2).contains(&b) {
        return;
    }
    let far = s.geo.front();
    let fades = 1.0 - seg(b, 2.4, 3.2);
    for i in 0..26u32 {
        let d = |n: u64| dice(p.sn * 5 + i, n);
        let u = (0.42 * (b - IN.1) * (0.7 + 0.6 * d(1)) + d(2)).min(1.0);
        if u >= 1.0 {
            continue;
        }
        let at = (
            lerp(s.geo.x0, s.geo.x1(), d(3)) + 22.0 * wave(0.7 * b + d(4)),
            lerp(20.0, far - 10.0, d(5)),
            300.0 * (1.0 - u),
        );
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.dot((0.0, 0.0), (7.0 + 5.0 * d(6)) * fades, WHITE);
        fx.tool(t);
    }
    if let Some(u) = after(b, IN.1 - 0.05, 0.5) {
        let Some(view) = Globe::now(s, OUT.0) else { return };
        for i in 0..14u32 {
            let d = |n: u64| dice(p.sn * 7 + i, n);
            let q = polar(
                (180.0, 330.0),
                dmath::TAU * f64::from(i) / 14.0,
                60.0 + 260.0 * eo(u) * (0.6 + 0.6 * d(1)),
            );
            fx.puff(
                view.seen(q, 560.0),
                70.0 * (1.0 - 0.4 * u),
                SNOW,
                0.05 + 0.95 * u,
                u64::from(p.sn + i),
            );
        }
    }
}

/// One flake sits on our side of the glass, and slides down it.
fn our_flake(fx: &mut Fx, s: &Scene, b: f64) {
    let k = spring(seg(b, IN.1 + 0.15, IN.1 + 0.45)) * (1.0 - ei(seg(b, 3.5, 3.9)));
    if k <= 0.02 {
        return;
    }
    let Some(view) = Globe::now(s, OUT.0) else { return };
    let slides = 70.0 * ei(seg(b, 1.9, 3.9));
    let at = view.seen((286.0 + 3.0 * wave(1.5 * b) * seg(b, 1.9, 2.4), 250.0 + slides), 560.0);
    let mut t = Tool::sized(
        Place::facing(at, 0.25 + 0.2 * slides / 70.0),
        k * 0.8 / view.units(560.0),
    );
    for (grow, col) in [(2.0, [110.0, 160.0, 220.0]), (0.0, WHITE)] {
        for i in 0..6 {
            let a = dmath::TAU * f64::from(i) / 6.0;
            let tip = polar((0.0, 0.0), a, 26.0);
            t.rod((0.0, 0.0), tip, 2.6 + grow, col).flat();
            for side in [-0.75, 0.75] {
                let from = polar((0.0, 0.0), a, 15.0);
                t.rod(from, polar(from, a + side, 9.0), 2.0 + grow, col).flat();
            }
        }
    }
    fx.tool(t);
}

/// It sits deep in it.
pub fn held(it: &Stay, b: f64, who: usize) -> Body {
    if !it.came.who.contains(&who) || b < IN.1 {
        return Body::SAME;
    }
    let k = 1.0 - eo(seg(b, it.goes, it.goes + 0.4));
    Body {
        by: (0.0, 0.0, -13.0 * k),
        ring: 1.0 - 0.6 * k,
        ..Body::SAME
    }
}

/// The heap round somebody who was in it: only its top looks out, until it has had its turn.
pub fn snow(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    // (before that it is in the globe)
    if b < IN.1 - 0.02 || !s.there(on) {
        return;
    }
    let k = 1.0 - ei(seg(b, it.goes, it.goes + 0.45));
    if k <= 0.02 {
        return;
    }
    let (x, y) = s.foot(on);
    let lands = 1.0 + 0.25 * (1.0 - spring(seg(b, IN.1, IN.1 + 0.4)));
    let d = |n: u64| dice(it.id, n);
    // behind it and before it, so that it stands in the middle
    for (off, wide, high, seed) in [(-24.0, 62.0, 34.0, 0), (30.0, 76.0, 46.0, 1)] {
        let mut t = Tool::sized(Place::facing((x, y + off, 0.0), 0.0), k);
        let mut line = vec![(-wide, 0.0)];
        for i in 0..=10 {
            let u = f64::from(i) / 10.0;
            let a = dmath::PI * (1.0 - u);
            let lump = 1.0 + 0.1 * wave(2.3 * u + d(seed));
            line.push((wide * lands * dmath::cos(a), high / lands * dmath::sin(a) * lump + 6.0));
        }
        line.push((wide, 0.0));
        t.slab(&line, SNOW);
        t.slab(
            &[
                (-0.86 * wide, 2.0),
                (-0.5 * wide, 10.0),
                (0.1 * wide, 5.0),
                (0.7 * wide, 12.0),
                (0.94 * wide, 2.0),
            ],
            BLUE_SNOW,
        )
        .flat();
        if seed == 1 {
            t.oval((-0.3 * wide, 0.62 * high), 15.0, 5.0, WHITE).flat();
            for i in 0..3u64 {
                let at = (wide * (d(20 + i) * 1.8 - 0.9), 3.0 + 4.0 * d(30 + i));
                t.dot(at, 8.0 + 4.0 * d(40 + i), SNOW);
            }
        }
        fx.tool(t);
    }
    if let Some(u) = after(b, it.goes, 0.6) {
        for i in 0..6u32 {
            let q = polar((x, y), dmath::TAU * f64::from(i) / 6.0, 40.0 + 50.0 * eo(u));
            fx.puff(up(q, 20.0), 22.0, SNOW, 0.1 + 0.9 * u, u64::from(it.id + i));
        }
    }
}
