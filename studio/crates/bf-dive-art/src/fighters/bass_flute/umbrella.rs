//! The gentleman's umbrella, shut, open, and all between; and Pop-up, in which it opens inside somebody.

use super::super::prelude::*;
use super::{COBALT, CRIMSON};
use bf_picture::dive::tricks::*;

const SILVER: V3 = [214.0, 222.0, 238.0];
/// How long its shaft is behind the middle of its page, and where its tip is.
const HANDLE: f64 = 62.0;
pub const TIP: f64 = 70.0;

/// An umbrella on a page whose right is where its tip points: `open` from 0 (shut) to 1, and a little over when it snaps.
pub struct Umbrella {
    pub place: Place,
    pub size: f64,
    pub open: f64,
    /// How much longer its shaft is than usual, for a thing that stands on the floor.
    pub long: f64,
}

impl Umbrella {
    /// Upright at `at`, its tip up, leaning by `roll` (clockwise).
    pub fn upright(at: P3, roll: f64, size: f64, open: f64) -> Umbrella {
        Umbrella {
            place: Place::facing(at, roll - dmath::PI / 2.0),
            size,
            open,
            long: 0.0,
        }
    }

    /// Shut, its tip pointing the way `dir`.
    pub fn pointing(at: P3, dir: P3, size: f64) -> Umbrella {
        Umbrella {
            place: Place::axis(at, dir),
            size,
            open: 0.0,
            long: 0.0,
        }
    }

    pub fn draw(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        let mut t = Tool::sized(self.place, self.size);
        let k = self.open;
        // its shaft with the J
        let end = -HANDLE - self.long;
        t.rod((end, 0.0), (52.0, 0.0), 3.4, SILVER).metal();
        let hook: Vec<(f64, f64)> = (0..=7)
            .map(|i| {
                let a = f64::from(i) / 7.0 * 3.5;
                (end - 11.0 * dmath::sin(a), -11.0 + 11.0 * dmath::cos(a))
            })
            .collect();
        t.taper(&hook, 5.0, 5.0, CRIMSON);
        // eight panels hang between its ribs; five of them are seen
        let wide = lerp(12.0, 84.0, k);
        let (top, foot) = (58.0, lerp(-28.0, 12.0, k));
        const RIBS: [f64; 6] = [-1.0, -0.8, -0.32, 0.32, 0.8, 1.0];
        let rib = |i: usize, u: f64| {
            let a = u * dmath::PI / 2.0;
            let round = lerp(0.35, 1.0, k.min(1.0));
            let out = lerp(u, dmath::sin(a), round);
            (
                foot + (top - foot) * lerp(1.0 - u, dmath::cos(a), round),
                wide * RIBS[i] * out,
            )
        };
        const TONES: [V3; 5] = [
            [30.0, 66.0, 190.0],
            COBALT,
            [96.0, 146.0, 255.0],
            COBALT,
            [24.0, 54.0, 168.0],
        ];
        for (i, tone) in TONES.into_iter().enumerate() {
            let (p, q) = (rib(i, 1.0), rib(i + 1, 1.0));
            let mut pts: Vec<(f64, f64)> = (0..=6).map(|n| rib(i, f64::from(n) / 6.0)).collect();
            // (its hem swings up between two ribs)
            for n in 1..4 {
                let u = f64::from(n) / 4.0;
                let (x, y) = along(p, q, u);
                pts.push((x + lerp(-5.0, 11.0, k) * bump(u), y));
            }
            pts.extend((0..=6).rev().map(|n| rib(i + 1, f64::from(n) / 6.0)));
            t.slab(&pts, tone);
            let hem: Vec<(f64, f64)> = (0..=4)
                .map(|n| {
                    let u = f64::from(n) / 4.0;
                    let (x, y) = along(p, q, u);
                    (x + lerp(-5.0, 11.0, k) * bump(u) + 2.0, y)
                })
                .collect();
            if k > 0.3 {
                t.taper(&hem, 3.0, 3.0, CRIMSON).flat();
            }
        }
        if k <= 0.3 {
            // (the strap round it)
            t.rod((-6.0, -11.0), (-6.0, 11.0), 3.4, CRIMSON);
        } else {
            for i in 0..6 {
                t.dot(rib(i, 1.0), 4.0, WHITE);
            }
        }
        t.taper(&[(top - 3.0, 0.0), (TIP, 0.0)], 4.0, 2.4, SILVER).metal();
        fx.tool(t);
    }
}

// ---- Pop-up

/// When it goes in, how long that ball is a tent, and when the umbrella is home again.
const PLOP: f64 = -1.0;
const SHUTS: f64 = 0.95;
const HOME: f64 = 1.5;
/// How far the eight points reach to the side and up.
const STAR: (f64, f64) = (132.0, 104.0);

/// How far the tent is open.
fn opened(b: f64) -> f64 {
    if b < 0.0 {
        return 0.0;
    }
    (0.55 + 0.45 * spring(seg(b, 0.0, 0.5))) * (1.0 - ei(seg(b, SHUTS - 0.14, SHUTS)))
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(foe) = p.told("opens").and_then(|t| t.who.first().copied()) else {
        return Body::SAME;
    };
    let side = if s.foot(foe).0 < s.foot(p.who).0 { -1.0 } else { 1.0 };
    if who == p.who {
        // a small bow
        let bow = hop(b, -2.35, -1.5);
        return Body {
            roll: 24.0 * side * bow,
            squash: (1.0 + 0.05 * bow, 1.0 - 0.1 * bow),
            ..Body::SAME
        };
    }
    if who == foe {
        // plop; it looks down at the thing in its belly; and after the tent it wobbles, with one hiccup
        let plop = hop(b, PLOP - 0.02, PLOP + 0.3);
        let looks = seg(b, -0.8, -0.6) * (1.0 - seg(b, 0.0, 0.05));
        let after = b - SHUTS;
        let shake = if after > 0.0 {
            0.3 * dmath::exp(-3.6 * after) * wave(1.9 * after + 0.25)
        } else {
            0.0
        };
        let hic = hop(b, HOME, HOME + 0.34);
        return Body {
            by: (0.0, 0.0, 26.0 * hic),
            roll: -15.0 * side * looks,
            squash: (
                1.0 + 0.1 * plop - shake + 0.26 * hic,
                1.0 - 0.1 * plop + shake + 0.02 * hic,
            ),
            ..Body::SAME
        };
    }
    if p.told("pokes").is_some_and(|t| t.who.contains(&who)) {
        let way = if s.foot(who).0 < s.foot(foe).0 { -1.0 } else { 1.0 };
        let k = hop(b, -0.02, 0.7);
        return Body {
            by: (12.0 * way * k, 0.0, 14.0 * hop(b, 0.0, 0.4)),
            roll: 24.0 * way * k,
            ..Body::SAME
        };
    }
    Body::SAME
}

pub fn pop_up(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("opens").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let (me, on) = (s.foot(p.who), s.foot(foe));
    let side = if on.0 < me.0 { -1.0 } else { 1.0 };
    let way = angle(me, on);
    // in its hand like a stick, up to its shoulder, and in
    let hand = up((me.0 + 50.0 * side, me.1 + 22.0), MID + 6.0);
    // (its tip is in the ball's middle at last)
    let at_ball = polar(on, way + dmath::PI, 66.0);
    let goes_in = |k: f64| up(along((hand.0, hand.1), at_ball, k), MID + 4.0);
    if b < SHUTS {
        let grown = eo(seg(b, -3.9, -3.4));
        let level = ei(seg(b, -1.9, -1.4));
        let thrust = ei(seg(b, -1.35, PLOP));
        let mut u = if level <= 0.0 {
            // (upright, its tip down, swinging a little)
            Umbrella::upright(hand, dmath::PI + 0.16 * side * wave(0.5 * b), grown, 0.0)
        } else {
            // (from hanging down to level, over the short way)
            let (x, y) = polar((0.0, 0.0), way, level);
            let pull = 16.0 * hop(b, -1.7, -1.1);
            let mut at = goes_in(thrust);
            (at.0, at.1) = polar((at.0, at.1), way, -pull);
            Umbrella::pointing(at, (x, y, -1.0 + level), 1.0)
        };
        if b >= 0.0 {
            u.size = 0.0;
        }
        if b > PLOP {
            let still = 3.0 * wave(3.0 * (b - PLOP)) * (1.0 - seg(b, PLOP, PLOP + 0.4));
            u.place.at.2 += still;
        }
        u.draw(fx);
        if (-0.5..0.12).contains(&(b - PLOP)) && b < PLOP {
            fx.streaks(goes_in(thrust), way, 60.0 * thrust, 12.0, WHITE, 0.8);
        }
    }
    let into = up(polar(on, way + dmath::PI, 40.0), MID + 4.0);
    if let Some(u) = after(b, PLOP, 0.45) {
        fx.ring3(into, 12.0 + 34.0 * eo(u), 7.0, WHITE, 1.0 - u);
    }
    tent(fx, s, foe, b);
    if b >= 0.0 {
        let age = b * s.beat;
        fx.shock(on, 150.0, seg(age, 0.0, 0.36), COBALT);
        fx.flash(up(on, MID), [255.0, 60.0, 90.0], 2.0, 170.0, age);
        for i in 0..8u32 {
            // (the air it pushes away)
            let a = f64::from(i) * dmath::TAU / 8.0;
            let u = seg(b, 0.0, 0.5);
            let (x, y) = (dmath::cos(a) * STAR.0, dmath::sin(a) * STAR.1);
            let k = 1.05 + 0.4 * eo(u);
            let at = Place::facing(s.mid(foe), 0.0).point((x * k, y * k));
            fx.puff(at, 15.0, WHITE, u, u64::from(p.sn * 9 + i));
        }
        for (i, v) in p.told("pokes").iter().flat_map(|t| &t.who).enumerate() {
            let (at, way) = s.side(*v, on);
            fx.blow(at, Some(way), COBALT, 0.8, age, u64::from(p.sn) * 5 + i as u64);
        }
    }
    // out again, shaken twice, and away
    if b >= SHUTS {
        let u = seg(b, SHUTS, HOME);
        let from = up(at_ball, MID + 4.0);
        let gone = 1.0 - ei(seg(b, 2.5, 2.8));
        if u < 1.0 {
            let fly = Throw::new(from, hand, 40.0).in_view(s, 40.0);
            let (x, y) = polar((0.0, 0.0), way, 1.0 - u);
            Umbrella::pointing(fly.at(eo(u)), (x, y, 1.2 * u), 1.0).draw(fx);
        } else {
            let shakes = there(b, 1.6, 2.3, 0.1);
            let half = 0.45 * bump(seg(b, 1.6, 2.35));
            let up_now = Umbrella::upright(
                up((hand.0, hand.1), MID + 24.0),
                0.3 * side + 0.35 * shakes * wave(3.0 * b),
                gone,
                half,
            );
            up_now.draw(fx);
            for (i, at) in [1.75, 2.05].into_iter().enumerate() {
                if let Some(u) = after(b, at, 0.5) {
                    let x = if i == 0 { 1.0 } else { -1.0 };
                    let fly = Throw::new(
                        up((hand.0, hand.1), 100.0),
                        (hand.0 + 62.0 * x, hand.1 + 24.0, 4.0),
                        34.0,
                    );
                    drop(fx, fly.at(u), fly.way(u), 8.0);
                }
            }
        }
    }
}

/// A fat blue drop at `at` that falls toward `way`.
pub fn drop(fx: &mut Fx, at: P3, way: P3, r: f64) {
    let mut t = Tool::new(Place::axis(at, way));
    t.taper(&[(-2.4 * r, 0.0), (0.0, 0.0)], 0.2 * r, r, WATER)
        .dot((0.0, 0.0), r, WATER)
        .dot((0.1 * r, 0.35 * r), 0.35 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// What water looks like here.
pub const WATER: V3 = [70.0, 150.0, 255.0];

/// The ball of `foe` with the open umbrella in it: a tent with eight points, its glass pulled tight between the ribs.
fn tent(fx: &mut Fx, s: &Scene, foe: usize, b: f64) {
    let k = opened(b);
    if k <= 0.02 {
        return;
    }
    let mid = s.mid(foe);
    let page = Place::facing(behind((mid.0, mid.1, MID + 20.0), -46.0), 0.0);
    let glass = s.color(foe);
    let point = |i: usize, u: f64| {
        let a = i as f64 * dmath::TAU / 8.0;
        let long = lerp(44.0, STAR.0, k) / STAR.0;
        (STAR.0 * long * u * dmath::cos(a), STAR.1 * long * u * dmath::sin(a))
    };
    // (its edge sags to the middle between two points)
    let edge = |i: usize, u: f64| {
        let (p, q) = (point(i, 1.0), point((i + 1) % 8, 1.0));
        let (x, y) = along(p, q, u);
        let sag = 1.0 - lerp(-0.06, 0.13, k) * bump(u);
        (x * sag, y * sag)
    };
    // the J hangs out below
    let mut t = Tool::new(page);
    let low = -STAR.1 * k;
    t.rod((0.0, -40.0), (0.0, low - 34.0), 5.0, SILVER).metal();
    let hook: Vec<(f64, f64)> = (0..=7)
        .map(|i| {
            let a = f64::from(i) / 7.0 * 3.5;
            (13.0 - 13.0 * dmath::cos(a), low - 34.0 - 13.0 * dmath::sin(a))
        })
        .collect();
    t.taper(&hook, 6.0, 6.0, CRIMSON);
    for i in 0..8 {
        let mut pts = vec![(0.0, 0.0)];
        pts.extend((0..=6).map(|n| edge(i, f64::from(n) / 6.0)));
        // (the same blue as when it was shut, panel by panel lighter and darker)
        t.slab(&pts, if i % 2 == 0 { COBALT } else { [104.0, 154.0, 255.0] });
        // the glass itself, along the edge
        let mut rim: Vec<(f64, f64)> = (0..=6).map(|n| edge(i, f64::from(n) / 6.0)).collect();
        rim.extend((0..=6).rev().map(|n| {
            let (x, y) = edge(i, f64::from(n) / 6.0);
            (0.87 * x, 0.87 * y)
        }));
        t.slab(&rim, mix(glass, WHITE, 0.15)).flat();
        // its crimson hem under the glass
        let hem: Vec<(f64, f64)> = (0..=6)
            .map(|n| {
                let (x, y) = edge(i, f64::from(n) / 6.0);
                (0.85 * x, 0.85 * y)
            })
            .collect();
        t.taper(&hem, 3.4, 3.4, CRIMSON).flat();
    }
    for i in 0..8 {
        let line: Vec<(f64, f64)> = (0..=6).map(|n| edge(i, f64::from(n) / 6.0)).collect();
        t.taper(&line, 3.4, 3.4, mix(glass, WHITE, 0.6)).flat();
    }
    for i in 0..8 {
        t.rod((0.0, 0.0), point(i, 1.0), 3.4, SILVER);
        t.dot(point(i, 1.03), 7.0, WHITE);
    }
    fx.tool(t);
    let wide = lerp(1.0, 1.75, k);
    let art = Place::facing(behind(page.at, -12.0), 0.0);
    fx.card(Card::instrument(foe, art).size(1.25).squash(wide, lerp(1.0, 1.15, k)));
}
