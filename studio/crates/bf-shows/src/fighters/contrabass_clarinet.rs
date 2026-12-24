//! CONTRABASS CLARINET's show ([`Show`]): its four attacks as Bar Fight's page draws them. In Boxing the lowest horn there
//! is belongs to the smallest boat: a stubborn little tugboat, the ball on its deck, the folded silver horn its funnel, a
//! fat black tyre on its bow. A striped rope runs from its stern out of the picture, and every attack asks the same thing:
//! what is on the other end?
//!
//! - Ordinary, Tug life (straight, pierce): it chugs over and BOMPs the enemy with its tyre. It stops; what it has in tow
//!   does not, and comes down on the enemy. That changes: somebody's washing line, whose polka-dot drawers the enemy then
//!   wears, until they SNAP on to the tug's own head; a shark that has bitten on, a fin behind the tug all the way, which
//!   chews on the enemy till all its teeth fall out; the piece of the quay it never was untied from, with a gull asleep on
//!   it.
//! - LV2, OH BUOY (big ring): a jolly buoy with a bell slides in on the rope. The tug bumps it over, its hat flies off, and
//!   it is a sea mine. A hot potato: every touch lights a quarter of its lamp, tug, enemy, tug, enemy, BOOM. The hat comes
//!   down on the enemy, and now it is the buoy: ding, ding.
//! - LV3, SHIP AHOY (3 shots): it heaves, and something heaves back. Two bored eyes come up out of the page, an arm has the
//!   enemy, slams it left, slams it right, and holds it up to have a look. The tug sounds a horn far too big for it, and
//!   the kraken gets such a fright that it drops everything. It looks once more whether that thing is still there. Peep.
//! - LOW, BIGGER BOAT (wave, from the top): heave, heave, heave; and down over the page comes the bow of the liner it has
//!   been pulling all along, two anchors for eyes, and shoves every enemy down before it.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, grow, hex, land,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(tug_life),
    lv2: Act::new(oh_buoy).hit(BOOM),
    lv3: Act::new(ship_ahoy).marks(cups).hit(Hit::NONE),
    low: Act::new(bigger_boat).marks(scraped).hit(RAMMED),
    wears: None,
};

/// The mine is its own star.
const BOOM: Hit = Hit {
    star: 0.0,
    light: 0.6,
    dust: 0.0,
    ..Hit::FULL
};
/// A steel wall: a star at its foot, and foam, no dust.
const RAMMED: Hit = Hit {
    star: 0.8,
    dust: 0.0,
    ..Hit::FULL
};

// ---- what it is painted in: as in Boxing

const TEAL: Col = hex(0x1c8084);
const TEAL_LO: Col = hex(0x0c4050);
const TEAL_HI: Col = hex(0x4bb5ac);
const CREAM: Col = hex(0xf6ecc8);
const DECK: Col = hex(0x9c6036);
const RED: Col = hex(0xce2c2c);
const RUBBER: Col = hex(0x2c3242);
const RUBBER_HI: Col = hex(0x5c667c);
const STEEL: Col = hex(0xaab8c6);
const STEEL_HI: Col = hex(0xf0f6fa);
const GOLD: Col = hex(0xf0b034);
const ROPE: Col = hex(0xfff0c8);
const ROPE_LO: Col = hex(0xe08a2c);
const FOAM: Col = hex(0xf4fdff);
const WET: Col = hex(0x3f8f9c);

// ---- the tug

/// The tug, the ball's middle its own: x to its bow, y up, seen from the side as in a picture book.
struct Tug {
    at: P,
    /// Which way it looks: 1 right, -1 left.
    dir: f64,
    /// How far its bow is up, radians.
    tilt: f64,
    /// Off the page, balls.
    lift: f64,
    /// How much of it is there.
    k: f64,
    /// Where its painted eye looks: 1 ahead, -1 back along its rope; and how far that is shut: 0 wide open.
    look: P,
    lid: f64,
    /// How flat its tyre is pressed.
    press: f64,
    /// How big its horn is just now: 1 as it is.
    horn: f64,
    /// Whether one of its tyres is off.
    lost: bool,
}

/// The front of its tyre and the middle of that, its cleat and its horn's mouth, in its own balls.
const NOSE: P = (2.86, -0.4);
const CLEAT: P = (-2.12, -0.28);
const MOUTH: P = (-1.62, 2.1);
/// The tyre on its side that comes loose.
const TYRE: P = (-0.42, -1.04);

impl Tug {
    /// Under way at `at`: its eye on what is ahead, half shut, as stubborn as ever.
    fn new(at: P, dir: f64) -> Tug {
        Tug {
            at,
            dir,
            tilt: 0.0,
            lift: 0.0,
            k: 1.0,
            look: (1.0, 0.0),
            lid: 0.42,
            press: 0.0,
            horn: 1.0,
            lost: false,
        }
    }

    fn place(&self, h: f64) -> Place {
        let k = 1.0 / grow(h);
        Place::facing(up(self.at, h), -self.dir * self.tilt).scaled(self.dir * k, k)
    }

    /// The page point of its own point `p`.
    fn point(&self, p: P) -> P {
        let c = Place::facing(up(self.at, 0.0), -self.dir * self.tilt).scaled(self.dir * self.k, self.k);
        c.point(p)
    }

    fn cleat(&self) -> P {
        self.point(CLEAT)
    }

    /// A point of its bell, as far too big for it as the bell is now.
    fn bell(&self, p: P) -> P {
        let (wide, high) = (self.horn, 1.0 + 0.8 * (self.horn - 1.0));
        (MOUTH.0 + (p.0 - MOUTH.0) * wide, 1.42 + (p.1 - 1.42) * high)
    }

    /// The page point over the middle of its bell, `h` over the rim.
    fn mouth(&self, h: f64) -> P {
        let p = self.bell(MOUTH);
        self.point((p.0, p.1 + h))
    }

    /// The ball goes with it.
    fn pose(&self, fx: &mut Fx, s: &Strike) {
        fx.pose(
            s.who,
            Pose {
                off: (self.at.0 - s.me.0, self.at.1 - s.me.1),
                lift: self.lift,
                roll: (-self.dir * self.tilt).to_degrees(),
                ..Pose::REST
            },
        );
    }

    fn draw(&self, fx: &mut Fx, s: &Strike) {
        if self.k < 0.04 {
            return;
        }
        self.pose(fx, s);
        // what lies behind the ball: the deck between its far rail and its near one, and the horn
        let mut t = Tool::new(self.place(LOW + 0.1 + self.lift));
        t.slab(
            &[
                (-2.32, -0.3),
                (-1.9, 0.0),
                (-0.6, 0.02),
                (0.9, 0.1),
                (2.0, 0.24),
                (2.2, 0.06),
                (1.1, -0.9),
                (-1.8, -1.0),
            ],
            CREAM,
        );
        t.slab(
            &[
                (-2.05, -0.38),
                (-1.75, -0.14),
                (-0.6, -0.12),
                (0.9, -0.04),
                (1.85, 0.06),
                (1.1, -0.9),
                (-1.7, -1.0),
            ],
            DECK,
        )
        .flat();
        // the thin tube of the folded horn with its cap, the fat one with its red band, and its bell for a funnel
        t.rod((-1.02, -0.4), (-1.02, 1.28), 0.2 * self.k, STEEL).metal();
        t.dot((-1.02, 1.36), 0.26 * self.k, STEEL_HI);
        for y in [0.35, 0.8] {
            t.dot((-1.02, y), 0.12 * self.k, GOLD).flat();
        }
        t.slab(&[(-1.94, -0.4), (-1.94, 1.5), (-1.3, 1.5), (-1.3, -0.4)], STEEL)
            .metal();
        t.bar(-1.98, 0.72, -1.26, 1.2, RED);
        t.bar(-1.98, 0.6, -1.26, 0.72, GOLD).flat();
        t.bar(-1.98, 1.2, -1.26, 1.32, GOLD).flat();
        let bell = [
            (-1.98, 1.42),
            (-1.26, 1.42),
            (-1.14, 1.72),
            (-0.9, 2.08),
            (-2.34, 2.08),
            (-2.1, 1.72),
        ];
        t.slab(&bell.map(|p| self.bell(p)), STEEL).metal();
        let (rim, wide) = (self.bell(MOUTH), self.horn);
        t.oval(rim, 0.74 * wide, 0.27 * wide, STEEL_HI);
        t.oval(rim, 0.56 * wide, 0.17 * wide, hex(0x10121c)).flat();
        t.shrink(self.k);
        fx.tool(t);
        // its side, over the ball's foot
        let mut t = Tool::new(self.place(MID + 0.12 + self.lift));
        let x = 2.3 - 0.3 * self.press;
        t.oval(
            (x, -0.4),
            0.56 * (1.0 - 0.34 * self.press),
            0.58 * (1.0 + 0.16 * self.press),
            RUBBER,
        );
        t.oval((x, -0.4), 0.3, 0.32, RUBBER_HI).flat();
        t.oval((x, -0.4), 0.18, 0.2, hex(0x141824)).flat();
        t.slab(
            &[
                (-2.38, -0.34),
                (-1.7, -0.62),
                (-0.5, -0.74),
                (0.7, -0.6),
                (1.5, -0.28),
                (2.12, 0.16),
                (2.0, -0.5),
                (1.66, -1.2),
                (1.3, -1.62),
                (-1.8, -1.62),
                (-2.2, -1.2),
            ],
            TEAL,
        );
        t.slab(
            &[
                (-2.24, -1.1),
                (1.7, -1.1),
                (1.62, -1.24),
                (1.3, -1.62),
                (-1.8, -1.62),
                (-2.2, -1.24),
            ],
            RED,
        );
        t.slab(&[(-2.26, -1.0), (1.76, -1.0), (1.68, -1.16), (-2.22, -1.16)], CREAM)
            .flat();
        t.taper(
            &[
                (-2.34, -0.36),
                (-1.7, -0.62),
                (-0.5, -0.74),
                (0.7, -0.6),
                (1.5, -0.28),
                (2.08, 0.14),
            ],
            0.13 * self.k,
            0.15 * self.k,
            CREAM,
        );
        // two old tyres on its side
        for x in [-1.42, TYRE.0].into_iter().take(if self.lost { 1 } else { 2 }) {
            t.dot((x, TYRE.1), 0.3 * self.k, RUBBER);
            t.dot((x, TYRE.1), 0.13 * self.k, TEAL_LO).flat();
        }
        // the eye that sailors paint on a bow, so that a boat sees where it goes
        let e = (1.12, -0.7);
        t.dot(e, 0.36 * self.k, INK).flat();
        t.dot(e, 0.3 * self.k, WHITE).flat();
        t.dot((e.0 + 0.12 * self.look.0, e.1 + 0.1 * self.look.1), 0.15 * self.k, INK)
            .flat();
        if self.lid > 0.03 {
            let y = e.1 + 0.36 - 0.72 * self.lid;
            let mut lid: Vec<P> = Vec::new();
            for i in 0..=8 {
                let a = PI * f64::from(i) / 8.0;
                let p = polar(e, a, 0.38);
                lid.push((p.0, p.1.max(y)));
            }
            // (it slopes toward the bow: it means it)
            lid[0].1 -= 0.12 * self.lid;
            t.slab(&lid, TEAL_HI);
        }
        t.shrink(self.k);
        fx.tool(t);
    }

    /// The water round it: foam along its side, a white moustache before its bow, `ahead` how hard it goes (below 0:
    /// astern), and the paper heaving a little.
    fn wash(&self, fx: &mut Fx, s: &Strike, ahead: f64) {
        if self.k < 0.3 || self.lift > 0.6 {
            return;
        }
        let k = self.k;
        let mut t = Tool::new(self.place(MID + 0.14));
        let go = ahead.abs().min(1.0);
        for i in 0..9u32 {
            let u = f64::from(i) / 8.0;
            let x = lerp(-2.15, 1.75, u);
            let wave = sin(9.0 * s.t - 2.1 * f64::from(i) * ahead.signum());
            let r = (0.2 + 0.05 * wave + 0.1 * go * if ahead > 0.0 { u } else { 1.0 - u }) * k;
            t.dot((x, -1.56 + 0.05 * wave), r, FOAM);
        }
        // the moustache, or the churn of its screw
        let (x, side) = if ahead >= 0.0 { (1.75, 1.0) } else { (-2.25, -1.0) };
        for i in 0..4u32 {
            let f = f64::from(i);
            let r = (0.12 + 0.24 * go * (1.0 - 0.17 * f)) * k;
            let hop = 0.1 * go * sin(17.0 * s.t + 2.0 * f);
            t.dot((x + side * (0.2 + 0.24 * f), -1.42 + 0.12 * f + hop), r, FOAM);
        }
        t.shrink(k);
        fx.tool(t);
    }
}

/// A white cloud out of its funnel, `r` big, `u` how far through its life.
fn cloud(fx: &mut Fx, at: P, r: f64, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) || r < 0.06 {
        return;
    }
    let k = r * pop(seg(u, 0.0, 0.16)) * (1.0 - ei(seg(u, 0.72, 1.0)));
    let mut t = Tool::new(Place::facing(up(at, HIGH - 3.0), 0.0));
    for i in 0..4u64 {
        let a = TAU * i as f64 / 4.0 + 1.3 * rnd(seed, i) + 0.6 * u;
        let far = if i == 0 { 0.1 } else { 0.52 };
        t.dot(
            polar((0.0, 0.0), a, far * k),
            (0.52 + 0.2 * rnd(seed, 9 + i)) * k,
            hex(0xf3f5f7),
        );
    }
    t.dot((-0.1 * k, 0.16 * k), 0.5 * k, WHITE).flat();
    fx.tool(t);
}

/// The striped tow rope along `pts` at the height `h`, `r` thick.
fn rope(fx: &mut Fx, h: f64, pts: &[P], r: f64) {
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    if long < 0.2 {
        return;
    }
    let mut t = Tool::new(Place::page(h));
    t.taper(pts, r, r, ROPE);
    let n = (long / 0.78).floor() as usize;
    for i in 0..n {
        let u = (i as f64 + 0.5) * 0.78 / long;
        let (p, a) = along_path(pts, u);
        if !fx.seen(p, 1.0) {
            continue;
        }
        t.slab(
            &[
                off(p, a, -0.26, -r),
                off(p, a, 0.1, -r),
                off(p, a, 0.28, r),
                off(p, a, -0.08, r),
            ],
            ROPE_LO,
        )
        .flat();
    }
    fx.tool(t);
}

/// The rope's way from `from` to `to`: `slack` how far it lies out to the sides, `hum` how hard it trembles.
fn hangs(from: P, to: P, slack: f64, hum: f64, t: f64) -> Vec<P> {
    let a = angle(from, to);
    (0..=22)
        .map(|i| f64::from(i) / 22.0)
        .map(|u| {
            let side = slack * sin(TAU * 1.5 * u + 0.9 * t) * bump(u).sqrt() + hum * sin(PI * 7.0 * u) * sin(95.0 * t);
            off(along(from, to, u), a, 0.0, side)
        })
        .collect()
}

/// Where the rope leaves the picture: out over the page's side behind it, a little up.
fn away(s: &Strike, from: P) -> P {
    let x = if s.dir() > 0.0 { -7.0 } else { s.page.0 + 7.0 };
    (x, from.1 - 1.4)
}

/// It toots: short lines round the mouth of its horn, `k` how loud.
fn toot(fx: &mut Fx, at: P, age: f64, k: f64) {
    let u = seg(age, 0.0, 0.26);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, HIGH - 2.0), 0.0));
    for i in 0..5 {
        let a = PI / 2.0 + 0.5 * (f64::from(i) - 2.0);
        let r0 = (0.62 + 0.7 * eo(u)) * k;
        let long = 0.62 * bump(0.2 + 0.8 * u) * k;
        let (p, q) = (polar((0.0, 0.0), a, r0), polar((0.0, 0.0), a, r0 + long));
        t.taper(&[p, q], 0.1 * k, 0.07 * k, WHITE).flat();
    }
    fx.tool(t);
}

// ---- Tug life

/// The four strokes of its engine on the way over: how far it is on each half beat.
const CHUGS: [f64; 5] = [0.0, 0.1, 0.27, 0.54, 1.0];
/// When the rope is out, beats after the one.
const OUT: f64 = 1.0;

/// How far it is on its way, `b` beats from the one.
fn chugs(b: f64) -> f64 {
    let x = (2.0 * (b + 2.0)).clamp(0.0, 4.0);
    let i = (x.floor() as usize).min(3);
    let u = x - i as f64;
    let step = if i == 3 { ei(u) } else { 0.45 * u + 0.55 * eio(u) };
    lerp(CHUGS[i], CHUGS[i + 1], step)
}

/// The middle of the tug whose tyre touches the ball at `c`, its bow up by `tilt`.
fn astern_of(c: P, dir: f64, tilt: f64) -> P {
    let x = (dir * cos(tilt), -sin(tilt));
    let y = (-dir * sin(tilt), -cos(tilt));
    let (on, high) = (NOSE.0 + 0.96, NOSE.1);
    (c.0 - on * x.0 - high * y.0, c.1 - on * x.1 - high * y.1)
}

/// Whom it strikes and how it gets there.
struct Voyage {
    d: f64,
    /// The struck ball's place, where it is shoved to, and by which beat.
    c: P,
    to: P,
    by: f64,
    /// How far its bow is up as it touches, and at the end of the shove.
    tilt: (f64, f64),
}

impl Voyage {
    fn of(s: &Strike) -> Option<Voyage> {
        let shot = s.shots.first()?;
        let d = s.dir();
        let struck = s.blows.first();
        let c = struck.map_or(shot.at(1.0).0, |b| b.at);
        // (it never climbs steeper than a boat can)
        let steep = |p: P, q: P| ((p.1 - q.1) / (d * (q.0 - p.0)).max(0.8)).clamp(-0.6, 0.6);
        let tilt = 0.9 * steep(s.me, c);
        // against whoever stands behind, or a good way along
        let behind = struck.and_then(|a| {
            s.blows
                .iter()
                .find(|b| b.ball != a.ball && b.kind == HitKind::Own && (1..=3).contains(&b.slot))
        });
        let (to, by) = match behind {
            Some(b) => (along(b.at, c, 2.0 / dist(b.at, c).max(2.0)), 0.5 * b.slot as f64),
            None => {
                // (a short way: something is to come down on it)
                let far = 1.2;
                (
                    (
                        (c.0 + far * d * cos(tilt)).clamp(1.4, s.page.0 - 1.4),
                        (c.1 - far * sin(tilt)).clamp(1.4, s.page.1 - 1.4),
                    ),
                    1.0,
                )
            }
        };
        Some(Voyage {
            d,
            c,
            to,
            by,
            tilt: (tilt, 0.6 * steep(c, to)),
        })
    }

    /// Where the struck ball is, `b` beats after the one, as long as the tyre is on it.
    fn shoved(&self, b: f64) -> P {
        along(self.c, self.to, eo(seg(b, 0.0, self.by)))
    }

    /// The tug's middle and how far its bow is up, `b` beats after the one, until the rope is out.
    fn sails(&self, s: &Strike, b: f64) -> (P, f64) {
        let d = self.d;
        if b >= 0.0 {
            let tilt = lerp(self.tilt.0, self.tilt.1, eo(seg(b, 0.0, self.by)));
            return (astern_of(self.shoved(b), d, tilt), tilt);
        }
        // it backs up a little first, bow down; then four strokes, each longer, its bow up at each
        let backs = eio(seg(b, -3.0, -2.35)) * (1.0 - seg(b, -2.0, -1.8));
        let first = astern_of(self.c, d, self.tilt.0);
        let far = 0.45 * dist(s.me, first);
        let turn = (first.0 - far * d * cos(self.tilt.0), first.1 + far * sin(self.tilt.0));
        let way = |u: f64| along(along(s.me, turn, u), along(turn, first, u), u);
        let u = chugs(b);
        let (p, q) = (way((u - 0.02).max(0.0)), way((u + 0.02).min(1.0)));
        let nose = ((p.1 - q.1) / (d * (q.0 - p.0)).max(0.02)).clamp(-0.6, 0.6);
        let stroke = bump((2.0 * (b + 2.0)).clamp(0.0, 4.0).fract());
        let at = way(u);
        (
            (at.0 - 0.55 * d * backs, at.1),
            nose * seg(u, 0.0, 0.25) + 0.13 * stroke - 0.15 * backs,
        )
    }
}

fn tug_life(fx: &mut Fx, s: &Strike) {
    // (nothing leaves the ball on its mat: it is on its way itself)
    fx.no_launch();
    let Some(v) = Voyage::of(s) else { return };
    let (d, c) = (v.d, v.c);
    let struck = s.blows.first().filter(|b| !(b.popped && b.landed()));
    let (at, tilt) = v.sails(s, s.b.min(OUT));
    // where the rope springs it back to, a length off the ball's place, so that one sees who comes home to it
    let first = astern_of(c, d, v.tilt.0);
    let rest = (first.0 - 0.8 * d * cos(v.tilt.0), first.1 + 0.8 * sin(v.tilt.0));
    let sprung = if s.b > OUT {
        1.0 - ring(s.since(OUT), 1.6, 0.16)
    } else {
        0.0
    };
    let mut tug = Tug::new(along(at, rest, sprung), d);
    tug.tilt = lerp(tilt, v.tilt.0, sprung.clamp(0.0, 1.0));
    tug.k = pop(s.on(-4.05, -3.72)) * (1.0 - ei(s.on(3.6, 3.95)));
    tug.press = if s.b < 0.0 {
        0.0
    } else {
        lerp(1.0, 0.45, s.on(0.0, 0.6)) * (1.0 - s.on(OUT, OUT + 0.2))
    };

    // ---- TWANG: the rope is out, and it leans into it
    let end = away(s, tug.cleat());
    let which = tow(s);
    let tight = eo(s.on(OUT - 0.3, OUT));
    let strains = s.on(OUT, OUT + 0.1) * (1.0 - s.on(1.45, 1.5));
    let mut ahead = if s.b < -2.0 { -0.4 } else { 1.0 };
    if s.b > OUT {
        tug.lid = 0.7;
        tug.tilt += 0.2 * strains;
        tug.at.0 += 0.08 * strains * sin(70.0 * s.t);
    }
    match which {
        Tow::Shark if s.b > 0.0 => {
            // so that is what was behind it: it gets out of the way, and dares not stir
            tug.look = (0.4, 1.0);
            tug.lid = 0.0;
            let scared = s.on(0.4, 0.5) * (1.0 - s.on(2.7, 2.9));
            tug.at.0 += 0.06 * scared * sin(85.0 * s.t);
            tug.at.0 -= 1.1 * d * eo(s.on(0.45, 0.9));
            let back = eio(s.on(2.9, 3.8));
            tug.at = along(tug.at, s.me, back);
            ahead = -0.8;
        }
        Tow::Washing if s.b > OUT => {
            // it wants its washing back, and backs away with it, till it gets it: in the face
            let pulls = eio(s.on(OUT, SNAPS - 0.1)) * (1.0 - ei(s.on(SNAPS - 0.05, SNAPS + 0.2)));
            tug.at.0 -= 1.1 * d * pulls;
            tug.tilt -= 0.16 * pulls;
            tug.at.0 += 0.05 * pulls * sin(80.0 * s.t);
            ahead = -1.0;
            let hit = s.since(SNAPS + 0.18);
            if hit > 0.0 {
                tug.tilt += 0.45 * ring(hit, 2.5, 0.5);
                tug.at.0 -= 0.9 * d * bump(seg(hit, 0.0, 0.35));
            }
            let back = eio(s.on(2.7, 3.8));
            tug.at = along(tug.at, s.me, back);
            // (blind, it wobbles all the way)
            tug.tilt += 0.16 * sin(9.0 * s.t) * bump(back);
        }
        Tow::Quay if s.b > OUT => {
            // it looks up at what has flown over it
            tug.look = (0.5, 1.0);
            tug.lid = 0.1;
            let pulls = bump(s.on(1.95, 2.2)) + bump(s.on(2.45, 2.75));
            tug.at.0 -= 0.6 * d * pulls;
            tug.tilt -= 0.14 * pulls;
            let back = eio(s.on(3.0, 3.8));
            tug.at = along(tug.at, s.me, back);
            ahead = -0.8;
        }
        _ => {}
    }

    tug.lost = s.shots.iter().any(|q| q.from_hit && q.gone >= 0.0);

    // ---- the rope, the water, the boat
    let slack = 0.75 * (1.0 - tight) * (1.0 - 0.8 * s.on(-3.0, -2.4) * (1.0 - s.on(-2.0, -1.6)));
    let out = s.since(OUT);
    let hum = if out > 0.0 { 0.26 * fade(out, 0.45) } else { 0.0 };
    // the struck ball: along on the tyre, a little farther by itself, and home
    let mut head = v.shoved(s.b.max(0.0));
    let on = angle(c, v.to);
    head = off(head, on, 0.45 * eo(s.on(OUT, 1.3)), 0.0);
    let comes_home = s.on(2.0, 2.6);
    head = along(head, c, eio(comes_home));
    let gnawed = if which == Tow::Shark { gnaws(s) } else { 0.0 };
    head.0 += 0.3 * gnawed;
    let pier = Quay::of(s, &v, &tug, head).filter(|_| which == Tow::Quay);
    let bites = Shark::of(s, &v, &tug, head).filter(|_| which == Tow::Shark);
    let line = match &pier {
        Some(q) => hangs(
            tug.cleat(),
            q.knot(),
            0.1 + 0.9 * bump(s.on(0.0, 0.5)) + 0.5 * s.on(0.3, 0.5),
            hum,
            s.t,
        ),
        None => match &bites {
            Some(q) => hangs(tug.cleat(), q.tail(), 0.2 + 0.6 * s.on(0.3, 0.5), 0.0, s.t),
            None => hangs(tug.cleat(), end, slack, hum, s.t),
        },
    };
    if tug.k > 0.3 {
        rope(fx, LOW - 0.3, &line, 0.17 * tug.k);
    }
    wake(fx, &tug);
    tug.draw(fx, s);
    tug.wash(fx, s, ahead);

    // ---- one of its old tyres has had enough: it comes loose and bowls into the next one
    for shot in s.shots.iter().filter(|q| q.from_hit) {
        if shot.gone < 0.0 {
            continue;
        }
        let from = Tug::new(v.sails(s, s.b.min(0.0)).0, d).point(TYRE);
        let (to, way) = shot.at(1.0);
        let on = off(to, way, -1.55, 0.0);
        let takes = (shot.gone - shot.age).max(0.05);
        let u = seg(shot.gone, 0.0, takes);
        let side = if cos(way) < 0.0 { 1.0 } else { -1.0 };
        let (at, hop, roll, flat) = if shot.age < 0.0 {
            (
                along(from, on, u),
                1.5 * bump((2.0 * u).fract()) * (1.0 - 0.5 * u),
                side * 9.0 * u,
                1.0,
            )
        } else {
            // it bounces off, runs round itself like a coin, and lies down
            let v = shot.age / s.beat;
            let off_ = eo(seg(v, 0.0, 0.8));
            let falls = eo(seg(v, 0.45, 1.5));
            (
                along(on, (on.0 - 2.9 * d, on.1 + 0.7), off_),
                1.1 * bump(seg(v, 0.0, 0.5)),
                side * 9.0 - 4.0 * d * off_,
                1.0 - 0.45 * falls + 0.12 * falls * sin(26.0 * shot.age) * (1.0 - seg(v, 0.9, 1.7)),
            )
        };
        let k = (0.55 + 0.45 * eo(seg(shot.gone, 0.0, 0.12))) * (1.0 - ei(seg(shot.age / s.beat, 2.0, 2.4)));
        tyre(fx, up(at, MID + 0.3 + hop), roll, k, flat);
    }

    // ---- its smoke: two toots, then a cloud a stroke, and they stay where they were let go
    let bell = (MOUTH.0, MOUTH.1 + 0.25);
    for (i, b) in [-4.0, -3.0].into_iter().enumerate() {
        toot(fx, tug.point(bell), s.since(b), 1.0 + 0.25 * i as f64);
    }
    for i in 0..5u32 {
        let b = -2.0 + 0.5 * f64::from(i);
        let u = s.since(b);
        if u < 0.0 {
            continue;
        }
        let (p, tilt) = v.sails(s, b);
        let from = Tug { tilt, ..Tug::new(p, d) }.point(bell);
        let p = (from.0 - 0.1 * d, from.1 - 0.5 - 0.35 * eo(seg(u, 0.0, 1.0)));
        let mut k = 0.5 + 0.09 * f64::from(i);
        k *= 1.0 - ei(s.on(1.4 + 0.2 * f64::from(i), 2.0 + 0.2 * f64::from(i)));
        cloud(fx, p, k * pop(seg(u, 0.0, 0.14)), 0.3, s.seed + u64::from(i));
    }

    // ---- what it has in tow, and the struck ball under that
    let knock = match which {
        Tow::Washing => laundry(fx, s, &tug, &line, head),
        Tow::Quay => pier.as_ref().map_or(0.0, |q| q.draw(fx, s, head)),
        Tow::Shark => bites.as_ref().map_or(0.0, |q| q.draw(fx, s, head)),
    };
    if let Some(b) = struck.filter(|_| s.b >= 0.0) {
        // (blind, it staggers)
        let blind = if which == Tow::Washing {
            s.on(LANDS, LANDS + 0.2) * (1.0 - s.on(SNAPS, SNAPS + 0.1))
        } else {
            0.0
        };
        fx.pose(
            b.ball,
            Pose {
                off: (head.0 - c.0 + 0.16 * blind * sin(TAU * s.b), head.1 - c.1),
                roll: 50.0 * d * (s.on(0.0, v.by) - eio(comes_home))
                    + 14.0 * blind * sin(TAU * s.b + 1.0)
                    + 13.0 * gnawed,
                squash: -0.16 * (1.0 - s.on(0.0, OUT)) - knock,
                way: if knock > 0.01 { PI / 2.0 } else { on },
                ..Pose::REST
            },
        );
    }
}

/// An old tyre on its edge at `at`, `flat` how much of it one still sees as it lies down.
fn tyre(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    let r = 0.8 * k;
    t.oval((0.0, 0.0), r, r * flat, RUBBER);
    t.oval((0.0, 0.02), 0.68 * r, 0.68 * r * flat, RUBBER_HI).flat();
    t.oval((0.0, 0.0), 0.44 * r, 0.44 * r * flat, hex(0x141824)).flat();
    for i in 0..4 {
        let a = roll + TAU * f64::from(i) / 4.0;
        t.dot((0.85 * r * cos(a), 0.85 * r * flat * sin(a)), 0.1 * k, STEEL)
            .flat();
    }
    fx.tool(t);
}

/// What it has in tow this time: somebody's washing, something that has bitten on, or the quay itself.
#[derive(Clone, Copy, PartialEq)]
enum Tow {
    Washing,
    Shark,
    Quay,
}

fn tow(s: &Strike) -> Tow {
    match s.nth % 3 {
        0 => Tow::Washing,
        1 => Tow::Shark,
        _ => Tow::Quay,
    }
}

/// The tug stops dead on the one, and what it has in tow does not: when that is on the struck ball, beats after the one.
const LANDS: f64 = 0.5;
/// When the washing has had enough of being pulled at, and lets go.
const SNAPS: f64 = 2.0;

/// A pair of drawers with polka dots, its waistband at the tool's own `(0, 0)` and its legs up, `flap` how they swing; `pull` how far
/// the one end of its waistband is pulled out, to the side it is signed for.
fn drawers(at: P3, roll: f64, k: f64, flap: f64, pull: f64) -> Tool {
    let mut t = Tool::new(Place::facing(at, roll));
    let q = |x: f64, y: f64| ((x + flap * y * 0.35) * k, y * k);
    let cloth = hex(0xfdfdff);
    t.slab(
        &[
            q(-1.04, 0.0),
            q(1.04, 0.0),
            q(1.36, 0.85),
            q(1.62, 1.95),
            q(0.34, 2.12),
            q(0.0, 1.22),
            q(-0.34, 2.12),
            q(-1.62, 1.95),
            q(-1.36, 0.85),
        ],
        cloth,
    )
    .flat();
    for (x, y) in [
        (-0.70, 0.62),
        (0.02, 0.72),
        (0.74, 0.62),
        (-1.08, 1.22),
        (-0.48, 1.24),
        (0.52, 1.24),
        (1.10, 1.22),
    ] {
        t.dot(q(x, y), 0.2 * k, RED).flat();
    }
    // its hems, and its elastic
    for x in [-1.0, 1.0] {
        t.slab(
            &[
                q(1.55 * x, 1.70),
                q(0.26 * x, 1.86),
                q(0.34 * x, 2.14),
                q(1.64 * x, 1.98),
            ],
            RED,
        )
        .flat();
    }
    let (left, right) = (-1.12 + pull.min(0.0), 1.12 + pull.max(0.0));
    t.slab(
        &[
            q(left, -0.06),
            q(-1.1, -0.24),
            q(1.1, -0.24),
            q(right, -0.06),
            q(right, 0.10),
            q(1.1, 0.24),
            q(-1.1, 0.24),
            q(left, 0.10),
        ],
        RED,
    );
    t
}

/// A piece of washing hung up at `at`, by `sway`: a sock, a shirt or a towel.
fn hung(fx: &mut Fx, at: P3, which: usize, sway: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, sway).scaled(k, k));
    match which {
        0 => {
            t.slab(
                &[
                    (-0.34, 0.1),
                    (0.34, 0.1),
                    (0.34, -1.0),
                    (0.95, -1.3),
                    (0.8, -1.72),
                    (0.1, -1.66),
                    (-0.34, -1.2),
                ],
                GOLD,
            );
            t.bar(-0.34, -0.28, 0.34, -0.06, WHITE).flat();
            t.bar(-0.34, -0.72, 0.34, -0.5, WHITE).flat();
        }
        1 => {
            t.slab(
                &[
                    (-0.7, 0.1),
                    (-0.25, 0.0),
                    (0.25, 0.0),
                    (0.7, 0.1),
                    (1.3, -0.56),
                    (0.98, -0.92),
                    (0.7, -0.68),
                    (0.7, -1.75),
                    (-0.7, -1.75),
                    (-0.7, -0.68),
                    (-0.98, -0.92),
                    (-1.3, -0.56),
                ],
                hex(0x4aa3dc),
            );
            t.bar(-0.7, -1.2, 0.7, -0.94, WHITE).flat();
        }
        _ => {
            t.slab(&[(-0.6, 0.1), (0.6, 0.1), (0.6, -1.6), (-0.6, -1.6)], hex(0xf08a9a));
            t.bar(-0.6, -1.3, 0.6, -1.05, WHITE).flat();
        }
    }
    // the peg
    t.bar(-0.09, -0.2, 0.09, 0.3, hex(0xdca868));
    t.shrink(k);
    fx.tool(t);
}

/// The washing line it has got its rope mixed up with: on the way over the washing flaps behind it, and as it stops the drawers
/// do not: they come down on the head of the ball at `head`, the rest of it hangs from there across the tug. How hard they press
/// the ball.
fn laundry(fx: &mut Fx, s: &Strike, tug: &Tug, line: &[P], head: P) -> f64 {
    let d = s.dir();
    let long = dist(line[0], line[line.len() - 1]).max(1.0);
    let u = s.on(0.0, LANDS);
    let big = 1.22;
    // on the way: drawers, sock, shirt, towel, and all of it flaps the more the faster it goes
    let runs = s.on(-4.0, -3.7) * (1.0 - s.on(0.0, 0.12));
    let stroke = bump((2.0 * (s.b + 2.0)).clamp(0.0, 4.0).fract());
    let blown = d * (0.25 + 0.55 * stroke);
    if u <= 0.0 && runs > 0.0 {
        for (i, l) in [(2usize, 6.7), (1, 5.2), (0, 3.6)] {
            if l < long {
                let (p, _) = along_path(line, l / long);
                let sway = blown + 0.16 * sin(9.0 * s.t + 2.0 * i as f64);
                hung(fx, up((p.0, p.1 + 0.1), LOW + 0.1), i, sway, runs);
            }
        }
    }
    let hangs_at = along_path(line, (1.9 / long).min(1.0)).0;
    if u <= 0.0 {
        let mut t = drawers(
            up((hangs_at.0, hangs_at.1 + 0.1), LOW + 0.2),
            PI + blown,
            big,
            0.35 * sin(11.0 * s.t),
            0.0,
        );
        t.shrink(runs);
        fx.tool(t);
        return 0.0;
    }
    let lands = s.since(LANDS);
    // and away again: they give, and give, and let go
    let given = eio(s.on(OUT, SNAPS)) * (1.0 - s.on(SNAPS, SNAPS + 0.04));
    let back = ei(s.on(SNAPS, SNAPS + 0.18));
    let gone = ei(s.on(3.55, 3.95));
    if gone >= 1.0 {
        return 0.0;
    }
    // worn as one wears them, up to the middle; and over the head, on the other one
    let on = (head.0, head.1 + 0.10);
    let blind = tug.point((0.0, 0.42));
    let (p, roll) = if back > 0.0 {
        (along(on, blind, back), PI - d * PI * back)
    } else {
        let p = along(hangs_at, on, u);
        (
            (p.0, p.1 - 4.2 * bump(u) * (1.0 - 0.2 * u)),
            PI + d * (1.0 - u) * TAU - 0.12 * d * given,
        )
    };
    let flap = if u < 1.0 {
        0.9 * sin(20.0 * s.t)
    } else {
        0.7 * ring(lands, 3.0, 0.7)
            + 0.12 * sin(5.0 * s.t)
            + 0.9 * ring(s.since(SNAPS + 0.18).max(0.0), 3.0, 0.5) * back
    };
    // the line they hang on, over the tug's funnel, with a sock and a shirt
    let far = tug.mouth(0.1);
    let sag = 0.5 + 0.9 * ring(lands.max(0.0), 2.0, 0.5).max(0.0) - 0.4 * given;
    let h = MID + 1.3 + 1.6 * bump(u);
    let left = 1.0 - gone;
    let pull = 1.5 * given;
    if back < 1.0 {
        let tied = (p.0 - (1.05 + pull) * d * big, p.1 - 0.25 * given);
        let down = hangs(far, tied, sag, 0.0, s.t);
        rope(fx, h, &down, 0.12 * left);
        for (i, v) in [(1, 0.40), (0, 0.74)] {
            let (q, _) = along_path(&down, v);
            let sway = 0.2 * sin(8.0 * s.t + 2.0 * i as f64)
                + 0.7 * d * (1.0 - u)
                + 0.5 * ring(lands.max(0.0), 3.0, 0.5) * if lands > 0.0 { 1.0 } else { 0.0 };
            hung(fx, up(q, h + 0.1), i, sway, 0.95 * pop(s.on(0.0, 0.25)) * (1.0 - back));
        }
    }
    let mut t = drawers(
        up(p, MID + 0.9 + 2.0 * bump(u) + 1.4 * bump(back)),
        roll,
        big * (1.0 - 0.10 * back),
        flap,
        d * pull,
    );
    t.shrink(left);
    fx.tool(t);
    if back >= 1.0 {
        fx.star(up(blind, MID + 0.8), 1.5, WHITE, s.since(SNAPS + 0.18), s.seed + 14);
    }
    if lands >= 0.0 { 0.2 * fade(lands, 0.25) } else { 0.0 }
}

/// When the shark's teeth come down on the glass, in beats after the one; the last time they come out.
const BITES: [f64; 4] = [LANDS, 1.0, 1.5, 2.0];

/// How far the shark has the struck ball to one side as it shakes it, like a dog a slipper.
fn gnaws(s: &Strike) -> f64 {
    s.on(0.6, 0.7) * (1.0 - s.on(1.85, 1.97)) * sin(TAU * 2.0 * (s.b - 0.6))
}

/// The shark that has bitten on, the rope round its tail: a fin on the page behind the tug, all the way; then the tug stops,
/// and it does not. It has the struck ball in its mouth, chews, and the glass is harder: all its teeth fall out.
struct Shark {
    /// Where its mouth is, how high, how it is turned, how big, which way it swims.
    at: P,
    lift: f64,
    roll: f64,
    k: f64,
    d: f64,
    /// How far its mouth is open, and how much of it has come up out of the page.
    gape: f64,
    up: bool,
}

impl Shark {
    fn of(s: &Strike, v: &Voyage, tug: &Tug, head: P) -> Option<Shark> {
        let d = v.d;
        let u = s.on(0.0, LANDS);
        let climbs = v.tilt.0 * s.on(-2.5, -1.0);
        let lag = 0.7 * bump((2.0 * (s.b + 2.0)).clamp(0.0, 4.0).fract());
        let mid = if s.b < 0.0 { tug.at } else { v.sails(s, 0.0).0 };
        let far = 5.2 + lag;
        let from = (mid.0 - far * d * cos(climbs), mid.1 + far * sin(climbs) + 0.9);
        // away again, backwards, and off with nothing but its fin to be seen
        let lets_go = eio(s.on(2.25, 2.8));
        let home = (head.0 - 6.4 * d - 5.0 * d * ei(s.on(2.8, 3.8)), head.1 + 0.9);
        let at = along(from, head, if u < 1.0 { 0.3 * u + 0.7 * ei(u) } else { 1.0 });
        let at = along(at, home, lets_go);
        let chews: f64 = BITES.iter().map(|b| bump(s.on(b - 0.2, *b))).sum();
        Some(Shark {
            at: (at.0, at.1 - 2.6 * bump(u) - 2.2 * bump(lets_go)),
            lift: 1.5 * bump(u) + bump(lets_go),
            roll: d * (0.9 * bump(u) - 0.55 * ei(u) + 0.5 * lets_go) + 0.12 * gnaws(s),
            k: 1.0,
            d,
            gape: if u < 1.0 {
                0.75 * eo(s.on(0.05, 0.3)) * (1.0 - ei(s.on(0.4, LANDS)))
            } else {
                0.3 * chews + 0.3 * s.on(BITES[3], BITES[3] + 0.1)
            },
            up: s.b > 0.02 && lets_go < 0.97,
        })
    }

    fn place(&self, h: f64) -> Place {
        Place::facing(up(self.at, h + self.lift), self.roll).scaled(self.d * self.k, self.k)
    }

    /// Where the rope is tied to it.
    fn tail(&self) -> P {
        if self.up {
            self.place(MID).point((-4.4, 0.98))
        } else {
            (self.at.0 - 0.5 * self.d, self.at.1)
        }
    }

    /// It, and how hard it bites the ball, whose middle is at `head`.
    fn draw(&self, fx: &mut Fx, s: &Strike, head: P) -> f64 {
        let (skin, dark, pale) = (hex(0x8aa8cc), hex(0x5d7a9e), hex(0xf4f8fc));
        if !self.up {
            // its fin, and the page's water on both sides of it
            let k = pop(s.on(-3.9, -3.5)) * (1.0 - ei(s.on(3.5, 3.85)));
            if k > 0.05 {
                let mut t = Tool::new(Place::facing(up(self.at, LOW), 0.0).scaled(self.d * k, k));
                t.slab(&[(0.95, 0.0), (-0.45, 1.75), (-0.3, 0.8), (-0.6, 0.0)], skin);
                t.taper(&[(0.5, 0.28), (-0.2, 1.2)], 0.05 * k, 0.09 * k, pale).flat();
                for i in 0..5 {
                    let x = 1.0 - 0.55 * f64::from(i);
                    let wave = 0.06 * sin(9.0 * s.t + 1.7 * f64::from(i));
                    t.dot((x, -0.08 + wave), (0.24 - 0.02 * f64::from(i)) * k, FOAM);
                }
                t.shrink(k);
                fx.tool(t);
            }
        } else {
            let sore = s.b >= BITES[3];
            // its throat, behind the ball, and close behind its jaws once it has let go of that
            let deep = if s.b < 2.25 { LOW + 0.2 } else { MID + 0.8 };
            let mut t = Tool::new(self.place(deep));
            t.slab(
                &[
                    (-1.3, -0.2),
                    (-0.7, 1.1),
                    (0.4, 1.3),
                    (0.8, 0.4),
                    (0.7, -0.6),
                    (0.2, -1.2),
                    (-0.7, -1.0),
                ],
                hex(0xa8384e),
            );
            fx.tool(t);
            // the lower jaw hangs on a hinge
            let hinge = (-1.2, -0.25);
            let low = |x: f64, y: f64| {
                let (x, y) = (x - hinge.0, y - hinge.1);
                let (c, n) = (cos(self.gape), -sin(self.gape));
                (x * c - y * n + hinge.0, x * n + y * c + hinge.1)
            };
            let tooth = |a: f64| {
                [
                    polar((0.0, 0.0), a - 0.17, 1.1),
                    polar((0.0, 0.0), a, 0.62),
                    polar((0.0, 0.0), a + 0.17, 1.1),
                ]
            };
            let mut t = Tool::new(self.place(MID + 0.9));
            if !sore {
                for a in [-2.2, -1.75, -1.3, -0.88] {
                    let pts = tooth(a).map(|p| low(p.0, p.1));
                    t.slab(&pts, WHITE);
                }
                for a in [2.5, 2.05, 1.6, 1.15, 0.72] {
                    t.slab(&tooth(a), WHITE);
                }
            }
            let jaw = [
                (-1.4, -0.1),
                (-0.98, -0.5),
                (-0.72, -0.8),
                (-0.3, -1.05),
                (0.2, -1.1),
                (0.72, -0.98),
                (0.92, -1.12),
                (0.7, -1.5),
                (0.0, -1.72),
                (-0.9, -1.6),
                (-1.8, -1.0),
            ]
            .map(|p| low(p.0, p.1));
            t.slab(&jaw, pale);
            t.slab(
                &[
                    (1.32, 0.76),
                    (1.22, 1.38),
                    (0.4, 2.05),
                    (-0.9, 2.36),
                    (-1.7, 2.3),
                    (-2.75, 3.45),
                    (-2.95, 2.05),
                    (-4.4, 1.35),
                    (-5.6, 2.55),
                    (-5.15, 1.0),
                    (-5.6, -0.4),
                    (-4.4, 0.6),
                    (-3.0, -0.4),
                    (-2.0, -1.0),
                    (-1.35, -0.8),
                    (-1.12, -0.2),
                    (-1.03, 0.28),
                    (-0.75, 0.78),
                    (-0.26, 1.07),
                    (0.3, 1.07),
                    (0.82, 0.86),
                ],
                skin,
            );
            t.slab(
                &[
                    (-1.25, -0.3),
                    (-1.42, -0.68),
                    (-2.0, -0.88),
                    (-3.0, -0.28),
                    (-4.3, 0.66),
                    (-3.0, 0.34),
                    (-1.9, 0.06),
                ],
                pale,
            )
            .flat();
            t.slab(&[(-2.0, 0.2), (-2.7, -1.45), (-3.15, -1.4), (-2.85, 0.2)], dark);
            for x in [-1.62, -1.92, -2.22] {
                t.taper(&[(x, 1.45), (x - 0.16, 0.62)], 0.05, 0.05, dark).flat();
            }
            // its eye: it means it; and then it does not know what has happened to it
            let e = (-0.92, 1.3);
            let wide = if sore { 0.4 } else { 0.3 };
            t.dot(e, wide + 0.07, INK).flat();
            t.dot(e, wide, WHITE).flat();
            t.dot((e.0 + 0.08, e.1 - 0.04), if sore { 0.12 } else { 0.16 }, INK)
                .flat();
            if !sore {
                t.slab(&[(-1.42, 1.8), (-0.4, 1.74), (-0.4, 1.34), (-1.42, 1.64)], skin)
                    .flat();
                t.taper(&[(-1.4, 1.62), (-0.4, 1.32)], 0.07, 0.07, INK).flat();
            }
            fx.tool(t);
        }
        // CRACK: there they lie
        let out = s.since(BITES[3]);
        let left = 1.0 - ei(s.on(3.3, 3.6));
        if out > 0.0 && left > 0.05 {
            for i in 0..9u64 {
                let r = |n: u64| rnd(s.seed + 40 + n, i);
                let u = s.on(BITES[3], BITES[3] + 0.45 + 0.35 * r(0));
                let to = (head.0 + 5.2 * (r(1) - 0.5), head.1 + 1.5 + 1.1 * r(2));
                let from = polar(head, TAU * i as f64 / 9.0, 0.9);
                let p = along(from, to, u);
                let mut t = Tool::new(
                    Place::facing(
                        up((p.0, p.1 - 1.9 * bump(u)), MID + 1.2),
                        9.0 * (r(3) - 0.5) * (1.0 + u),
                    )
                    .scaled(left, left),
                );
                t.slab(&[(-0.24, 0.26), (0.24, 0.26), (0.0, -0.36)], WHITE);
                fx.tool(t);
            }
            fx.star(up(head, MID + 1.6), 1.2, WHITE, out, s.seed + 15);
        }
        let since = s.since(LANDS);
        if since < 0.0 {
            return 0.0;
        }
        fx.star(up(head, MID + 1.6), 1.1, GOLD, since, s.seed + 16);
        (BITES.iter())
            .map(|b| s.since(*b))
            .filter(|t| *t >= 0.0)
            .map(|t| 0.24 * fade(t, 0.16))
            .sum()
    }
}

/// The piece of the quay it was tied to all along: planks on broken piles, the bollard with the rope's eye round it, and a
/// gull that was asleep on it and still is.
struct Quay {
    at: P,
    lift: f64,
    roll: f64,
    k: f64,
    /// Balls the gull is over its bollard, and how far its eyes are open.
    gull: P,
    wakes: f64,
}

impl Quay {
    /// Where it is: dragged along behind the tug on `v`, a jerk behind every stroke of it; then the tug stops, and it goes on, over
    /// the tug and down on the head of the ball at `head`.
    fn of(s: &Strike, v: &Voyage, tug: &Tug, head: P) -> Option<Quay> {
        let d = v.d;
        let u = s.on(0.0, LANDS);
        let lands = s.since(LANDS);
        let slips = eo(s.on(2.75, 3.2));
        let climbs = v.tilt.0 * s.on(-2.5, -1.0);
        let lag = 0.9 * bump((2.0 * (s.b + 2.0)).clamp(0.0, 4.0).fract()) - 0.4 * s.on(-4.0, -3.6);
        let (far, sinks) = (5.4 + lag, 0.55);
        let mid = if s.b < 0.0 { tug.at } else { v.sails(s, 0.0).0 };
        let from = (mid.0 - far * d * cos(climbs), mid.1 + far * sin(climbs) + sinks);
        let p = along(
            from,
            (head.0, head.1 - 1.32),
            if u < 1.0 { 0.35 * u + 0.65 * ei(u) } else { 1.0 },
        );
        let flies = eio(s.on(2.2, 2.9));
        Some(Quay {
            at: (
                p.0 - 2.4 * d * slips,
                p.1 - 3.6 * bump(u) + 2.6 * slips - 0.8 * bump(slips),
            ),
            lift: 2.0 * bump(u),
            roll: d * 1.1 * bump(u) - d * 0.55 * slips - 0.10 * d * lag
                + if lands > 0.0 { 0.1 * ring(lands, 4.0, 0.35) } else { 0.0 },
            k: 0.9 * pop(s.on(-4.05, -3.7)) * (1.0 - ei(s.on(3.4, 3.8))),
            gull: (-1.5 * d * flies + 5.0 * d * flies * flies, 7.5 * flies),
            wakes: s.on(LANDS, LANDS + 0.06),
        })
    }

    fn place(&self) -> Place {
        // (on the page behind the tug, over everything as it flies)
        let h = if self.wakes > 0.0 || self.lift > 0.02 {
            MID + 0.9
        } else {
            LOW
        };
        Place::facing(up(self.at, h + self.lift), self.roll).scaled(self.k, self.k)
    }

    /// Where the rope's eye is.
    fn knot(&self) -> P {
        self.place().point((0.0, 0.75))
    }

    /// It, and how hard it presses the ball under it, whose middle is at `head`.
    fn draw(&self, fx: &mut Fx, s: &Strike, head: P) -> f64 {
        if self.k < 0.05 {
            return 0.0;
        }
        let (wood, dark, pale) = (hex(0xb87842), hex(0x6a3e24), hex(0xdca868));
        let mut t = Tool::new(self.place());
        for (x, low) in [(-1.75, 1.5), (1.65, 1.9)] {
            t.slab(
                &[
                    (x - 0.34, 0.0),
                    (x + 0.34, 0.0),
                    (x + 0.34, -low),
                    (x + 0.1, 0.35 - low),
                    (x - 0.06, -0.2 - low),
                    (x - 0.34, 0.2 - low),
                ],
                dark,
            );
            t.bar(x - 0.34, -0.9, x + 0.34, -0.7, hex(0x3f8a5a)).flat();
        }
        // three planks, one of them broken off
        for (x0, x1, y) in [(-2.4, 2.35, 0.24), (-2.2, 2.5, -0.1), (-2.5, 1.9, -0.44)] {
            t.slab(
                &[
                    (x0, y - 0.16),
                    (x0 + 0.1, y + 0.17),
                    (x1, y + 0.17),
                    (x1 - 0.16, y),
                    (x1 + 0.06, y - 0.16),
                ],
                wood,
            );
            t.bar(x0 + 0.12, y + 0.07, x1 - 0.1, y + 0.16, pale).flat();
            for x in [-1.75, 1.65] {
                t.dot((x, y), 0.08 * self.k, INK).flat();
            }
        }
        // the bollard, the rope's eye round its neck
        t.slab(
            &[
                (-0.62, 0.4),
                (0.62, 0.4),
                (0.44, 0.6),
                (0.4, 1.25),
                (-0.4, 1.25),
                (-0.44, 0.6),
            ],
            RUBBER,
        );
        t.oval((0.0, 1.42), 0.82, 0.34, RUBBER_HI);
        t.oval((-0.16, 1.5), 0.42, 0.12, STEEL).flat();
        t.taper(
            &[(-0.46, 0.7), (0.0, 0.62), (0.46, 0.7)],
            0.17 * self.k,
            0.17 * self.k,
            ROPE,
        );
        t.taper(
            &[(-0.46, 0.96), (0.0, 0.88), (0.46, 0.96)],
            0.17 * self.k,
            0.17 * self.k,
            ROPE,
        );
        for x in [-0.24, 0.24] {
            t.dot((x, 0.65), 0.11 * self.k, ROPE_LO).flat();
            t.dot((x + 0.1, 0.91), 0.11 * self.k, ROPE_LO).flat();
        }
        self.bird(&mut t, s);
        fx.tool(t);
        let lands = s.since(LANDS);
        if lands < 0.0 {
            return 0.0;
        }
        fx.star(up((head.0, head.1 - 1.0), MID), 1.1, GOLD, lands, s.seed + 12);
        fx.chips(
            up((head.0, head.1 - 1.0), MID),
            None,
            lands,
            0.7,
            9,
            7.0,
            wood,
            s.seed + 13,
        );
        0.3 * fade(lands, 0.3)
    }

    /// The gull on its bollard: asleep on the way, wide awake as it lands, and off.
    fn bird(&self, t: &mut Tool, s: &Strike) {
        let (x, y) = (self.gull.0, 1.7 + self.gull.1);
        let (white, grey, beak) = (hex(0xfdfdff), hex(0x9fb0c4), hex(0xffa62e));
        let k = self.k;
        let flies = self.gull.1 > 0.2;
        if !flies {
            t.taper(&[(x - 0.12, y), (x - 0.12, y + 0.3)], 0.06 * k, 0.06 * k, beak);
            t.taper(&[(x + 0.16, y), (x + 0.16, y + 0.3)], 0.06 * k, 0.06 * k, beak);
        }
        // its tail, body, head
        t.slab(
            &[
                (x - 0.5, y + 0.6),
                (x - 1.2, y + 0.75),
                (x - 1.15, y + 0.5),
                (x - 0.4, y + 0.3),
            ],
            grey,
        );
        t.oval((x, y + 0.62), 0.72, 0.46, white);
        t.dot((x + 0.52, y + 1.12), 0.38 * k, white);
        t.slab(
            &[(x + 0.82, y + 1.22), (x + 1.32, y + 1.04), (x + 0.82, y + 0.94)],
            beak,
        );
        if flies {
            let beat = sin(24.0 * s.t);
            for side in [-1.0, 1.0] {
                t.slab(
                    &[
                        (x - 0.3, y + 0.8),
                        (x + 0.3, y + 0.85),
                        (x + 1.3 * side, y + 0.9 + 1.1 * beat),
                        (x + 1.75 * side - 0.2, y + 0.7 + 1.5 * beat),
                    ],
                    grey,
                );
            }
        } else {
            t.slab(
                &[
                    (x - 0.75, y + 0.55),
                    (x + 0.1, y + 0.86),
                    (x + 0.36, y + 0.56),
                    (x - 0.2, y + 0.36),
                ],
                grey,
            );
        }
        let e = (x + 0.6, y + 1.2);
        if self.wakes > 0.5 {
            t.dot(e, 0.2 * k, WHITE);
            t.dot((e.0 + 0.02, e.1 - 0.04), 0.09 * k, INK).flat();
        } else {
            t.taper(
                &[(e.0 - 0.13, e.1), (e.0, e.1 - 0.07), (e.0 + 0.13, e.1)],
                0.045 * k,
                0.045 * k,
                INK,
            )
            .flat();
        }
    }
}

/// The wet it leaves on the page behind it, two white lines that run apart.
fn wake(fx: &mut Fx, tug: &Tug) {
    let k = tug.k;
    let foot = tug.point((-2.0, -1.5));
    let bow = tug.point((1.9, -1.5));
    let a = angle(bow, foot);
    let mut pen = fx.paper();
    pen.stroke(&[bow, foot, polar(foot, a, 1.6)], 0.0, 0.5 * k, WET, 0.35);
}

// ---- OH BUOY

const PAINT: Col = hex(0xdc3434);
const IRON: Col = hex(0x3a4766);
const IRON_LO: Col = hex(0x1c2438);
const LIT: Col = hex(0xffb42e);
const UNLIT: Col = hex(0x4a1a20);
const SEA: Col = hex(0x4bb4d2);
const SEA_LO: Col = hex(0x1f7ea6);

/// The hat of the buoy, its foot at the tool's own `(0, 0)`: a striped cone with a bell on it.
fn hat_in(t: &mut Tool, k: f64) {
    let y = |v: f64| v * k;
    let w = |v: f64| lerp(0.78, 0.36, v / 1.5) * k;
    t.slab(
        &[(-w(0.0), 0.0), (w(0.0), 0.0), (w(1.5), y(1.5)), (-w(1.5), y(1.5))],
        PAINT,
    );
    for v in [0.0, 0.86] {
        t.slab(
            &[
                (-w(v), y(v)),
                (w(v), y(v)),
                (w(v + 0.42), y(v + 0.42)),
                (-w(v + 0.42), y(v + 0.42)),
            ],
            WHITE,
        )
        .flat();
    }
    // the bell in its frame
    t.slab(
        &[
            (-0.5 * k, y(1.46)),
            (0.5 * k, y(1.46)),
            (0.34 * k, y(1.78)),
            (0.24 * k, y(2.16)),
            (-0.24 * k, y(2.16)),
            (-0.34 * k, y(1.78)),
        ],
        GOLD,
    )
    .metal();
    t.dot((0.0, y(2.24)), 0.17 * k, GOLD);
}

/// The whole buoy, its waterline's middle at `at`, leaning by `tilt`: as jolly as can be.
fn buoy(fx: &mut Fx, at: P3, tilt: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, tilt));
    let bowl: Vec<P> = (0..=12)
        .map(|i| PI + PI * f64::from(i) / 12.0)
        .map(|a| (1.0 * k * cos(a), 1.0 * k * sin(a)))
        .collect();
    t.slab(&bowl, PAINT);
    hat_in(&mut t, k);
    t.oval((0.0, 0.02 * k), 1.22 * k, 0.3 * k, WHITE);
    fx.tool(t);
}

/// The mine that was under it: iron, eight horns, a lamp in four quarters of which `lit` are on.
fn mine(fx: &mut Fx, at: P3, turn: f64, k: f64, horns: f64, lit: usize, hot: bool) {
    let mut t = Tool::new(Place::facing(at, turn));
    for i in 0..8 {
        let a = TAU * (f64::from(i) + 0.5) / 8.0;
        let (p, q) = (
            polar((0.0, 0.0), a, 0.8 * k),
            polar((0.0, 0.0), a, (0.95 + 0.42 * horns) * k),
        );
        t.taper(&[p, q], 0.24 * k, 0.15 * k, STEEL);
        t.dot(q, 0.17 * k, STEEL_HI);
    }
    t.dot((0.0, 0.0), 1.02 * k, IRON);
    t.oval((-0.4 * k, 0.55 * k), 0.26 * k, 0.15 * k, hex(0x8fa0c4)).flat();
    fx.tool(t);
    // (its lamp stays upright, so that one can read it)
    let mut t = Tool::new(Place::facing((at.0, at.1, at.2 + 0.02), 0.0));
    t.dot((0.0, 0.0), 0.68 * k, IRON_LO).flat();
    for i in 0..4 {
        let a0 = PI / 2.0 - PI / 2.0 * f64::from(i);
        let mut q = vec![(0.0, 0.0)];
        q.extend((0..=6).map(|j| polar((0.0, 0.0), a0 - PI / 2.0 * f64::from(j) / 6.0, 0.58 * k)));
        t.slab(
            &q,
            if (i as usize) < lit {
                if hot { hex(0xfff2b8) } else { LIT }
            } else {
                UNLIT
            },
        )
        .flat();
    }
    t.bar(-0.06 * k, -0.6 * k, 0.06 * k, 0.6 * k, IRON_LO).flat();
    t.bar(-0.6 * k, -0.06 * k, 0.6 * k, 0.06 * k, IRON_LO).flat();
    fx.tool(t);
    if lit > 0 {
        fx.glow(at, 1.3 * k, LIT, 0.07 * lit as f64);
    }
}

/// Ding: two little lines on either side of the bell at `at`.
fn ding(fx: &mut Fx, at: P, age: f64, k: f64) {
    let u = seg(age, 0.0, 0.24);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    for side in [-1.0, 1.0] {
        for i in 0..2 {
            let r = (0.55 + 0.34 * f64::from(i) + 0.4 * eo(u)) * k;
            let a = if side > 0.0 { 0.0 } else { PI };
            fx.arc3(up(at, HIGH - 2.0), r, a - 0.6, a + 0.6, 0.13 * (1.0 - u), WHITE, 1.0);
        }
    }
}

/// The beats of the hot potato: tug, enemy, tug; and on the one it is the enemy's again.
const BUMPS: [f64; 3] = [-2.5, -1.5, -0.5];
/// How big the buoy and the mine are, so that one sees on a phone what they play with.
const BIG: f64 = 1.32;
/// How high the sea throws it, balls; and when the hat lands on its head, beats after the one.
const GEYSER: f64 = 6.4;
const HAT: f64 = 2.5;

fn oh_buoy(fx: &mut Fx, s: &Strike) {
    // (nothing leaves the ball on its mat: it is on its way itself)
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let d = s.dir();
    let struck = s.blows.iter().find(|b| b.kind == HitKind::Own);
    let c = struck.map_or(shot.at(1.0).0, |b| b.at);
    let domed = struck.is_some_and(|b| b.shielded);

    // ---- the tug at home: it heaves, bumps, bumps again, and gets away from there
    let mut tug = Tug::new(s.me, d);
    let there = 1.0 - ei(s.on(3.3, 3.7));
    tug.k = pop(s.on(-4.05, -3.75)) * there;
    let heave = bump(s.on(-4.0, -3.45));
    let nod = |b: f64| s.on(b - 0.2, b) * (1.0 - eo(s.on(b, b + 0.35)));
    let bumped = nod(BUMPS[0]) + nod(BUMPS[2]);
    let flees = eo(s.on(-0.35, 0.5)) * (1.0 - eio(s.on(2.0, 2.9)));
    tug.at.0 += d * (0.45 * bumped - 0.35 * heave - 2.2 * flees);
    tug.tilt = 0.2 * heave - 0.1 * bumped + 0.12 * bump(flees);
    tug.press = nod(BUMPS[0]).max(nod(BUMPS[2]));
    if s.b > -2.35 {
        // it did not know that either
        tug.lid = 0.0;
        tug.look = (1.0, 0.0);
    }
    let nose = tug.point((NOSE.0 + 0.1, NOSE.1));

    // ---- the buoy comes in on the rope, over the tug, and plop
    let gate = (s.me.0 - 3.4 * d, s.me.1 - 0.4);
    let far = away(s, tug.cleat());
    let landing = (s.me.0 + (NOSE.0 + 0.1 + 1.25 * BIG) * d, s.me.1 + 0.3);
    let slides = eo(s.on(-4.3, -3.2));
    let hops = s.on(-3.1, -2.66);
    let hangs_ = 0.2 * sin(7.0 * s.t) * (1.0 - hops);
    if s.b < BUMPS[0] {
        let along_rope = along(along(gate, far, 1.0), gate, slides);
        let p = along(along_rope, landing, eio(hops));
        let at = (p.0, p.1 - 1.2 * (1.0 - hops) - 3.4 * bump(hops));
        let tilt = hangs_ - d * 0.7 * bump(hops) + 0.25 * ring(s.since(-2.66), 3.0, 0.5);
        buoy(fx, up(at, MID + 1.0 + 1.6 * bump(hops)), tilt, 0.96 * BIG);
        let bell = polar((at.0, at.1 - 2.0 * BIG), 0.0, 2.0 * tilt);
        for b in [-3.5, -3.0] {
            ding(fx, bell, s.since(b), 1.1 * BIG);
        }
        fx.splash(up(landing, MID), None, s.since(-2.66), 0.4, 6, 4.0, SEA, s.seed);
    }

    // ---- and it is a mine: there, back, there
    let rim = |k: f64| off(c, angle(s.me, c), -k, 0.0);
    let theirs = rim(1.0 + 1.05 * BIG);
    let ours = (landing.0 - 0.1 * d, landing.1);
    let legs = [
        (BUMPS[0], BUMPS[1], ours, theirs),
        (BUMPS[1], BUMPS[2], theirs, ours),
        (BUMPS[2], 0.0, ours, theirs),
    ];
    let lit = if s.b < BUMPS[0] {
        0
    } else {
        1 + BUMPS.iter().skip(1).filter(|&&b| s.b >= b).count()
    };
    let mut ball_at = c;
    if s.b >= BUMPS[0] && s.age <= 0.0 {
        let mut at = theirs;
        let mut lob = 0.0;
        for (i, &(b0, b1, p, q)) in legs.iter().enumerate() {
            if s.b >= b0 && s.b < b1 {
                let u = seg(s.b, b0, b1);
                let v = if i == 2 { u } else { 0.7 * u + 0.3 * eo(u) };
                at = along(p, q, v);
                lob = bump(u) * [2.6, 2.4, 1.1][i];
            }
        }
        let turns = 5.0 * (s.b - BUMPS[0]);
        let born = s.since(BUMPS[0]);
        let shake = if lit >= 3 { 0.07 * sin(95.0 * s.t) } else { 0.0 };
        mine(
            fx,
            up((at.0 + shake, at.1 - lob), MID + 0.6 + 0.8 * lob),
            d * turns,
            BIG,
            pop(seg(born, 0.0, 0.14)),
            if s.age >= 0.0 { 4 } else { lit },
            lit >= 3 && sin(60.0 * s.t) > 0.0 || s.age >= 0.0,
        );
        // the two halves of its red coat
        for side in [-1.0, 1.0] {
            let u = seg(born, 0.0, 0.62);
            if u < 1.0 {
                let p = (ours.0 + side * 3.0 * eo(u), ours.1 - 1.6 * bump(u) + 2.4 * u * u);
                let mut t = Tool::new(Place::facing(up(p, MID + 0.8), side * 7.0 * u));
                let half: Vec<P> = (0..=8)
                    .map(|i| polar((0.0, 0.0), PI + PI * f64::from(i) / 8.0, 0.95 * BIG))
                    .collect();
                t.slab(&half, PAINT);
                t.shrink(1.0 - ei(u));
                fx.tool(t);
            }
        }
    }
    // the enemy sees it come, bats it away, sees it come again
    {
        let (b, k) = (BUMPS[1], 1.0);
        let u = s.on(b - 0.3, b) * (1.0 - eo(s.on(b, b + 0.4)));
        let a = angle(c, s.me);
        ball_at = (ball_at.0 + 0.75 * k * u * cos(a), ball_at.1 + 0.75 * k * u * sin(a));
        let star = s.since(b);
        fx.star(up(off(theirs, a, -0.9, 0.0), MID + 1.4), 0.8, LIT, star, s.seed + 5);
    }
    if s.b > -0.45 && s.age < 0.0 {
        ball_at.0 += 0.08 * sin(90.0 * s.t);
    }

    // ---- its hat: up and out of the picture; it comes down at the end
    let up_ = s.since(BUMPS[0]);
    if up_ >= 0.0 && s.b < -1.2 {
        let u = seg(up_, 0.0, 1.3 * s.beat);
        let mut t = Tool::new(Place::facing(
            up((landing.0 + 1.6 * d * u, landing.1 - 14.0 * eo(u)), HIGH - 1.0),
            d * 11.0 * u,
        ));
        hat_in(&mut t, BIG * (1.0 + 0.2 * u));
        fx.tool(t);
    }

    // ---- BOOM
    let mut high = 0.0;
    if s.age >= 0.0 {
        let reach = if s.reach > 0.0 { s.reach } else { 3.6 };
        fx.boom(
            up(c, LOW + 0.2),
            2.6,
            s.now,
            [hex(0xff7828), hex(0xffce46), hex(0xfffad6)],
            s.seed,
        );
        fx.crown(up(c, LOW - 0.1), 3.9, 0.16 + 0.84 * seg(s.now, 0.0, 0.8), SEA, s.seed);
        // the ring of water that runs out to whoever stands near
        let u = seg(s.now, 0.0, 0.55);
        if u < 1.0 {
            let r = lerp(1.2, reach + 1.2, eo(u));
            fx.ring3(up(c, LOW), r, 0.34 * (1.0 - 0.7 * u), SEA, 1.0 - u * u);
            fx.ripple(c, r + 1.6, 1.8, 2.0, 0.5 * (1.0 - u));
        }
        fx.chips(up(c, MID), None, s.age, 0.9, 9, 9.0, IRON, s.seed + 2);
        fx.splash(up(c, MID), None, s.age, 1.0, 14, 9.0, SEA, s.seed + 3);
        fx.soak(
            c,
            3.2 * eo(s.on(0.1, 1.0)),
            hex(0x8ec6dd),
            0.75 * (1.0 - s.on(2.8, 4.2)),
            s.seed,
        );
        if !domed {
            high = GEYSER.min(c.1 + 3.2) * eo(s.on(0.0, 0.55)) * (1.0 - ei(s.on(1.35, 1.95)));
            if high > 0.15 {
                geyser(fx, c, high, s);
            }
            fx.splash(up(c, LOW), None, s.since(1.95), 0.7, 14, 7.0, SEA, s.seed + 4);
            let u = seg(s.since(1.95), 0.0, 0.5);
            if u > 0.0 && u < 1.0 {
                fx.crown(up(c, LOW), 2.4, 0.16 + 0.84 * u, SEA, s.seed + 8);
            }
        }
    }

    // ---- and now it is the buoy itself
    let bobs = s.on(1.95, 2.1);
    let sways = 0.24 * sin(PI * (s.b - 2.5)) * s.on(2.5, 2.7) * (1.0 - s.on(3.6, 3.9));
    let bobbing = 0.12 * sin(TAU * (s.b - 2.5)) * bobs * (1.0 - s.on(3.6, 3.9));
    let alive = struck.is_some_and(|b| !(b.popped && b.landed()));
    if let Some(b) = struck
        && alive
        && !domed
    {
        let bonk = fade(s.since(HAT), 0.24) * if s.b >= HAT { 1.0 } else { 0.0 };
        let top = if high > 0.3 { 0.16 * sin(21.0 * s.t) } else { 0.0 };
        ball_at.0 += 0.3 * sin(PI * (s.b - 2.5)) * s.on(2.5, 2.7) * (1.0 - s.on(3.6, 3.9));
        fx.pose(
            b.ball,
            Pose {
                off: (ball_at.0 - c.0 + top, ball_at.1 - c.1 - high + bobbing),
                lift: 0.45 * high,
                roll: 420.0 * d * s.on(0.0, 1.95) - 60.0 * d * s.on(1.95, 2.2) + sways.to_degrees(),
                squash: -0.24 * bonk - 0.25 * fade(s.since(1.95), 0.25) * if s.b >= 1.95 { 1.0 } else { 0.0 },
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let falls = s.on(1.9, HAT);
    let goes = ei(s.on(3.7, 4.05));
    if falls > 0.0 && goes < 1.0 {
        let rest = alive && !domed;
        let on = (c.0 + ball_at.0 - c.0, c.1 + bobbing);
        let head = if rest { 0.78 } else { -0.4 };
        let base = polar(on, sways - PI / 2.0, head);
        let y = 13.0 * (1.0 - ei(falls));
        let mut t = Tool::new(Place::facing(
            up((base.0, base.1 - y), if s.b < HAT { HIGH } else { MID + 0.8 }),
            sways + d * 6.0 * (1.0 - falls) + 0.12 * ring(s.since(HAT), 4.0, 0.5),
        ));
        hat_in(&mut t, 1.14);
        t.shrink(1.0 - goes);
        fx.tool(t);
        if s.b >= HAT && rest {
            // the white ring it floats in, and the rings it makes
            let mut t = Tool::new(Place::facing(up(on, MID + 0.7), sways));
            t.slab(
                &(0..=20)
                    .map(|i| PI + PI * f64::from(i) / 20.0)
                    .map(|a| (1.36 * cos(a), 0.1 + 0.5 * sin(a)))
                    .chain(
                        (0..=20)
                            .rev()
                            .map(|i| PI + PI * f64::from(i) / 20.0)
                            .map(|a| (1.02 * cos(a), 0.1 + 0.22 * sin(a))),
                    )
                    .collect::<Vec<_>>(),
                WHITE,
            );
            t.shrink(1.0 - goes);
            fx.tool(t);
            let bell = polar(on, sways - PI / 2.0, 3.1);
            for b in [HAT, 3.0, 3.5] {
                ding(fx, bell, s.since(b), 1.25);
                fx.shock(on, 2.7, seg(s.since(b), 0.0, 0.5), SEA);
            }
        }
    }

    // ---- the rope, and the tug
    if tug.k > 0.3 {
        let slack = 0.25 + 0.6 * s.on(-2.6, -2.2);
        rope(
            fx,
            LOW - 0.3,
            &hangs(tug.cleat(), far, slack, 0.12 * heave, s.t),
            0.17 * tug.k,
        );
        wake(fx, &tug);
        tug.draw(fx, s);
        tug.wash(
            fx,
            s,
            if flees > 0.0 && s.b < 0.5 {
                -1.0
            } else {
                0.3 + 0.7 * heave
            },
        );
    }
    let bell = tug.point((MOUTH.0, MOUTH.1 + 0.2));
    for (i, b) in [-4.0, BUMPS[0], BUMPS[2]].into_iter().enumerate() {
        let u = seg(s.since(b), 0.0, 1.1 * s.beat);
        cloud(
            fx,
            (bell.0 - 0.5 * d * u, bell.1 - 1.5 * u),
            0.55,
            u,
            s.seed + 20 + i as u64,
        );
    }
    for i in 0..3 {
        // toot, toot, toot: full astern
        toot(fx, bell, s.since(-0.4 + 0.25 * f64::from(i)), 0.8);
    }
    fx.star(up(nose, MID + 1.4), 0.8, LIT, s.since(BUMPS[2]), s.seed + 6);
}

/// The sea stands up under the ball at `c`: a column as high as `high` with the ball on it.
fn geyser(fx: &mut Fx, c: P, high: f64, s: &Strike) {
    let wide = |u: f64| lerp(1.75, 0.95, u.sqrt()) + 0.12 * sin(9.0 * u - 26.0 * s.t);
    let mut pts: Vec<P> = Vec::new();
    const N: i32 = 10;
    for i in 0..=N {
        let u = f64::from(i) / f64::from(N);
        pts.push((-wide(u), high * u));
    }
    for i in (0..=N).rev() {
        let u = f64::from(i) / f64::from(N);
        pts.push((wide(u + 0.05), high * u));
    }
    let mut t = Tool::new(Place::facing(up(c, MID - 0.4), 0.0));
    t.slab(&pts, SEA);
    for (x, w, col) in [
        (-0.55, 0.22, hex(0xb8ecf8)),
        (0.62, 0.26, SEA_LO),
        (0.1, 0.14, hex(0xb8ecf8)),
    ] {
        t.taper(&[(1.3 * x, 0.2), (0.85 * x, 0.94 * high)], w, 0.7 * w, col)
            .flat();
    }
    for i in 0..7 {
        let u = (f64::from(i) / 7.0 + 1.9 * s.t).fract();
        let x = [-0.9, 0.5, -0.2, 0.95, -0.55, 0.2, 0.75][i as usize] * wide(u) * 0.9;
        t.dot((x, high * u), 0.2 * (1.0 - 0.5 * u), FOAM).flat();
    }
    // foam at its foot and under the ball
    for i in 0..9 {
        let a = f64::from(i);
        t.dot(
            (1.95 * (a / 4.0 - 1.0), -0.12 + 0.1 * sin(17.0 * s.t + 2.0 * a)),
            0.42 + 0.08 * sin(13.0 * s.t + a),
            FOAM,
        );
    }
    for i in 0..5 {
        let a = f64::from(i);
        t.dot(
            (1.05 * (a / 2.0 - 1.0), high - 0.75 + 0.08 * sin(19.0 * s.t + 2.0 * a)),
            0.46 + 0.07 * sin(15.0 * s.t + a),
            FOAM,
        );
    }
    fx.tool(t);
}

// ---- SHIP AHOY

const SKIN: Col = hex(0xe0523a);
const SKIN_HI: Col = hex(0xff9258);
const SKIN_LO: Col = hex(0x9c2a34);
const CUP: Col = hex(0xffe8c8);
const EYE: Col = hex(0xffd646);
const DEEP: Col = hex(0x14435a);
const DEEP_HI: Col = hex(0x3a8ca0);

/// How wide its pool is, and how flat: balls.
const POOL: P = (3.5, 1.25);

/// The kraken's head in its pool in the page.
struct Kraken {
    /// The middle of the pool: its waterline.
    at: P,
    /// How wide the pool is open, 0 to 1, and how far it is out of it.
    open: f64,
    rise: f64,
    /// How far its lids are down: 0 wide open, 0.5 bored, 1 shut; and how frightened it is.
    lid: f64,
    fright: f64,
    /// Where it looks.
    look: P,
}

impl Kraken {
    fn draw(&self, fx: &mut Fx, s: &Strike) {
        if self.open < 0.05 {
            return;
        }
        let (rx, ry) = (POOL.0 * self.open, POOL.1 * self.open);
        let rim: Vec<P> = (0..26u32)
            .map(|i| {
                let a = TAU * f64::from(i) / 26.0;
                let r = 1.0 + 0.09 * rnd2(s.seed + 71, u64::from(i));
                (self.at.0 + rx * r * cos(a), self.at.1 + ry * r * sin(a))
            })
            .collect();
        fx.hole(&rim, s.seed + 71);
        let h = LOW - 0.5;
        let mut t = Tool::new(Place::facing(up(self.at, h), 0.0));
        t.oval((0.0, 0.0), 0.93 * rx, 0.9 * ry, DEEP).flat();
        for i in 0..3 {
            let u = (0.33 * f64::from(i) + 0.45 * s.t).fract();
            let (x, y) = (0.86 * rx * (0.55 + 0.45 * u), 0.82 * ry * (0.55 + 0.45 * u));
            t.slab(
                &hoop(|a| (x * cos(a), y * sin(a)), |a| (0.955 * x * cos(a), 0.9 * y * sin(a))),
                mix(DEEP, DEEP_HI, 0.8 * bump(u)),
            )
            .flat();
        }
        fx.tool(t);
        if self.rise > 0.02 {
            self.head(fx, s);
        }
        // the water before it, and the foam where it comes out
        let mut t = Tool::new(Place::facing(up(self.at, LOW + 0.02), 0.0));
        let n = 9;
        for i in 0..n {
            let x = 2.45 * (2.0 * f64::from(i) / f64::from(n - 1) - 1.0) * self.open;
            let y = -0.62 * dome(x / (2.9 * self.open.max(0.1))) * self.open;
            let r = (0.3 + 0.06 * sin(11.0 * s.t + 1.7 * f64::from(i))) * self.open * eo(self.rise * 3.0);
            t.dot((x, y), r, FOAM);
        }
        fx.tool(t);
    }

    fn head(&self, fx: &mut Fx, s: &Strike) {
        // a great soft dome; what is under the waterline is not drawn
        let (rx, ry) = (2.5, 2.35);
        let yc = lerp(-3.1, 1.75, self.rise);
        let breath = 0.05 * sin(3.1 * s.t);
        let foot = |x: f64| -0.62 * dome(x / 2.9);
        let mut pts: Vec<P> = Vec::new();
        for i in 0..=30 {
            let a = -0.35 * PI + 1.7 * PI * f64::from(i) / 30.0;
            let p = (rx * cos(a) * (1.0 + 0.4 * breath), yc + (ry + breath) * sin(a));
            pts.push((p.0, p.1.max(foot(p.0))));
        }
        let mut t = Tool::new(Place::facing(up(self.at, LOW - 0.2), 0.0));
        t.slab(&pts, SKIN);
        let inside = |p: P| p.1 > foot(p.0) + 0.3;
        for (p, r) in [((-1.1, 1.5), 0.42), ((-0.45, 1.86), 0.2)] {
            let q = (p.0, yc + p.1);
            if inside(q) {
                t.oval(q, 1.5 * r, r, SKIN_HI).flat();
            }
        }
        for (p, r) in [((1.1, 1.75), 0.24), ((1.62, 1.2), 0.17), ((0.5, 2.0), 0.13)] {
            let q = (p.0, yc + p.1);
            if inside(q) {
                t.oval(q, 1.2 * r, r, SKIN_LO).flat();
            }
        }
        for side in [-1.0, 1.0] {
            let r = lerp(0.8, 1.02, self.fright);
            let e = (1.12 * side, yc + 0.1);
            if e.1 < -0.45 {
                continue;
            }
            t.dot(e, r + 0.12, INK).flat();
            t.dot(e, r, mix(EYE, WHITE, 0.92 * self.fright)).flat();
            let look = (e.0 + 0.26 * self.look.0, e.1 + 0.24 * self.look.1);
            if self.fright > 0.5 {
                let shake = 0.05 * sin(60.0 * s.t);
                t.dot((e.0 + shake, e.1 + 0.03), 0.24, INK).flat();
            } else {
                // a pupil like a slot, as they have
                t.taper(&[(look.0 - 0.3, look.1), (look.0 + 0.3, look.1)], 0.19, 0.19, INK)
                    .flat();
                t.dot((look.0 - 0.3, look.1 + 0.08), 0.08, WHITE).flat();
            }
            if self.lid > 0.03 {
                let cut = e.1 + r + 0.13 - 2.0 * (r + 0.13) * self.lid;
                let mut lid: Vec<P> = Vec::new();
                for i in 0..=12 {
                    let a = PI * f64::from(i) / 12.0 * 1.0;
                    let p = polar(e, a, r + 0.14);
                    lid.push((p.0, p.1.max(cut)));
                }
                if self.lid > 0.5 {
                    // it is down past the eye's middle: the lid is wider there
                    lid.clear();
                    for i in 0..=16 {
                        let a = lerp(
                            -0.5 * (self.lid - 0.5) * PI * 2.0,
                            PI + 0.5 * (self.lid - 0.5) * PI * 2.0,
                            f64::from(i) / 16.0,
                        );
                        let p = polar(e, a, r + 0.14);
                        lid.push((p.0, p.1.max(cut)));
                    }
                }
                let droop = 0.13 * (1.0 - (2.0 * self.lid - 1.0).abs());
                let low = |p: P| {
                    (
                        p.0,
                        p.1 - if (p.1 - cut).abs() < 1e-6 {
                            droop * side * (p.0 - e.0) / r
                        } else {
                            0.0
                        },
                    )
                };
                let lid: Vec<P> = lid.into_iter().map(low).collect();
                t.slab(&lid, mix(SKIN, SKIN_HI, 0.35));
                let (a, b) = (low((e.0 - r - 0.08, cut)), low((e.0 + r + 0.08, cut)));
                let wide = dome(2.0 * self.lid - 1.0).max(0.25);
                let m = along(a, b, 0.5);
                t.taper(&[along(m, a, wide), along(m, b, wide)], 0.07, 0.07, SKIN_LO)
                    .flat();
            }
        }
        fx.tool(t);
    }
}

/// How high half a circle stands over `x` (-1 to 1).
fn dome(x: f64) -> f64 {
    (1.0 - x * x).max(0.0).sqrt()
}

/// A ring as one piece: its outer edge and its inner one, by angle.
fn hoop(outer: impl Fn(f64) -> P, inner: impl Fn(f64) -> P) -> Vec<P> {
    const N: i32 = 30;
    let a = |i: i32| TAU * f64::from(i) / f64::from(N);
    (0..=N)
        .map(|i| outer(a(i)))
        .chain((0..=N).rev().map(|i| inner(a(i))))
        .collect()
}

/// One of its arms along `pts` at the height `h`, `r0` thick where it comes out of the water and `r1` at its tip, its cups
/// on the side `cups` of its way (1 its right).
fn arm(fx: &mut Fx, h: f64, pts: &[P], r0: f64, r1: f64, cups: f64) {
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    if long < 0.4 {
        return;
    }
    let mut t = Tool::new(Place::page(h));
    t.taper(pts, r0, r1, SKIN);
    let mut l = 0.4;
    while l < long - 0.1 {
        let u = l / long;
        let r = lerp(r0, r1, u);
        let (p, a) = along_path(pts, u);
        let q = off(p, a, 0.0, 0.42 * r * cups);
        t.dot(q, 0.4 * r, CUP).flat();
        t.dot(q, 0.17 * r, SKIN_LO).flat();
        l += (1.5 * r).max(0.3);
    }
    fx.tool(t);
}

/// The arm that holds the ball at `e`: up out of the water at `from`, over, and once round it. `grip` how far round.
fn holds(fx: &mut Fx, from: P, e: P, side: f64, grip: f64, lift: f64) {
    let high = grow(MID + lift);
    let mid = (0.5 * (from.0 + e.0) + 1.5 * side, from.1.min(e.1) - 1.9 - 0.3 * lift);
    let r = 1.3 * high;
    let a0 = angle(e, mid);
    let turn = side * 1.62 * PI * grip;
    let mut knots = vec![from, (from.0 + 0.9 * side, from.1 - 1.5), mid];
    let coil: Vec<P> = (0..=14)
        .map(|i| f64::from(i) / 14.0)
        .map(|u| polar(e, a0 + 0.25 * side + turn * u, r * lerp(1.06, 0.93, u)))
        .collect();
    knots.push(coil[0]);
    let mut pts = smooth(&knots, 9);
    pts.extend(coil.into_iter().skip(1));
    arm(fx, MID + 0.5 + lift, &pts, 0.62, 0.2, -side);
}

/// The best of the places `by` round `c` (the first ones rather than the later ones) for something `r` round, its middle
/// `lift` over it: over nobody else, and on the page.
fn free(s: &Strike, c: P, by: &[P], r: P, lift: f64) -> P {
    let mut best = (f64::MAX, c);
    for (i, by) in by.iter().enumerate() {
        let p = (c.0 + s.dir() * by.0, c.1 + by.1);
        let mut cost = 0.45 * i as f64;
        for q in s.foes.iter().chain(&s.mates).map(|b| b.at) {
            let near = ((q.0 - p.0) / (r.0 + 1.1), (q.1 - p.1 + lift) / (r.1 + 1.1));
            cost += 4.0 * (1.0 - dist(near, (0.0, 0.0))).max(0.0);
        }
        cost += 2.0 * (r.0 - p.0).max(0.0) + 2.0 * (p.0 + r.0 - s.page.0).max(0.0);
        cost += 2.0 * (1.5 - p.1).max(0.0) + 2.0 * (p.1 + 1.5 - s.page.1).max(0.0);
        if cost < best.0 {
            best = (cost, p);
        }
    }
    best.1
}

/// Where the kraken comes up beside the ball at `c`: between the two sides, its eyes as high as the ball, or under it. (Not
/// over it: that is behind the bar with the names.)
fn pool_by(s: &Strike, c: P) -> P {
    let low = (s.page.1 - 5.4 - c.1).clamp(-1.4, 1.8);
    let by = [
        (-3.9, low),
        (0.0, 5.0),
        (-3.4, 3.4),
        (3.4, 4.0),
        (4.4, low),
        (0.0, -2.75),
    ];
    free(s, c, &by, (2.7, 2.3), 1.7)
}

/// And where the rope drags the tug to: before the kraken, in the picture.
fn berth_by(s: &Strike, c: P, pool: P) -> P {
    let d = s.dir();
    let y = (s.page.1 - 1.7).min(pool.1 + 4.0) - c.1;
    let low = (s.page.1 - 1.7).min(c.1 + 7.2) - c.1;
    let by = [
        (-1.4, y),
        (-1.4, low),
        (-2.6, y),
        (-3.7, y),
        (-3.0, low),
        (0.6, low),
        (-4.7, y),
        (-5.6, y),
        (-6.4, 0.5 * y),
    ];
    let p = free(s, c, &by, (2.5, 1.9), 0.0);
    // (under a kraken that came up under the ball it would sit in its pool)
    if (p.0 - pool.0).abs() < 4.4 && p.1 - pool.1 < 2.2 {
        ((pool.0 - 5.2 * d).clamp(2.6, s.page.0 - 2.6), p.1.min(s.page.1 - 1.7))
    } else {
        p
    }
}

/// When the tug has had enough, and when the ball is down again, that the kraken drops in its fright.
const HONK: f64 = 2.65;
const DROPPED: f64 = 3.08;
/// When the tug says the smallest thing it can, and the kraken goes for good.
const PEEP: f64 = 3.6;

fn ship_ahoy(fx: &mut Fx, s: &Strike) {
    // (nothing leaves the ball on its mat: it is on its way itself)
    fx.no_launch();
    let Some(first) = s.shots.first() else { return };
    let d = s.dir();
    let c = s.blows.first().map_or(first.at(1.0).0, |b| b.at);
    let pool = pool_by(s, c);
    // which side of its head the arm comes up on that has the ball
    let beside = (pool.0 - c.0).abs() > 1.5;
    let side = if beside { (c.0 - pool.0).signum() } else { 1.0 };

    // ---- where the ball is: thrown down here, there, and here again; held up to be looked at; dropped
    let domed = s.blows.first().is_some_and(|b| b.shielded);
    let reach = |x: f64| x.clamp(1.6, s.page.0 - 1.6);
    let low = |y: f64| y.clamp(1.6, s.page.1 - 1.6);
    let (left, right, front) = if beside {
        (
            (reach(c.0 - 0.3 * side), low(c.1 + 1.5)),
            (reach(c.0 + 3.3 * side), low(c.1 + 0.9)),
            (reach(c.0 + 0.9 * side), low(c.1 + 1.9)),
        )
    } else {
        (
            (reach(c.0 - 3.5), low(c.1 + 1.6)),
            (reach(c.0 + 3.5), low(c.1 + 1.6)),
            (reach(c.0 - 3.5), low(c.1 + 1.9)),
        )
    };
    let high = (c.0 + 0.9 * side, c.1 - 1.9);
    let shown = if beside {
        (c.0 - 0.1 * side, c.1 - 1.0)
    } else {
        (c.0, c.1 - 0.6)
    };
    let keys: [(f64, P, f64); 14] = [
        (-0.62, c, 0.0),
        (-0.26, high, 3.0),
        (0.0, left, 0.0),
        (0.42, left, 0.0),
        (0.72, high, 3.0),
        (1.0, right, 0.0),
        (1.22, right, 0.0),
        (1.66, high, 4.0),
        (2.0, front, 0.0),
        (2.16, front, 0.0),
        (2.4, shown, 1.4),
        (HONK + 0.1, shown, 1.4),
        (DROPPED, c, 0.0),
        (9.0, c, 0.0),
    ];
    let mut e = c;
    let mut lift = 0.0;
    for w in keys.windows(2) {
        let ((b0, p0, h0), (b1, p1, h1)) = (w[0], w[1]);
        if s.b >= b0 && s.b < b1 {
            let u = seg(s.b, b0, b1);
            // it comes down hard and goes up in one swing
            let v = if h1 < h0 { ei(u) } else { eio(u) };
            e = along(p0, p1, v);
            lift = lerp(h0, h1, v);
        }
    }
    if domed {
        e = c;
        lift = 0.0;
    }
    let at_slot = |b: &Blow| match b.slot {
        0 => left,
        1..=3 => right,
        _ => front,
    };

    // ---- the tug: heave, heave; then its rope is a way down, and it is going backwards
    let mouth = (s.me.0 + 5.2 * d, s.me.1 + 0.5);
    let berth = berth_by(s, c, pool);
    let dragged = eio(s.on(-2.75, -1.35));
    let heaves = bump(s.on(-4.0, -3.5)) + bump(s.on(-3.35, -2.85));
    let turned = eio(s.on(3.72, 4.0));
    let home = eio(s.on(3.72, 4.05));
    let mut tug = Tug::new(along(along(s.me, berth, dragged), s.me, home), d);
    tug.k = pop(s.on(-4.05, -3.75)) * (1.0 - ei(s.on(3.98, 4.3)));
    // (it looks the other way as it pulls; and so its horn is where one sees it)
    let faces = d * (2.0 * turned - 1.0);
    tug.dir = if faces.abs() < 0.16 {
        0.16 * faces.signum()
    } else {
        faces
    };
    tug.at.0 -= 0.7 * d * heaves * (1.0 - dragged);
    let panics = s.on(-2.9, -2.6) * (1.0 - s.on(0.4, 0.9));
    tug.tilt = 0.2 * heaves + 0.16 * panics * sin(31.0 * s.t) + 0.1 * bump(dragged);
    if panics > 0.3 {
        tug.look = (-1.0, 0.1);
        tug.lid = 0.0;
    }
    // it has had enough: it draws itself up, and sounds a horn far too big for it
    let honks = s.on(HONK - 0.45, HONK) * (1.0 - eo(s.on(HONK + 0.4, HONK + 0.6)));
    let blows_ = s.on(HONK, HONK + 0.08) * (1.0 - s.on(HONK + 0.35, HONK + 0.48));
    tug.horn = 1.0 + 0.9 * eio(honks) + 0.35 * blows_ * (1.0 + 0.3 * sin(80.0 * s.t));
    tug.tilt += 0.22 * honks - 0.3 * blows_;
    if s.b > HONK - 0.45 {
        tug.lid = 0.6;
    }
    let peeps = s.on(PEEP, PEEP + 0.05) * (1.0 - s.on(PEEP + 0.12, PEEP + 0.2));
    tug.horn += 0.12 * peeps;

    // ---- under the page
    let goes = s.on(-2.75, -1.45);
    let bulge = along(mouth, pool, eio(goes));
    let under = s.on(-2.95, -2.7) * (1.0 - s.on(-1.45, -1.25));
    if under > 0.02 {
        fx.ripple(bulge, 3.4, 3.4, 1.0, 0.55 * under);
        fx.stain()
            .oval(bulge, 2.7 * under, 1.7 * under, 0.0, DEEP, 0.62 * under);
        let mut pen = fx.light();
        for x in [-0.85, 0.85] {
            let e = (bulge.0 + x, bulge.1 - 0.1);
            pen.oval(e, 0.5, 0.5, 0.0, INK, 0.7 * under)
                .oval(e, 0.4, 0.17, 0.0, EYE, under);
        }
    }

    // ---- the kraken
    let blink = |b: f64| bump(s.on(b - 0.09, b + 0.09));
    let scared = eo(s.on(HONK + 0.04, HONK + 0.16));
    let gone = ei(s.on(HONK + 0.22, HONK + 0.6));
    // it has another look; peep; and that was that
    let again = eio(s.on(3.3, 3.45)) * (1.0 - ei(s.on(PEEP + 0.04, PEEP + 0.14)));
    let comes = pop(s.on(-1.5, -1.12));
    let rise = (comes * (1.0 - gone) * (1.0 + 0.09 * scared)).max(0.68 * again);
    let looks = if again > 0.0 {
        (d * lerp(1.0, -1.0, eio(s.on(3.46, 3.56))), 0.0)
    } else {
        let a = angle(pool, e);
        (cos(a), -sin(a))
    };
    let k = Kraken {
        at: pool,
        open: pop(s.on(-1.62, -1.3)) * (1.0 - ei(s.on(3.8, 4.1))),
        rise,
        lid: if again > 0.0 {
            0.12
        } else {
            (0.5 + 0.5 * (blink(-0.95) + blink(2.52)).min(1.0)) * (1.0 - scared)
        },
        fright: if again > 0.0 { 0.0 } else { scared },
        look: looks,
    };
    // the rope goes down where it went
    let tight = 1.0 - s.on(0.0, 0.5);
    let end = if s.b < -2.75 { mouth } else { bulge };
    if s.b < 1.0 && tug.k > 0.3 {
        let a = tug.cleat();
        let slack = 0.5 * (1.0 - tight) + 0.35 * (1.0 - heaves.min(1.0)) * (1.0 - panics);
        let way = hangs(a, along(a, end, 1.0 - ei(s.on(0.4, 1.0))), slack, 0.05 * panics, s.t);
        rope(fx, LOW - 0.6, &way, 0.17);
        let open = pop(s.on(-4.0, -3.7)) * (1.0 - s.on(-2.75, -2.5));
        if open > 0.05 {
            let mut t = Tool::new(Place::facing(up(mouth, LOW - 0.62), 0.0));
            t.oval((0.0, 0.0), 1.0 * open, 0.62 * open, FOAM);
            t.oval((0.0, 0.0), 0.8 * open, 0.44 * open, DEEP).flat();
            fx.tool(t);
            rope(fx, LOW - 0.58, &[along(mouth, a, 0.3), mouth], 0.17);
        }
    }
    k.draw(fx, s);
    let burst = s.since(-1.5);
    fx.splash(up(pool, LOW), None, burst, 0.7, 11, 7.0, DEEP_HI, s.seed + 3);
    fx.splash(
        up(pool, LOW),
        None,
        s.since(HONK + 0.55),
        0.7,
        12,
        7.0,
        DEEP_HI,
        s.seed + 5,
    );
    fx.splash(
        up(pool, LOW),
        None,
        s.since(PEEP + 0.13),
        0.5,
        7,
        5.0,
        DEEP_HI,
        s.seed + 6,
    );

    // ---- its arms: one has the ball, two lie about
    let out = eo(s.on(-1.15, -0.72)) * (1.0 - gone);
    let flail = scared * (1.0 - gone);
    for (i, sgn) in [-side, side].into_iter().enumerate() {
        let root = (pool.0 + 2.3 * sgn, pool.1 + 0.15);
        let sway = 0.25 * sin(2.2 * s.t + 2.0 * i as f64) + 0.5 * flail * sin(40.0 * s.t + i as f64);
        let tip = (
            root.0 + sgn * (1.5 + 0.3 * i as f64) * out,
            root.1 - (0.7 + 2.6 * flail + sway) * out,
        );
        let elbow = (root.0 + sgn * 1.35 * out, root.1 - (1.7 + 0.9 * flail) * out);
        if out > 0.1 && i == 0 {
            arm(fx, LOW + 0.15, &smooth(&[root, elbow, tip], 8), 0.48 * out, 0.16, sgn);
        }
    }
    let grip = eo(s.on(-0.8, -0.5)) * (1.0 - eo(s.on(HONK + 0.1, HONK + 0.3)));
    if out > 0.1 {
        let root = (pool.0 + 2.2 * side, pool.1 + 0.2);
        if grip > 0.02 {
            let at = if s.b < -0.62 {
                along((c.0 + 1.5 * side, c.1 - 2.4), c, eo(s.on(-0.95, -0.62)))
            } else {
                e
            };
            holds(fx, root, at, side, 0.25 + 0.75 * grip, lift);
        } else {
            let sway = 0.6 * flail * sin(43.0 * s.t);
            let tip = (root.0 + side * (2.2 + sway) * out, root.1 - 3.4 * out);
            let elbow = (root.0 + side * 1.6 * out, root.1 - 1.4 * out);
            arm(
                fx,
                MID + 0.5,
                &smooth(&[root, elbow, tip], 8),
                0.55 * out.max(0.3),
                0.2,
                side,
            );
        }
    }

    // ---- the ball in it, and where it is thrown down
    for b in &s.blows {
        let now = Blow {
            at: at_slot(b),
            above: true,
            ..*b
        };
        if b.shielded || b.ball != s.blows[0].ball || b.kind != HitKind::Own {
            land(fx, s, b, &SLAMMED);
        } else {
            land(fx, s, &now, &SLAMMED);
            if b.landed() {
                fx.cracks(
                    now.at,
                    2.6,
                    7,
                    eo(seg(b.now, 0.0, 0.12)),
                    0.8 * (1.0 - seg(b.age, 0.9, 1.5)),
                    s.seed + b.slot as u64,
                );
            }
        }
    }
    if let Some(b) = s.blows.first() {
        let alive = !s.blows.iter().any(|a| a.ball == b.ball && a.popped && a.landed());
        if alive && !domed && s.b > -0.62 {
            let spin = 40.0 * sin(5.0 * s.b) * (1.0 - s.on(2.2, 2.4));
            fx.pose(
                b.ball,
                Pose {
                    off: (e.0 - c.0, e.1 - c.1),
                    lift,
                    roll: spin,
                    squash: -0.22
                        * if s.b >= DROPPED {
                            fade(s.since(DROPPED), 0.25)
                        } else {
                            0.0
                        },
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        } else if s.b < -0.62 && s.b > -1.5 {
            // it sees that coming
            fx.pose(
                b.ball,
                Pose {
                    off: (0.06 * sin(70.0 * s.t), 0.0),
                    ..Pose::REST
                },
            );
        }
    }

    // ---- the tug before all that, and its horn
    wake(fx, &tug);
    tug.draw(fx, s);
    let ahead = if s.b < 1.0 { 0.9 } else { 0.2 };
    tug.wash(fx, s, ahead);
    let bell = tug.mouth(0.4);
    if blows_ > 0.0 {
        let a = angle(bell, (pool.0, pool.1 - 1.5));
        for i in 0..3 {
            let u = (2.6 * s.since(HONK) + 0.33 * f64::from(i)).fract();
            let r = lerp(0.8, 6.0, u);
            fx.arc3(
                up(bell, HIGH - 2.0),
                r,
                a - 0.55,
                a + 0.55,
                0.34 * (1.0 - 0.5 * u),
                WHITE,
                1.0 - u,
            );
        }
        fx.ripple(bell, 7.0, 1.4, 5.0, 0.2 * blows_);
    }
    toot(fx, bell, s.since(PEEP), 0.6);
    cloud(
        fx,
        (bell.0, bell.1 - 0.7),
        0.4,
        seg(s.since(PEEP + 0.03), 0.0, 0.5),
        s.seed,
    );
    for (i, b) in [-4.0, -3.35].into_iter().enumerate() {
        let u = seg(s.since(b), 0.0, 0.7);
        cloud(fx, (bell.0 + 0.4 * d * u, bell.1 - 1.4 * u), 0.55, u, s.seed + i as u64);
    }
}

/// A ball thrown down by an arm as thick as itself.
const SLAMMED: Hit = Hit { star: 0.9, ..Hit::FULL };

/// What stays: where its cups held on to the page.
fn cups(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let c = s.blows.first().map_or(first.at(1.0).0, |b| b.at);
    let pool = pool_by(s, c);
    let k = eo(s.on(3.2, 3.8));
    if k <= 0.0 {
        return;
    }
    fx.stain().oval(pool, 2.7 * k, 0.95 * k, 0.0, DEEP, 0.3 * k);
    let mut pen = fx.paper();
    for side in [-1.0, 1.0] {
        let pts = smooth(
            &[
                (pool.0 + 2.4 * side, pool.1 + 0.2),
                (pool.0 + 3.5 * side, pool.1 + 1.6),
                (pool.0 + 2.9 * side, pool.1 + 3.4),
            ],
            6,
        );
        for i in 0..6 {
            let u = f64::from(i) / 5.0;
            let (p, _) = along_path(&pts, u);
            pen.ring(p, lerp(0.42, 0.18, u), 0.11, SKIN_LO, 0.42 * k);
        }
    }
}

// ---- BIGGER BOAT

const NAVY: Col = hex(0x24406c);
const NAVY_LO: Col = hex(0x16284a);
const HOUSE: Col = hex(0xd4dce6);
const PANE: Col = hex(0xffdc6a);

/// How wide the ship is at its rail and at the water, how high its rail is over its foot at the sides and at the stem,
/// how steeply its foot runs up from the stem to the sides: balls, and balls a ball.
const RAIL: f64 = 5.5;
const WATERLINE: f64 = 4.0;
const SIDES: f64 = 7.4;
const STEM: f64 = 6.0;
const FOOT: f64 = 0.27;

/// The ship from ahead, the foot of its stem at `at`.
fn ship(fx: &mut Fx, at: P, s: &Strike, wink: f64, foam: f64) {
    let mut t = Tool::new(Place::facing(up(at, LOW), 0.0));
    // from behind forward: the mast, the funnel, the bridge with its wings, the house, the deck
    t.rod((0.0, 9.0), (0.0, 17.0), 0.13, STEEL);
    t.bar(-1.15, 9.5, 1.15, 15.0, RED);
    t.bar(-1.15, 13.6, 1.15, 15.0, INK).flat();
    t.bar(-5.0, 9.1, 5.0, 10.7, HOUSE);
    for i in 0..9 {
        let x = -4.45 + 1.0 * f64::from(i);
        t.bar(x, 9.55, x + 0.62, 10.25, PANE).flat();
    }
    t.dot((-5.05, 10.0), 0.36, hex(0x3fe07c));
    t.dot((5.05, 10.0), 0.36, hex(0xe0483c));
    t.bar(-3.9, 6.6, 3.9, 9.15, mix(HOUSE, NAVY, 0.22));
    for (row, y) in [(0, 7.0), (1, 8.05)] {
        for i in 0..7 {
            let x = -3.35 + 1.0 * f64::from(i);
            let dark = (i * 3 + row) % 5 == 2;
            t.bar(x, y, x + 0.58, y + 0.56, if dark { NAVY } else { PANE }).flat();
        }
    }
    let rail = |x: f64| STEM + (SIDES - STEM) * (x / RAIL).abs() * (x / RAIL).abs();
    let xs = |n: i32, w: f64| (0..=n).map(move |i| w * (2.0 * f64::from(i) / f64::from(n) - 1.0));
    let mut deck: Vec<P> = xs(12, RAIL).map(|x| (x, rail(x))).collect();
    deck.extend([(4.4, SIDES + 0.25), (-4.4, SIDES + 0.25)]);
    t.slab(&deck, DECK);
    // the hull: it flares out to its rail
    let mut hull: Vec<P> = xs(12, RAIL).map(|x| (x, rail(x))).collect();
    hull.extend([
        (RAIL - 0.75, 4.4),
        (WATERLINE + 0.2, 2.2),
        (WATERLINE, FOOT * WATERLINE),
        (0.0, 0.0),
    ]);
    hull.extend([
        (-WATERLINE, FOOT * WATERLINE),
        (-WATERLINE - 0.2, 2.2),
        (-RAIL + 0.75, 4.4),
    ]);
    t.slab(&hull, NAVY);
    t.slab(
        &[(0.0, 0.3), (0.0, STEM), (-1.6, rail(1.6)), (-1.15, 0.5)],
        mix(NAVY, WHITE, 0.17),
    )
    .flat();
    t.slab(&[(0.0, 0.3), (0.0, STEM), (2.3, rail(2.3)), (1.6, 0.6)], NAVY_LO)
        .flat();
    // red below, a white line over it, a white rail, the stem
    let band = |y0: f64, y1: f64| {
        let w = |y: f64| WATERLINE + 0.1 * y;
        [
            (0.0, y0),
            (w(y0), FOOT * w(y0) + y0),
            (w(y1), FOOT * w(y1) + y1),
            (0.0, y1),
            (-w(y1), FOOT * w(y1) + y1),
            (-w(y0), FOOT * w(y0) + y0),
        ]
    };
    t.slab(&band(0.0, 0.95), RED);
    t.slab(&band(0.95, 1.15), WHITE).flat();
    let top: Vec<P> = xs(12, RAIL).map(|x| (x, rail(x))).collect();
    t.taper(&top, 0.2, 0.2, WHITE);
    t.taper(&[(0.0, STEM), (0.0, 0.2)], 0.17, 0.2, STEEL_HI);
    for i in 0..5 {
        for side in [-1.0, 1.0] {
            let x = 2.5 + 0.55 * f64::from(i);
            t.dot((side * x, rail(x) - 0.85), 0.14, PANE).flat();
        }
    }
    // its two anchors, hauled right up: it looks at you
    for side in [-1.0, 1.0] {
        let e = (2.05 * side, 3.9);
        t.oval(e, 0.95, 0.92, STEEL_HI);
        t.oval(e, 0.78, 0.75, hex(0x0a0e1a)).flat();
        let shut = if side > 0.0 { wink } else { 0.0 };
        if shut < 0.6 {
            let y = e.1 - 0.12;
            t.rod((e.0, y + 0.75), (e.0, y - 0.75), 0.15, STEEL_HI);
            t.rod((e.0 - 0.42, y + 0.38), (e.0 + 0.42, y + 0.38), 0.11, STEEL_HI);
            t.taper(
                &[
                    (e.0 - 0.72, y - 0.22),
                    (e.0 - 0.46, y - 0.68),
                    (e.0, y - 0.86),
                    (e.0 + 0.46, y - 0.68),
                    (e.0 + 0.72, y - 0.22),
                ],
                0.15,
                0.15,
                STEEL_HI,
            );
        }
        if shut > 0.05 {
            // a flap comes down over the hole: it winks
            let cut = 0.8 - 1.6 * shut;
            let lid: Vec<P> = (0..=24)
                .map(|i| TAU * f64::from(i) / 24.0)
                .map(|a| (e.0 + 0.82 * cos(a), e.1 + (0.8 * sin(a)).max(cut)))
                .collect();
            t.slab(&lid, mix(NAVY, WHITE, 0.25));
        }
    }
    fx.tool(t);
    // the bone in its teeth
    let mut t = Tool::new(Place::facing(up(at, LOW + 0.05), 0.0));
    for side in [-1.0, 1.0] {
        for i in 0..8 {
            let f = f64::from(i);
            let x = side * (0.25 + 0.6 * f);
            let hop = 0.12 * sin(19.0 * s.t + 1.9 * f + side);
            let r = (0.55 - 0.035 * f + 0.06 * sin(13.0 * s.t + 2.7 * f)) * (0.55 + 0.45 * foam);
            t.dot((x, FOOT * x.abs() + 0.05 + hop), r, FOAM);
        }
    }
    fx.tool(t);
}

/// The way its bow goes down the page: over which column, where its foot is at each blow, and where it stops.
struct Course {
    x: f64,
    /// Beats and the foot's row, in order.
    at: Vec<(f64, f64)>,
}

/// When it has come to rest, when it answers, when it goes astern: beats after the one.
const ANSWERS: f64 = 2.5;
const ASTERN: f64 = 3.05;
/// When it sets out toward the one, beats, and how far above the first ball it is then: over the picture's upper edge.
const COMES: f64 = -1.4;
const FROM: f64 = 14.0;

impl Course {
    fn of(s: &Strike) -> Course {
        let hit: Vec<&Blow> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
        let n = hit.len().max(1) as f64;
        let x = if hit.is_empty() {
            s.to.0
        } else {
            hit.iter().map(|b| b.at.0).sum::<f64>() / n
        };
        let x = x.clamp(RAIL, s.page.0 - RAIL);
        let mut at: Vec<(f64, f64)> = Vec::new();
        for b in &hit {
            let y = b.at.1 - 0.95 + FOOT * (b.at.0 - x).abs();
            let t = 0.5 * b.slot as f64;
            let y = at.last().map_or(y, |l| y.max(l.1 + 0.3));
            if at.last().is_none_or(|l| t > l.0) {
                at.push((t, y));
            }
        }
        if at.is_empty() {
            at.push((0.0, s.to.1 - 1.0));
        }
        let (t, y) = at[at.len() - 1];
        at.push((t + 1.0, (y + 2.4).min(s.page.1 - 3.2).max(y + 0.4)));
        Course { x, at }
    }

    /// The row of its foot, `b` beats after the one.
    fn foot(&self, b: f64) -> f64 {
        let (t0, y0) = self.at[0];
        if b <= t0 {
            // it slides in like a cliff, slowly enough to be seen coming, and leans on it at the end
            let u = seg(b, COMES, t0);
            return y0 - FROM * (1.0 - lerp(u, u * u, 0.6));
        }
        let last = self.at[self.at.len() - 1];
        let mut y = last.1;
        for (i, w) in self.at.windows(2).enumerate() {
            if b >= w[0].0 && b < w[1].0 {
                let u = seg(b, w[0].0, w[1].0);
                let v = if i + 2 == self.at.len() { eo(u) } else { u };
                y = lerp(w[0].1, w[1].1, v);
            }
        }
        // (and as slowly out of the picture again)
        let u = seg(b, ASTERN, 4.0);
        y - (FROM + 3.0) * lerp(u, u * u, 0.6)
    }

    /// Where the ball at `p`, struck at the beat `t` as the `rank`th of `n` by its column, is `b` beats after the one.
    fn before(&self, p: P, t: f64, rank: usize, n: usize, b: f64) -> P {
        if b < t {
            return p;
        }
        let slot = self.x + (rank as f64 - 0.5 * (n as f64 - 1.0)) * 2.15;
        let on = b.min(ASTERN);
        let x = lerp(p.0, slot, eo(seg(on, t, t + 0.7)));
        let q = (x, (self.foot(on) + 0.95 + FOOT * (x - self.x).abs()).max(p.1));
        // it goes home by itself, rolling
        along(q, p, eio(seg(b, ASTERN, ASTERN + 0.75)))
    }
}

fn bigger_boat(fx: &mut Fx, s: &Strike) {
    // (nothing leaves the ball on its mat: it is on its way itself)
    fx.no_launch();
    let d = s.dir();
    let course = Course::of(s);
    let foot = course.foot(s.b);
    let heave = |b: f64| bump(s.on(b, b + 0.7));
    let heaves = heave(-4.0) + heave(-3.0) + heave(-2.0);

    // ---- its shadow comes first
    let near = ei(s.on(-2.6, -0.4)) * (1.0 - s.on(-0.35, 0.0));
    fx.dim(0.42 * eio(s.on(-3.2, -1.2)) * (1.0 - s.on(2.9, 3.9)));
    if near > 0.02 {
        let y = lerp(-1.0, course.at[0].1 + 0.4, near);
        fx.paper().poly(
            &[
                (course.x - RAIL, -2.0),
                (course.x + RAIL, -2.0),
                (course.x + WATERLINE + 0.6, y - 2.0 + FOOT * WATERLINE),
                (course.x, y),
                (course.x - WATERLINE - 0.6, y - 2.0 + FOOT * WATERLINE),
            ],
            hex(0x120c22),
            0.5,
        );
    }

    // ---- the tug: heave, heave, heave, a length each; then it looks up
    let steps = eio(s.on(-4.0, -3.55)) + eio(s.on(-3.0, -2.55)) + eio(s.on(-2.0, -1.5));
    let berth = (
        (course.x - d * 4.4).clamp(3.0, s.page.0 - 3.0),
        (course.at[course.at.len() - 1].1 + 3.9).clamp(3.0, s.page.1 - 1.7),
    );
    let there = along(s.me, berth, 0.86 * steps / 3.0 + 0.14 * eo(s.on(-0.9, -0.2)));
    let mut tug = Tug::new(there, d);
    tug.k = pop(s.on(-4.05, -3.75));
    tug.tilt = -0.12 + 0.3 * heaves;
    tug.at.1 += 0.25 * heaves;
    let trembles = s.on(-1.5, -1.3) * (1.0 - s.on(-0.6, -0.4));
    tug.at.0 += 0.05 * trembles * sin(80.0 * s.t);
    if s.b > -1.4 {
        tug.lid = 0.0;
        tug.look = (-0.3, 1.0);
    }
    if s.b > 1.4 {
        tug.lid = 0.42;
        tug.look = if s.b < ASTERN + 0.1 { (0.3, 0.9) } else { (-1.0, 0.3) };
        tug.lid = if s.b < ASTERN + 0.1 { 0.42 } else { 0.0 };
    }
    // (and the answer goes right through it)
    let answered = s.on(ANSWERS, ANSWERS + 0.08) * (1.0 - eio(s.on(ANSWERS + 0.4, ANSWERS + 0.6)));
    if answered > 0.0 {
        tug.at.0 -= 0.9 * d * answered + 0.1 * sin(85.0 * s.t) * answered;
        tug.tilt += 0.28 * answered;
        tug.lid = 0.0;
    }
    // the ship leaves, and it was the one on the rope all along
    // (slowly enough that it is seen to go: it is as bright as a lamp)
    let towed = s.on(ASTERN + 0.05, ASTERN + 0.85);
    let towed = lerp(towed, towed * towed, 0.4);
    let gone = s.b > ASTERN + 0.85;
    let back = s.on(ASTERN + 0.87, 4.35);
    if gone {
        tug.at = s.me;
        tug.lift = 6.0 * (1.0 - ei(seg(back, 0.0, 0.6)));
        tug.k = 0.0;
        fx.pose(
            s.who,
            // (small at first: a ball that big and that near, all at once, would be a flash)
            Pose {
                lift: 5.0 * (1.0 - ei(seg(back, 0.0, 0.55))),
                size: lerp(0.3, 1.0, eio(seg(back, 0.0, 0.5))),
                squash: -0.3 * ring(s.since(ASTERN + 0.87 + 0.55 * (4.35 - ASTERN - 0.87)), 3.0, 0.4).max(-0.5),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    } else {
        tug.at = along(tug.at, (course.x - d * 3.0, tug.at.1 - FROM - 3.0), towed);
        tug.tilt += 0.9 * bump(towed.min(0.5)) + 0.2 * towed * sin(30.0 * s.t);
    }

    // ---- the ship
    let shown = s.b > COMES && s.b < 4.0;
    let runs = s.on(-1.3, -0.9) * (1.0 - s.on(1.6, 2.3)) + 0.5 * s.on(ASTERN, ASTERN + 0.2);
    let answer = s.on(ANSWERS, ANSWERS + 0.06) * (1.0 - s.on(ANSWERS + 0.42, ANSWERS + 0.52));
    let quake = 0.09 * answer * sin(90.0 * s.t);
    if shown {
        ship(fx, (course.x + quake, foot), s, bump(s.on(1.85, 2.2)), runs);
    }
    // the paper goes the way of ice before an ice breaker
    if (0.0..1.6).contains(&s.b) {
        for side in [-1.0, 1.0] {
            let p = (course.x + 2.6 * side, foot + 0.6);
            let k = (1.0 - s.on(1.0, 1.6)) * (0.6 + 0.4 * sin(8.0 * s.t));
            fx.ridge(
                &[(course.x, foot + 0.8), p, (p.0 + 2.6 * side, p.1 - 0.4)],
                1.3,
                0.8 * k,
            );
        }
    }
    let hits: Vec<&Blow> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
    let mut order: Vec<(f64, usize)> = hits.iter().map(|b| (b.at.0, b.ball)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for b in &hits {
        let now = b.at;
        fx.scraps(
            up((now.0, now.1 - 0.4), MID),
            b.age,
            0.8,
            9,
            7.0,
            hex(0xfaf1da),
            s.seed + b.i as u64,
        );
        fx.splash(
            up((now.0, now.1 - 0.6), MID),
            None,
            b.age,
            0.6,
            8,
            7.0,
            FOAM,
            s.seed + 9 + b.i as u64,
        );
        if b.popped && b.landed() || b.shielded {
            continue;
        }
        let rank = order.iter().position(|o| o.1 == b.ball).unwrap_or(0);
        let t = 0.5 * b.slot as f64;
        let p = course.before(b.at, t, rank, order.len(), s.b);
        let on = s.on(t, t + 0.05) * (1.0 - s.on(ASTERN, ASTERN + 0.2));
        fx.pose(
            b.ball,
            Pose {
                off: (p.0 - b.at.0 + 0.8 * quake, p.1 - b.at.1),
                squash: -0.2 * on * (0.6 + 0.4 * (1.0 - s.on(1.0, 2.0))) - 0.12 * answer,
                way: PI / 2.0,
                roll: 25.0 * (rank as f64 - 0.5) * on,
                ..Pose::REST
            },
        );
    }

    // ---- the rope: up out of the picture, as tight as a string on the heaves
    if !gone && tug.k > 0.3 {
        let hawse = (course.x + quake, foot - STEM + 0.2);
        let a = tug.cleat();
        let slack = 1.5 * s.on(-0.7, 0.2) * (1.0 - s.on(ASTERN - 0.1, ASTERN + 0.15)) + 0.12 * (1.0 - heaves.min(1.0));
        let hum = 0.1 * heaves.min(1.0) + 0.13 * trembles;
        rope(
            fx,
            if s.b < -0.4 { LOW - 0.3 } else { LOW + 0.2 },
            &hangs(a, hawse, slack.min(0.16 * dist(a, hawse)), hum, s.t),
            0.18,
        );
        wake(fx, &tug);
        tug.draw(fx, s);
        tug.wash(fx, s, if s.b < -0.8 { 0.5 + 0.5 * heaves.min(1.0) } else { 0.1 });
    }
    let bell = tug.point((MOUTH.0, MOUTH.1 + 0.2));
    for (i, b) in [-4.0, -3.0, -2.0].into_iter().enumerate() {
        let u = seg(s.since(b), 0.0, 1.1 * s.beat);
        cloud(
            fx,
            (bell.0 - 0.5 * d * u, bell.1 - 1.5 * u),
            0.55 + 0.12 * i as f64,
            u,
            s.seed + 20 + i as u64,
        );
    }
    // peep, says the tug; and the ship answers
    if !gone {
        toot(fx, bell, s.since(2.1), 0.6);
        cloud(
            fx,
            (bell.0, bell.1 - 0.7),
            0.35,
            seg(s.since(2.12), 0.0, 0.5),
            s.seed + 31,
        );
    }
    if answer > 0.0 {
        let from = (course.x, foot - 4.0);
        for i in 0..4 {
            let u = (2.2 * s.since(ANSWERS) + 0.25 * f64::from(i)).fract();
            fx.arc3(
                up(from, HIGH - 3.0),
                lerp(4.9, 14.0, u),
                0.14 * PI,
                0.86 * PI,
                0.34 * (1.0 - 0.6 * u),
                WHITE,
                0.9 * (1.0 - u),
            );
        }
        fx.ripple((course.x, foot), 14.0, 1.8, 7.0, 0.32 * answer);
    }
}

/// What stays: two lines of red paint off its foot, right down the page.
fn scraped(fx: &mut Fx, s: &Strike) {
    let course = Course::of(s);
    let k = eo(s.on(ASTERN, 3.9));
    if k <= 0.0 {
        return;
    }
    let y = course.at[course.at.len() - 1].1;
    let mut pen = fx.paper();
    for side in [-1.0, 1.0] {
        for (x, w, a) in [(0.35, 0.3, 0.5), (1.5, 0.2, 0.36), (2.8, 0.13, 0.26)] {
            let p = (course.x + side * x, y + FOOT * x);
            pen.stroke(
                &[(p.0, 0.0), (p.0 + 0.1 * side, 0.5 * p.1), p],
                0.4 * w,
                w,
                hex(0xa23a34),
                a * k,
            );
        }
    }
}
