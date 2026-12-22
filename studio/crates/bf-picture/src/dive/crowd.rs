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

use super::camera::{CATCH_AT, catch_spot};
use super::cards::RequestArt;
use super::festival::{FIRST_ROW, LIGHT};
use super::fighters::seg;
use super::geo::Geo;
use super::places::Places;
use crate::boxlook::{Ball, CrowdNow, Frame, View, fill_poly, fx};
use crate::config::W;
use crate::img::Rgb8;

/// How long the hands hold a fighter where they caught it before they carry it off, in seconds (the kit's CATCH).
pub const CATCH: f64 = 0.5;
/// How fast the crowd carries a fighter, floor units a second.
const CARRY: f64 = 470.0;
/// How far in from the frame's side the first column of seats stands on the screen of the whole-stage view.
const SEAT_PX: f64 = 44.0;
/// How far past the stage's front edge the first seat of a column is, and how far apart the seats are, floor units.
const SEATS_FROM: f64 = 100.0;
const SEAT_STEP: f64 = 82.0;
/// How big a seated fallen fighter is against a fighter on the stage.
const SEATED: f64 = 0.88;
/// Seats in a column under a stack before the next column starts, inward.
const COLUMN: usize = 4;
/// How long the fallen take to leave over the last bar, in beats.
const LEAVE_BEATS: f64 = 1.0;
/// How high over the field the crowd holds a fighter up.
const HELD: f64 = Geo::FIELD_H + CATCH_AT.1 + 16.0;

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
                    let inner = catch_inner(geo).min(geo.side() / 2.0);
                    (x.clamp(inner, geo.side() - inner), geo.front() + CATCH_AT.0)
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
                    spot.0 > geo.side() / 2.0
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

    /// What the crowd does at `t`: arms up and everyone hopping as a dive lands in it, and phones and arms up, wildly,
    /// while a special fires.
    pub fn mood(&self, t: f64) -> CrowdNow {
        let dive = self
            .dives
            .iter()
            .map(|&d| 1.0 - (t - d - 0.3).abs() / 0.9)
            .fold(0.0f64, f64::max);
        let wild = self
            .specials
            .iter()
            .filter(|&&e| t >= e - 0.45 && t < e + 2.4)
            .map(|&e| seg(t, e - 0.45, e - 0.15) * (1.0 - seg(t, e + 1.6, e + 2.4)))
            .fold(0.0f64, f64::max);
        let up = dive.max(wild).clamp(0.0, 1.0);
        CrowdNow {
            wk: 0.6 * wild,
            arms: up,
            all_hop: up > 0.3,
            points: 0.5,
            ..CrowdNow::default()
        }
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
            return Some((s, true));
        }
        // to its seat: down (or up) the crowd clear of the seats' columns, then out along its seat's row; never over
        // the floor (the hands catch below its front edge, or beside it)
        let inner = (seats_inner(&self.geo) + seat_radius()).min(self.geo.side() / 2.0);
        let lane = if c.right {
            s.0.min(self.geo.side() - inner)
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

    /// The caught, the carried and the watching fallen at `t` as the look kit draws them: who, and its ball, held up over
    /// the crowd by its hands.
    pub fn balls(&self, t: f64) -> Vec<(usize, Ball)> {
        // over the last bar they sink into the crowd
        let gone = self.leaving(t);
        self.catches
            .iter()
            .filter_map(|c| {
                let ((x, y), moving) = self.place(c, t)?;
                let age = t - c.t;
                // the hands give as they catch it, then bob it along
                let bob = if age < CATCH {
                    -14.0 * dmath::sin(age / CATCH * dmath::PI)
                } else if moving {
                    5.0 * dmath::sin(age * 9.0)
                } else {
                    0.0
                };
                let mut ball = Ball::new(c.who, (x, y, HELD + bob - 90.0 * gone * gone));
                ball.scale = if moving { 1.0 } else { SEATED } * (1.0 - 0.7 * gone);
                let turn = if moving {
                    23.0 * dmath::sin(age * 7.0)
                } else {
                    7.0 * dmath::sin(t * 6.0)
                };
                ball.roll = (turn / 6.0).round() * 6.0;
                ball.glow = 0.25 + if age < 0.3 { 1.0 - age / 0.3 } else { 0.0 };
                ball.contact = false;
                Some((c.who, ball))
            })
            .collect()
    }

    /// Where hands hold a fighter up at `t`: the ball's floor point and height, and how long since it was caught.
    pub fn hands(&self, t: f64) -> Vec<((f64, f64, f64), f64)> {
        let up = self.balls(t);
        self.catches
            .iter()
            .filter(|c| self.place(c, t).is_some_and(|p| p.1))
            .filter_map(|c| up.iter().find(|b| b.0 == c.who).map(|b| (b.1.at, t - c.t)))
            .collect()
    }

    /// The requester's sign, held up by a fan of the front rows on the side of the fighter it backs, on the finished
    /// picture through `view`; it hops with the crowd (`up`, screen pixels).
    pub fn draw_sign(&self, img: &mut Rgb8, view: &View, request: &RequestArt, backs_right: bool, up: f64) {
        let Some(handle) = request.handles.first().filter(|h| !h.is_empty()) else {
            return;
        };
        let (x, y) = self.sign_spot(backs_right);
        let h = Geo::FIELD_H + 60.0;
        let at = view.to_screen(x, y, h);
        let head = 9.0 * view.px_per_unit(x, y, h);
        fx::held_sign(
            img,
            handle,
            (at.0, at.1 - up),
            head,
            [92.0, 60.0, 98.0],
            LIGHT.map(|c| c / 255.0),
        );
    }

    /// The floor point where the sign's holder stands: in the front rows, left of the middle for the left side, right of
    /// it for the right, clear of the fallen's seats at both sides.
    pub fn sign_spot(&self, right: bool) -> (f64, f64) {
        let w = self.geo.side();
        let x = 0.45 * w;
        (if right { w - x } else { x }, self.geo.front() + FIRST_ROW + 40.0)
    }
}

/// Draws the hands holding a fighter up, its ball's middle at `at`, `age` after the catch: five arms out of the crowd,
/// each fist bobbing in its turn.
pub(super) fn draw_hands(fr: &mut Frame, view: &View, at: (f64, f64, f64), age: f64) {
    let (x, y, h) = (at.0, at.1 + 6.0, at.2);
    for i in 0..5 {
        let lr = f64::from(i) - 2.0;
        let step = f64::from(((i as i64) + (age * 8.0).floor() as i64).rem_euclid(2) as u8);
        let (hx, hh) = (x + lr * 19.0, h - 40.0 + 7.0 * lr.abs() + 5.0 * step);
        let (ex, eh) = (x + lr * 27.0, Geo::FIELD_H + 24.0);
        let (arm, fist) = ([62.0, 40.0, 66.0], [148.0, 100.0, 104.0]);
        fill_poly(
            fr,
            view,
            &[
                (ex - 6.0, y, eh),
                (ex + 6.0, y, eh),
                (hx + 4.5, y, hh),
                (hx - 4.5, y, hh),
            ],
            arm,
        );
        let palm: Vec<(f64, f64, f64)> = (0..8)
            .map(|k| {
                let a = dmath::TAU * f64::from(k) / 8.0;
                (hx + 7.5 * dmath::cos(a), y + 0.5, hh + 7.5 * dmath::sin(a))
            })
            .collect();
        fill_poly(fr, view, &palm, fist);
    }
}

/// How big a seated fallen fighter is.
pub(super) fn seat_radius() -> f64 {
    SEATED * Geo::BALL_R
}

/// The `k`th seat (from 0) at the frame's left side (`right`: the right) on the stage `geo`: in the front crowd below the
/// stage's face, down a column of [`COLUMN`] seats that keeps [`SEAT_PX`] in from the frame's side in the whole-stage
/// view, and then a column further in.
pub(super) fn seat(geo: &Geo, k: usize, right: bool) -> (f64, f64) {
    let (x0, y0, _) = geo.whole();
    let view = geo.view((x0, y0, 1.0), (0.0, 0.0));
    let y = geo.front() + SEATS_FROM + (k % COLUMN) as f64 * SEAT_STEP;
    let px = view.px_per_unit(x0, y, HELD);
    let x = x0 - (W as f64 / 2.0 - SEAT_PX) / px + (k / COLUMN) as f64 * SEAT_STEP;
    (if right { geo.side() - x } else { x }, y)
}

/// How far the seats of one column (more than [`COLUMN`] fallen at one side never stand in the way of a dive: the
/// match is nearly over) reach in from the stage's side, and a little room.
fn seats_inner(geo: &Geo) -> f64 {
    seat(geo, 0, false).0 + seat_radius() + 4.0
}

/// How far in from the stage's sides the hands catch a dive at least: past the seats' column by a caught ball, so a
/// catch never lands on a seated fallen.
pub(super) fn catch_inner(geo: &Geo) -> f64 {
    seats_inner(geo) + Geo::BALL_R
}

#[cfg(test)]
mod tests {
    use super::super::geo::on_screen;
    use super::super::tests::{cracking, matches};
    use super::*;
    use bf_stagedive::time::VIDEO;

    /// Ruling 42: up to seven fallen at each side sit on the screen, at its sides in the front crowd
    /// before the stage (never over the floor), apart from each other, and clear of the requester's sign.
    #[test]
    fn seats_sit_on_screen_below_the_floor_apart() {
        for n in 5..=8u8 {
            let geo = Geo::new(n);
            let r = seat_radius();
            // the smallest stage is a one on one's
            let most = if n == 5 { 3 } else { 7 };
            let seats: Vec<(f64, f64)> = [false, true]
                .into_iter()
                .flat_map(|right| (0..most).map(move |k| seat(&geo, k, right)))
                .collect();
            let (x0, y0, _) = geo.whole();
            let view = geo.view((x0, y0, 1.0), (0.0, 0.0));
            for (i, &(x, y)) in seats.iter().enumerate() {
                let ((sx, sy), rp) = on_screen(&view, (x, y, HELD), r);
                assert!(sx - rp >= 0.0 && sx + rp <= 360.0, "{n}: seat {i} at x {sx:.1}");
                assert!(y - r >= geo.front() && sy + rp <= 640.0, "{n}: seat {i} at row {sy:.1}");
                for (j, &(ox, oy)) in seats.iter().enumerate().skip(i + 1) {
                    let d = dmath::hypot(x - ox, y - oy);
                    assert!(d >= 2.0 * r, "{n}: seats {i} and {j} {d:.1} apart");
                }
            }
            // the first column sits out at the frame's side, the next one further in
            assert!(seat(&geo, COLUMN, false).0 > seat(&geo, 0, false).0);
            assert_eq!(seat(&geo, 0, true).0, geo.side() - seat(&geo, 0, false).0);
        }
        // the sign, held over the front rows, keeps clear of the seats
        let crowd = Crowd::new(&matches()[1], &Geo::new(matches()[1].stage));
        let r = seat_radius();
        for right in [false, true] {
            // the longest handle's board, on the screen of the whole-stage view
            let (x0, y0, _) = crowd.geo.whole();
            let view = crowd.geo.view((x0, y0, 1.0), (0.0, 0.0));
            let (x, y) = crowd.sign_spot(right);
            let (at, _) = on_screen(&view, (x, y, HELD), r);
            let half = crate::font::text_mask("@longest_handle", 1).w as f64 / 2.0 + 4.0;
            for k in 0..7 {
                let (sx, sy) = seat(&crowd.geo, k, right);
                let (s, rp) = on_screen(&view, (sx, sy, HELD), r);
                assert!(
                    (at.0 - s.0).abs() > rp + half,
                    "the sign at {at:?} over seat {k} at {s:?}"
                );
            }
        }
    }

    /// A catch never lands on a seated fallen (the merge's item 2): while the hands hold a dive up where they caught
    /// it, its ball keeps clear of every fighter already sitting.
    #[test]
    fn a_catch_never_lands_on_a_seated_fallen() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let crowd = Crowd::new(m, &geo);
            let caught = geo.ball_r();
            let r = seat_radius();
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
            let r = seat_radius();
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
                    assert!(p.1 - r >= geo.front(), "match {i} at {t}: a fallen over the floor");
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
}
