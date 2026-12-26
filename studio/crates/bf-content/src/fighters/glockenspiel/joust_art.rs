//! The JOUST's two horses and their lances. A horse is a flat, painted figure as on Munich's town hall clock: it is put
//! together part by part on a small picture of its own ([`Cel`]), every part with a dark edge, and then shown on the frame
//! facing either way, narrowed when it turns (its brass edge shows then) or cut off at the floor when it sinks.
//!
//! Its own measure is pixels: x forward, y down, 0 where the floor is under its rider.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;

use super::steel::{
    BRASS, BRASS_DARK, BRASS_LIGHT, INK, P2, Pen, WHITE, bounds, inside, mix, ramp, rnd, scale, ss, times,
};

// ------------------------------------------------------------------ the colours

/// What one of the two horses is painted in: three tones each, light to shade.
struct Paints {
    coat: [V3; 3],
    mane: [V3; 2],
    /// The cloth's figure (lozenges or bars) and its ground.
    figure: [V3; 3],
    ground: [V3; 3],
}

const WHITE_HORSE: Paints = Paints {
    coat: [[255.0, 255.0, 255.0], [226.0, 233.0, 244.0], [160.0, 174.0, 204.0]],
    mane: [[186.0, 202.0, 228.0], [122.0, 142.0, 182.0]],
    figure: [[52.0, 176.0, 232.0], [0.0, 132.0, 196.0], [0.0, 88.0, 146.0]],
    ground: [[255.0, 255.0, 252.0], [232.0, 238.0, 246.0], [170.0, 186.0, 212.0]],
};
const BLACK_HORSE: Paints = Paints {
    coat: [[126.0, 114.0, 148.0], [66.0, 58.0, 80.0], [38.0, 31.0, 50.0]],
    mane: [[108.0, 92.0, 132.0], [54.0, 44.0, 70.0]],
    figure: [[240.0, 66.0, 72.0], [206.0, 30.0, 44.0], [140.0, 14.0, 36.0]],
    ground: [[255.0, 252.0, 244.0], [240.0, 230.0, 216.0], [190.0, 172.0, 172.0]],
};
/// Hems, hooves, bridle and saddle frame.
const GOLD: [V3; 3] = [[255.0, 240.0, 170.0], [250.0, 196.0, 74.0], [180.0, 118.0, 40.0]];
const RIM_LIGHT: V3 = [136.0, 140.0, 182.0];
const LEATHER: [V3; 3] = [[176.0, 104.0, 60.0], [122.0, 66.0, 40.0], [74.0, 38.0, 30.0]];

// ------------------------------------------------------------------ a small picture

/// The size of the small picture, and where the figure's origin is on it.
const CW: usize = 236;
const CH: usize = 176;
const OX: f64 = 112.0;
const OY: f64 = 142.0;

/// A small picture a figure is put together on, part by part, each part with a dark edge a pixel wide.
pub(super) struct Cel {
    done: Vec<Option<V3>>,
    part: Vec<Option<V3>>,
}

impl Cel {
    pub fn new() -> Cel {
        Cel {
            done: vec![None; CW * CH],
            part: vec![None; CW * CH],
        }
    }

    /// Paints on the part in work every pixel of a box that `paint` gives a colour, asked with the pixel's middle.
    fn by(&mut self, lo: P2, hi: P2, paint: impl Fn(f64, f64) -> Option<V3>) {
        let cut = |v: f64, n: usize| v.clamp(0.0, n as f64 - 1.0) as usize;
        let (xa, xb) = (cut((lo.0 + OX).floor(), CW), cut((hi.0 + OX).ceil(), CW));
        let (ya, yb) = (cut((lo.1 + OY).floor(), CH), cut((hi.1 + OY).ceil(), CH));
        for y in ya..=yb {
            for x in xa..=xb {
                if let Some(c) = paint(x as f64 + 0.5 - OX, y as f64 + 0.5 - OY) {
                    self.part[y * CW + x] = Some(c);
                }
            }
        }
    }

    fn poly_by(&mut self, pts: &[P2], paint: impl Fn(f64, f64) -> V3) {
        let (lo, hi) = bounds(pts);
        self.by(lo, hi, |x, y| inside(pts, x, y).then(|| paint(x, y)));
    }

    fn poly(&mut self, pts: &[P2], col: V3) {
        self.poly_by(pts, |_, _| col);
    }

    /// A round piece from `a` to `b`, `wa` wide at its start and `wb` at its end; `paint` gets how far across it a pixel is
    /// (-1 on its upper or left side, 1 on the other).
    fn limb(&mut self, a: P2, b: P2, wa: f64, wb: f64, paint: impl Fn(f64) -> V3) {
        let r = wa.max(wb) / 2.0;
        let (lo, hi) = bounds(&[a, b]);
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (vx * vx + vy * vy).max(1e-9);
        self.by((lo.0 - r, lo.1 - r), (hi.0 + r, hi.1 + r), |x, y| {
            let u = (((x - a.0) * vx + (y - a.1) * vy) / len2).clamp(0.0, 1.0);
            let (dx, dy) = (x - a.0 - u * vx, y - a.1 - u * vy);
            let half = (wa + (wb - wa) * u) / 2.0;
            let d = (dx * dx + dy * dy).sqrt();
            (d <= half).then(|| paint((dx - 0.4 * dy).signum() * d / half))
        });
    }

    fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        self.by((c.0 - rx, c.1 - ry), (c.0 + rx, c.1 + ry), |x, y| {
            let (dx, dy) = ((x - c.0) / rx, (y - c.1) / ry);
            (dx * dx + dy * dy <= 1.0).then_some(col)
        });
    }

    /// The part in work is done: it goes on the picture with a dark edge round it (when `ink`).
    fn stamp(&mut self, ink: bool) {
        for y in 0..CH {
            for x in 0..CW {
                let i = y * CW + x;
                if let Some(c) = self.part[i] {
                    self.done[i] = Some(c);
                } else if ink {
                    let near = (x > 0 && self.part[i - 1].is_some())
                        || (x + 1 < CW && self.part[i + 1].is_some())
                        || (y > 0 && self.part[i - CW].is_some())
                        || (y + 1 < CH && self.part[i + CW].is_some());
                    if near {
                        self.done[i] = Some(INK);
                    }
                }
            }
        }
        self.part.fill(None);
    }

    /// Shows it on the frame.
    pub fn show(&self, pen: &mut Pen<'_>, s: &Showing) {
        let (cx, cy) = (s.at.0.round(), s.at.1.round());
        let wide = s.wide.max(0.03);
        // turned edge on, a flat figure shows how thick it is: brass
        let thick = (s.thick * (1.0 - wide * wide).max(0.0).sqrt()).round() as i64;
        let half = (CW as f64 * wide) as i64 + 2;
        let get = |lx: f64, y: usize| -> Option<V3> {
            let i = (lx / wide * s.face + OX).floor();
            (i >= 0.0 && i < CW as f64)
                .then(|| self.done[y * CW + i as usize])
                .flatten()
        };
        for y in 0..CH {
            let py = cy + y as f64 - OY;
            if py >= s.floor {
                break;
            }
            for dx in -half..=half {
                let x = cx as i64 + dx;
                let lx = dx as f64 + 0.5;
                if let Some(c) = get(lx, y) {
                    pen.dot(x, py as i64, times(c, s.light), 1.0);
                    continue;
                }
                if s.rim > 0.0 && y + 1 < CH && get(lx, y + 1).is_some() {
                    pen.dot(x, py as i64, RIM_LIGHT, s.rim);
                    continue;
                }
                for k in 1..=thick {
                    if get(lx + (k as f64) * s.back, y).is_some() {
                        let c = if k == thick {
                            INK
                        } else {
                            mix(BRASS_DARK, BRASS, (k % 2) as f64 * 0.6)
                        };
                        pen.dot(x, py as i64, times(c, s.light), 1.0);
                        break;
                    }
                }
            }
        }
    }
}

/// How a figure is shown on the frame.
pub(super) struct Showing {
    /// Where its origin is on the screen.
    pub at: P2,
    /// 1 as painted, facing right; -1 mirrored.
    pub face: f64,
    /// How wide it looks, 0 to 1 (it is flat: turning, it narrows), how thick it is, and to which side its edge shows.
    pub wide: f64,
    pub thick: f64,
    pub back: f64,
    pub light: V3,
    /// How strong the line of light over its upper edges is (0 to 1): on a dark floor its dark edge would be lost.
    pub rim: f64,
    /// Nothing shows below this screen row (it sinks into its slot).
    pub floor: f64,
}

// ------------------------------------------------------------------ the horse

/// How a horse stands at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Horse {
    /// The black one with red and white bars, or the white one with blue and white lozenges.
    pub black: bool,
    /// Strides done, and how much of a gallop it is: 0 stands, 1 at full stretch.
    pub stride: f64,
    pub gait: f64,
    /// Its forehand up (radians), about its hind feet.
    pub rear: f64,
    /// 1: its forelegs are off the floor and paw.
    pub paws: f64,
    /// 1: all four feet are set against the floor, forward (it is reined in, or strains against the lance).
    pub brace: f64,
    /// Its neck over the level, its face under it (radians).
    pub neck: f64,
    pub nod: f64,
    /// How far the wind of its ride lays cloth, mane and tail back, -1 to 1.
    pub wind: f64,
    /// The key in its flank, radians.
    pub key: f64,
    /// How open its eye is: 0 shut, 1 as usual, 2 wide.
    pub eye: f64,
    /// Its rider is off: the saddle shows no weight on it.
    pub empty: bool,
}

/// Where the ball sits, over the floor: so much cloth shows under it.
pub(super) const SEAT: f64 = 28.0;
/// The figure turns about its hind feet when it rears.
const PIVOT: P2 = (-31.0, -6.0);
/// A leg's two parts.
const LEG: (f64, f64) = (14.0, 15.5);
/// Its back, from the croup to the chest.
const BACK: [P2; 10] = [
    (-50.0, -28.0),
    (-47.0, -35.0),
    (-41.0, -39.5),
    (-32.0, -41.0),
    (-20.0, -39.0),
    (0.0, -35.0),
    (18.0, -38.0),
    (30.0, -42.0),
    (41.0, -39.0),
    (48.0, -29.0),
];
/// The middle height of the cloth's hem.
const HEM: f64 = -7.5;

/// The height of the line through `pts` at `x`.
fn line_at(pts: &[P2], x: f64) -> f64 {
    let n = pts.len();
    if x <= pts[0].0 {
        return pts[0].1;
    }
    for q in pts.windows(2) {
        if x <= q[1].0 {
            return q[0].1 + (q[1].1 - q[0].1) * (x - q[0].0) / (q[1].0 - q[0].0);
        }
    }
    pts[n - 1].1
}

/// A foot's way through one stride: when, how far forward of its joint, how high.
const FORE: [(f64, f64, f64); 8] = [
    (0.0, 17.0, 0.0),
    (0.3, -13.0, 0.0),
    (0.42, -19.0, -7.0),
    (0.55, -8.0, -15.0),
    (0.7, 12.0, -17.0),
    (0.84, 27.0, -12.0),
    (0.93, 25.0, -5.0),
    (1.0, 17.0, 0.0),
];
const HIND: [(f64, f64, f64); 8] = [
    (0.0, 16.0, 0.0),
    (0.3, -14.0, 0.0),
    (0.42, -25.0, -5.0),
    (0.55, -24.0, -11.0),
    (0.7, -4.0, -13.0),
    (0.84, 15.0, -10.0),
    (0.93, 19.0, -4.0),
    (1.0, 16.0, 0.0),
];

/// When each foot lands in a stride: near and far hind foot, near and far forefoot.
const LANDS: [f64; 4] = [0.12, 0.0, 0.58, 0.46];

/// Where a foot is `u` of a stride after it landed.
fn step(way: &[(f64, f64, f64)], u: f64) -> P2 {
    let u = u.rem_euclid(1.0);
    for w in way.windows(2) {
        if u <= w[1].0 {
            let k = (u - w[0].0) / (w[1].0 - w[0].0);
            return (w[0].1 + (w[1].1 - w[0].1) * k, w[0].2 + (w[1].2 - w[0].2) * k);
        }
    }
    (way[0].1, way[0].2)
}

/// Where the body is: turned about its hind feet, then moved.
struct Body {
    c: f64,
    s: f64,
    dx: f64,
    dy: f64,
}

impl Body {
    fn go(&self, q: P2) -> P2 {
        let (x, y) = (q.0 - PIVOT.0, q.1 - PIVOT.1);
        (
            PIVOT.0 + self.c * x + self.s * y + self.dx,
            PIVOT.1 - self.s * x + self.c * y + self.dy,
        )
    }

    fn back(&self, q: P2) -> P2 {
        let (x, y) = (q.0 - PIVOT.0 - self.dx, q.1 - PIVOT.1 - self.dy);
        (PIVOT.0 + self.c * x - self.s * y, PIVOT.1 + self.s * x + self.c * y)
    }
}

impl Horse {
    /// One at rest.
    pub fn new(black: bool) -> Horse {
        Horse {
            black,
            stride: 0.0,
            gait: 0.0,
            rear: 0.0,
            paws: 0.0,
            brace: 0.0,
            neck: 1.1,
            nod: 0.95,
            wind: 0.0,
            key: 0.0,
            eye: 1.0,
            empty: false,
        }
    }

    /// Its body's place: the rocking of the gallop, and its saddle always over the origin.
    fn body(&self) -> Body {
        let w = TAU * self.stride;
        // forehand up as the hind feet land, down as the forefeet do; highest when all four are off the floor
        let rock = 0.075 * self.gait * dmath::cos(w - 0.4);
        let bob = -2.6 * self.gait * dmath::sin(w - 3.9) + 1.5 * self.brace;
        let a = self.rear + rock;
        let mut b = Body {
            c: dmath::cos(a),
            s: dmath::sin(a),
            dx: 0.0,
            dy: bob,
        };
        b.dx = -b.go((0.0, -SEAT)).0;
        b
    }

    /// How high over the floor the ball's lowest point is, in pixels.
    pub fn seat(&self) -> f64 {
        -self.body().go((0.0, -SEAT)).1
    }

    /// Where its nostril is.
    pub fn nostril(&self) -> P2 {
        let b = self.body();
        let (poll, _) = self.poll();
        b.go(self.face(poll, (30.0, 3.0)))
    }

    /// The top of its neck (where the head begins), in the body's own measure, and the way the neck goes.
    fn poll(&self) -> (P2, P2) {
        let w = TAU * self.stride;
        let a = self.neck - 0.13 * self.gait * dmath::cos(w - 0.4);
        let way = (dmath::cos(a), -dmath::sin(a));
        ((35.0 + 26.0 * way.0, -37.0 + 26.0 * way.1), way)
    }

    /// A point of the head: `q` along the face from the poll and across it (down to the jaw).
    fn face(&self, poll: P2, q: P2) -> P2 {
        let a = self.nod + 0.1 * self.gait * dmath::cos(TAU * self.stride - 1.2);
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        (poll.0 + c * q.0 - s * q.1, poll.1 + s * q.0 + c * q.1)
    }

    fn paints(&self) -> &'static Paints {
        if self.black { &BLACK_HORSE } else { &WHITE_HORSE }
    }

    /// The horse, put together.
    pub fn cel(&self) -> Cel {
        let mut c = Cel::new();
        let b = self.body();
        self.tail(&mut c, &b);
        self.leg(&mut c, &b, 1);
        self.leg(&mut c, &b, 3);
        self.leg(&mut c, &b, 0);
        self.leg(&mut c, &b, 2);
        self.cloth(&mut c, &b);
        self.flank_key(&mut c, &b);
        self.neck_and_head(&mut c, &b);
        self.saddle(&mut c, &b);
        c
    }

    /// Leg `i` (near hind, far hind, near fore, far fore).
    fn leg(&self, c: &mut Cel, b: &Body, i: usize) {
        let (fore, far) = (i >= 2, i % 2 == 1);
        let coat = self.paints().coat;
        let joint = if fore { (35.0, -26.0) } else { (-35.0, -26.0) };
        let joint = (joint.0 + if far { 5.0 } else { 0.0 }, joint.1);
        let hip = b.go(joint);
        let up = if far { -2.0 } else { 0.0 };
        let way = if fore { &FORE } else { &HIND };
        let (sx, sy) = step(way, self.stride - LANDS[i]);
        let g = self.gait;
        // under it: standing, set against the floor, or in its stride
        let set = if fore { 15.0 } else { 9.0 } * self.brace + if far { -3.0 } else { 2.0 } * (1.0 - g);
        let mut foot = (hip.0 + sx * g + set * (1.0 - 0.5 * g), up + sy * g);
        if fore && self.paws > 0.0 {
            let beat = dmath::sin(TAU * self.stride * 1.0 + if far { PI } else { 0.0 });
            let reach = (hip.0 + 17.0 + 5.0 * beat, hip.1 + 14.0 - 7.0 * beat);
            foot = (
                foot.0 + (reach.0 - foot.0) * self.paws,
                foot.1 + (reach.1 - foot.1) * self.paws,
            );
        }
        // two parts and a joint between them, bent forward in a foreleg and back in a hind one
        let (l1, l2) = LEG;
        let (vx, vy) = (foot.0 - hip.0, foot.1 - hip.1);
        let d = dmath::hypot(vx, vy).clamp(4.0, l1 + l2 - 0.2);
        let n = dmath::hypot(vx, vy).max(1e-6);
        let (ux, uy) = (vx / n, vy / n);
        let foot = (hip.0 + ux * d, hip.1 + uy * d);
        let a = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
        let h = (l1 * l1 - a * a).max(0.0).sqrt() * if fore { 1.0 } else { -1.0 };
        let knee = (hip.0 + ux * a + uy * h, hip.1 + uy * a - ux * h);
        let tone = |n: f64| -> V3 {
            let k = usize::from(n > -0.3) + usize::from(far || n > 0.45);
            coat[k.min(2)]
        };
        c.limb(hip, knee, 11.0, 7.0, tone);
        c.limb(knee, foot, 6.4, 4.6, tone);
        // the hoof, square to the leg but flat on the floor
        let (kx, ky) = (foot.0 - knee.0, foot.1 - knee.1);
        let lean = if foot.1 > -1.5 { 0.0 } else { dmath::atan2(-kx, ky) };
        let (hc, hs) = (dmath::cos(lean), dmath::sin(lean));
        let hoof = |x: f64, y: f64| (foot.0 + hc * x - hs * y, foot.1 + hs * x + hc * y);
        let shoe = [hoof(-3.4, -4.6), hoof(3.2, -4.6), hoof(5.0, 0.4), hoof(-4.2, 0.4)];
        let gold = if far { GOLD[2] } else { GOLD[1] };
        c.poly(&shoe, gold);
        if !far {
            c.poly(
                &[hoof(-3.4, -4.6), hoof(3.2, -4.6), hoof(3.6, -3.0), hoof(-3.6, -3.0)],
                GOLD[0],
            );
        }
        c.stamp(true);
    }

    /// The tail: it hangs, streams out behind it as it goes, and swings after it.
    fn tail(&self, c: &mut Cel, b: &Body) {
        let mane = self.paints().mane;
        let w = TAU * self.stride;
        let out = 0.5 + 0.75 * self.wind.max(-0.4);
        for (k, (wide, col)) in [(9.0, mane[1]), (5.0, mane[0])].iter().enumerate() {
            let mut q = b.go((-46.0, -36.0 + 1.5 * k as f64));
            let mut pts = vec![q];
            let mut a = PI - 0.35 * out;
            for j in 0..6 {
                let lag = 0.42 * self.gait * dmath::sin(w - 0.9 * j as f64 - 0.6);
                a -= (0.42 - 0.3 * out) * if j < 3 { 1.0 } else { 0.35 };
                q = (q.0 + 6.0 * dmath::cos(a + lag), q.1 + 6.0 * dmath::sin(a + lag));
                pts.push(q);
            }
            let n = pts.len() as f64 - 1.0;
            for (j, s) in pts.windows(2).enumerate() {
                let at =
                    |i: f64| wide * (0.55 + 1.5 * (i / n) * (1.0 - i / n) * 1.7) * (1.0 - 0.75 * ramp(0.7, 1.0, i / n));
                c.limb(s[0], s[1], at(j as f64), at(j as f64 + 1.0), |_| *col);
            }
            if k == 0 {
                c.stamp(true);
            }
        }
        c.stamp(false);
    }

    /// The cloth's tone `v` down it (0 to 1) where its folds slope by `slope`.
    fn tone(v: f64, slope: f64) -> usize {
        let l = 0.62 - 0.75 * v - 0.85 * slope;
        if l > 0.5 {
            0
        } else if l > -0.42 {
            1
        } else {
            2
        }
    }

    /// The colour of the cloth's figures at `u` along it and `v` pixels down it.
    fn figure(&self, u: f64, v: f64, tone: usize) -> V3 {
        let p = self.paints();
        let on = if self.black {
            // broad bars
            (u / 13.0).floor().rem_euclid(2.0) < 1.0
        } else {
            // the lozenges of Bavaria
            let (a, b) = ((u + 0.78 * v) / 11.0, (u - 0.78 * v) / 11.0);
            (a.floor() + b.floor()).rem_euclid(2.0) < 1.0
        };
        if on { p.figure[tone] } else { p.ground[tone] }
    }

    /// The cloth over its body: folds that run through it with the gallop, a pointed gold hem that lags behind.
    fn cloth(&self, c: &mut Cel, b: &Body) {
        let w = TAU * self.stride;
        let g = self.gait;
        let sweep = 9.0 * self.wind;
        let paint = |x: f64, y: f64| -> Option<V3> {
            let (x, y) = b.back((x, y));
            let v = ((y + 40.0) / (HEM + 40.0)).clamp(0.0, 1.25);
            let x0 = x + sweep * v * v;
            let (l, r) = (-49.5 - 2.5 * v, 47.5 + 2.5 * v);
            if x0 < l || x0 > r || y < line_at(&BACK, x0) {
                return None;
            }
            // the hem: points of cloth, and a wave that runs back along it
            let tooth = ((x0 / 11.0).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let wave = 2.6 * g * dmath::sin(w - x0 * 0.075 + 0.8) - 2.0 * g;
            let hem = HEM + 2.0 - 4.5 * tooth + wave;
            if y > hem {
                return None;
            }
            // the folds hang from the saddle and spread toward the hem
            let a = TAU * x0 / 19.0 + 1.5 * g * dmath::sin(w - 0.05 * x0) + 0.7;
            let slope = v * dmath::cos(a);
            let u = x0 + 2.6 * v * dmath::sin(a);
            let tone = Horse::tone(v, slope);
            if y > hem - 3.2 {
                // the light runs along the gold
                let glint = dmath::sin(a + 0.6) > 0.72;
                return Some(GOLD[if glint { 0 } else { tone.max(1) }]);
            }
            let mut col = self.figure(u, y + 40.0, tone);
            // the ball's weight on it: a dark place round where it sits
            if !self.empty {
                let (sx, sy) = (x / 25.0, (y + SEAT + 3.0) / 8.0);
                if sx * sx + sy * sy < 1.0 {
                    col = scale(col, 0.62);
                }
            }
            Some(col)
        };
        c.by((-85.0, -110.0), (85.0, 12.0), paint);
        c.stamp(true);
    }

    /// The key it is wound up with, in its flank.
    fn flank_key(&self, c: &mut Cel, b: &Body) {
        let at = b.go((-34.0, -24.0));
        let (kc, ks) = (dmath::cos(self.key), dmath::sin(self.key));
        for s in [-1.0, 1.0] {
            let q = (at.0 + s * 6.0 * kc, at.1 + s * 6.0 * ks);
            c.oval(q, 4.3, 4.3, BRASS);
            c.oval((q.0 - 0.8, q.1 - 1.0), 2.6, 2.6, BRASS_LIGHT);
        }
        c.stamp(true);
        for s in [-1.0, 1.0] {
            let q = (at.0 + s * 6.4 * kc, at.1 + s * 6.4 * ks);
            c.oval(q, 1.6, 1.6, BRASS_DARK);
        }
        c.limb(
            (at.0 - 3.0 * kc, at.1 - 3.0 * ks),
            (at.0 + 3.0 * kc, at.1 + 3.0 * ks),
            3.0,
            3.0,
            |_| BRASS,
        );
        c.oval(at, 2.0, 2.0, GOLD[0]);
        c.stamp(false);
    }

    /// Neck, mane, head and bridle.
    fn neck_and_head(&self, c: &mut Cel, b: &Body) {
        let p = self.paints();
        let w = TAU * self.stride;
        let (poll, way) = self.poll();
        let out = (way.1, -way.0);
        let at = |q: P2| b.go(q);
        // the mane, tufts along the crest that fly back
        let crest = |k: f64| {
            (
                24.0 + (poll.0 - 24.0) * k,
                -41.0 + (poll.1 + 41.0) * k - 2.0 * dmath::sin(PI * k),
            )
        };
        for pass in 0..2 {
            for j in 0..6 {
                let k = 0.18 + 0.165 * j as f64;
                let q = crest(k);
                let fly = 0.55 + 0.6 * self.wind + 0.28 * self.gait * dmath::sin(w - 1.1 * j as f64);
                let len = if pass == 0 { 13.0 } else { 9.0 } + 2.5 * rnd(7, j as u64);
                let a = PI - 0.2 + 0.75 * (1.0 - fly);
                let tip = (q.0 + len * dmath::cos(a), q.1 - 3.0 + len * dmath::sin(a) * 0.8);
                let (r0, r1) = (crest(k - 0.1), crest((k + 0.1).min(1.0)));
                c.poly(&[at(r0), at(tip), at((r1.0, r1.1 - 1.0))], p.mane[1 - pass]);
            }
            c.stamp(pass == 0);
        }
        // the neck in its own piece of cloth, a gold band where it ends
        let throat = self.face(poll, (1.0, 14.0));
        let nape = self.face(poll, (-2.0, -1.0));
        let under = (throat.0 * 0.4 + 51.0 * 0.6 + 1.5, throat.1 * 0.4 - 25.0 * 0.6 + 4.0);
        let neck: Vec<P2> = [
            (18.0, -36.0),
            crest(0.12),
            crest(0.5),
            nape,
            throat,
            under,
            (49.0, -21.0),
            (40.0, -14.0),
            (28.0, -22.0),
        ]
        .iter()
        .map(|&q| at(q))
        .collect();
        c.poly_by(&neck, |x, y| {
            let q = b.back((x, y));
            let (rx, ry) = (q.0 - 34.0, q.1 + 34.0);
            let (u, v) = (rx * way.0 + ry * way.1, rx * out.0 + ry * out.1);
            // round: light on the crest, dark under the throat
            let slope = -v / 17.0 + 0.35 * dmath::sin(u / 3.4 + 1.2 * self.gait * dmath::sin(w));
            let tone = if slope < -0.42 {
                0
            } else if slope < 0.5 {
                1
            } else {
                2
            };
            let edge = (q.0 - throat.0) * (nape.1 - throat.1) - (q.1 - throat.1) * (nape.0 - throat.0);
            let far = edge.abs() / dmath::hypot(nape.0 - throat.0, nape.1 - throat.1).max(1.0);
            if far < 2.6 {
                return GOLD[tone];
            }
            self.figure(-v * 1.1 + 40.0, u + 6.0, tone)
        });
        c.stamp(true);
        self.head(c, b, poll);
    }

    /// The head.
    fn head(&self, c: &mut Cel, b: &Body, poll: P2) {
        let p = self.paints();
        let f = |x: f64, y: f64| b.go(self.face(poll, (x, y)));
        // the far ear, then the near one: laid back at a gallop, pricked at rest
        let back = 0.25 + 0.75 * self.gait.max(self.brace);
        for (dx, col) in [(3.5, p.coat[2]), (0.0, p.coat[1])] {
            let tip = (-1.0 + dx - 8.0 * back, -11.0 + 3.0 * back);
            c.poly(&[f(-2.5 + dx, -1.0), f(tip.0, tip.1), f(4.0 + dx, -3.0)], col);
            c.stamp(true);
        }
        c.poly(
            &[f(-1.0, -2.0), f(-0.5 - 5.5 * back, -8.0 + 2.6 * back), f(2.0, -3.0)],
            p.coat[2],
        );
        c.stamp(false);
        // forehead, nose, lips, chin, jaw, cheek
        let open = 1.2 * self.brace + 0.8 * self.paws;
        let skull = [
            f(-3.0, -1.0),
            f(3.0, -4.0),
            f(9.0, -4.0),
            f(20.0, -2.4),
            f(28.0, -1.8),
            f(32.0, 0.4),
            f(33.0, 4.0),
            f(30.5, 6.4 + open),
            f(27.0, 9.4 + open),
            f(23.0, 8.4 + open),
            f(16.0, 10.0),
            f(9.0, 13.4),
            f(3.0, 13.0),
            f(-2.0, 9.0),
        ];
        c.poly(&skull, p.coat[1]);
        // light on the bridge of the nose and the cheek, shade under the jaw and in the hollow behind the mouth
        c.poly(
            &[
                f(3.0, -4.0),
                f(9.0, -4.0),
                f(28.0, -1.8),
                f(28.0, 0.2),
                f(9.0, -1.4),
                f(2.0, -1.0),
            ],
            p.coat[0],
        );
        c.poly(
            &[
                f(16.0, 10.0),
                f(9.0, 13.4),
                f(3.0, 13.0),
                f(-2.0, 9.0),
                f(4.0, 10.4),
                f(10.0, 10.2),
                f(15.0, 7.4),
                f(22.0, 6.6),
                f(27.0, 7.6 + open),
                f(27.0, 9.4 + open),
                f(23.0, 8.4 + open),
            ],
            p.coat[2],
        );
        c.poly(&[f(5.0, 3.0), f(10.0, 4.0), f(9.0, 8.0), f(4.0, 8.0)], p.coat[0]);
        c.stamp(true);
        // the mouth, and the nostril, wide with its breath
        c.limb(f(26.0, 5.6), f(32.0, 4.8), 1.0, 1.0, |_| INK);
        c.oval(f(29.0, 1.8), 1.7, 1.4, INK);
        // the eye
        let e = f(11.0, 1.2);
        if self.eye < 0.35 {
            c.limb(f(8.8, 1.4), f(13.4, 2.0), 1.2, 1.2, |_| INK);
        } else {
            let r = 1.9 + 0.7 * self.eye.min(2.0);
            c.oval(e, r + 0.9, r + 0.4, INK);
            let ball = if self.black { [255.0, 236.0, 190.0] } else { WHITE };
            c.oval(e, r, r - 0.4, ball);
            c.oval(
                (e.0 + 0.7, e.1 + 0.3),
                1.3,
                1.5,
                if self.black { [170.0, 20.0, 30.0] } else { INK },
            );
            // the lid: angry on the black one
            let (l0, l1) = if self.black {
                (f(7.6, -2.6), f(14.6, 0.0))
            } else {
                (f(8.0, -1.6), f(14.0, -1.4))
            };
            c.limb(l0, l1, 1.7, 1.7, |_| INK);
        }
        // the bridle: cheek strap, noseband, bit, and the rein back to the saddle
        c.limb(f(2.0, -2.8), f(6.0, 12.0), 1.7, 1.7, |_| GOLD[1]);
        c.limb(f(21.0, -2.0), f(22.0, 7.8), 1.9, 1.9, |_| GOLD[1]);
        c.limb(f(5.0, 8.2), f(21.5, 3.8), 1.2, 1.2, |_| GOLD[2]);
        c.stamp(false);
        c.oval(f(23.0, 6.2), 2.2, 2.2, GOLD[0]);
        c.stamp(true);
        let (bit, horn) = (f(23.0, 7.4), b.go((25.0, -39.0)));
        let mid = ((bit.0 + horn.0) / 2.0, (bit.1 + horn.1) / 2.0 + 5.0);
        for s in [(bit, mid), (mid, horn)] {
            c.limb(s.0, s.1, 1.6, 1.6, |_| GOLD[2]);
        }
        c.stamp(false);
        if !self.black {
            // a plume for the one that wins
            self.plume(c, f(1.0, -4.0));
        }
    }

    /// Three feathers on the white one's head.
    fn plume(&self, c: &mut Cel, at: P2) {
        let w = TAU * self.stride;
        let cols = [WHITE_HORSE.figure[1], WHITE, WHITE_HORSE.figure[0]];
        for (j, col) in cols.iter().enumerate() {
            let a = -PI / 2.0 - 0.35 - 0.6 * self.wind - 0.33 * (j as f64 - 1.0)
                + 0.16 * self.gait * dmath::sin(w - 0.8 * j as f64);
            let mid = (at.0 + 6.5 * dmath::cos(a), at.1 + 6.5 * dmath::sin(a));
            let a2 = a - 0.75;
            let tip = (mid.0 + 5.5 * dmath::cos(a2), mid.1 + 5.5 * dmath::sin(a2));
            c.limb(at, mid, 2.4, 4.4, |_| *col);
            c.limb(mid, tip, 4.4, 2.2, |_| *col);
            c.stamp(true);
        }
        c.oval(at, 1.8, 1.8, GOLD[1]);
        c.stamp(true);
    }

    /// The saddle: a high gilt bow before and behind, the leather seat between them.
    fn saddle(&self, c: &mut Cel, b: &Body) {
        let m = |pts: &[P2]| -> Vec<P2> { pts.iter().map(|&q| b.go(q)).collect() };
        // the strap that holds it, and the stirrup, which swings
        let swing = 2.6 * self.gait * dmath::sin(TAU * self.stride - 0.8) + 3.0 * self.wind;
        let (s0, s1) = (b.go((3.0, -32.0)), b.go((3.0 - swing, -17.0)));
        c.limb(s0, s1, 2.0, 2.0, |_| LEATHER[1]);
        c.stamp(true);
        c.poly(
            &[(s1.0, s1.1 - 1.0), (s1.0 + 4.4, s1.1 + 6.0), (s1.0 - 4.4, s1.1 + 6.0)],
            GOLD[1],
        );
        c.stamp(true);
        c.poly(
            &[(s1.0, s1.1 + 1.6), (s1.0 + 2.0, s1.1 + 4.6), (s1.0 - 2.0, s1.1 + 4.6)],
            INK,
        );
        c.stamp(false);
        let seat = m(&[
            (-24.0, -42.0),
            (-14.0, -36.0),
            (0.0, -34.0),
            (14.0, -36.0),
            (22.0, -42.0),
            (24.0, -36.0),
            (14.0, -29.0),
            (0.0, -27.0),
            (-14.0, -29.0),
            (-26.0, -35.0),
        ]);
        c.poly_by(&seat, |x, y| {
            let q = b.back((x, y));
            LEATHER[if q.1
                < line_at(
                    &[
                        (-24.0, -42.0),
                        (-14.0, -36.0),
                        (0.0, -34.0),
                        (14.0, -36.0),
                        (24.0, -42.0),
                    ],
                    q.0,
                ) + 2.0
            {
                0
            } else {
                1
            }]
        });
        c.stamp(true);
        for (bow, s) in [
            (
                [
                    (-34.0, -37.0),
                    (-36.0, -46.0),
                    (-32.0, -53.0),
                    (-28.0, -51.0),
                    (-27.0, -43.0),
                    (-22.0, -36.0),
                ],
                -1.0,
            ),
            (
                [
                    (32.0, -38.0),
                    (33.0, -46.0),
                    (30.0, -52.0),
                    (26.0, -50.0),
                    (25.0, -43.0),
                    (20.0, -36.0),
                ],
                1.0,
            ),
        ] {
            let mid = if s < 0.0 { -31.0 } else { 29.0 };
            c.poly_by(&m(&bow), |x, y| {
                let q = b.back((x, y));
                let out = (q.0 - mid) * s;
                GOLD[if out > 1.5 {
                    2
                } else if out > -1.5 {
                    1
                } else {
                    0
                }]
            });
            c.stamp(true);
        }
    }
}

/// How much a flat figure that turns from one side to the other shows of itself `u` of the way round (0 to 1), and whether it
/// faces the new way.
pub(super) fn turned(u: f64) -> (f64, bool) {
    let a = PI * ss(0.0, 1.0, u);
    (dmath::cos(a).abs(), a > PI / 2.0)
}
