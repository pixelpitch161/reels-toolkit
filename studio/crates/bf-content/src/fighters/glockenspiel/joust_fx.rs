//! What happens round the JOUST's horses and lances: the tilt rail, the graze, the burst, the corner, chips and prints of
//! hooves, steam, and the two lines under the number.

use bf_core::dmath::{self, PI};
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::V3;
use bf_picture::font;
use bf_picture::look::{CanvasCtx, FrameCtx, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::joust::{BEND, CROSS, LANE, RIM, Riders, SHATTER, SLAM, Steed, Tilt};
use super::joust_art::Showing;
use super::joust_lance::{draw_tip, gap, stripes};
use super::ricochet::text;
use super::steel::{
    self, INK, P2, Pen, WHITE, brightness, cast, floor_colour, lit, mix, on_screen, ramp, rnd, scale, spring, ss,
    times, to_ud, ud, world,
};

// ------------------------------------------------------------------ numbers

const STAR_GOLD: V3 = [255.0, 214.0, 92.0];
/// The rail: half its length, its height, half its depth (ring units), a stripe's length.
const RAIL: f64 = 3.25;
const RAIL_HIGH: f64 = 0.42;
const RAIL_DEEP: f64 = 0.09;
const STRIPE: f64 = 0.5;
/// The lit edge of a slot in the floor.
const SLOT_EDGE: V3 = [84.0, 108.0, 160.0];
/// Beats: it rises from the middle outward; it falls back piece after piece, from where the lance burst.
const RAIL_UP: f64 = 1.5;
const SLOT_OPENS: f64 = 1.1;
const RAIL_DOWN: f64 = 7.3;

/// What a drawing needs to know.
pub(super) struct Stage<'a> {
    pub p: &'a PictureCtx,
    pub f: &'a FrameCtx<'a>,
    pub j: &'a Tilt,
    pub k: usize,
    pub b: f64,
    pub riders: Riders,
}

impl Stage<'_> {
    pub fn pen<'a>(&self, fr: &'a mut Frame, u: f64, d: f64) -> Pen<'a> {
        let z = self.f.cam.depth(&[world(ud(u, d), R)])[0];
        Pen { fr, clip: None, z }
    }

    /// The arena's light on something upright at (`u`, `d`).
    pub fn lit(&self, u: f64, d: f64) -> V3 {
        lit(self.p, self.f, [0.0, 0.6, 0.8], world(ud(u, d), 1.0))
    }

    /// The middle of ball `mine` on the screen at beat `b` of the ride.
    pub fn ball(&self, mine: bool, b: f64) -> P2 {
        self.j.on_screen(self.f.cam, mine, b)
    }

    // -------------------------------------------------------------- the horses

    /// Horse `mine`, and the black one's breath.
    pub fn horse(&self, fr: &mut Frame, mine: bool) {
        let Some(s) = self.j.steed(mine, self.b) else {
            return;
        };
        let foot = on_screen(self.f.cam, ud(s.u, s.d), 0.0);
        let mut pen = self.pen(fr, s.u, s.d);
        let deep = 112.0 * s.sunk;
        if s.sunk > 0.0 {
            slot(
                &mut pen,
                foot,
                56.0,
                8.0,
                ss(0.0, 0.15, s.sunk) * (1.0 - ss(0.86, 1.0, s.sunk)),
            );
        }
        let show = Showing {
            at: (foot.0, foot.1 - s.y + deep),
            face: s.face,
            wide: s.wide,
            thick: 7.0,
            back: 1.0,
            light: self.lit(s.u, s.d),
            rim: 1.0 - ramp(0.1, 0.24, brightness(floor_colour(self.p, ud(s.u, s.d), self.f.t))),
            floor: if s.sunk > 0.0 {
                foot.1.round() + 4.0
            } else {
                f64::INFINITY
            },
        };
        s.horse.cel().show(&mut pen, &show);
        if !mine {
            self.steam(&mut pen);
        }
    }

    /// Two jets out of the black horse's nostrils: at every other stride, and long ones while it waits and strains.
    fn steam(&self, pen: &mut Pen<'_>) {
        const LIFE: f64 = 0.34;
        let puffs = (0..64).map(|i| 1.6 + 0.09 * f64::from(i)).filter(|&at| {
            let long = (4.2..4.42).contains(&at) || (4.72..4.95).contains(&at) || (BEND..SHATTER).contains(&at);
            let short = (at * 2.0).rem_euclid(1.0) < 0.19 && at < SHATTER;
            long || short
        });
        for (n, at) in puffs.enumerate() {
            let age = (self.b - at) * self.j.beat;
            if !(0.0..LIFE).contains(&age) {
                continue;
            }
            let Some(s) = self.j.steed(false, at) else {
                continue;
            };
            if s.wide < 0.9 {
                continue;
            }
            let u = age / LIFE;
            let foot = on_screen(self.f.cam, ud(s.u, s.d), 0.0);
            let q = s.horse.nostril();
            let r = rnd(31, n as u64);
            let go = 1.0 - (1.0 - u) * (1.0 - u);
            let c = (
                foot.0 + s.face * (q.0 + 4.0 + (13.0 + 7.0 * r) * go),
                foot.1 + q.1 + (7.0 - 6.0 * r) * go - 9.0 * u * u,
            );
            let size = (2.2 + 2.4 * go) * (1.0 - ramp(0.55, 1.0, u));
            if size > 0.7 {
                pen.oval(c, size + 1.0, 0.85 * size + 1.0, INK, 0.55);
                pen.oval(c, size, 0.85 * size, [206.0, 210.0, 232.0], 1.0);
                pen.oval(
                    (c.0 - 0.3 * size, c.1 - 0.35 * size),
                    0.55 * size,
                    0.45 * size,
                    WHITE,
                    1.0,
                );
            }
        }
    }

    // -------------------------------------------------------------- the rail

    /// The rail between the lanes, piece by piece out of its slot.
    pub fn rail(&self, fr: &mut Frame) {
        let mut pen = self.pen(fr, 0.0, 0.0);
        let cam = self.f.cam;
        let at = |u: f64, d: f64, y: f64| on_screen(cam, ud(u, d), y);
        let n = (2.0 * RAIL / STRIPE).round() as i32;
        let light = self.lit(0.0, 0.0);
        // the slot it stands in
        let open = rail_slot(self.b, self.j);
        let long = RAIL * open + 0.06;
        if open > 0.0 {
            let deep = 0.11 * open;
            let slot = [
                at(-long, -deep, 0.0),
                at(long, -deep, 0.0),
                at(long, deep, 0.0),
                at(-long, deep, 0.0),
            ];
            pen.poly(&slot, INK, 1.0);
            pen.line(slot[3], slot[2], 1.0, SLOT_EDGE, 1.0);
        }
        let cols = stripes(true);
        for i in 0..n {
            let (a, b) = (-RAIL + STRIPE * f64::from(i), -RAIL + STRIPE * f64::from(i + 1));
            let h = rail_height(self.b, self.j, (a + b) / 2.0);
            if h < 0.03 {
                continue;
            }
            let col = cols[(i % 2) as usize];
            let front = [
                at(a, RAIL_DEEP, 0.0),
                at(b, RAIL_DEEP, 0.0),
                at(b, RAIL_DEEP, h),
                at(a, RAIL_DEEP, h),
            ];
            let top = [
                at(a, RAIL_DEEP, h),
                at(b, RAIL_DEEP, h),
                at(b, -RAIL_DEEP, h),
                at(a, -RAIL_DEEP, h),
            ];
            pen.path(&front, true, 3.0, INK, 1.0);
            pen.path(&top, true, 3.0, INK, 1.0);
            let low = front[0].1;
            pen.poly_by(&front, |_, y| {
                let k = if low - y < 2.6 { 0.55 } else { 0.76 };
                (times(scale(col, k), light), 1.0)
            });
            pen.poly(&top, times(mix(col, WHITE, 0.22), light), 1.0);
        }
        // a gilt knob on each end
        for s in [-1.0, 1.0] {
            let h = rail_height(self.b, self.j, s * (RAIL - 0.1));
            if h > 0.1 {
                draw_tip(&mut pen, at(s * RAIL, 0.0, h + 0.16), light);
            }
        }
    }

    // -------------------------------------------------------------- the graze

    /// The first pass: the lances scrape over each other's riders, sparks along the way, and a hard knock in the middle.
    pub fn clash(&self, fr: &mut Frame) {
        let q = to_ud(self.f.fs[1 - self.k].p);
        let mut pen = self.pen(fr, q[0], q[1]);
        pen.z += 0.02;
        let (b, beat) = (self.b, self.j.beat);
        for i in 0..34_u64 {
            // struck off between the lances' first touch and the knock, most of them in the knock
            let at = if i < 14 { CROSS - 0.3 + 0.3 * rnd(11, i) } else { CROSS };
            let life = 0.16 + 0.2 * rnd(12, i);
            let age = (b - at) * beat;
            if !(0.0..life).contains(&age) {
                continue;
            }
            let mine = i % 2 == 0;
            let (me, foe) = (self.ball(true, at), self.ball(false, at));
            let from = if mine {
                (foe.0, foe.1 - RIM - 1.0)
            } else {
                (me.0, me.1 + RIM + 1.0)
            };
            let s = self.j.side(mine);
            let (vx, vy) = (
                s * (110.0 + 270.0 * rnd(13, i)),
                if mine { -1.0 } else { 0.35 } * (30.0 + 130.0 * rnd(14, i)),
            );
            let pos = |t: f64| (from.0 + vx * t, from.1 + vy * t + 260.0 * t * t);
            let (h, t) = (pos(age), pos((age - 0.05).max(0.0)));
            let col = [WHITE, STAR_GOLD, if mine { steel::SKY } else { [255.0, 120.0, 112.0] }][(i % 3) as usize];
            pen.line(t, h, 3.0, INK, 1.0);
            pen.line(t, h, 1.4, col, 1.0);
        }
        let age = (b - CROSS) * beat;
        if (0.0..0.12).contains(&age) {
            let (me, foe) = (self.ball(true, CROSS), self.ball(false, CROSS));
            let c = ((me.0 + foe.0) / 2.0, (me.1 + foe.1) / 2.0 - 4.0);
            let u = age / 0.12;
            // the balls hide its middle: it shows left and right between them
            for i in 0..6 {
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                let a = (f64::from(i / 2) - 1.0) * 0.2;
                let far = 88.0 + 30.0 * rnd(17, i as u64);
                let col = if i / 2 == 1 { STAR_GOLD } else { WHITE };
                ray(
                    &mut pen,
                    c,
                    (s * dmath::cos(a), dmath::sin(a)),
                    (40.0 + 40.0 * u, far),
                    6.0,
                    col,
                );
            }
            star(&mut pen, c, 50.0 * (1.0 - 0.6 * u), 12, 0.3, STAR_GOLD);
            star(&mut pen, c, 38.0 * (1.0 - 0.6 * u), 10, 0.6, WHITE);
        }
    }

    // -------------------------------------------------------------- the burst

    /// The lance breaks on the enemy: a star on the spot, and hard lines the way the lance went.
    pub fn burst(&self, fr: &mut Frame) {
        let q = to_ud(self.f.fs[1 - self.k].p);
        let mut pen = self.pen(fr, q[0], q[1]);
        pen.z += 0.02;
        let age = (self.b - SHATTER) * self.j.beat;
        let pts = self.bow(SHATTER - 1e-6);
        let c = pts[pts.len() - 1];
        let face = self.j.facing(true, SHATTER);
        let hold = 0.12;
        let u = ramp(hold, hold + 0.16, age);
        if u < 1.0 {
            for i in 0..13_u64 {
                let v = (i as f64 - 6.0) / 6.0;
                let a = 0.12 + 0.95 * v + 0.1 * (rnd(21, i) - 0.5);
                let way = (face * dmath::cos(a), dmath::sin(a));
                let far = (150.0 - 70.0 * v.abs()) * (0.75 + 0.45 * rnd(22, i));
                let near = 26.0 + (far - 30.0) * u;
                let col = if i % 3 == 1 { STAR_GOLD } else { WHITE };
                ray(&mut pen, c, way, (near, far), 8.0 - 3.0 * v.abs(), col);
            }
            // and a few back past the hand
            for i in 0..5_u64 {
                let a = 0.5 * (i as f64 - 2.0) - 0.25;
                let way = (-face * dmath::cos(a), dmath::sin(a));
                ray(
                    &mut pen,
                    c,
                    way,
                    (22.0 + 30.0 * u, 44.0 + 18.0 * rnd(23, i)),
                    5.0,
                    steel::SKY,
                );
            }
        }
        let u = ramp(hold, hold + 0.1, age);
        if u < 1.0 {
            let k = 1.0 - 0.75 * u;
            star(&mut pen, c, 34.0 * k, 11, 0.2, STAR_GOLD);
            star(&mut pen, c, 23.0 * k, 9, 0.5, WHITE);
        }
    }

    /// The enemy hits the corner: hard lines away from the post, up and down along it and back over the ropes.
    pub fn corner(&self, fr: &mut Frame) {
        const LIFE: f64 = 0.16;
        let u = (self.b - SLAM) * self.j.beat / LIFE;
        if u >= 1.0 {
            return;
        }
        let foe = self.ball(false, SLAM);
        let mut pen = self.pen(fr, 0.0, 0.0);
        let to = -self.j.way;
        let c = (foe.0 + to * (RIM - 3.0), foe.1);
        for i in 0..8_u64 {
            // none of them over the ball
            let a = (52.0 + 19.0 * (i / 2) as f64) * PI / 180.0;
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let far = 40.0 + 26.0 * rnd(41, i);
            let col = if i % 3 == 0 { STAR_GOLD } else { WHITE };
            ray(
                &mut pen,
                c,
                (to * dmath::cos(a), s * dmath::sin(a)),
                (12.0 + (far - 12.0) * u, far),
                6.0,
                col,
            );
        }
        star(&mut pen, c, 22.0 * (1.0 - 0.7 * u), 9, 0.2, STAR_GOLD);
        star(&mut pen, c, 13.0 * (1.0 - 0.7 * u), 7, 0.5, WHITE);
    }

    // -------------------------------------------------------------- the floor's bits

    /// Chips of canvas that the hooves throw up behind them.
    pub fn chips(&self, fr: &mut Frame) {
        let cam = self.f.cam;
        let mut pen = self.pen(fr, 0.0, 0.9);
        for mine in [true, false] {
            for h in footfalls(self.j, mine, self.b, 1.0) {
                let age = (self.b - h.b) * self.j.beat;
                let floor = floor_colour(self.p, ud(h.u, h.d), self.f.t);
                let bright = brightness(floor);
                let col = if bright > 0.55 {
                    scale(floor, 0.62)
                } else {
                    mix(floor, WHITE, 0.5)
                };
                let seed = (h.b * 97.0) as u64 + u64::from(mine) * 1000;
                for i in 0..5_u64 {
                    let life = 0.2 + 0.2 * rnd(seed, i);
                    if age > life {
                        continue;
                    }
                    let back = -h.face * (1.0 + 3.6 * rnd(seed, i + 10)) * (0.5 + 0.5 * h.hard);
                    let up = (2.2 + 3.0 * rnd(seed, i + 20)) * (0.5 + 0.5 * h.hard);
                    let y = (up * age - 14.0 * age * age).max(0.0);
                    let q = ud(h.u + back * age, h.d + (rnd(seed, i + 30) - 0.4) * 1.4 * age);
                    let c = on_screen(cam, q, y);
                    let r = if i % 2 == 0 { 2.0 } else { 1.4 } * (1.0 - ramp(0.6 * life, life, age) * 0.6);
                    pen.oval(c, r + 1.0, r + 0.6, INK, 0.9);
                    pen.oval(c, r, r - 0.3, col, 1.0);
                }
            }
        }
    }
}

/// A hard line from `at.0` to `at.1` pixels out of `c`, `wide` where it starts and nothing at its end.
fn ray(pen: &mut Pen<'_>, c: P2, way: P2, at: (f64, f64), wide: f64, col: V3) {
    if at.1 - at.0 < 4.0 {
        return;
    }
    let p = |r: f64, s: f64| (c.0 + way.0 * r - way.1 * s, c.1 + way.1 * r + way.0 * s);
    let h = wide / 2.0;
    let q = [
        p(at.0, -0.3 * h),
        p(at.0 + 0.3 * (at.1 - at.0), -h),
        p(at.1, 0.0),
        p(at.0 + 0.3 * (at.1 - at.0), h),
        p(at.0, 0.3 * h),
    ];
    pen.inked(&q, col);
}

/// A star with a dark edge.
fn star(pen: &mut Pen<'_>, c: P2, r: f64, n: usize, rot: f64, col: V3) {
    pen.inked(&px::star_points(c, r, r * 0.46, n, rot), col);
}

/// The slot in the floor something sinks into, open by `open`.
fn slot(pen: &mut Pen<'_>, c: P2, rx: f64, ry: f64, open: f64) {
    if open > 0.02 {
        pen.oval((c.0, c.1 + 1.0), rx + 1.0, ry * open + 1.0, SLOT_EDGE, 1.0);
        pen.oval(c, rx, ry * open, INK, 1.0);
    }
}

// ------------------------------------------------------------------ the rail's rise

/// The beat it is broken off or done with, when it sinks.
fn rail_ends(j: &Tilt) -> f64 {
    j.stopped()
        .unwrap_or(if j.burst.is_some() { RAIL_DOWN } else { f64::INFINITY })
}

/// Whether any of it shows.
pub(super) fn rail_up(j: &Tilt, b: f64) -> bool {
    b > SLOT_OPENS && b < rail_ends(j) + 1.1
}

/// How far its slot is open.
fn rail_slot(b: f64, j: &Tilt) -> f64 {
    ss(SLOT_OPENS, RAIL_UP, b) * (1.0 - ss(0.7, 1.1, b - rail_ends(j)))
}

/// How high it stands over the floor at `u` across the ring: it comes up from the middle outward, a little too far.
fn rail_height(b: f64, j: &Tilt, u: f64) -> f64 {
    let far = u.abs() / RAIL;
    let up = spring(ramp(RAIL_UP + 0.28 * far, RAIL_UP + 0.28 * far + 0.22, b), 0.3);
    // the burst runs through it as a wave: each piece hops, and drops into the slot
    let late = 0.1 * (u + j.way * 1.3).abs();
    let down = ss(late, late + 0.2, b - rail_ends(j));
    let v = (b - SHATTER - late) / 0.3;
    let hop = if j.burst.is_some() && (0.0..1.0).contains(&v) {
        (0.24 - 0.2 * late) * dmath::sin(PI * v)
    } else {
        0.0
    };
    RAIL_HIGH * up * (1.0 - down) + hop
}

/// Its shadow.
pub(super) fn rail_shadow(j: &Tilt, b: f64, spot: V3) -> Option<Vec<(f64, f64)>> {
    let h = rail_height(b, j, 0.0);
    (h > 0.1 && b < rail_ends(j) + 0.3).then(|| {
        let q = [
            world(ud(-RAIL, 0.0), 0.0),
            world(ud(RAIL, 0.0), 0.0),
            world(ud(RAIL, 0.0), h),
            world(ud(-RAIL, 0.0), h),
        ];
        cast(&q, spot)
    })
}

// ------------------------------------------------------------------ hooves

/// Where a hoof came down: at which beat, across, toward the camera, the way it went, how hard (0 to 1).
pub(super) struct Fall {
    pub b: f64,
    pub u: f64,
    pub d: f64,
    pub face: f64,
    pub hard: f64,
}

/// Where the hooves of horse `mine` came down in the last `back` beats before `b`.
pub(super) fn footfalls(j: &Tilt, mine: bool, b: f64, back: f64) -> Vec<Fall> {
    const STEP: f64 = 1.0 / 36.0;
    /// When in its stride a pair of feet lands, and how far before the rider that is (ring units).
    const PAIRS: [(f64, f64); 2] = [(0.06, -0.52), (0.52, 1.42)];
    let mut out = Vec::new();
    let first = ((b - back).max(0.0) / STEP).ceil() as i64;
    let last = (b / STEP).floor() as i64;
    let mut was: Option<Steed> = None;
    for i in first..=last {
        let at = i as f64 * STEP;
        let Some(s) = j.steed(mine, at) else {
            was = None;
            continue;
        };
        if let Some(w) = was
            && s.horse.gait > 0.18
            && s.y <= 0.0
            && s.wide > 0.95
        {
            for (when, ahead) in PAIRS {
                let (a, z) = ((w.horse.stride - when).floor(), (s.horse.stride - when).floor());
                if z > a {
                    out.push(Fall {
                        b: at,
                        u: s.u + s.face * ahead,
                        d: s.d,
                        face: s.face,
                        hard: s.horse.gait.min(1.0),
                    });
                }
            }
        }
        was = Some(s);
    }
    out
}

/// The hoofprints on the canvas: two small shoes at each fall, open behind, a lit edge below them. They stay a while.
pub(super) fn prints(col: &mut [V3], c: &CanvasCtx<'_>, falls: &[Fall], b: f64) {
    const STAY: f64 = 2.6;
    /// A shoe's half length and half width, and how far the two of a pair stand apart.
    const SHOE: (f64, f64) = (0.105, 0.085);
    const APART: f64 = 0.13;
    let marks: Vec<(f64, f64, f64, f64)> = (falls.iter())
        .flat_map(|h| {
            let left = 1.0 - ramp(0.55 * STAY, STAY, b - h.b);
            [(-0.09, -APART), (0.09, APART)].map(|(x, y)| (h.u + h.face * x, h.d + y, h.face, left))
        })
        .collect();
    if marks.is_empty() {
        return;
    }
    for (i, px) in col.iter_mut().enumerate() {
        let q = to_ud([c.sxp[i], c.szp[i]]);
        if q[1].abs() > LANE + 0.4 {
            continue;
        }
        for &(u, d, face, left) in &marks {
            let (x, y) = ((q[0] - u) * face / SHOE.0, (q[1] - d) / SHOE.1);
            if x.abs() > 1.3 || y.abs() > 1.8 {
                continue;
            }
            let r = (x * x + y * y).sqrt();
            // it wears away from the outside in
            if r < 1.0 && r > 1.0 - 0.62 * left && !(x < -0.3 && y.abs() < 0.45) {
                *px = scale(*px, 0.55);
            } else if left > 0.5 && (1.0..1.5).contains(&r) && y > 0.5 {
                *px = mix(*px, WHITE, 0.2);
            }
        }
    }
}

/// A picture with holes: nothing is drawn on the balls, so that words pass behind them.
pub(super) struct Behind<'a> {
    pub on: &'a mut Pic,
    /// The balls' middles.
    pub balls: Vec<P2>,
}

impl Behind<'_> {
    fn free(&self, x: i32, y: i32) -> bool {
        let q = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        self.balls.iter().all(|&c| gap(q, c) > RIM + 1.0)
    }
}

impl Surface for Behind<'_> {
    fn size(&self) -> (usize, usize) {
        self.on.size()
    }

    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.free(x, y) {
            self.on.mix(x, y, col, a);
        }
    }

    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if self.free(x, y) {
            self.on.add(x, y, col, a);
        }
    }

    fn dim(&mut self, x: i32, y: i32, k: f64) {
        if self.free(x, y) {
            self.on.dim(x, y, k);
        }
    }

    fn grey(&mut self, x: i32, y: i32, k: f64) {
        if self.free(x, y) {
            self.on.grey(x, y, k);
        }
    }
}

/// The two lines under the number, `age` seconds after the enemy hit the corner at `c`: written letter by letter, and
/// wiped off the same way.
pub(super) fn words<S: Surface + ?Sized>(s: &mut S, c: P2, age: f64) {
    const LINES: [&str; 2] = ["LOSES DAILY", "SINCE 1908"];
    const LETTER: f64 = 0.028;
    const STAY: f64 = 1.05;
    if !(0.05..STAY + 0.8).contains(&age) {
        return;
    }
    for (i, line) in LINES.iter().enumerate() {
        let of = line.chars().count();
        let from = 0.05 + 0.2 * i as f64;
        let shown = (((age - from) / LETTER).floor().max(0.0) as usize).min(of);
        let gone = (((age - STAY - from) / LETTER).floor().max(0.0) as usize).min(of);
        if shown <= gone {
            continue;
        }
        let wide = |a: usize, z: usize| font::text_mask(&line[a..z], 2).w as f64;
        let x = c.0.clamp(82.0, 278.0) - wide(0, of) / 2.0;
        let left = if gone > 0 { wide(0, of) - wide(gone, of) } else { 0.0 };
        let part = &line[gone..shown];
        let w = wide(gone, shown);
        let y = c.1 + 52.0 + 17.0 * i as f64;
        text(
            s,
            part,
            (x + left + w / 2.0, y),
            2,
            if i == 0 { WHITE } else { STAR_GOLD },
            INK,
            1.0,
        );
    }
}
