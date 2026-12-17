//! The crowd's part (design 6.1, 6.2; the kit's `hands7`, `surf7`, `fallen12`, `crowd11`, `crowdJump11`): the hands
//! catching each dive (VD2) and carrying the fallen fighter to its own side's speaker stack (VC3; in a Free For All
//! the nearer stack), where it watches the rest of the match (or, in a one on one, until the round card puts it
//! back on the stage); the crowd jumping and holding up phones when a special fires (XV3, the picture only: there are
//! no crowd sounds); and the requester's sign held up in the front rows.
//!
//! The fallen sit at the inner foot of their stack's side of the frame, in the front crowd below the floor's front
//! edge (Ruling 42): a column of seats from the top down, a second column inward when it is full, so they never sit
//! over the floor or on each other. Over the last bar they leave, sinking into the crowd, so the world behind the
//! returning line-up card is frame 0's again (Ruling 43).
//!
//! A fighter that fell into a hole drops under the stage and comes out at the front, where the crowd picks it up the
//! same way. Every time here is the picture's time.

use bf_core::dmath;
use bf_stagedive::lineup::Kind;
use bf_stagedive::record::{Match, TurnPlay};

use super::camera::catch_spot;
use super::fighters::{BallLook, ball, ring_radius, ring_width, seg};
use super::pen::Pen;
use super::places::Places;
use super::sprites::{BallSprites, RequestArt};
use super::stage::{CROWD, Geo, INK, mix};
use crate::bold::px;
use crate::camera::V3;
use crate::config::{H, W};

/// How long the hands hold a fighter where they caught it before they carry it off, in seconds (the kit's CATCH).
pub const CATCH: f64 = 0.5;
/// How fast the crowd carries a fighter, in world pixels a second.
const CARRY: f64 = 210.0;
/// The inner side of the left speaker stack (the right one's mirrors it): the fallen sit at its foot, this far in
/// from the frame's side, clear of the frame's edge.
const STACK_INNER: f64 = 38.0;
/// How big a seated fallen fighter is against a fighter on the stage.
const SEATED: f64 = 0.88;
/// Seats in a column under a stack before the next column starts, inward.
const COLUMN: usize = 4;
/// The gap between two seats, and between the seats and the stage's face.
const SEAT_GAP: f64 = 2.0;
/// How long the fallen take to leave over the last bar, in beats.
const LEAVE_BEATS: f64 = 1.0;
/// How far apart the phones' spots are, across and down.
const PHONE_STEP: (f64, f64) = (32.0, 28.0);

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
    /// When the last bar starts, and a beat.
    last: f64,
    beat: f64,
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
                    // under the stage and out at the front, below the hole's column (clear of the seats)
                    let x = geo.tc(f64::from(o.over.c), 0.0).0;
                    let inner = catch_inner(geo);
                    (x.clamp(inner, W as f64 - inner), geo.front() + geo.face() + 18.0)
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
        // each stack seats its fallen in the order they landed, afresh each round
        for i in 0..catches.len() {
            let c = &catches[i];
            let k = catches[..i]
                .iter()
                .filter(|o| o.right == c.right && o.end > c.t)
                .count();
            catches[i].seat = seat(geo, k, c.right);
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
            last: (f64::from(m.clock.bars) - 1.0) * m.clock.bar,
            beat: m.clock.bar / 4.0,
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

    /// How far the fallen have left at `t`, 0 to 1: they go over the last bar's first beat.
    fn leaving(&self, t: f64) -> f64 {
        seg(t, self.last, self.last + LEAVE_BEATS * self.beat)
    }

    /// Where catch `c`'s fighter is at `t` and whether the crowd is still carrying it, or `None` before it lands
    /// and after it leaves (the round card that puts it back, or the last bar).
    pub fn place(&self, c: &Catch, t: f64) -> Option<((f64, f64), bool)> {
        let age = t - c.t;
        if age < 0.0 || t >= c.end || self.leaving(t) >= 1.0 {
            return None;
        }
        // held up where the fall lands in the hands
        let s = c.spot;
        if age < CATCH {
            return Some(((s.0, s.1 - 6.0 * dmath::sin(age / CATCH * dmath::PI)), true));
        }
        // to its seat: down (or up) the crowd clear of the seats' columns, then out along its seat's row; never over
        // the floor (the hands catch below its front edge, or beside it)
        let inner = seats_inner(&self.geo) + seat_radius(&self.geo);
        let lane = if c.right {
            s.0.min(W as f64 - inner)
        } else {
            s.0.max(inner)
        };
        let path: Vec<(f64, f64)> = vec![s, (lane, s.1), (lane, c.seat.1), c.seat];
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
        let (r0, k) = (self.geo.ball_r(), self.geo.k());
        // over the last bar they sink into the crowd and fade
        let gone = self.leaving(t);
        for c in &self.catches {
            let Some(((x, y), moving)) = self.place(c, t) else {
                continue;
            };
            let y = y + 24.0 * k * gone * gone;
            let age = t - c.t;
            if moving {
                hands(pen, (x, y), age, k);
            }
            let r = r0 * if moving { 1.0 } else { SEATED };
            let angle = if moving {
                dmath::sin(age * 7.0) * 0.4
            } else {
                dmath::sin(t * 6.0) * 0.12
            };
            let ring = rings.get(c.who).copied().unwrap_or([200.0; 3]);
            pen.disc((x, y), r * 1.2, ring, 0.12 * (1.0 - gone));
            let look = BallLook {
                col: colors.get(c.who).copied().unwrap_or([200.0; 3]),
                ring,
                angle,
                squash: 1.0,
                alpha: 1.0 - gone,
                white: if age < 0.2 { 1.0 - age / 0.2 } else { 0.0 },
            };
            ball(pen, sprites.get(c.who), (x, y), r, k, &look);
        }
    }

    /// The phones held up in the front rows at `t` while a special fires (XV3, `crowd11`): where each is held
    /// (before the crowd's jump lifts it) and how far up it is, 0 to 1. One phone to a raised hand, each in its own
    /// spot of a loose grid over the front rows, so they never pile up; clear of the fallen; up as the crowd starts
    /// to jump and down again by the end of its jump.
    pub fn phones(&self, t: f64) -> Vec<((f64, f64), f64)> {
        let Some(&e) = self.specials.iter().find(|&&e| t >= e - 0.45 && t < e + 2.4) else {
            return Vec::new();
        };
        let u = seg(t, e - 0.45, e - 0.15) * (1.0 - seg(t, e + 1.6, e + 2.4));
        if u <= 0.0 {
            return Vec::new();
        }
        let fallen: Vec<(f64, f64)> = self
            .catches
            .iter()
            .filter_map(|c| self.place(c, t).map(|p| p.0))
            .collect();
        let clear = seat_radius(&self.geo) + PHONE_STEP.0 / 2.0;
        let top = self.geo.front() + self.geo.face() + 26.0;
        let mut out = Vec::new();
        for row in 0u32.. {
            let y = top + f64::from(row) * PHONE_STEP.1;
            if y > H as f64 - 12.0 {
                break;
            }
            let shift = if row % 2 == 1 { PHONE_STEP.0 / 2.0 } else { 0.0 };
            for col in 0..11u32 {
                let x = 14.0 + shift + f64::from(col) * PHONE_STEP.0;
                let cell = u64::from(row) * 16 + u64::from(col);
                if x > W as f64 - 14.0 || px::rnd(cell, 5) < 0.5 {
                    continue;
                }
                let at = (x + (px::rnd(cell, 6) - 0.5) * 8.0, y + (px::rnd(cell, 7) - 0.5) * 6.0);
                if fallen.iter().any(|f| dmath::hypot(f.0 - at.0, f.1 - at.1) < clear) {
                    continue;
                }
                out.push((at, u));
            }
        }
        out
    }

    /// The phones of [`Crowd::phones`] at `t`, each in the hand holding it up, `lift` higher as the crowd jumps.
    pub fn draw_phones(&self, pen: &mut Pen, t: f64, lift: f64) {
        for (i, ((x, y), u)) in self.phones(t).into_iter().enumerate() {
            let fi = i as f64;
            let y = y + dmath::sin(t * 6.0 + fi) * 2.0 - lift + 10.0 * (1.0 - u);
            let arm = mix(CROWD[i % CROWD.len()], [0.0; 3], 0.5);
            pen.line((x + 4.0, y + 16.0), (x + 1.0, y + 1.0), 3.0, arm, u);
            let lit = dmath::sin(t * 17.0 + fi * 1.9) > 0.86;
            pen.disc((x, y - 4.0), 8.0, [255.0; 3], 0.12 * u);
            let screen = if lit {
                [255.0; 3]
            } else {
                [0xcf as f64, 0xe6 as f64, 255.0]
            };
            pen.rrect_edged(x - 3.0, y - 9.0, 6.0, 9.0, 1.5, mix(INK, screen, u), INK, 1.2);
            pen.disc((x + 1.0, y), 2.2, arm, u);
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
    /// it for the right, clear of the fallen's seats at both sides (a sign too wide for the room between them is
    /// held in the middle).
    pub fn sign_spot(&self, handle: &str, right: bool) -> (f64, f64) {
        let w = crate::font::text_mask(handle, 1).w as f64 + 8.0;
        let cx = if right { 262.0 } else { 98.0 };
        let (lo, hi) = (seats_inner(&self.geo), W as f64 - seats_inner(&self.geo));
        let x0 = if w <= hi - lo {
            (cx - w / 2.0).clamp(lo, hi - w)
        } else {
            (W as f64 - w) / 2.0
        };
        (x0, self.geo.front() + self.geo.face() + 4.0)
    }
}

/// How big a seated fallen fighter is on the stage `geo`, its ring included.
pub(super) fn seat_radius(geo: &Geo) -> f64 {
    let k = geo.k();
    ring_radius(SEATED * geo.ball_r(), k) + ring_width(k) / 2.0
}

/// The `k`th seat (from 0) under the left stack (`right`: the right one) on the stage `geo`: at the stack's inner foot,
/// in the front crowd just below the stage's face, down a column of [`COLUMN`] seats and then a column further in.
pub(super) fn seat(geo: &Geo, k: usize, right: bool) -> (f64, f64) {
    let r = seat_radius(geo);
    let step = 2.0 * r + SEAT_GAP;
    let x = STACK_INNER + (k / COLUMN) as f64 * step;
    let y = geo.front() + geo.face() + SEAT_GAP + r + (k % COLUMN) as f64 * step;
    (if right { W as f64 - x } else { x }, y)
}

/// How far in from the frame's side the seats reach (two columns of them), and a little room.
fn seats_inner(geo: &Geo) -> f64 {
    let r = seat_radius(geo);
    seat(geo, COLUMN, false).0 + r + 2.0 * SEAT_GAP
}

/// How far in from the frame's sides the hands catch a dive at least: past the seats' two columns by a caught ball
/// and its ring, so a catch never lands on a seated fallen.
pub(super) fn catch_inner(geo: &Geo) -> f64 {
    let k = geo.k();
    seats_inner(geo) + ring_radius(geo.ball_r(), k) + ring_width(k) / 2.0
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

#[cfg(test)]
mod tests {
    use super::super::tests::{cracking, matches};
    use super::*;
    use bf_stagedive::time::VIDEO;

    /// Ruling 42: up to seven fallen at each side sit on the screen, at their stack's inner foot in the front crowd
    /// below the stage's face (never over the floor), apart from each other, and clear of the requester's sign.
    #[test]
    fn seats_sit_on_screen_below_the_floor_apart() {
        for n in 3..=8u8 {
            let geo = Geo::new(n);
            let r = seat_radius(&geo);
            let seats: Vec<(f64, f64)> = [false, true]
                .into_iter()
                .flat_map(|right| (0..7).map(move |k| seat(&geo, k, right)))
                .collect();
            for (i, &(x, y)) in seats.iter().enumerate() {
                assert!(x - r >= 20.0 && x + r <= 340.0, "{n}: seat {i} at x {x:.1}");
                assert!(
                    y - r >= geo.front() + geo.face() && y + r <= H as f64,
                    "{n}: seat {i} at y {y:.1}"
                );
                for (j, &(ox, oy)) in seats.iter().enumerate().skip(i + 1) {
                    let d = dmath::hypot(x - ox, y - oy);
                    assert!(d >= 2.0 * r, "{n}: seats {i} and {j} {d:.1} apart");
                }
            }
            // the first column sits at the stack's foot, the next one further in
            assert_eq!(seat(&geo, 0, false).0, STACK_INNER);
            assert_eq!(seat(&geo, 0, true).0, W as f64 - STACK_INNER);
            assert!(seat(&geo, COLUMN, false).0 > STACK_INNER);
        }
        // the sign, held over the front rows, keeps clear of the seats
        let crowd = Crowd::new(&matches()[1], &Geo::new(matches()[1].stage));
        let r = seat_radius(&crowd.geo);
        for handle in ["a", "bandkid", "the_longest_handle_here"] {
            for right in [false, true] {
                let (x0, _) = crowd.sign_spot(handle, right);
                let w = crate::font::text_mask(handle, 1).w as f64 + 8.0;
                for k in 0..7 {
                    let (sx, _) = seat(&crowd.geo, k, right);
                    assert!(x0 > sx + r || x0 + w < sx - r, "{handle}: the sign over seat {k}");
                }
            }
        }
    }

    /// A catch never lands on a seated fallen (the merge's item 2): while the hands hold a dive up where they caught
    /// it, its ball and ring keep clear of every fighter already sitting.
    #[test]
    fn a_catch_never_lands_on_a_seated_fallen() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let crowd = Crowd::new(m, &geo);
            let k = geo.k();
            let caught = ring_radius(geo.ball_r(), k) + ring_width(k) / 2.0;
            let r = seat_radius(&geo);
            for c in &crowd.catches {
                for t in (0..=10).map(|j| c.t + CATCH * f64::from(j) / 10.0) {
                    let Some(((x, y), true)) = crowd.place(c, t) else {
                        continue;
                    };
                    seen += 1;
                    for o in &crowd.catches {
                        if let Some(((sx, sy), false)) = crowd.place(o, t) {
                            let d = dmath::hypot(x - sx, y - sy);
                            assert!(
                                d >= caught + r,
                                "match {i} at {t:.2}: fighter {} caught {d:.1} from fighter {} seated at {:?}",
                                c.who,
                                o.who,
                                (sx, sy)
                            );
                        }
                    }
                }
            }
        }
        assert!(seen > 100, "{seen} held");
    }

    /// Every fallen fighter is carried to its seat, sits there watching apart from the others, and the crowd lets
    /// it go over the last bar (Ruling 43): from the last bar's second beat on, nobody is in the crowd.
    #[test]
    fn the_fallen_sit_apart_and_leave_over_the_last_bar() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let crowd = Crowd::new(m, &geo);
            let r = seat_radius(&geo);
            let gone = crowd.last + LEAVE_BEATS * crowd.beat;
            for t in (0..(VIDEO * 10.0) as usize).map(|f| f as f64 / 10.0) {
                let sat: Vec<(f64, f64)> = crowd
                    .catches
                    .iter()
                    .filter_map(|c| crowd.place(c, t))
                    .filter(|p| !p.1)
                    .map(|p| p.0)
                    .collect();
                for (a, p) in sat.iter().enumerate() {
                    assert!(
                        p.1 - r >= geo.front() + geo.face(),
                        "match {i} at {t}: a fallen over the floor"
                    );
                    for q in &sat[a + 1..] {
                        assert!(
                            dmath::hypot(p.0 - q.0, p.1 - q.1) >= 2.0 * r,
                            "match {i} at {t}: {p:?} on {q:?}"
                        );
                    }
                }
                seen += sat.len();
                if t >= gone {
                    assert!(
                        crowd.catches.iter().all(|c| crowd.place(c, t).is_none()),
                        "match {i}: a fallen still in the crowd at {t}"
                    );
                }
            }
        }
        assert!(seen > 1000, "{seen} seated fallen looked at");
    }

    /// The fallen are drawn where they sit: each seated fallen's own colour shows at its seat.
    #[test]
    fn the_fallen_are_drawn_at_their_seats() {
        use super::super::pen::View;
        use crate::img::{Img, Rgb8};
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let crowd = Crowd::new(m, &geo);
            let n = m.fighters.len();
            let colors: Vec<V3> = (0..n).map(|f| [60.0, 100.0 + 10.0 * f as f64, 200.0]).collect();
            let rings = vec![[250.0, 60.0, 170.0]; n];
            for c in &crowd.catches {
                let t = c.t + 6.0;
                if t >= c.end || crowd.leaving(t) > 0.0 || crowd.place(c, t) != Some((c.seat, false)) {
                    continue;
                }
                let mut img: Rgb8 = Img::new(360, 640, 3);
                let mut pen = Pen::new(&mut img, View::frame(180.0, 320.0, 1.0));
                crowd.draw(&mut pen, t, &colors, &rings, &[]);
                // the plain ball's middle, a little off its shine
                let got = img.px(c.seat.0 as usize + 2, c.seat.1 as usize + 2);
                let want = colors[c.who];
                assert!(
                    (0..3).all(|k| (f64::from(got[k]) - want[k]).abs() < 40.0),
                    "match {i}: fighter {} at its seat {:?}: {got:?} for {want:?}",
                    c.who,
                    c.seat
                );
                seen += 1;
            }
        }
        assert!(seen > 20, "{seen} fallen looked at");
    }

    /// Stills #7: the phones are one to a hand, each in its own spot, never piling up into chains, clear of the
    /// fallen, and gone when the crowd's jump ends.
    #[test]
    fn one_phone_to_a_hand_and_gone_after_the_jump() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let crowd = Crowd::new(m, &geo);
            for &e in &crowd.specials {
                for t in (0..60).map(|j| e - 0.6 + f64::from(j) * 0.05) {
                    let phones = crowd.phones(t);
                    let jumping = crowd.specials.iter().any(|&o| t >= o - 0.45 && t < o + 2.4);
                    if !jumping {
                        assert!(phones.is_empty(), "match {i}: phones up at {t:.2}, after the jump");
                    }
                    for (a, (p, _)) in phones.iter().enumerate() {
                        for (q, _) in &phones[a + 1..] {
                            let d = dmath::hypot(p.0 - q.0, p.1 - q.1);
                            assert!(d >= 16.0, "match {i} at {t:.2}: two phones {d:.1} apart");
                        }
                        for c in &crowd.catches {
                            if let Some((f, _)) = crowd.place(c, t) {
                                let d = dmath::hypot(p.0 - f.0, p.1 - f.1);
                                assert!(d >= seat_radius(&geo), "match {i} at {t:.2}: a phone on a fallen");
                            }
                        }
                    }
                    seen += phones.len();
                }
            }
        }
        assert!(seen > 1000, "{seen} phones looked at");
    }
}
