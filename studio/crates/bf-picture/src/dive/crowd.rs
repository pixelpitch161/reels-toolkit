//! The crowd's part (design 6.1, 6.2; the kit's `hands7`, `surf7`, `fallen12`, `crowd11`, `crowdJump11`): the hands
//! catching each dive (VD2) and carrying the fallen fighter to its own side's speaker stack (VC3; in a Free For All
//! the nearer stack), where it watches the rest of the match (or, in a one on one, until the round card puts it
//! back on the stage); the crowd jumping and holding up phones when a special fires (XV3, the picture only: there are
//! no crowd sounds); and the requester's sign held up in the front rows.
//!
//! A fighter that fell into a hole drops under the stage and comes out at the front, where the crowd picks it up the
//! same way. Every time here is the picture's time.

use bf_core::dmath;
use bf_stagedive::lineup::Kind;
use bf_stagedive::record::{Match, TurnPlay};

use super::camera::catch_spot;
use super::fighters::{BallLook, ball, ball_radius, seg};
use super::pen::Pen;
use super::places::Places;
use super::sprites::{BallSprites, RequestArt};
use super::stage::{CROWD, Geo, INK, mix};
use crate::camera::V3;
use crate::config::{H, W};

/// How long the hands hold a fighter where they caught it before they carry it off, in seconds (the kit's CATCH).
pub const CATCH: f64 = 0.5;
/// How fast the crowd carries a fighter, in world pixels a second.
const CARRY: f64 = 210.0;
/// The fallen watch from this far in from the frame's side.
const STACK_X: f64 = 22.0;
/// The first fallen watches at this height under its stack; each next one a little lower.
const STACK_Y: f64 = 232.0;
/// How far apart the fallen under one stack sit.
const STACK_STEP: f64 = 36.0;

/// One fighter caught by the crowd.
#[derive(Clone, Debug, PartialEq)]
pub struct Catch {
    /// The fighter.
    pub who: usize,
    /// When it lands in the crowd.
    pub t: f64,
    /// Where the hands catch it.
    pub spot: (f64, f64),
    /// Where it watches from, under its stack.
    pub seat: (f64, f64),
    /// Whether that is the right-hand stack.
    pub right: bool,
    /// When it leaves the crowd (the round card's end that puts it back), or never.
    pub end: f64,
}

/// The crowd's part over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd {
    geo: Geo,
    /// Every catch, in landing order.
    pub catches: Vec<Catch>,
    /// When each special lands its first push (its one).
    specials: Vec<f64>,
    /// Every dive that lands in the crowd (not a hole).
    dives: Vec<f64>,
}

/// `u` eased in and out.
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Crowd {
    /// The crowd's part in the recorded match `m` on the stage `geo`.
    pub fn new(m: &Match, geo: &Geo) -> Crowd {
        let mut catches: Vec<Catch> = Vec::new();
        let mut dives = Vec::new();
        let places = Places::new(m);
        for (i, turn) in m.turns.iter().enumerate() {
            for o in &turn.outs {
                let spot = if o.hole {
                    // under the stage and out at the front, below the hole's column
                    (geo.tc(f64::from(o.over.c), 0.0).0, geo.front() + geo.face() + 18.0)
                } else {
                    dives.push(o.t);
                    catch_spot(m, geo, &places, turn, o)
                };
                let end = m.turns[i + 1..]
                    .iter()
                    .find(|x| matches!(x.play, TurnPlay::RoundCard { .. }))
                    .map_or(f64::INFINITY, |x| x.t_end);
                let side = m.fighters.get(o.who).map_or(0, |f| f.side);
                let right = if m.kind == Kind::FreeForAll {
                    spot.0 > W as f64 / 2.0
                } else {
                    side == 1
                };
                catches.push(Catch {
                    who: o.who,
                    t: o.t,
                    spot,
                    seat: (0.0, 0.0),
                    right,
                    end,
                });
            }
        }
        catches.sort_by(|a, b| a.t.total_cmp(&b.t).then(a.who.cmp(&b.who)));
        // each stack seats its fallen top down, in the order they landed, afresh each round
        for i in 0..catches.len() {
            let c = &catches[i];
            let k = catches[..i]
                .iter()
                .filter(|o| o.right == c.right && o.end > c.t)
                .count();
            let x = if c.right { W as f64 - STACK_X } else { STACK_X };
            catches[i].seat = (x, STACK_Y + k as f64 * STACK_STEP);
        }
        let specials = m
            .turns
            .iter()
            .filter(|t| matches!(t.play, TurnPlay::Special { .. }))
            .map(|t| t.t_one)
            .collect();
        Crowd {
            geo: *geo,
            catches,
            specials,
            dives,
        }
    }

    /// How far the crowd jumps at `t`, in world pixels: as a dive lands in it, and wildly when a special fires
    /// (`crowdJump11`).
    pub fn jump(&self, t: f64) -> f64 {
        let dive = self.dives.iter().fold(0.0f64, |j, &d| {
            let u = (t - d) / 0.5;
            if (0.0..=1.0).contains(&u) {
                j.max(dmath::sin(u * dmath::PI))
            } else {
                j
            }
        });
        let wild = self.specials.iter().fold(0.0f64, |j, &e| {
            if t < e - 0.45 || t >= e + 2.4 {
                return j;
            }
            let k = dmath::sin((t - e) * dmath::PI * 2.4).abs()
                * ((t - e + 0.45) / 0.3).clamp(0.0, 1.0)
                * (1.0 - seg(t, e + 1.6, e + 2.4));
            j.max(k)
        });
        7.0 * dive.max(wild)
    }

    /// Where catch `c`'s fighter is at `t` and whether the crowd is still carrying it, or `None` before it lands
    /// and after it leaves.
    pub fn place(&self, c: &Catch, t: f64) -> Option<((f64, f64), bool)> {
        let age = t - c.t;
        if age < 0.0 || t >= c.end {
            return None;
        }
        let s = (c.spot.0, c.spot.1 - 4.0);
        if age < CATCH {
            return Some(((s.0, s.1 - 6.0 * dmath::sin(age / CATCH * dmath::PI)), true));
        }
        // to its stack: along the front rows first when it came over the front, then up the side
        let fy = self.geo.front() + self.geo.face() + 48.0;
        let same = (s.0 > W as f64 / 2.0) == c.right && s.1 < fy;
        let path: Vec<(f64, f64)> = if same {
            vec![s, c.seat]
        } else {
            vec![s, (s.0, fy.max(s.1)), (c.seat.0, fy.max(s.1)), c.seat]
        };
        let lens: Vec<f64> = path
            .windows(2)
            .map(|p| dmath::hypot(p[1].0 - p[0].0, p[1].1 - p[0].1))
            .collect();
        let total: f64 = lens.iter().sum();
        let dur = (total / CARRY).max(0.5);
        let u = ease((age - CATCH) / dur);
        if u >= 1.0 {
            return Some((c.seat, false));
        }
        let mut d = u * total;
        let mut j = 0;
        while j + 1 < lens.len() && d > lens[j] {
            d -= lens[j];
            j += 1;
        }
        let w = if lens[j] > 0.0 {
            (d / lens[j]).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (a, b) = (path[j], path[j + 1]);
        Some(((a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w), true))
    }

    /// The catches, the carried and the watching fallen at `t`, over the crowd; `colors`, `rings` and `sprites` by
    /// fighter.
    pub fn draw(&self, pen: &mut Pen, t: f64, colors: &[V3], rings: &[V3], sprites: &[BallSprites]) {
        let (r0, k) = (ball_radius(&self.geo), self.geo.k());
        for c in &self.catches {
            let Some(((x, y), moving)) = self.place(c, t) else {
                continue;
            };
            let age = t - c.t;
            if moving {
                hands(pen, (x, y), age, k);
            }
            let r = r0 * if moving { 1.0 } else { 0.88 };
            let angle = if moving {
                dmath::sin(age * 7.0) * 0.4
            } else {
                dmath::sin(t * 6.0) * 0.12
            };
            let ring = rings.get(c.who).copied().unwrap_or([200.0; 3]);
            pen.disc((x, y), r * 1.5, ring, 0.12);
            let look = BallLook {
                col: colors.get(c.who).copied().unwrap_or([200.0; 3]),
                ring,
                angle,
                squash: 1.0,
                alpha: 1.0,
                white: if age < 0.2 { 1.0 - age / 0.2 } else { 0.0 },
            };
            ball(pen, sprites.get(c.who), (x, y), r, k, &look);
        }
    }

    /// The phones held up in the front rows while a special fires (`crowd11`), at `t`, `lift` higher as the crowd
    /// jumps.
    pub fn draw_phones(&self, pen: &mut Pen, t: f64, lift: f64) {
        let Some(&e) = self.specials.iter().find(|&&e| t >= e - 0.45 && t < e + 3.0) else {
            return;
        };
        let u = ((t - e + 0.45) / 0.3).clamp(0.0, 1.0) * (1.0 - seg(t, e + 2.4, e + 3.0));
        let base = self.geo.front() + self.geo.face() + 30.0;
        let room = (H as f64 - base - 30.0).max(40.0);
        for i in 0..46u32 {
            let x = 10.0 + f64::from(i * 97 % 340);
            let y = base + f64::from(i * 53) % room + dmath::sin(t * 6.0 + f64::from(i)) * 3.0 - lift;
            let lit = dmath::sin(t * 17.0 + f64::from(i) * 1.9) > 0.86;
            pen.disc((x, y - 4.0), 9.0, [255.0; 3], 0.12 * u);
            let screen = if lit {
                [255.0; 3]
            } else {
                [0xcf as f64, 0xe6 as f64, 255.0]
            };
            pen.rrect_edged(x - 3.0, y - 9.0, 6.0, 9.0, 1.5, mix(INK, screen, u), INK, 1.2);
        }
    }

    /// The requester's sign held up over a fan's head in the front rows, on the side of the fighter it backs, at
    /// `lift` as the crowd jumps.
    pub fn draw_sign(&self, pen: &mut Pen, request: &RequestArt, backs_right: bool, lift: f64) {
        let Some(handle) = request.handles.first().filter(|h| !h.is_empty()) else {
            return;
        };
        let (x0, y) = self.sign_spot(handle, backs_right);
        let y = y - lift;
        let m = crate::font::text_mask(handle, 1);
        let (w, h) = (m.w as f64 + 8.0, 11.0);
        let (hx, rh) = (x0 + w / 2.0, 6.5);
        let body = mix(CROWD[3], [0.0; 3], 0.45);
        // the holder, arms up to the board's lower corners
        let (top, bottom) = (y, y + h);
        for side in [-1.0, 1.0] {
            pen.line(
                (hx + side * rh * 0.7, bottom + rh * 2.6),
                (hx + side * (w / 2.0 - 3.0), bottom),
                3.0,
                body,
                1.0,
            );
        }
        pen.ellipse((hx, bottom + rh * 4.6), rh * 1.75, rh * 1.6, body, 1.0);
        pen.disc((hx, bottom + rh * 2.6), rh, body, 1.0);
        pen.rect(x0 - 1.0, top - 1.0, w + 2.0, h + 2.0, INK, 1.0);
        pen.rect(x0, top, w, h, [244.0, 240.0, 226.0], 1.0);
        pen.rect(x0, bottom - 2.0, w, 2.0, [200.0, 192.0, 170.0], 1.0);
        pen.mask(&m, (x0 + 4.0, top + 2.0), 1.0, INK, 1.0);
    }

    /// The sign's top left for `handle`, held over the front rows: left of the middle for the left side, right of
    /// it for the right.
    pub fn sign_spot(&self, handle: &str, right: bool) -> (f64, f64) {
        let w = crate::font::text_mask(handle, 1).w as f64 + 8.0;
        let cx = if right { 262.0 } else { 98.0 };
        let x0 = (cx - w / 2.0).clamp(6.0, W as f64 - 6.0 - w);
        (x0, self.geo.front() + self.geo.face() + 4.0)
    }
}

/// Raised hands under a carried fighter at `(x, y)` (`hands7`), `age` after the catch.
fn hands(pen: &mut Pen, (x, y): (f64, f64), age: f64, k: f64) {
    for i in 0..5 {
        let fi = f64::from(i);
        let hx = x - 22.0 + fi * 11.0;
        let hy = y + 12.0 + f64::from(((i as i64) + (age * 8.0).floor() as i64).rem_euclid(2) as u8) * 4.0;
        pen.line(
            (hx + (fi - 2.0) * 3.0, hy + 26.0),
            (hx, hy),
            4.5 * k.max(0.8),
            [0x14 as f64, 0x14 as f64, 0x1a as f64],
            1.0,
        );
        pen.disc((hx, hy), 3.8, [0x2c as f64, 0x2c as f64, 0x36 as f64], 1.0);
    }
}
