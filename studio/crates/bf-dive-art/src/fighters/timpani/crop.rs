//! CROP CIRCLE: a round field of wheat on nine squares, the enemy that is dragged through it as a pen, and the two giant
//! mallets that stamp the eyes.

use super::super::prelude::*;
use super::saucer::{FELT, STEEL, STICK};
use super::soft;

type P2 = (f64, f64);

/// How far the field goes from its middle, and how high the wheat stands.
const FIELD: f64 = 162.0;
const HIGH: f64 = 46.0;
/// The grin: an arc round the middle, from one end to the other, and half as wide as the road that is pressed.
const GRIN: f64 = 90.0;
const ENDS: f64 = 0.24;
const ROAD: f64 = 22.0;
/// The eyes: where, how wide and how deep. (So far up that the ball that ends as the nose is below them.)
const EYE: P2 = (74.0, -80.0);
const PUPIL: P2 = (24.0, 32.0);
/// When the mallets come down: first the left one, then the right one.
const STAMPS: [f64; 2] = [-0.3, 0.0];

const EARTH: V3 = [56.0, 36.0, 24.0];
const DARK: V3 = [46.0, 20.0, 24.0];
const LIES: V3 = [104.0, 66.0, 36.0];
const DEEP: V3 = [132.0, 78.0, 26.0];
const STEMS: V3 = [214.0, 150.0, 48.0];
const EARS: [V3; 3] = [[250.0, 190.0, 62.0], [236.0, 168.0, 46.0], [255.0, 208.0, 88.0]];
const TIPS: V3 = [255.0, 240.0, 164.0];

/// How far apart the stalks stand in a row, and how many rows there are. (Two rows are one piece of the picture.)
const STEP: f64 = 12.0;
const ROWS: i32 = 16;

/// When the pen is on the boards, and when it lifts off again.
const DOWN: f64 = -2.4;
const OFF: f64 = -0.8;

/// One stalk of wheat.
struct Stalk {
    /// Which one of its row it is.
    i: i32,
    /// Where it stands, how high, and how far its ear hangs over to the right.
    at: P2,
    high: f64,
    lean: f64,
    /// Which gold it is.
    kind: usize,
}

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

    /// How high the wheat at floor point `q` may stand at beat `b`: not at all where it is pressed flat, and right before that
    /// only so high that it doesn't hide it.
    fn room(&self, q: P2, b: f64) -> f64 {
        const FREE: f64 = 1.3 * HIGH;
        // (over an oval round `at` that is pressed by `k`)
        let over = |at: P2, rx: f64, ry: f64, k: f64| {
            let x = (q.0 - at.0) / rx;
            let deep = ry * (1.0 - x * x).max(0.0).sqrt();
            let before = q.1 - at.1 - deep;
            if deep <= 0.0 || before < -2.0 * deep {
                FREE
            } else {
                lerp(FREE, (before.max(0.0) / 0.86).min(FREE), k)
            }
        };
        let done = Crop::drawn(b);
        let road = (0..=26).map(|i| {
            let u = f64::from(i) / 26.0;
            let k = if b < DOWN { 0.0 } else { seg(done, u - 0.02, u + 0.03) };
            over(grin(self.mid, u), ROAD, ROAD, k)
        });
        let eyes = self
            .eyes()
            .map(|(at, eye)| over(eye, PUPIL.0, PUPIL.1, seg(b, at - 0.03, at + 0.03)));
        // (and whoever was the pen is seen, as the nose)
        let nose = over(self.ends, 40.0, 18.0, seg(b, -0.03, 0.05));
        road.chain(eyes).fold(nose, f64::min)
    }

    /// The field at beat `b`: it shoots up from the middle, and sinks away at last, here and there.
    pub fn field(&self, fx: &mut Fx, b: f64, seed: u32) {
        let gone = seg(b, 1.7, 3.6);
        if gone >= 1.0 {
            return;
        }
        self.ground(fx, b, 1.0 - ei(gone), seed);
        for piece in 0..ROWS / 2 {
            let rows = [2 * piece, 2 * piece + 1].map(|row| self.row(fx, row, b, gone, seed));
            // (as near as its row at the back: it must not hide whoever stands before that one)
            let page = Place::facing((self.mid.0, self.row_at(2 * piece) - 8.0, 40.0), 0.0);
            let on = |q: P2, h: f64| {
                let y = h - page.at.2 - q.1 + page.at.1;
                (q.0 - page.at.0, y * std::f64::consts::FRAC_1_SQRT_2)
            };
            let mut wheat = Tool::new(page);
            for row in &rows {
                // the stems of all that stand side by side, dark between them
                for strip in row.chunk_by(|a, b| b.i - a.i == 1) {
                    let (Some(first), Some(last)) = (strip.first(), strip.last()) else {
                        continue;
                    };
                    let half = 0.5 * STEP;
                    let mut edge = vec![on((first.at.0 - half, first.at.1), 0.0)];
                    edge.extend(strip.iter().map(|w| on((w.at.0 + 0.4 * w.lean, w.at.1), 0.62 * w.high)));
                    edge.push(on((last.at.0 + half, last.at.1), 0.0));
                    wheat.slab(&edge, DEEP).flat();
                }
                for w in row {
                    // an ear hangs over to the side the wind blows
                    let on = |lean: f64, k: f64| on((w.at.0 + lean * w.lean + 8.0 * k * k * k, w.at.1), k * w.high);
                    wheat.rod(on(0.0, 0.0), on(0.4, 0.5), 1.0, STEMS).flat();
                    wheat.taper(
                        &[on(0.4, 0.5), on(0.65, 0.76), on(0.9, 0.92), on(1.0, 1.0)],
                        4.8,
                        2.2,
                        EARS[w.kind],
                    );
                    wheat.dot(on(1.0, 1.0), 1.8, TIPS).flat();
                }
            }
            fx.tool(wheat);
        }
    }

    /// How far down the stage a row of the wheat stands.
    fn row_at(&self, row: i32) -> f64 {
        self.mid.1 + FIELD * (2.0 * (f64::from(row) + 0.5) / f64::from(ROWS) - 1.0)
    }

    /// The stalks of a row that stand in beat `b`, from left to right; `gone` says how much of the field has sunk away.
    fn row(&self, fx: &Fx, row: i32, b: f64, gone: f64, seed: u32) -> Vec<Stalk> {
        let pen = self.over(b);
        let ploughs = there(b, DOWN, OFF, 0.2);
        let stalk = |i: i32| {
            let chance = |k: i32| dice(seed, (4 * (row * 64 + i + 32) + k) as u64);
            let x = self.mid.0 + STEP * (f64::from(i) + if row % 2 == 0 { 0.0 } else { 0.5 });
            let at = (x + 5.0 * (chance(0) - 0.5), self.row_at(row) + 8.0 * (chance(1) - 0.5));
            let far = dist(at, self.mid);
            if far > FIELD - 4.0 || !fx.over_boards(at) {
                return None;
            }
            let late = 0.45 * far / FIELD;
            let sinks = 0.55 * chance(2);
            let high = HIGH
                * (0.8 + 0.4 * chance(3))
                * spring(seg(b, -3.75 + late, -3.05 + late))
                * (1.0 - ei(seg(gone, sinks, sinks + 0.45)));
            let high = high.min(self.room(at, b));
            // the wind goes over it, and it bends away from the pen
            let wind = 5.0 * wave(0.3 * b - 0.0075 * at.0 + 0.004 * at.1);
            let near = ploughs * (1.0 - dist(at, pen) / 96.0).max(0.0);
            let lean = wind + 26.0 * near * ((at.0 - pen.0) / 24.0).clamp(-1.0, 1.0);
            (high > 12.0).then_some(Stalk {
                i,
                at,
                high,
                lean: lean * high / HIGH,
                kind: (3.0 * chance(2)) as usize % 3,
            })
        };
        (-14..=14).filter_map(stalk).collect()
    }

    /// The earth it grows from, `k` of it still there, and the pressed straw, darker than all the rest.
    fn ground(&self, fx: &mut Fx, b: f64, k: f64, seed: u32) {
        let r = (FIELD - 2.0) * seg(b, -3.7, -3.25);
        if r < 1.0 || k <= 0.0 {
            return;
        }
        let done = if b < DOWN { -1.0 } else { Crop::drawn(b) };
        let mut pen = fx.floor();
        pen.disc(self.mid, r, EARTH, k);
        for i in 0..=26 {
            let u = f64::from(i) / 26.0;
            if u <= done {
                pen.disc(grin(self.mid, u), ROAD + 5.0, DARK, k);
            }
        }
        for i in 0..46_u32 {
            let u = f64::from(i) / 45.0;
            if u <= done {
                // (the stalks lie the way the pen went)
                let chance = |n: u32| dice(seed + 5, u64::from(3 * i + n)) - 0.5;
                let (at, on) = (grin(self.mid, u), grin(self.mid, u + 0.02));
                let way = angle(at, on) + 0.7 * chance(0);
                let c = polar(at, way + 0.5 * dmath::PI, 1.7 * ROAD * chance(1));
                pen.line(
                    polar(c, way, -9.0),
                    polar(c, way, 9.0),
                    3.4,
                    LIES,
                    k * (0.75 + 0.5 * chance(2)),
                );
            }
        }
        for (n, (at, eye)) in self.eyes().into_iter().enumerate() {
            if b < at {
                continue;
            }
            pen.ellipse(eye, PUPIL.0 + 4.0, PUPIL.1 + 4.0, DARK, k);
            for i in 0..9_u32 {
                // (and round and round under a mallet)
                let turns = dmath::TAU * f64::from(i) / 9.0 + dice(seed + n as u32, u64::from(i));
                let on = |a: f64| {
                    let r = 0.45 + 0.35 * dice(seed + 9, u64::from(i));
                    (eye.0 + PUPIL.0 * r * dmath::cos(a), eye.1 + PUPIL.1 * r * dmath::sin(a))
                };
                pen.line(on(turns), on(turns + 0.8), 3.4, LIES, 0.75 * k);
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
                fx.chips((x, y, 26.0), None, age, 0.5, 5, 230.0, EARS[2], u64::from(seed + i));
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
