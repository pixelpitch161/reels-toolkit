//! RING THE BELL: the column an enemy stands in gets up like the strongman's tower at a fair. A mighty swing, the tiniest tap, and up
//! it goes.

use super::super::prelude::*;
use super::{GOLD_DARK, GOLDEN, LINE, SKY, tinkles};

/// When it gets up, when it stands, the tap, when it shoots up, and when it lies down again. (The tap and the way up as the rules
/// have them.)
const RISES: (f64, f64) = (-3.5, -2.6);
const TAP: f64 = -1.0;
const SHOOTS: f64 = -0.85;
const DOWN: (f64, f64) = (0.45, 1.0);
const FOLDS: (f64, f64) = (1.75, 2.4);

const RED: V3 = [226.0, 40.0, 54.0];

struct Tower {
    squares: Vec<Sq>,
    who: usize,
    /// Its middle column, its foot and how long it is.
    x: f64,
    foot: f64,
    long: f64,
    /// How much smaller it is when it stands, so that its bell can be seen under the name.
    size: f64,
    /// How far it comes forward when it gets up: there is more room above it there.
    slides: f64,
}

/// How steep it stands, and how much there is of it above its boards.
const STEEP: f64 = 1.3;
const ABOVE: f64 = 24.0;

impl Tower {
    fn of(s: &Scene, p: &Played) -> Option<Tower> {
        let t = p.told("tower")?;
        let (x, near) = s.at(*t.sq.first()?);
        let (_, far) = s.at(*t.sq.last()?);
        let (foot, long) = (near + 50.0, near - far + 100.0);
        // (as high as there is room under the move's name)
        let front = s.geo.rows as f64 * Geo::SQ;
        let slides = (front - 20.0 - foot).clamp(0.0, 60.0);
        let fits = |k: f64| {
            let top = k * (long + ABOVE);
            headroom(s, (x, foot + slides - top * dmath::cos(STEEP), 0.0)) >= top * dmath::sin(STEEP) + 6.0
        };
        let size = (0..12)
            .map(|i| 1.0 - 0.035 * f64::from(i))
            .find(|&k| fits(k))
            .unwrap_or(0.62);
        Some(Tower {
            squares: t.sq.clone(),
            who: *t.who.first()?,
            x,
            foot,
            long,
            size,
            slides,
        })
    }

    /// How far it is up.
    fn up_now(&self, b: f64) -> f64 {
        let u = seg(b, RISES.0, RISES.1);
        u * u * (3.0 - 2.0 * u) * (1.0 - ei(seg(b, FOLDS.0, FOLDS.1)))
    }

    fn angle(&self, b: f64) -> f64 {
        let rocks = 0.05 * wave(1.5 * (b - RISES.1)) * (1.0 - seg(b, RISES.1, RISES.1 + 0.7)) * f64::from(b > RISES.1);
        (STEEP * self.up_now(b) + rocks - 0.05 * hop(b, 1.0, 1.35)).max(0.0)
    }

    /// Where its foot is now.
    fn toe(&self, b: f64) -> f64 {
        self.foot + self.slides * self.up_now(b)
    }

    /// How big it is now.
    fn grown(&self, b: f64) -> f64 {
        lerp(1.0, self.size, self.up_now(b))
    }

    fn plate(&self, s: &Scene, b: f64) -> Plate {
        let k = self.grown(b);
        Plate::of(s, &self.squares)
            .thick(20.0)
            .sides(RED)
            .painted(
                [255.0, 206.0, 128.0],
                0.62 * seg(b, RISES.0, RISES.0 + 0.4) * (1.0 - seg(b, FOLDS.1 - 0.3, FOLDS.1)),
            )
            .sized(k)
            .to((self.x, self.toe(b) - 0.5 * k * self.long, 0.0))
            .hinged((self.x, self.toe(b), 0.0), -dmath::PI / 2.0, self.angle(b))
    }

    /// The world point `u` up the tower, `side` beside its middle and `out` before its boards.
    fn point(&self, b: f64, side: f64, u: f64, out: f64) -> P3 {
        let (a, k) = (self.angle(b), self.grown(b));
        let (sn, cs) = (dmath::sin(a), dmath::cos(a));
        let (side, u, out) = (k * side, k * u, k * out);
        (self.x + side, self.toe(b) - u * cs + out * sn, u * sn + out * cs)
    }

    /// How far up the tower the one who is shot up is.
    fn height(&self, own: f64, b: f64) -> f64 {
        let (low, top) = (62.0, self.long - 108.0);
        if b < SHOOTS {
            // it slides down as the tower gets up
            return lerp(own, low, ei(seg(b, RISES.0 + 0.35, RISES.1 + 0.15)));
        }
        if b < 0.0 {
            return lerp(low, top, seg(b, SHOOTS, 0.0));
        }
        if b < DOWN.0 {
            return top - 5.0 * bump(seg(b, 0.0, 0.25));
        }
        if b < FOLDS.0 {
            return lerp(top, low, ei(seg(b, DOWN.0, DOWN.1))) + 16.0 * hop(b, DOWN.1, DOWN.1 + 0.3);
        }
        lerp(low, own, eo(seg(b, FOLDS.0, FOLDS.1)))
    }
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let mut own = Body::SAME;
    if who == p.who {
        // a huge swing goes through all of it; and then hardly anything
        let back = there(b, -2.6, -1.35, 0.5);
        let toward = if p.foe().is_some_and(|f| s.foot(f).0 < s.foot(who).0) {
            -1.0
        } else {
            1.0
        };
        own.roll = -24.0 * back * toward;
        own.squash = (1.0 + 0.1 * back, 1.0 - 0.1 * back);
        return own;
    }
    let Some(tower) = Tower::of(s, p) else { return own };
    if !(RISES.0..FOLDS.1 + 0.4).contains(&b) {
        return own;
    }
    // where it stands when nothing happens
    let rest = s.foot_at(who, p.one);
    let at_home = tower.squares.iter().any(|&q| dist(s.at(q), rest) < 30.0);
    if !at_home {
        return own;
    }
    let up_there = tower.foot - rest.1;
    // (they hold on between its foot and the bell)
    let hold = 140.0 + (up_there - 50.0) * (tower.long - 290.0).max(0.0) / (tower.long - 100.0);
    let hold = lerp(up_there, hold, tower.up_now(b));
    let u = if who == tower.who {
        tower.height(up_there, b)
    } else {
        hold
    };
    let sways = if who == tower.who {
        0.0
    } else {
        6.0 * wave(0.7 * b + 0.1 * up_there) * there(b, RISES.1, FOLDS.0, 0.3)
    };
    let to = tower.point(b, rest.0 - tower.x + sways, u, MID);
    let now = s.mid(who);
    let on = there(b, RISES.0, FOLDS.1, 0.08);
    own.by = ((to.0 - now.0) * on, (to.1 - now.1) * on, (to.2 - now.2) * on);
    own.ring = 1.0 - on;
    own.scale = lerp(1.0, tower.grown(b), on);
    if who == tower.who {
        own.roll = -18.0 * there(b, RISES.1, TAP, 0.3) * wave(b);
        let fast = there(b, SHOOTS, 0.0, 0.06).max(there(b, DOWN.0 + 0.2, DOWN.1, 0.1));
        own.squash = (1.0 - 0.2 * fast, 1.0 + 0.26 * fast);
        let ding = 1.0 - spring(seg(b, 0.0, 0.4));
        if (0.0..DOWN.0).contains(&b) {
            own.squash = (1.0 + 0.3 * ding, 1.0 - 0.34 * ding);
            own.roll = 9.0 * wave(3.0 * b) * (1.0 - seg(b, 0.0, DOWN.0));
        }
        if (DOWN.1..DOWN.1 + 0.9).contains(&b) {
            let flat = 1.0 - spring(seg(b, DOWN.1 + 0.1, DOWN.1 + 0.8));
            own.squash = (1.0 + 0.5 * flat, 1.0 - 0.6 * flat);
        }
    } else if let Some(t) = p.all("passes").find(|t| t.who.contains(&who)) {
        // an elbow in its side: it swings out and holds on
        let u = seg(b, t.b, t.b + 0.7);
        let side = if t.n * 10.0 % 2.0 < 1.0 { 1.0 } else { -1.0 };
        if b >= t.b && u < 1.0 {
            own.by.0 += 44.0 * side * bump(u);
            own.roll += 50.0 * side * bump(u) * wave(1.5 * u + 0.2);
        }
    }
    own
}

pub fn ring_the_bell(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(tower) = Tower::of(s, p) else { return };
    if (RISES.0..FOLDS.1).contains(&b) {
        Hole::of(s, &tower.squares).draw(fx);
        tower.plate(s, b).draw(fx);
        frame(fx, &tower, b);
    }
    swing(fx, s, p, &tower, b);
    let age = b * s.beat;
    let top = tower.point(b, 0.0, tower.long - 66.0, 50.0);
    if b >= 0.0 {
        fx.star(top, 78.0, GOLDEN, age, u64::from(p.sn));
        fx.flash(top, GOLDEN, 1.9, 190.0, age);
        for i in 0..3 {
            let k = seg(b, 0.12 * f64::from(i), 0.12 * f64::from(i) + 0.55);
            if k > 0.0 && k < 1.0 {
                fx.ring3(
                    top,
                    50.0 + 120.0 * eo(k),
                    9.0 * (1.0 - k) + 1.0,
                    GOLDEN,
                    0.9 * (1.0 - k),
                );
            }
        }
        fx.sparks(top, GOLDEN, 14, age, p.sn.into());
    }
    if b >= DOWN.1 {
        let at = tower.point(b, 0.0, 14.0, 40.0);
        let age = (b - DOWN.1) * s.beat;
        fx.blow(at, None, SKY, 1.5, age, u64::from(p.sn) + 3);
        fx.shock((at.0, at.1 + 20.0), 180.0, seg(age, 0.0, 0.45), WHITE);
        for i in 0..6u32 {
            let q = polar(
                (at.0, at.1),
                dmath::TAU * f64::from(i) / 6.0,
                40.0 + 70.0 * eo(seg(b, DOWN.1, DOWN.1 + 0.8)),
            );
            fx.puff(
                up(q, 12.0),
                30.0,
                SMOKE,
                0.1 + 0.9 * seg(b, DOWN.1, DOWN.1 + 0.9),
                u64::from(p.sn + i),
            );
        }
    }
    for t in p.all("passes") {
        for &v in t.who.iter().filter(|&&v| s.there(v)) {
            let (x, y, z) = s.mid(v);
            fx.blow(
                (x, y + 26.0, z),
                None,
                SKY,
                0.7,
                (b - t.b) * s.beat,
                u64::from(p.sn) + v as u64,
            );
        }
    }
    if let Some(u) = after(b, FOLDS.1 - 0.02, 0.7) {
        for i in 0..5u32 {
            let at = (
                tower.x + if i % 2 == 0 { 56.0 } else { -56.0 },
                tower.foot - tower.long * (f64::from(i) + 0.5) / 5.0,
            );
            fx.dust(at, 34.0, u, u64::from(p.sn + i));
        }
    }
}

/// Red rails with a lamp in every square, the golden bell on top, and the pad at its foot.
fn frame(fx: &mut Fx, tower: &Tower, b: f64) {
    let k = spring(seg(b, RISES.0, RISES.0 + 0.5)) * (1.0 - ei(seg(b, FOLDS.1 - 0.25, FOLDS.1)));
    if k <= 0.02 {
        return;
    }
    let at = |side: f64, u: f64, out: f64| tower.point(b, side, u, out);
    for side in [-1.0, 1.0] {
        let line: Vec<(P3, f64)> = [0.0, 0.5, 1.0]
            .iter()
            .map(|&u| (at(47.0 * side, u * (tower.long + 6.0), 26.0), 7.5 * k))
            .collect();
        fx.pipe(&line, RED, 0.15);
    }
    // the lamps race up
    let n = (2.0 * tower.long / 100.0) as i32;
    let runs = seg(b, TAP, 0.0) * f64::from(n);
    for i in 0..n {
        let u = tower.long * (f64::from(i) + 0.5) / f64::from(n);
        let on = if b < TAP {
            0.25
        } else if b < DOWN.0 + 0.3 {
            if f64::from(i) <= runs { 1.0 } else { 0.25 }
        } else {
            let blinks = (b * 4.0).floor() as i32 + i;
            if blinks % 2 == 0 { 1.0 } else { 0.35 }
        };
        for side in [-1.0, 1.0] {
            let c = at(47.0 * side, u, 38.0);
            let mut t = Tool::sized(Place::facing(c, 0.0), k * tower.grown(b));
            let part = t.dot((0.0, 0.0), 11.0, mix([120.0, 70.0, 40.0], [255.0, 232.0, 120.0], on));
            if on > 0.8 {
                part.hot();
            }
            fx.tool(t);
            if on > 0.8 {
                fx.glow(c, 24.0, [255.0, 214.0, 90.0], 0.5 * k);
            }
        }
    }
    // the bell, 130 wide, hangs over its upper end and swings
    let rings = 0.32 * wave(2.0 * b) * f64::from(b >= 0.0) * (1.0 - seg(b, 0.0, 1.6));
    let c = at(0.0, tower.long - 66.0, 16.0);
    let mut t = Tool::sized(Place::facing(at(0.0, tower.long - 66.0, 12.0), 0.0), k * tower.grown(b));
    t.taper(
        &[(-56.0, 30.0), (-46.0, 92.0), (46.0, 92.0), (56.0, 30.0)],
        7.0,
        7.0,
        RED,
    );
    fx.tool(t);
    let mut t = Tool::sized(Place::facing(c, rings), k * tower.grown(b));
    t.dot((0.0, 4.0 - 4.0 * rings.abs()), 11.0, GOLD_DARK);
    t.slab(
        &[
            (-50.0, 6.0),
            (-40.0, 20.0),
            (-34.0, 44.0),
            (-24.0, 64.0),
            (0.0, 74.0),
            (24.0, 64.0),
            (34.0, 44.0),
            (40.0, 20.0),
            (50.0, 6.0),
        ],
        GOLDEN,
    )
    .metal();
    t.rod((-50.0, 8.0), (50.0, 8.0), 6.0, [255.0, 222.0, 110.0]).metal();
    t.taper(
        &[(-26.0, 22.0), (-20.0, 44.0), (-12.0, 56.0)],
        5.0,
        3.0,
        [255.0, 252.0, 224.0],
    )
    .flat();
    t.dot((0.0, 80.0), 8.0, GOLD_DARK);
    fx.tool(t);
    // the pad that is hit
    let c = at(0.0, 0.0, 18.0);
    let pressed = 5.0 * hop(b, TAP - 0.05, TAP + 0.3);
    let mut t = Tool::sized(Place::facing((c.0, c.1 + 44.0, 0.0), 0.0), k);
    t.slab(
        &[(-34.0, 0.0), (-30.0, 14.0), (30.0, 14.0), (34.0, 0.0)],
        [90.0, 60.0, 110.0],
    );
    t.oval((0.0, 18.0 - pressed), 22.0, 8.0, [255.0, 236.0, 120.0]);
    fx.tool(t);
}

/// The mallet flies to the foot of the tower, winds up for a mighty blow, and stops. Tick.
fn swing(fx: &mut Fx, s: &Scene, p: &Played, tower: &Tower, b: f64) {
    let from = s.mid(p.who);
    let pad = (tower.x, tower.toe(b) + 66.0, 30.0);
    let dir = if from.0 > tower.x + 10.0 { 1.0 } else { -1.0 };
    let comes = eo(seg(b, -3.0, -2.4));
    let goes = ei(seg(b, 0.5, 1.0));
    let k = seg(b, -3.0, -2.7) * (1.0 - seg(b, 0.8, 1.0));
    if k <= 0.0 {
        return;
    }
    // the end of its stick stays where a hand would be, and the head goes round it
    let hand = (pad.0 + 112.0 * dir, pad.1 + 8.0, 44.0);
    let far = there(b, -2.55, TAP - 0.4, 0.45);
    let far = far * far * (3.0 - 2.0 * far);
    // (0: on the pad; the mighty swing goes up and all the way back)
    let near =
        0.24 * there(b, TAP - 0.4, 0.5, 0.05) * (1.0 - seg(b, TAP - 0.1, TAP)) + 0.3 * eo(seg(b, TAP, TAP + 0.2));
    let turn = near + 2.5 * far;
    let ang = if dir > 0.0 { dmath::PI + turn } else { -turn };
    let trembles = 0.05 * wave(9.0 * b) * there(b, -2.0, TAP - 0.75, 0.1);
    let long = 104.0;
    let head = polar((0.0, 0.0), ang + trembles, long);
    let on_page = |q: (f64, f64)| {
        let h = std::f64::consts::FRAC_1_SQRT_2;
        (hand.0 + q.0, hand.1 + h * q.1, hand.2 - h * q.1)
    };
    let at = on_page(head);
    let at = (
        lerp(lerp(from.0, at.0, comes), from.0, goes),
        lerp(lerp(from.1, at.1, comes), from.1, goes),
        lerp(lerp(from.2, at.2, comes), from.2, goes),
    );
    let mut t = Tool::sized(Place::facing(at, 0.0), (0.4 + 0.6 * comes) * k * (1.0 - 0.6 * goes));
    let stick = polar((0.0, 0.0), -(ang + trembles + dmath::PI), long);
    t.rod((0.0, 0.0), stick, 6.4, LINE).flat();
    t.rod((0.0, 0.0), stick, 4.2, [236.0, 184.0, 118.0]);
    t.dot((0.0, 0.0), 17.0, GOLDEN).metal();
    fx.tool(t);
    tinkles(fx, (pad.0, pad.1 + 6.0, 24.0), b - TAP);
}
