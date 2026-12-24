//! CROP CIRCLE: a round field of wheat on nine squares, the enemy that is dragged through it as a pen, and the two giant
//! mallets that stamp the eyes.

use super::super::prelude::*;
use super::saucer::{FELT, STEEL, STICK};
use super::soft;

type P2 = (f64, f64);

/// How far the field goes from its middle, and how high the wheat stands.
const FIELD: f64 = 162.0;
const HIGH: f64 = 38.0;
/// The grin: an arc round the middle, from one end to the other, and half as wide as the road that is pressed.
const GRIN: f64 = 90.0;
const ENDS: f64 = 0.24;
const ROAD: f64 = 22.0;
/// The eyes: where, how wide and how deep. (So far up that the ball that ends as the nose is below them.)
const EYE: P2 = (74.0, -80.0);
const PUPIL: P2 = (24.0, 32.0);
/// When the mallets come down: first the left one, then the right one.
const STAMPS: [f64; 2] = [-0.3, 0.0];

const STUBBLE: V3 = [222.0, 156.0, 44.0];
const DARK: V3 = [46.0, 20.0, 24.0];
const STEMS: V3 = [198.0, 130.0, 34.0];
const EARS: V3 = [255.0, 220.0, 96.0];

/// When the pen is on the boards, and when it lifts off again.
const DOWN: f64 = -2.4;
const OFF: f64 = -0.8;

/// The drawing as the rules have it.
pub struct Crop {
    /// Who is the pen.
    pub pen: usize,
    /// The middle of the field, where the pen is picked up, and where it ends.
    pub mid: P2,
    from: P2,
    ends: P2,
    /// Who else is under the face.
    pub under: Vec<usize>,
}

/// A point of the grin, `u` of the way along it.
fn grin(mid: P2, u: f64) -> P2 {
    polar(mid, lerp(dmath::PI - ENDS, ENDS, u), GRIN)
}

impl Crop {
    pub fn of(s: &Scene, p: &Played) -> Option<Crop> {
        let t = p.told("draws")?;
        let at = |i: usize| t.sq.get(i).map(|&q| s.at(q));
        Some(Crop {
            pen: *t.who.first()?,
            mid: at(0)?,
            from: at(1)?,
            ends: at(2)?,
            under: p.told("under").map_or_else(Vec::new, |t| t.who.clone()),
        })
    }

    /// How much of the grin is drawn at beat `b`.
    fn drawn(b: f64) -> f64 {
        let u = seg(b, DOWN, OFF);
        0.6 * u + 0.4 * soft(u)
    }

    /// The middle of the pen's ball at beat `b`: lifted over the wheat, along the grin, and over to where it ends.
    pub fn pen_at(&self, b: f64) -> P3 {
        let (start, end) = (grin(self.mid, 0.0), grin(self.mid, 1.0));
        if b < DOWN {
            let u = soft(seg(b, -3.2, DOWN));
            return up(along(self.from, start, u), MID + 74.0 * bump(u));
        }
        if b < OFF {
            return up(grin(self.mid, Crop::drawn(b)), MID - 4.0 + 5.0 * wave(3.0 * b).abs());
        }
        let u = seg(b, OFF, 0.0);
        let (x, y) = along(end, self.ends, soft(seg(u, 0.0, 0.7)));
        (x, y, MID + 120.0 * dmath::sin(dmath::PI * dmath::pow(u, 0.8)))
    }

    /// The floor point below the pen.
    pub fn over(&self, b: f64) -> P2 {
        let (x, y, _) = self.pen_at(b);
        (x, y)
    }

    /// When the pen gets to whoever stands at floor point `q`: that one is pressed down. (Those under an eye wait for the
    /// mallet.)
    pub fn ploughs(&self, q: P2) -> f64 {
        if q.1 < self.mid.1 - 40.0 {
            return STAMPS[usize::from(q.0 > self.mid.0)];
        }
        let near = |i: u32| (i, dist(q, grin(self.mid, f64::from(i) / 20.0)));
        let at = (0..=20).map(near).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |n| n.0);
        lerp(DOWN, OFF, f64::from(at) / 20.0)
    }

    /// The two eyes: when each is stamped, and its middle on the boards.
    pub fn eyes(&self) -> [(f64, P2); 2] {
        let (x, y) = self.mid;
        [(STAMPS[0], (x - EYE.0, y + EYE.1)), (STAMPS[1], (x + EYE.0, y + EYE.1))]
    }

    /// Whether the wheat at floor point `q` is pressed flat at beat `b`.
    fn pressed(&self, q: P2, b: f64) -> bool {
        // (the wheat before a road would hide it: as much as that goes down, too)
        let hides = |at: P2, rx: f64, ry: f64| {
            let (x, y) = ((q.0 - at.0) / rx, q.1 - at.1);
            let y = if y > 0.0 { (y - 0.86 * HIGH).max(0.0) } else { y } / ry;
            x * x + y * y < 1.0
        };
        let done = Crop::drawn(b);
        let road = b >= DOWN
            && (0..=26)
                .map(|i| f64::from(i) / 26.0)
                .take_while(|&u| u <= done)
                .any(|u| hides(grin(self.mid, u), ROAD, ROAD));
        let stamped = self
            .eyes()
            .iter()
            .any(|&(at, eye)| b >= at && hides(eye, PUPIL.0, PUPIL.1));
        road || stamped
    }

    /// The field at beat `b`: it shoots up from the middle, and sinks away at last.
    pub fn field(&self, fx: &mut Fx, b: f64, seed: u32) {
        let gone = seg(b, 1.7, 3.6);
        let grown = |q: P2| {
            let far = dist(q, self.mid) / FIELD;
            spring(seg(b, -3.75 + 0.45 * far, -3.05 + 0.45 * far)) * (1.0 - ei(gone))
        };
        let r = FIELD * eo(seg(b, -3.8, -3.2));
        let k = 1.0 - ei(gone);
        if r > 1.0 && k > 0.0 {
            let mut pen = fx.floor();
            pen.disc(self.mid, r, STUBBLE, k);
            // the pressed straw, darker than all the rest
            let done = Crop::drawn(b);
            if b >= DOWN {
                for i in 0..=26 {
                    let u = f64::from(i) / 26.0;
                    if u <= done {
                        pen.disc(grin(self.mid, u), ROAD + 5.0, DARK, k);
                    }
                }
            }
            for (at, eye) in self.eyes() {
                if b >= at {
                    pen.ellipse(eye, PUPIL.0 + 4.0, PUPIL.1 + 4.0, DARK, k);
                }
            }
        }
        if k <= 0.0 {
            return;
        }
        const STEP: f64 = 13.0;
        const ROWS: i32 = 13;
        for row in 0..ROWS {
            let y = self.mid.1 + FIELD * (2.0 * (f64::from(row) + 0.5) / f64::from(ROWS) - 1.0);
            let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
            let x = |i: i32| self.mid.0 + STEP * (f64::from(i) + shift);
            let stands = |i: i32| {
                let q = (x(i), y);
                dist(q, self.mid) < FIELD && fx.over_boards(q) && !self.pressed(q, b)
            };
            let some: Vec<i32> = (-12..=12).filter(|&i| stands(i)).collect();
            // (what stands side by side is one strip, its ears a jagged edge)
            for strip in some.chunk_by(|a, b| b - a == 1) {
                let high = |i: i32, k: f64| {
                    let q = (x(i), y);
                    HIGH * k * grown(q) * (0.82 + 0.36 * dice(seed + row as u32, (i + 40) as u64))
                };
                let sways = |i: i32| 5.0 * wave(0.3 * b + 0.11 * f64::from(i) + 0.23 * f64::from(row));
                let (first, last) = (strip[0], strip[strip.len() - 1]);
                let edge = |k: f64, deep: f64| -> Vec<P3> {
                    let mut pts = vec![(x(first) - 0.5 * STEP, y, 0.0)];
                    for &i in strip {
                        let (h, lean) = (high(i, k), sways(i) * k);
                        pts.push((x(i) - 0.5 * STEP + lean, y, h * deep));
                        pts.push((x(i) + lean, y, h));
                    }
                    pts.push((x(last) + 0.5 * STEP + sways(last) * k, y, high(last, k) * deep));
                    pts.push((x(last) + 0.5 * STEP, y, 0.0));
                    pts
                };
                let mut wheat = Tool::new(Place::facing(up((x(first), y), 40.0), 0.0));
                let warm = 0.12 * f64::from(row % 3);
                wheat
                    .side(&edge(1.0, 0.6), mix(EARS, STEMS, warm))
                    .side(&edge(0.62, 0.6), STEMS);
                fx.tool(wheat);
            }
        }
    }

    /// Straw that flies where the pen ploughs.
    pub fn straw(&self, fx: &mut Fx, s: &Scene, b: f64, seed: u32) {
        for i in 0..8_u32 {
            let t = lerp(DOWN, OFF, f64::from(i) / 7.0);
            let (x, y) = grin(self.mid, Crop::drawn(t));
            let age = (b - t) * s.beat;
            if (0.0..0.5).contains(&age) {
                fx.chips((x, y, 26.0), None, age, 0.5, 5, 230.0, EARS, u64::from(seed + i));
            }
        }
    }

    /// The two giant mallets, on arms that grow from `roots` in the saucer: up, and down on the eyes, one, two.
    pub fn mallets(&self, fx: &mut Fx, roots: [P3; 2], b: f64) {
        let out = soft(seg(b, -1.35, -0.75)) * (1.0 - soft(seg(b, 0.5, 0.95)));
        if out <= 0.02 {
            return;
        }
        for ((side, root), (t, eye)) in [-1.0, 1.0].into_iter().zip(roots).zip(self.eyes()) {
            let page = Place::facing((eye.0, eye.1 + 80.0, 0.0), 0.0);
            let on = |p: P3| {
                let (x, y) = (p.0 - page.at.0, p.2 - page.at.2 - p.1 + page.at.1);
                (x, y * std::f64::consts::FRAC_1_SQRT_2)
            };
            // (they are raised, they come down, they bounce a bit, and they are lifted off again)
            let raised = (0.8 + 0.3 * soft(seg(b, t - 0.6, t - 0.22))) * (1.0 - ei(seg(b, t - 0.2, t)))
                + 0.12 * hop(b, t, t + 0.25)
                + 0.7 * soft(seg(b, 0.4, 0.9));
            let flat = hop(b, t - 0.02, t + 0.3);
            let hits = on(up(eye, 34.0 - 8.0 * flat));
            let head = (hits.0 + side * 14.0 * raised, hits.1 + 150.0 * raised);
            let a = lerp(1.05, -0.75, raised);
            let hand = (head.0 + side * LONG * dmath::cos(a), head.1 + LONG * dmath::sin(a));
            let grows = |q: P2| along(on(root), q, out);
            let (head, hand) = (grows(head), grows(hand));
            let elbow = grows((on(root).0 + side * 66.0, 0.5 * (on(root).1 + hand.1) - 26.0));
            let mut arm = Tool::new(page);
            arm.taper(&[on(root), elbow, hand], 6.0, 6.0, STEEL);
            fx.tool(arm);
            let r = lerp(12.0, 38.0, out);
            let (dx, dy) = ((head.0 - hand.0) / LONG, (head.1 - hand.1) / LONG);
            let past = |k: f64| (hand.0 - k * dx, hand.1 - k * dy);
            let mut mallet = Tool::new(page.moved(moved(page.at, (0.0, 6.0, 6.0))));
            let lifted = |q: P2| (q.0, q.1);
            mallet
                .rod(lifted(past(26.0)), lifted(head), 6.5, STICK)
                .dot(lifted(hand), 11.0, STEEL)
                .oval(
                    lifted(head),
                    r * (1.0 + 0.22 * flat),
                    r * (0.92 - 0.26 * flat),
                    [206.0, 190.0, 200.0],
                )
                .oval(
                    (head.0 - 0.08 * r, head.1 + 0.14 * r),
                    r * (0.82 + 0.22 * flat),
                    r * (0.7 - 0.2 * flat),
                    FELT,
                )
                .flat();
            fx.tool(mallet);
        }
    }
}

/// How long the stick of a mallet is.
const LONG: f64 = 116.0;
