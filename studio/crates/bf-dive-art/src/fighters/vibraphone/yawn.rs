//! CONTAGIOUS: the only mouth in the whole game. It opens in the glass of whoever yawns, a bag of sand flies in, and then
//! somebody else has to yawn as well.

use super::*;

/// How a yawn goes: from when until when it opens, and when it shuts on the bag of sand.
#[derive(Clone, Copy)]
struct Yawn {
    from: f64,
    shuts: f64,
}

/// The first one, over all the beats of the turn.
const FIRST: Yawn = Yawn { from: -3.3, shuts: 0.0 };

impl Yawn {
    /// How far it is open at beat `b`: very slowly, and widest for half a beat.
    fn open(&self, b: f64) -> f64 {
        if b >= self.shuts {
            return 0.0;
        }
        let u = seg(b, self.from, self.shuts - 0.5);
        u * u * (3.0 - 2.0 * u) + 0.05 * seg(b, self.shuts - 0.5, self.shuts)
    }

    /// From when on the bag of sand can be seen.
    fn waits(&self) -> f64 {
        lerp(self.from, self.shuts, 0.42)
    }

    /// The one of a later turn: in the middle of `it`, when `t` was told.
    fn later(it: &Stay, t: &Told) -> Yawn {
        let shuts = it.did.iter().find(|f| f.name == "flump" && f.b >= t.b).map(|f| f.b);
        Yawn {
            from: t.b - 0.1,
            shuts: shuts.unwrap_or(t.b + 1.5),
        }
    }

    /// What it does to the ball: long and longer, its mouth shuts, and it swallows.
    fn body(&self, b: f64) -> Body {
        let k = self.open(b);
        if b < self.shuts {
            return Body {
                squash: (1.0 - 0.13 * k, 1.0 + 0.5 * k),
                by: (0.8 * wave(6.0 * b) * seg(k, 0.99, 1.02), 0.0, 0.0),
                // (it would lie right across the lids: it is drawn over its head instead)
                bar: if k > 0.12 { 0.0 } else { 1.0 },
                ..Body::SAME
            };
        }
        let fat = hop(b, self.shuts - 0.12, self.shuts + 0.42);
        let gulps = hop(b, self.shuts + 0.5, self.shuts + 0.8);
        Body {
            squash: (1.0 + 0.4 * fat - 0.1 * gulps, 1.0 - 0.3 * fat + 0.14 * gulps),
            ..Body::SAME
        }
    }

    /// The mouth in the glass of `who`, and the bag that flies into it from `me`.
    fn draw(&self, fx: &mut Fx, s: &Scene, (me, who): (usize, usize), b: f64, seed: u32) {
        let k = self.open(b);
        let (x, y, h) = s.mid(who);
        let foot = h - MID;
        let mid = foot + 0.86 * MID * (1.0 + 0.5 * k);
        // (as far before its ball as it takes, on the line to whoever looks)
        let front = (x, y + 46.0, mid + 46.0);
        if k > 0.02 {
            mouth(fx, front, k);
        }
        if k > 0.12 {
            let over = (0.0, 2.0 * MID * (1.0 + 0.5 * k) - MID + 9.0);
            let top = Place::facing((x, y, h), 0.0).point(over);
            fx.bar(Bar::of(
                s,
                who,
                moved(top, (-30.0, 0.0, 0.0)),
                moved(top, (30.0, 0.0, 0.0)),
            ));
        }
        // the bag: it hangs beside the Vibraphone and waits until the mouth is wide open
        let comes = spring(seg(b, self.waits(), self.waits() + 0.4));
        let u = seg(b, self.shuts - 0.55, self.shuts);
        if comes > 0.0 && u < 1.0 {
            let (mx, my) = s.foot(me);
            let side = if x < mx { -1.0 } else { 1.0 };
            // (away from one who stands right beside it, or it would hang before the mouth; and always over the stage)
            let side = if dist((mx, my), (x, y)) < 170.0 { -side } else { side };
            let far = 78.0 * side;
            let on = (s.geo.x0 - 30.0..s.geo.x1() + 30.0).contains(&(mx + far));
            let hand = moved(s.mid(me), if on { (far, 16.0, 26.0) } else { (0.0, 74.0, 0.0) });
            let fly = Throw::new(hand, front, 70.0).in_view(s, 44.0);
            let back = hop(b, self.shuts - 0.85, self.shuts - 0.5);
            let sways = 0.16 * wave(b) * (1.0 - u) - 0.4 * back;
            let at = moved(fly.at(u), (0.0, 6.0, 6.0 + 14.0 * back));
            let size = comes * lerp(1.35, 0.75, ei(u));
            bag(fx, at, size, sways + dmath::TAU * u);
        }
        if let Some(u) = after(b, self.shuts, 0.9) {
            // flump: a cloud of sand out of both corners
            let at = (x, y + 30.0, foot + MID);
            for i in 0..7u32 {
                let d = |k: u64| dice(seed, 9 * u64::from(i) + k);
                let a = -0.5 + (f64::from(i) + 0.5 * d(0)) * 4.1 / 7.0 + dmath::PI;
                let far = 30.0 + 48.0 * eo(u) * (0.7 + 0.5 * d(1));
                let p = polar((0.0, 0.0), a, far);
                let r = 15.0 + 8.0 * d(2);
                fx.puff(moved(at, (p.0, 0.0, -0.6 * p.1)), r, SAND, u, u64::from(seed + i));
            }
            fx.chips(at, None, (b - self.shuts) * s.beat, 0.6, 14, 230.0, SAND, seed.into());
        }
    }
}

/// A mouth that yawns, `k` of it open: a round dark hole with a pale rim, a pink tongue, and the lids over it squeezed shut.
fn mouth(fx: &mut Fx, at: P3, k: f64) {
    let (rx, ry) = (4.0 + 18.0 * k, 2.0 + 26.0 * k);
    let mut t = Tool::new(Place::facing(at, 0.0));
    let rim = 3.0 + 3.0 * k;
    t.oval((0.0, 0.0), rx + rim, ry + rim, [255.0, 232.0, 240.0])
        .flat()
        .oval((0.0, 0.0), rx, ry, [92.0, 20.0, 62.0])
        .flat()
        .oval((0.0, 0.12 * ry), 0.84 * rx, 0.8 * ry, [36.0, 8.0, 36.0])
        .flat();
    if k > 0.3 {
        let up = eo(seg(k, 0.3, 0.9));
        t.oval((0.0, -0.52 * ry), 0.66 * rx, 0.4 * ry * up, [255.0, 120.0, 150.0])
            .flat()
            .oval((0.0, -0.46 * ry), 0.42 * rx, 0.22 * ry * up, [255.0, 160.0, 180.0])
            .flat();
    }
    fx.tool(t);
    // two lids, pressed together harder and harder
    let mut t = Tool::new(Place::facing(moved(at, (0.0, 2.0, 2.0)), 0.0));
    let (h, wide) = (ry + rim + 10.0, 7.0);
    for side in [-1.0, 1.0] {
        let mid = side * (8.0 + 0.2 * rx);
        let line =
            [-1.0, -0.5, 0.0, 0.5, 1.0_f64].map(|v| (mid + wide * v, h + side * 3.0 * v * -k - 6.0 * (1.0 - v * v)));
        t.taper(&line, 4.4, 4.4, [255.0, 240.0, 246.0]).flat();
        t.taper(&line, 2.3, 2.3, [54.0, 24.0, 66.0]).flat();
    }
    fx.tool(t);
}

/// A bag of sand with a moon on it, turned by `roll`.
fn bag(fx: &mut Fx, at: P3, size: f64, roll: f64) {
    let (sack, dark) = ([246.0, 208.0, 140.0], [176.0, 126.0, 74.0]);
    let mut t = Tool::sized(Place::facing(at, roll), 1.15 * size);
    t.slab(
        &[(-7.0, 20.0), (-15.0, 36.0), (0.0, 32.0), (15.0, 36.0), (7.0, 20.0)],
        sack,
    )
    .oval((0.0, -3.0), 26.0, 25.0, sack)
    .rod((-9.0, 21.0), (9.0, 21.0), 3.6, LILAC)
    .taper(&[(-13.0, 13.0), (-18.0, 2.0), (-16.0, -9.0)], 1.6, 1.6, dark)
    .flat()
    .taper(&[(12.0, 14.0), (17.0, 5.0)], 1.6, 1.6, dark)
    .flat();
    // a crescent
    let round = |from: f64, to: f64, r: f64, x: f64| {
        (0..=8).map(move |i| {
            let p = polar((0.0, 0.0), lerp(from, to, f64::from(i) / 8.0), r);
            (p.0 + x, p.1 - 5.0)
        })
    };
    let moon: Vec<(f64, f64)> = round(0.9, dmath::TAU - 0.9, 12.0, 0.0)
        .chain(round(5.0, 1.28, 9.8, 4.5))
        .collect();
    t.slab(&moon, [116.0, 76.0, 168.0]).flat();
    fx.tool(t);
}

/// Who has the first one.
fn first(p: &Played) -> Option<usize> {
    p.told("yawn").and_then(|t| t.who.first().copied())
}

pub(super) fn contagious(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if let Some(foe) = first(p) {
        FIRST.draw(fx, s, (p.who, foe), b, p.sn);
    }
}

pub(super) fn yawns(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if first(p) == Some(who) {
        return FIRST.body(b);
    }
    if who == p.who {
        // it waits, and throws
        let k = hop(b, -0.75, -0.2);
        return Body {
            squash: (1.0 - 0.08 * k, 1.0 + 0.14 * k),
            by: (0.0, 0.0, 14.0 * k),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// The later ones, and at the end the lamps have to yawn as well.
pub(super) fn goes_round(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    for t in it.all("yawns") {
        let (who, from) = (t.who[0], t.who[1]);
        let yawn = Yawn::later(it, t);
        if !(t.b - 0.5..yawn.shuts + 1.0).contains(&b) || !s.there(who) {
            continue;
        }
        yawn.draw(fx, s, (it.by, who), b, it.id + 40 * t.who[0] as u32);
        // it jumps over from the one before: a pale breath
        if let Some(u) = after(b, t.b - 0.35, 0.6)
            && who != from
        {
            let fly = Throw::new(
                moved(s.mid(from), (0.0, 30.0, 40.0)),
                moved(s.mid(who), (0.0, 30.0, 40.0)),
                50.0,
            );
            for i in 0..4 {
                let v = u - 0.09 * f64::from(i);
                if v > 0.0 {
                    fx.ring3(
                        fly.at(v),
                        24.0 - 4.0 * f64::from(i),
                        7.0,
                        LILAC,
                        (1.0 - 0.2 * f64::from(i)) * bump(u).min(1.0),
                    );
                }
            }
        }
    }
    if let Some(u) = after(b, it.goes, 1.4) {
        // very slowly dim, and up again
        let k = eo(bump(u));
        fx.out.dark = fx.out.dark.max(0.6 * k);
        fx.lamps().fill([14.0, 8.0, 34.0], 0.9 * k);
        for (c, r) in s.geo.squares() {
            let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
            fx.floor().rect(x, y, w, h, [16.0, 8.0, 40.0], 0.55 * k);
        }
    }
}

pub(super) fn catches_it(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let mine = it.all("yawns").filter(|t| t.who[0] == who);
    mine.map(|t| Yawn::later(it, t))
        .find(|y| (y.from..y.shuts + 1.0).contains(&b))
        .map_or(Body::SAME, |y| y.body(b))
}

/// The sand lies in its glass until it strikes: then only a puff of it comes out.
pub(super) fn sand_in_it(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let on = it.came.who[0];
    if !s.there(on) {
        return;
    }
    let puff = it.all("puff").next();
    let left = puff.map_or(1.0, |t| 1.0 - seg(b, t.b, t.b + 0.3)) * (1.0 - seg(b, it.goes, it.goes + 0.3));
    let full = eo(seg(b, 0.2, 0.7)) * left;
    if full > 0.03 {
        let top = lerp(-40.0, -8.0, full);
        let rolls = 2.5 * wave(0.5 * b);
        let half = (39.0_f64 * 39.0 - top * top).max(0.0).sqrt();
        let a = dmath::atan2(-top, half);
        let round = (0..=10).map(|i| {
            polar(
                (0.0, 0.0),
                dmath::PI + a + (dmath::PI - 2.0 * a) * f64::from(i) / 10.0,
                39.0,
            )
        });
        let heap = [0.6, 0.2, -0.2, -0.6].map(|v| (half * v, top + 9.0 * (1.0 - v * v) + rolls * v));
        let mut t = Tool::new(s.inside(on));
        let pts: Vec<(f64, f64)> = round.chain(heap).collect();
        t.slab(&pts, SAND).flat();
        for i in 0..14u32 {
            // (grains, lighter ones on top)
            let d = |k: u64| dice(it.id, 200 + 3 * u64::from(i) + k);
            let (v, down) = (1.5 * (d(0) - 0.5), 26.0 * d(1) * full);
            let col = if down < 9.0 {
                [255.0, 242.0, 184.0]
            } else {
                [206.0, 150.0, 52.0]
            };
            let deep = (39.0_f64 * 39.0 - (half * v) * (half * v)).sqrt() - 5.0;
            let y = (top + 9.0 * (1.0 - v * v) + rolls * v - 4.0 - down).max(-deep);
            t.dot((half * v, y), 2.1, col).flat();
        }
        fx.inside(t);
    }
    let Some(t) = puff else { return };
    // that was all of its blow
    let (from, to) = (s.mid(on), s.mid(*t.who.get(1).unwrap_or(&on)));
    let way = angle((from.0, from.1), (to.0, to.1));
    if let Some(u) = after(b, t.b - 0.1, 1.1) {
        for i in 0..6u32 {
            let d = |k: u64| dice(it.id, 11 * u64::from(i) + k);
            let far = 30.0 + (24.0 + 13.0 * f64::from(i)) * eo(u);
            let at = up(
                polar((from.0, from.1), way + 0.5 * (d(0) - 0.5), far),
                from.2 + 26.0 * (d(1) - 0.3),
            );
            fx.puff(at, 17.0 + 9.0 * d(2), SAND, u, u64::from(it.id + i));
        }
        fx.chips(
            from,
            Some(way),
            (b - t.b).max(0.0) * s.beat,
            0.6,
            12,
            190.0,
            SAND,
            it.id.into(),
        );
    }
}
