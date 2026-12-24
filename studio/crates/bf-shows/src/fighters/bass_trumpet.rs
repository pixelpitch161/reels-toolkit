//! BASS TRUMPET's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Hammer throw (boomerang, plain hit): hits going and coming back.
//! - LV2, VALKYRIE RIDE (swarm): ember riders charge, one at each enemy ball.
//! - LV3, SHIELD CHARGE (giant): a shield wall rams through cover into one ball.
//! - LOW, SPLITTING THE ANVIL (every ball): the anvil lands; three cracks race out to three balls.
//!
//! What is drawn, out of its Boxing forge (red-hot steel on black iron) and the opera that goes with it: a sword on a chain
//! that it whirls overhead until it nearly takes off, cuts with going and coming, and winds itself up in; black notes in
//! winged helmets and blond braids who ride the enemy down on burning horses; a wall of painted shields that ploughs the
//! staves before it like snow, and rolls away like coins; and an anvil as big as a car, split by the sword, whose cracks
//! run out full of lava and blow up under everybody.

use super::horn::{blaze, drawing, flare, is_gone, lean, lick, smoke};
use bf_picture::page::strike::geom::{
    P, PI, TAU, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, Wants, hex, jolt,
    mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    // (the chain winds its own thrower up, who stands there dizzy and bursts out of it)
    ordinary: Act::new(hammer_throw)
        .hit(CUT)
        .camera(Wants::Shooter((0.0, 0.0), 1.7), 2.0, 3.0),
    lv2: Act::new(valkyries).marks(hoofprints).hit(RIDDEN),
    lv3: Act::new(shield_charge).marks(ploughed).hit(RAMMED),
    low: Act::new(anvil).marks(lava).hit(ERUPTED),
    ..Show::STUB
};

/// What the shared hit adds to each. The point of a sword or a lance is a small thing while the picture stands still on
/// it, so it has the shared star behind it; the wall and the lava have their own.
const CUT: Hit = Hit {
    star: 1.0,
    dust: 0.0,
    ..Hit::SOFT.in_col(GLOW)
};
const RIDDEN: Hit = Hit {
    star: 0.8,
    dust: 0.5,
    ..Hit::SOFT.in_col(hex(0xb9ccff))
};
const RAMMED: Hit = Hit {
    star: 0.0,
    ..Hit::FULL.in_col(GOLD)
};
const ERUPTED: Hit = Hit {
    light: 0.8,
    dust: 0.3,
    ..Hit::SOFT.in_col(GLOW)
};

/// The forge's heat, from dull red to nearly white.
const EMBER: Col = hex(0xb02a0c);
const HOT: Col = hex(0xff5a12);
const GOLD: Col = hex(0xffc23c);
const PALE: Col = hex(0xfff2b8);
/// The light it all throws: yellower than the metal, for red light on the page means danger.
const GLOW: Col = hex(0xff932e);
/// Its fire, in the four flat layers of [`blaze`] and [`lick`].
const FORGE: [Col; 4] = [EMBER, HOT, GOLD, PALE];
/// Its iron: lit, plain, and dark.
const IRON_HI: Col = hex(0xa9a4b6);
const IRON: Col = hex(0x635e6e);
const IRON_LO: Col = hex(0x37333f);
/// What its smoke is.
const REEK: Col = hex(0x7d6f80);

/// The beat a blow lands on, from the one.
fn lands(b: &Blow) -> f64 {
    0.5 * b.slot as f64
}

// ---- Hammer throw: whirled overhead, let go, hauled back, and round its own thrower

/// When the sword is let go, and when its chain snaps taut behind it: beats from the one.
const LETS_GO: f64 = -1.0;
const TAUT: f64 = 0.35;
/// How far from the sword's middle its tip and its pommel are.
const TIP: f64 = 1.75;
const POMMEL: f64 = 1.62;

/// Where the sword is: its middle, the angle it points at, its height.
#[derive(Clone, Copy)]
struct Sword {
    mid: P,
    points: f64,
    h: f64,
}

/// The sword's whole way: what it needs of the turn, worked out once a frame.
struct Swing {
    me: P,
    way: f64,
    /// Which way round it whirls: 1 clockwise on the screen.
    spin: f64,
    touch: P,
    /// Where it is at which beat once the chain is taut: the angle round the thrower, how far out, how high.
    keys: Vec<(f64, f64, f64, f64)>,
}

impl Swing {
    fn new(s: &Strike, shot: &Shot) -> Swing {
        let touch = shot.at(1.0).0;
        let way = angle(s.me, touch);
        let ends = off(touch, way, if shot.on == On::Ball { 4.1 } else { 0.9 }, 0.0);
        let (a, r) = (angle(s.me, ends), dist(s.me, ends));
        let mut later: Vec<&Blow> = s.blows.iter().filter(|b| b.slot > 0).collect();
        later.sort_by_key(|b| b.slot);
        let first = later.first().map(|b| turn(0.0, angle(s.me, b.at) - a, 1.0));
        let spin = first.map_or(if cos(way) >= 0.0 { 1.0 } else { -1.0 }, f64::signum);
        let mut keys = vec![(TAUT, a, r, MID + 1.0), (TAUT + 0.18, a, r - 0.2, MID + 1.0)];
        let mut last = a;
        for b in later {
            let far = dist(s.me, b.at).max(2.6);
            // (its edge is at the ball's rim as the blow lands, and it goes on through)
            let at = last + spin * (spin * (turn(last, angle(s.me, b.at), 1.0) - last)).max(0.0);
            keys.push((lands(b), at - spin * 1.25 / far, far, MID + 0.8));
            last = at + spin * 1.7 / far;
            keys.push((lands(b) + 0.16, last, far, MID + 0.9));
        }
        let (b, _, r, _) = keys[keys.len() - 1];
        // home: round behind the thrower, high over everybody, closer and closer
        keys.push((b + 0.45, last + spin * 1.5, lerp(r, 2.6, 0.5), MID + 2.6));
        keys.push((b + 0.9, last + spin * 4.2, 2.5, MID + 1.4));
        keys.push((b + 1.35, last + spin * 9.0, 2.0, MID + 1.0));
        keys.push((b + 1.8, last + spin * 14.2, 1.55, MID + 0.9));
        Swing {
            me: s.me,
            way,
            spin,
            touch,
            keys,
        }
    }

    /// When it has wound its thrower up.
    fn wound(&self) -> f64 {
        self.keys[self.keys.len() - 1].0
    }

    /// Where the sword is at the beat `b`.
    fn at(&self, b: f64) -> Sword {
        if b < LETS_GO {
            // two turns and a half overhead, faster and faster, and it points at its target as it is let go
            let u = seg(b, -3.55, LETS_GO);
            let a = self.way - self.spin * TAU * 2.5 * (1.0 - u.powf(1.8));
            return Sword {
                mid: polar(self.me, a, 0.75 + TIP - 0.35 * (1.0 - u)),
                points: a,
                h: MID + 1.0 + 1.4 * u * u,
            };
        }
        let let_go = dist(self.me, polar(self.me, self.way, 0.75 + 2.0 * TIP));
        if b < TAUT {
            let far = dist(self.me, self.touch);
            let u = seg(b, LETS_GO, 0.0);
            let tip = if b < 0.0 {
                lerp(let_go.min(far), far, u.powf(1.35))
            } else {
                lerp(far, self.keys[0].2 + TIP, eo(seg(b, 0.0, TAUT)))
            };
            return Sword {
                mid: polar(self.me, self.way, tip - TIP),
                points: self.way,
                h: MID + 1.0,
            };
        }
        let i = self.keys.iter().rposition(|k| k.0 <= b).unwrap_or(0);
        let p = self.keys[i];
        let q = self.keys[(i + 1).min(self.keys.len() - 1)];
        let u = if q.0 > p.0 { seg(b, p.0, q.0) } else { 0.0 };
        let (a, r) = (lerp(p.1, q.1, u), lerp(p.2, q.2, eio(u)));
        let home = seg(b, self.wound() - 0.9, self.wound());
        Sword {
            mid: polar(self.me, a, r),
            // (it drags behind its chain, and lies round the ball in the end)
            points: a + self.spin * lerp(-0.35 * seg(b, TAUT, TAUT + 0.3), 0.5 * PI, eio(home)),
            h: lerp(p.3, q.3, u),
        }
    }
}

fn hammer_throw(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let w = Swing::new(s, shot);
    let wound = w.wound();
    let gone = s.on(wound + 1.1, wound + 1.5);
    let hot = eio(s.on(-3.4, -1.2)) * (1.0 - s.on(wound, wound + 1.0));
    let drops = 1.0 - ei(s.on(-4.0, -3.6));
    let mut at = w.at(s.b.min(wound));
    at.h += 5.0 * drops;
    // it drops off at last, and is gone
    let falls = seg(s.b, wound + 0.12, wound + 0.5);
    if falls > 0.0 {
        let to = beside(s);
        let u = eo(falls);
        at.mid = (lerp(at.mid.0, to.0, u), lerp(at.mid.1, to.1, u));
        at.h = lerp(at.h, 0.3, ei(falls)) + bump(falls);
        at.points += 1.2 * w.spin * falls;
    }
    if gone < 1.0 {
        // the swoosh behind it
        let fast = seg(s.b, -3.2, -1.6) * (1.0 - s.on(wound - 0.3, wound));
        if fast > 0.05 && !(LETS_GO..TAUT + 0.2).contains(&s.b) {
            let back = 0.34;
            let n = 12;
            let pts: Vec<(P, f64)> = (0..=n)
                .map(|i| {
                    let u = f64::from(i) / f64::from(n);
                    let q = w.at(s.b - back * (1.0 - u));
                    (off(q.mid, q.points, 0.55, 0.0), 0.62 * fast * u.powf(0.7))
                })
                .collect();
            fx.band(at.h - 0.05, pts, HOT, 0.38, false, 0.75);
        }
        if (LETS_GO..TAUT).contains(&s.b) {
            fx.streaks(
                up(off(at.mid, at.points, -0.6, 0.0), at.h),
                at.points,
                4.2,
                0.55,
                GOLD,
                0.9,
            );
        }
        let pommel = off(at.mid, at.points, -POMMEL, 0.0);
        hangs(fx, s, &w, pommel, at.h - 0.1);
        sword(fx, at, 1.0 - gone, hot);
        fx.lit(up(at.mid, 2.0), GLOW, 0.9 * hot, 2.8);
        // sparks off its tip as it whirls
        if s.b < LETS_GO && fast > 0.1 {
            let new = drawing(s.t);
            for i in 0..3u64 {
                let q = w.at(s.b - 0.05 * i as f64);
                let from = off(q.mid, q.points, TIP, 0.0);
                fx.embers(
                    up(from, q.h),
                    Some(q.points + 0.5 * PI * w.spin),
                    0.03 + 0.03 * i as f64,
                    0.4,
                    3,
                    9.0,
                    GOLD,
                    new + i,
                );
            }
        }
    }
    // the chain snaps taut
    let taut = s.since(TAUT);
    if taut >= 0.0 {
        let q = w.at(TAUT);
        let far = dist(s.me, q.mid) - POMMEL;
        for i in 0..3 {
            let p = polar(s.me, angle(s.me, q.mid), lerp(2.0, far, f64::from(i) / 2.0));
            fx.star(up(p, MID + 0.9), 0.9, IRON_HI, taut, s.seed + i as u64);
        }
    }
    thrower(fx, s, &w);
    for b in s.blows.iter().filter(|b| b.landed()) {
        cut(fx, s, b, &w);
    }
}

/// A free place on the page beside the thrower, for the sword to drop on.
fn beside(s: &Strike) -> P {
    let mut best = (f64::MIN, s.me);
    for i in 0..12 {
        let p = polar(s.me, s.way + PI + f64::from(i) * TAU / 12.0, 2.9);
        let on = (1.0..s.page.0 - 1.0).contains(&p.0) && (1.0..s.page.1 - 1.0).contains(&p.1);
        let room = (s.foes.iter().chain(&s.mates))
            .filter(|b| b.ball != s.who)
            .map(|b| dist(b.at, p))
            .fold(5.0, f64::min);
        if on && room > best.0 {
            best = (room, p);
        }
    }
    best.1
}

/// What the throw does to its thrower: it leans out against the whirl, lifts off like a helicopter, comes down with a bump,
/// is yanked along by the chain, spun as it is wound up, and stands there tied up and dizzy until it bursts out of it.
fn thrower(fx: &mut Fx, s: &Strike, w: &Swing) {
    let wound = w.wound();
    let whirl = seg(s.b, -3.5, LETS_GO) * (1.0 - seg(s.b, LETS_GO, LETS_GO + 0.1));
    let q = w.at(s.b.min(LETS_GO));
    let away = angle(s.me, q.mid) + PI;
    let yank = fade(s.since(TAUT), 0.35);
    let spins = eio(seg(s.b, wound - 0.9, wound + 0.1));
    let dizzy = seg(s.b, wound, wound + 0.3) * (1.0 - s.on(wound + 1.0, wound + 1.2));
    let bursts = fade(s.since(wound + 1.1), 0.3);
    let drop = seg(s.b, LETS_GO, LETS_GO + 0.22);
    let lift = 1.5 * whirl.powi(4) * (1.0 - ei(drop))
        + if s.b > LETS_GO {
            1.5 * (1.0 - ei(drop)) * (1.0 - whirl)
        } else {
            0.0
        };
    let (wob, up_) = (0.26 * whirl, 0.16 * dizzy);
    let sway = polar((0.0, 0.0), away, wob);
    let yanked = polar((0.0, 0.0), w.way, 0.55 * yank);
    fx.pose(
        s.who,
        Pose {
            off: (
                sway.0 + yanked.0 + up_ * cos(s.t * 11.0),
                sway.1 + yanked.1 + up_ * sin(s.t * 11.0),
            ),
            lift: if s.b < TAUT { lift } else { 0.0 },
            squash: -0.24 * yank + 0.22 * bursts,
            way: if yank > 0.0 { w.way } else { 0.0 },
            size: 1.0 + 0.12 * bursts,
            roll: w.spin * (360.0 * spins + 16.0 * whirl * sin(s.t * 20.0)) * f64::from(u8::from(spins < 1.0))
                + 10.0 * dizzy * sin(s.t * 13.0),
            glow: 0.4 * whirl,
            ..Pose::REST
        },
    );
    thud(fx, s.me, 1.9, s.since(LETS_GO + 0.22), s.seed + 3);
    // trussed up: two turns of chain round it, and off with them
    let c = (s.me.0 + up_ * cos(s.t * 11.0), s.me.1 + up_ * sin(s.t * 11.0));
    if s.b < wound + 1.1 {
        for (i, y) in [0.52, -0.42].into_iter().enumerate() {
            let on = seg(s.b, wound - 0.75 + 0.4 * i as f64, wound - 0.45 + 0.4 * i as f64);
            if on > 0.0 {
                let x = (1.0f64 - y * y).sqrt() + 0.06;
                let line = curve(
                    (c.0 - x, c.1 + y - 0.16),
                    (c.0, c.1 + y + 0.30),
                    (c.0 + x, c.1 + y - 0.16),
                    8,
                );
                let n = 1 + ((line.len() - 1) as f64 * on).round() as usize;
                chain(fx, MID + 0.3 + 0.05 * i as f64, &line[..n.min(line.len())], 0.72);
            }
        }
        // a bonk on the head, and little stars go round it
        fx.star(up((c.0, c.1 - 1.15), MID + 1.2), 1.3, GOLD, s.since(wound), s.seed + 9);
        if dizzy > 0.0 {
            for i in 0..3 {
                let an = s.t * 6.0 + f64::from(i) * TAU / 3.0;
                let p = (c.0 + 1.0 * cos(an), c.1 - 1.35 + 0.32 * sin(an));
                let mut t = Tool::new(Place::facing(up(p, MID + 1.0 + 0.3 * sin(an)), 0.0));
                t.slab(&star5(0.27 * dizzy), GOLD).flat();
                fx.tool(t);
            }
        }
    } else {
        fx.chips(
            up(c, MID + 0.5),
            None,
            s.since(wound + 1.1),
            0.7,
            12,
            8.0,
            IRON,
            s.seed + 12,
        );
    }
}

/// The points of a small star `r` out.
fn star5(r: f64) -> Vec<P> {
    (0..10)
        .map(|i| {
            polar(
                (0.0, 0.0),
                PI / 2.0 + f64::from(i) * PI / 5.0,
                if i % 2 == 0 { r } else { 0.45 * r },
            )
        })
        .collect()
}

/// The chain from the thrower to the sword's `pommel`: short as it whirls, straight as it flies, bent as it sweeps.
fn hangs(fx: &mut Fx, s: &Strike, w: &Swing, pommel: P, h: f64) {
    if s.b > w.wound() + 0.12 {
        return;
    }
    let a = angle(s.me, pommel);
    let long = dist(s.me, pommel);
    if long < 1.3 {
        return;
    }
    let from = polar(s.me, a, 0.96);
    let sweeps = s.on(TAUT + 0.1, TAUT + 0.5);
    let slack = if s.b < 0.0 && s.b > LETS_GO {
        0.12 * sin(s.t * 40.0)
    } else {
        0.0
    };
    let shiver = 0.35 * ring(s.since(TAUT), 9.0, 0.22);
    let mid = off(
        polar(s.me, a, 0.5 * long),
        a,
        0.0,
        -w.spin * 0.16 * long * sweeps + slack + shiver,
    );
    chain(fx, h, &curve(from, mid, pommel, 18), 1.0);
}

/// An iron chain through `pts` at the height `h`: links lying flat and standing on edge by turns, `k` their size.
fn chain(fx: &mut Fx, h: f64, pts: &[P], k: f64) {
    if pts.len() < 2 {
        return;
    }
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let gap = 0.36 * k;
    let n = (long / gap).floor() as u64;
    let mut t = Tool::new(Place::page(h));
    for odd in [1, 0] {
        for i in (odd..=n).step_by(2) {
            let (c, a) = along_path(pts, (i as f64 + 0.5) * gap / long.max(gap));
            let (p, q) = (off(c, a, -0.17 * k, 0.0), off(c, a, 0.17 * k, 0.0));
            if odd == 1 {
                t.taper(
                    &[off(p, a, -0.1 * k, 0.0), off(q, a, 0.1 * k, 0.0)],
                    0.085 * k,
                    0.085 * k,
                    IRON_HI,
                );
            } else {
                t.taper(&[p, q], 0.21 * k, 0.21 * k, IRON).metal();
                t.taper(
                    &[off(p, a, 0.02, 0.0), off(q, a, -0.02, 0.0)],
                    0.085 * k,
                    0.085 * k,
                    IRON_LO,
                )
                .flat();
            }
        }
    }
    fx.tool(t);
}

/// The sword at `at`, `k` of its size, as hot as `hot` says (0 cold iron, 1 out of the forge).
fn sword(fx: &mut Fx, at: Sword, k: f64, hot: f64) {
    let mut t = Tool::new(Place::along(up(at.mid, at.h), at.points).scaled(k, k));
    let blade = |w: f64, x0: f64, x1: f64| {
        [
            (x0, -w),
            (x0, w),
            (x1 - 0.5, 0.86 * w),
            (x1, 0.0),
            (x1 - 0.5, -0.86 * w),
        ]
    };
    t.slab(&blade(0.40, -0.55, TIP), mix(IRON_HI, EMBER, hot));
    t.slab(&blade(0.29, -0.5, TIP - 0.16), mix(IRON_HI, HOT, hot)).flat();
    t.slab(&blade(0.15, -0.5, TIP - 0.42), mix(IRON, GOLD, hot)).flat();
    t.slab(&blade(0.06, -0.5, TIP - 0.6), mix(IRON_LO, PALE, hot)).flat();
    t.rod((-0.7, 0.0), (-1.4, 0.0), 0.15, hex(0x6b3a22));
    for x in [-0.86, -1.06, -1.26] {
        t.rod((x, -0.12), (x - 0.06, 0.12), 0.04, GOLD).flat();
    }
    t.taper(&[(-0.62, -0.78), (-0.56, 0.0), (-0.62, 0.78)], 0.16, 0.16, IRON)
        .metal();
    t.dot((-0.62, -0.82), 0.2, GOLD)
        .metal()
        .dot((-0.62, 0.82), 0.2, GOLD)
        .metal();
    t.dot((-1.5, 0.0), 0.24, IRON)
        .metal()
        .dot((-1.5, 0.0), 0.1, IRON_LO)
        .flat();
    fx.tool(t);
}

/// What the sword does to a ball: a white slash right across it, and the cut glows in the glass until it has cooled.
fn cut(fx: &mut Fx, s: &Strike, b: &Blow, w: &Swing) {
    if b.shielded {
        return;
    }
    let first = b.slot == 0;
    let an = if first {
        w.way
    } else {
        angle(s.me, b.at) + 0.5 * PI * w.spin
    } + if first { 0.0 } else { 0.25 };
    let at = jolt(b, 1.0).off;
    let c = (b.at.0 + at.0, b.at.1 + at.1);
    let u = b.age / 0.2;
    // (while the picture stands still the blade has not gone through)
    if u > 0.0 && u < 1.0 {
        let long = 2.5 * eo(1.6 * u);
        let pts: Vec<(P, f64)> = (0..=10)
            .map(|i| {
                let x = f64::from(i) / 5.0 - 1.0;
                (off(c, an, long * x, 0.0), 0.2 * (1.0 - x * x) * (1.0 - u * u))
            })
            .collect();
        fx.band(MID + 1.6, pts, GOLD, 0.6, true, 1.0);
    }
    fx.embers(
        up(c, 1.9),
        Some(an),
        b.age,
        0.7,
        14,
        13.0,
        GOLD,
        s.seed + 40 + b.i as u64,
    );
    if is_gone(s, b.ball) {
        return;
    }
    let cools = seg(b.age / s.beat, 0.0, 2.4);
    let through = seg(b.age, 0.02, 0.10);
    if cools < 1.0 && through > 0.0 {
        let col = if cools < 0.35 {
            mix(PALE, HOT, cools / 0.35)
        } else {
            mix(HOT, hex(0x5a2a1c), seg(cools, 0.35, 0.8))
        };
        let wide = 0.10 * (1.0 - ei(cools));
        let pts: Vec<(P, f64)> = (0..=12)
            .map(|i| {
                let x = (f64::from(i) / 12.0 * through - 0.5) * 1.88;
                (off(c, an, x, 0.05 * x * x), wide * (1.0 - 0.75 * x * x))
            })
            .collect();
        fx.band(MID + 0.05, pts, col, 0.0, true, 1.0);
    }
}

// ---- VALKYRIE RIDE: black notes in winged helmets, on burning horses

/// How big a horse is, and how far before its middle the tip of its rider's lance is.
const RIDES: f64 = 1.2;
const LANCE: f64 = 2.75 * RIDES;
/// How fast a rider gallops, balls a beat, and how long before its hit it sets off at the most, beats.
const GALLOP: f64 = 7.5;
const SETS_OFF: f64 = 1.15;
/// How far it comes on past where its lance strikes to stamp on what it struck.
const COMES_ON: f64 = LANCE - 0.95;

/// One rider: every shot on the same ball is its own: the lance, and then its horse's hooves. It keeps to a line from before
/// the shooter through the ball it rides down and on off the page.
struct Lane {
    /// Which of the turn's shots it is there for, by when they land (beats from the one).
    lands: Vec<f64>,
    on: On,
    /// The ball's middle, or where it finds none.
    aims: P,
    from: P,
    way: f64,
    /// Where its horse's middle is as its lance touches.
    meets: f64,
    /// How long before that it set off, beats.
    lasts: f64,
    seed: u64,
}

impl Lane {
    /// Where along it the horse's middle is at the beat `b`.
    fn ran(&self, b: f64) -> f64 {
        let (first, last) = (self.lands[0], self.lands[self.lands.len() - 1]);
        let fast = (1.2 * GALLOP).max(self.meets / self.lasts);
        if b <= first {
            let u = seg(b, first - self.lasts, first);
            self.meets * lerp(u, u * u, 0.4)
        } else if last > first {
            self.meets + COMES_ON * eo(seg(b, first, first + 0.3)) + fast * (b - last - 0.12).max(0.0)
        } else {
            self.meets + fast * (b - first)
        }
    }
}

/// The riders, each on its line, in the order in which they strike.
fn riders(s: &Strike) -> Vec<Lane> {
    let ahead = angle(s.me, s.to);
    let mut out: Vec<Lane> = vec![];
    for shot in &s.shots {
        let touch = shot.at(1.0).0;
        let lands = s.b - shot.age / s.beat;
        let struck = s
            .blows
            .iter()
            .find(|b| (b.age - shot.age).abs() < 0.05 && !b.above)
            .map(|b| b.at);
        let aims = struck.unwrap_or(touch);
        if let Some(l) = out.iter_mut().find(|l| dist(l.aims, aims) < 1.6) {
            l.lands.push(lands);
            continue;
        }
        out.push(Lane {
            lands: vec![lands],
            on: shot.on,
            aims,
            from: s.me,
            way: 0.0,
            meets: 0.6,
            lasts: 0.45,
            seed: s.seed + 31 * shot.i as u64,
        });
    }
    // (they stand side by side before the shooter, in the order their balls stand)
    let across = |q: P| (q.1 - s.me.1) * cos(ahead) - (q.0 - s.me.0) * sin(ahead);
    let places: Vec<f64> = out.iter().map(|l| across(l.aims)).collect();
    let mid = 0.5 * (out.len() as f64 - 1.0);
    for (i, l) in out.iter_mut().enumerate() {
        l.lands.sort_by(f64::total_cmp);
        let rank = (places.iter().enumerate())
            .filter(|&(j, p)| (*p, j) < (places[i], i))
            .count() as f64;
        l.from = off(
            s.me,
            ahead,
            2.6f64.min(0.35 * dist(s.me, l.aims)),
            3.7 * (rank - mid) + 0.4,
        );
        l.way = angle(l.from, l.aims);
        let rim = if l.on == On::Ball || l.on == On::Dome { 1.0 } else { 0.0 };
        l.meets = (dist(l.from, l.aims) - rim - LANCE).max(0.6);
        l.lasts = (l.meets / GALLOP).clamp(0.45, SETS_OFF);
    }
    out
}

fn valkyries(fx: &mut Fx, s: &Strike) {
    let all = riders(s);
    herald(fx, s, all.len());
    for (n, l) in all.iter().enumerate() {
        let first = l.lands[0];
        let last = l.lands[l.lands.len() - 1];
        // its lane lights up on the paper, arrows running along it
        let comes = -3.5 + 0.5 * n as f64;
        let lit = s.on(comes, comes + 0.4) * (1.0 - seg(s.b, first, first + 0.8));
        if lit > 0.0 && s.b < first - 0.05 {
            for i in 0..9 {
                let x = (f64::from(i) + (s.t * 2.2).fract()) * 1.05 - 0.8;
                let near = seg(x, 0.0, 1.2) * (1.0 - seg(x, l.meets + LANCE - 1.0, l.meets + LANCE - 0.2));
                let on = lit * near * seg(12.0 * s.on(comes, comes + 0.5) - x, 0.0, 1.5);
                if on > 0.05 {
                    let p = off(l.from, l.way, x, 0.0);
                    let c = |x: f64, y: f64| off(p, l.way, x, y);
                    let arrow = [
                        c(0.34, 0.0),
                        c(-0.08, 0.5),
                        c(-0.34, 0.5),
                        c(0.08, 0.0),
                        c(-0.34, -0.5),
                        c(-0.08, -0.5),
                    ];
                    fx.paper().poly(&arrow, HOT, 0.85 * on);
                    fx.light().poly(&arrow, EMBER, 0.5 * on);
                }
            }
        }
        let shown = pop(s.on(comes + 0.1, comes + 0.45));
        if shown <= 0.0 {
            continue;
        }
        // it rears up out of a burst of fire, paws the air, and is off
        let x = l.ran(s.b);
        let end = if cos(l.way) >= 0.0 { s.page.0 + 3.2 } else { -3.2 };
        let p = off(l.from, l.way, x, 0.0);
        if (p.0 - end) * cos(l.way).signum() > 0.0 {
            continue;
        }
        let burst = s.since(comes + 0.1);
        blaze(
            fx,
            up(off(l.from, l.way, -0.2, 0.0), LOW),
            2.3 * fade(burst, 0.5),
            &FORGE,
            l.seed,
            s.t,
        );
        // over the ball in one jump
        let goes = if last > first {
            l.meets + COMES_ON + 0.2
        } else {
            l.meets + 0.5
        };
        let over = seg(x, goes, l.meets + LANCE + 3.9);
        let jump = if l.on == On::Ball || l.on == On::Dome {
            bump(over)
        } else {
            0.35 * bump(over)
        };
        let c = (p.0, p.1 - 0.45 - 2.7 * jump);
        let gallops = (s.t / s.beat * 4.0).floor() as i64 + n as i64;
        let stamps = s.b > first + 0.04 && s.b < last + 0.12;
        let pose = if s.b < first - l.lasts {
            Gait::Rears((s.t / s.beat * 2.0 + 0.5 * n as f64).fract())
        } else if stamps {
            // up on its hind legs, and down with both hooves on each of the later hits
            let down = (l.lands[1..].iter())
                .map(|&t| {
                    if s.b <= t {
                        let u = seg(s.b, t - 0.2, t);
                        u * u
                    } else {
                        1.0 - seg(s.b, t + 0.06, t + 0.22)
                    }
                })
                .fold(0.0, f64::max);
            Gait::Stamps(down)
        } else if over > 0.0 && over < 1.0 {
            Gait::Runs(2)
        } else {
            Gait::Runs(gallops.rem_euclid(4) as usize)
        };
        let nod = if over > 0.0 && over < 1.0 {
            0.45 * cos(PI * over)
        } else {
            0.0
        };
        // (it gallops past every ball behind it, and only stamps on its own and leaps over it)
        let h = if jump > 0.02 {
            MID + 0.4 + 0.8 * jump
        } else if stamps {
            MID + 0.3
        } else {
            LOW
        } + 0.02 * n as f64;
        horse(fx, up(c, h), l.way, nod, RIDES * shown, pose, s.t, l.seed);
        // dust where its hooves strike
        if s.b > first - l.lasts && jump < 0.1 && !stamps {
            let back = off(p, l.way, -2.0, 0.0);
            for i in 0..3u64 {
                let u = (s.t * 3.0 + i as f64 / 3.0).fract();
                let q = off(back, l.way, -1.5 * u, 0.3 * rnd2(l.seed + drawing(s.t), i));
                smoke(fx, up((q.0, q.1 + 0.85 - 0.5 * u), 0.8), 0.55, REEK, u, l.seed + i);
            }
        }
        if l.on == On::Page || l.on == On::Note {
            fx.star(
                up(off(l.from, l.way, l.meets + LANCE, 0.0), LOW),
                1.8,
                PALE,
                s.since(first),
                l.seed,
            );
        }
        // whoever it rode down is gone: one of its shoes comes down on the bare mat, rings, and lies there for luck
        if s.blows
            .iter()
            .any(|b| b.popped && b.landed() && dist(b.at, l.aims) < 0.6)
        {
            let falls = s.on(first + 0.6, first + 1.25);
            let rings = 0.35 * ring(s.since(first + 1.25), 4.0, 0.4) * f64::from(falls >= 1.0);
            let k = 1.0 - s.on(3.3, 3.6);
            if falls > 0.0 && k > 0.0 {
                let mut t = Tool::new(
                    Place::facing(up(l.aims, 0.6 + 5.0 * bump(0.5 + 0.5 * falls)), 9.0 * (1.0 - falls))
                        .scaled(1.0 - rings.abs(), 1.0),
                );
                iron_shoe(&mut t, 0.85 * k, k, 0.0);
                fx.tool(t);
                fx.dust(l.aims, 1.2, s.on(first + 1.25, first + 1.9), l.seed + 9);
            }
        }
    }
    for b in s.blows.iter().filter(|b| b.landed()) {
        trampled(fx, s, b);
    }
}

/// A horseshoe on `t`'s own page, `r` out, its two ends to the right: iron, or as hot as `hot` says.
fn iron_shoe(t: &mut Tool, r: f64, k: f64, hot: f64) {
    if r < 0.1 {
        return;
    }
    let line = |r: f64| -> Vec<P> {
        (0..=16)
            .map(|i| {
                let a = 0.62 + (TAU - 1.24) * f64::from(i) / 16.0;
                (1.12 * r * cos(a) + 0.12 * r, r * sin(a))
            })
            .collect()
    };
    let w = 0.3 * r;
    let ends = line(r);
    for e in [ends[0], ends[16]] {
        t.dot(e, 1.12 * w, mix(IRON_HI, HOT, hot));
    }
    t.taper(&ends, w, w, mix(IRON_HI, HOT, hot));
    t.taper(&line(r), 0.62 * w, 0.62 * w, mix(hex(0x8d889a), GOLD, hot))
        .flat();
    t.taper(&line(0.985 * r), 0.26 * w, 0.26 * w, mix(IRON, PALE, hot))
        .flat();
    for i in [3usize, 5, 7, 9, 11, 13] {
        t.dot(line(r)[i], 0.24 * w * k.min(1.0), mix(IRON_LO, EMBER, hot))
            .flat();
    }
}

/// The shooter blows the call: its bell up, a gust of sound with every rider that comes.
fn herald(fx: &mut Fx, s: &Strike, riders: usize) {
    let ahead = angle(s.me, s.to);
    let out = pop(s.on(-4.0, -3.65)) * (1.0 - ei(s.on(0.2, 0.7)));
    let calls = (0..riders.clamp(1, 4))
        .map(|i| fade(s.since(-3.5 + 0.5 * i as f64), 0.3))
        .fold(0.0, f64::max);
    if out > 0.05 {
        let x1 = (0.9 + 1.1 * out + 0.2 * calls) * out.min(1.0);
        // (under the riders, so that the one in the middle is seen whole)
        let mut t = Tool::new(Place::along(up(s.me, LOW - 0.05), ahead));
        t.bell(0.35, x1, 0.24, (0.95 + 0.15 * calls) * out, 0.75, hex(0xd9912f));
        t.bar(x1 - 0.8, -0.44 * out, x1 - 0.66, 0.44 * out, PALE).metal();
        fx.tool(t);
        for i in 0..riders.clamp(1, 4) {
            let u = s.on(-3.5 + 0.5 * i as f64, -2.9 + 0.5 * i as f64);
            fx.blast(up(polar(s.me, ahead, x1), MID + 0.3), ahead, 2.4, 0.5, GOLD, u, 2);
        }
    }
    fx.pose(
        s.who,
        Pose {
            squash: 0.12 * calls,
            way: ahead,
            off: polar((0.0, 0.0), ahead, -0.14 * calls),
            glow: 0.5 * calls,
            ..Pose::REST
        },
    );
}

/// How a horse moves: rearing on the spot (`u` its pawing), or one of the four drawings of its gallop.
#[derive(Clone, Copy)]
enum Gait {
    Rears(f64),
    Runs(usize),
    /// On its hind legs over whom it struck (0), and down on him with both fore hooves (1).
    Stamps(f64),
}

/// A burning horse seen from the side with its rider, its middle at `at`, going toward `way`, its nose up by `nod`.
#[allow(clippy::too_many_arguments)] // a horse's own numbers
fn horse(fx: &mut Fx, at: bf_picture::page::strike::P3, way: f64, nod: f64, k: f64, gait: Gait, t: f64, seed: u64) {
    // (steep ways are run a little flatter than they are, so that it stays a horse seen from the side)
    let level = if cos(way) >= 0.0 { 0.0 } else { PI };
    let up_ = if cos(way) >= 0.0 { -1.0 } else { 1.0 };
    let (pitch, bob) = match gait {
        Gait::Rears(u) => (0.62 + 0.06 * sin(u * TAU), 0.35),
        Gait::Runs(i) => ([-0.07, 0.14, 0.04, -0.12][i], [0.0, 0.1, 0.24, 0.08][i]),
        Gait::Stamps(u) => (lerp(0.7, 0.02, u), lerp(0.45, 0.15, u)),
    };
    let place = Place::along(
        (at.0, at.1 - bob * k, at.2),
        turn(level, way, 0.65) + up_ * (pitch + nod),
    )
    .scaled(k, k);
    let mut o = Tool::new(place);
    // hip, knee and hoof of its legs: near fore, near hind, far fore, far hind
    let legs: [[P; 2]; 4] = match gait {
        Gait::Rears(u) => {
            let paw = 0.3 * sin(u * TAU);
            [
                [(1.25, -0.25 + paw), (1.15, -0.95 + paw)],
                [(-0.75, -0.75), (-0.35, -1.45)],
                [(1.2, -0.1 - paw), (1.45, -0.7 - paw)],
                [(-1.0, -0.7), (-0.8, -1.5)],
            ]
        }
        Gait::Runs(0) => [
            [(0.85, -0.6), (0.3, -0.95)],
            [(-0.6, -0.65), (0.0, -1.05)],
            [(0.6, -0.65), (0.05, -0.85)],
            [(-0.8, -0.6), (-0.3, -1.1)],
        ],
        Gait::Runs(1) => [
            [(1.15, -0.2), (0.95, -0.85)],
            [(-1.05, -0.6), (-1.5, -1.15)],
            [(0.95, -0.4), (0.6, -0.95)],
            [(-0.85, -0.75), (-1.15, -1.35)],
        ],
        Gait::Runs(2) => [
            [(1.25, -0.2), (1.95, -0.4)],
            [(-1.25, -0.3), (-1.95, -0.5)],
            [(1.1, -0.45), (1.65, -0.85)],
            [(-1.05, -0.55), (-1.65, -0.95)],
        ],
        Gait::Stamps(u) => [
            [(1.4, lerp(0.1, -0.35, u)), (lerp(1.75, 1.6, u), lerp(-0.4, -0.95, u))],
            [(-0.85, -0.7), (-0.6, -1.4)],
            [(1.3, lerp(0.25, -0.4, u)), (lerp(1.95, 1.35, u), lerp(-0.1, -1.05, u))],
            [(-1.05, -0.65), (-0.95, -1.4)],
        ],
        Gait::Runs(_) => [
            [(1.1, -0.6), (1.4, -1.25)],
            [(-0.9, -0.6), (-1.1, -1.1)],
            [(0.9, -0.7), (0.95, -1.35)],
            [(-0.7, -0.7), (-0.55, -1.1)],
        ],
    };
    let hips: [P; 4] = [(0.62, -0.1), (-0.72, -0.1), (0.5, -0.1), (-0.6, -0.1)];
    let leg = |o: &mut Tool, i: usize, col: Col| {
        o.taper(&[hips[i], legs[i][0]], 0.24 * k, 0.14 * k, col);
        o.taper(&[legs[i][0], legs[i][1]], 0.13 * k, 0.10 * k, col);
        o.dot(legs[i][1], 0.18 * k, hex(0x33262e));
    };
    let new = drawing(t);
    leg(&mut o, 2, COAT_LO);
    leg(&mut o, 3, COAT_LO);
    // its tail, its body, its neck and head
    lick(&mut o, (-1.12, 0.12), 1.5, -1.05 + 0.15 * rnd2(seed + new, 1), &FORGE);
    leg(&mut o, 0, COAT);
    leg(&mut o, 1, COAT);
    o.taper(
        &smooth(&[(-0.82, 0.08), (-0.2, -0.02), (0.55, 0.1)], 4),
        0.5 * k,
        0.46 * k,
        COAT,
    );
    o.taper(
        &smooth(&[(0.6, 0.2), (1.0, 0.66), (1.2, 1.12)], 4),
        0.42 * k,
        0.26 * k,
        COAT,
    );
    for i in 0..4u64 {
        let u = i as f64 / 3.0;
        let c = (lerp(0.62, 1.12, u), lerp(0.62, 1.38, u));
        lick(
            &mut o,
            c,
            0.72 + 0.12 * rnd(seed + new, 20 + i),
            -1.0 + 0.2 * rnd2(seed + new, 30 + i),
            &FORGE[..3],
        );
    }
    o.taper(&[(1.16, 1.18), (1.55, 1.02), (1.92, 0.74)], 0.29 * k, 0.17 * k, COAT);
    o.slab(&[(1.02, 1.35), (1.1, 1.72), (1.28, 1.36)], COAT);
    o.dot((1.42, 1.16), 0.085 * k, INK).flat();
    o.dot((1.86, 0.78), 0.05 * k, hex(0x7a5a60)).flat();
    o.rod((1.3, 0.92), (1.62, 1.22), 0.05 * k, hex(0xc23a2a)).flat();
    rider(&mut o, k, t, seed);
    fx.tool(o);
    fx.lit((at.0, at.1, 2.4), GLOW, 0.8, 2.6);
}

/// A horse's coat: white, and its far side.
const COAT: Col = hex(0xfbf6f0);
const COAT_LO: Col = hex(0xb4acc2);

/// The rider: a suit of silver with a shut helmet, a slit to look out of and two great wings, two gold braids out of it
/// behind, its lance couched.
fn rider(o: &mut Tool, k: f64, t: f64, seed: u64) {
    let wave = |i: f64| 0.13 * sin(t * 17.0 - 1.6 * i + (seed % 5) as f64);
    let steel = hex(0xe6ebf5);
    // the braids, fat and tied with red
    for (y, far) in [(1.36, 0.1), (1.05, 0.0)] {
        let pts = [
            (-0.3, y),
            (-0.8, y + 0.10 + wave(1.0)),
            (-1.25, y + wave(2.0)),
            (-1.65 - far, y + 0.12 + wave(3.0)),
        ];
        o.taper(&smooth(&pts, 3), 0.17 * k, 0.12 * k, hex(0xffd75e));
        o.dot(pts[3], 0.15 * k, hex(0xd23a2a));
    }
    // its breastplate, and a leg down the horse's side
    o.taper(&[(-0.02, 0.25), (0.28, -0.35)], 0.2 * k, 0.15 * k, steel)
        .metal();
    o.taper(&[(-0.05, 0.45), (0.02, 1.0)], 0.36 * k, 0.42 * k, steel)
        .metal();
    o.rod((-0.2, 0.62), (0.3, 0.55), 0.06 * k, GOLD).flat();
    // the lance, and its guard over the hand that is not there
    o.rod((-0.9, 0.62), (2.4, 0.92), 0.09 * k, hex(0xf0cf9a));
    o.taper(&[(0.5, 0.73), (0.88, 0.77)], 0.34 * k, 0.12 * k, IRON_HI)
        .metal();
    o.slab(&[(2.18, 0.68), (2.78, 0.96), (2.16, 1.14)], steel).metal();
    // the helmet: round, shut, a gold band and a dark slit
    o.oval((0.06, 1.62), 0.56, 0.6, steel).metal();
    o.slab(
        &[(0.12, 1.28), (0.66, 1.34), (0.74, 1.62), (0.6, 1.78), (0.12, 1.78)],
        hex(0xc3cad9),
    );
    o.bar(0.2, 1.6, 0.74, 1.72, INK).flat();
    for x in [0.3, 0.46, 0.6] {
        o.dot((x, 1.46), 0.045 * k, INK).flat();
    }
    o.rod((-0.47, 1.8), (0.6, 1.84), 0.075 * k, GOLD).metal();
    o.dot((0.06, 2.26), 0.13 * k, GOLD).metal();
    // a wing on it
    o.slab(
        &[
            (0.1, 1.72),
            (0.12, 2.16),
            (-0.14, 3.05),
            (-0.42, 2.6),
            (-0.78, 2.84),
            (-0.82, 2.38),
            (-1.2, 2.4),
            (-0.6, 1.78),
        ],
        WHITE,
    );
    for (p, q) in [
        ((-0.1, 2.0), (-0.2, 2.7)),
        ((-0.3, 1.95), (-0.66, 2.55)),
        ((-0.42, 1.88), (-0.95, 2.25)),
    ] {
        o.rod(p, q, 0.035 * k, hex(0xaab4cc)).flat();
    }
}

/// A ball that was ridden down: hit by the lance, then hoof by hoof pressed into the page; two horseshoes stay on its
/// glass until its turn is over.
fn trampled(fx: &mut Fx, s: &Strike, b: &Blow) {
    let hooves = [0.10, 0.22, 0.34];
    fx.chips(
        up(b.at, 1.9),
        Some(b.way),
        b.age,
        0.7,
        7,
        9.0,
        WHITE,
        s.seed + 66 + b.i as u64,
    );
    if b.shielded || is_gone(s, b.ball) {
        return;
    }
    let pressed = hooves
        .map(|h| fade(b.age - h * s.beat, 0.12))
        .into_iter()
        .fold(0.0, f64::max);
    fx.pose(
        b.ball,
        Pose {
            size: 1.0 - 0.18 * pressed,
            ..Pose::REST
        },
    );
    let at = jolt(b, 1.0).off;
    let left = 1.0 - s.on(3.0, 3.6);
    for (i, (x, y, turned)) in [(-0.42, -0.34, -0.5), (0.36, 0.4, 0.35)].into_iter().enumerate() {
        let age = b.age - hooves[i] * s.beat;
        if age > 0.0 && left > 0.0 {
            let c = (b.at.0 + at.0 + x, b.at.1 + at.1 + y);
            let glows = fade(age, 1.2);
            let pts: Vec<(P, f64)> = shoe(c, 0.33, turned).into_iter().map(|p| (p, 0.085 * left)).collect();
            fx.band(MID + 0.05, pts, mix(hex(0x3a1a14), HOT, glows), 0.0, true, 1.0);
        }
    }
}

/// A horseshoe round `c`, `r` out, its open end turned by `turned` from straight down.
fn shoe(c: P, r: f64, turned: f64) -> Vec<P> {
    (0..=10)
        .map(|i| {
            let a = PI / 2.0 + turned + 0.62 + (TAU - 1.24) * f64::from(i) / 10.0;
            let r = r * (1.0 + 0.14 * sin(a - turned).max(0.0));
            polar(c, a, r)
        })
        .collect()
}

/// What VALKYRIE RIDE leaves: every rider's hoofprints, burnt into the page all along its lane.
fn hoofprints(fx: &mut Fx, s: &Strike) {
    for l in riders(s) {
        let x = l.ran(s.b) - 1.0;
        let end = l.meets + LANCE;
        let mut pen = fx.paper();
        for i in 0..14 {
            let at = 0.6 + 1.1 * f64::from(i);
            if at > x || at > end - 1.3 {
                break;
            }
            let c = off(l.from, l.way, at, if i % 2 == 0 { 0.4 } else { -0.4 });
            let heat = 1.0 - seg(s.b - l.lands[0], 0.0, 3.5);
            let pts = shoe(c, 0.33, l.way + PI / 2.0);
            pen.stroke(&pts, 0.25, 0.25, hex(0xa9713c), 0.45);
            pen.stroke(&pts, 0.15, 0.15, mix(hex(0x3a2015), HOT, heat), 0.9);
        }
    }
}

// ---- SHIELD CHARGE: four painted shields, one bulldozer

/// When the wall is locked, when it goes, beats from the one; how far the heap before it reaches as it arrives.
const LOCKS: f64 = -1.4;
const CHARGES: f64 = -1.0;
const HEAP: f64 = 2.3;
/// Where in the wall each of its four shields stands, across its way, and how big one is.
const RANKS: [f64; 4] = [-1.86, -0.62, 0.62, 1.86];
const SHIELD_R: f64 = 1.12;

/// The wall's middle and way at the beat `b`.
fn wall_at(s: &Strike, shot: &Shot, b: f64) -> (P, f64) {
    let touch = shot.at(1.0).0;
    let way = angle(s.me, touch);
    let far = dist(s.me, touch) - HEAP;
    let start = 2.5f64.min(0.6 * far);
    let u = seg(b, CHARGES, 0.0);
    let past = 0.9 * eo(seg(b, 0.0, 0.3));
    (polar(s.me, way, lerp(start, far, 0.35 * u + 0.65 * u * u) + past), way)
}

fn shield_charge(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (at, way) = wall_at(s, shot, s.b);
    let locked = eio(s.on(LOCKS - 0.35, LOCKS));
    let apart = s.b > 0.45;
    if s.b < 0.0 {
        ploughed(fx, s);
    }
    if s.b > CHARGES && s.b < 0.45 {
        heap(fx, s, shot, at, way);
        fx.streaks(
            up(off(at, way, -1.4, 0.0), 1.2),
            way,
            3.4,
            2.2,
            WHITE,
            0.8 * (1.0 - s.on(0.0, 0.2)),
        );
        for i in 0..6u64 {
            let u = (s.t * 2.6 + i as f64 / 6.0).fract();
            let p = off(at, way, -0.6 - 1.4 * u, 2.4 * rnd2(s.seed + drawing(s.t) / 3, 20 + i));
            smoke(fx, up(p, 0.8), 0.8, hex(0xd9c7a8), u, s.seed + i);
        }
    }
    if !apart {
        let shake = 0.35 * ring(s.since(LOCKS), 9.0, 0.25);
        let order: [usize; 4] = [0, 3, 1, 2];
        for i in order {
            // one comes up a beat, and joins the others going round the shooter
            let comes = -4.0 + 0.6 * i as f64;
            let shown = pop(s.on(comes, comes + 0.35));
            if shown <= 0.0 {
                continue;
            }
            let round = way + PI + TAU * i as f64 / 4.0 + 2.2 * (s.b + 4.0);
            let circles = polar(s.me, round, 2.0);
            let stands = off(at, way, 0.12 * (i % 2) as f64, RANKS[i] + shake * RANKS[i].signum());
            let c = (lerp(circles.0, stands.0, locked), lerp(circles.1, stands.1, locked));
            let hop = 1.6 * fade(s.since(comes), 0.4);
            let place = Place::facing(
                up(c, MID + 0.5 + hop + 0.06 * i as f64),
                turn(0.0, way, locked) + (1.0 - locked) * (s.t * 3.0 + i as f64),
            );
            let lean = lerp(1.0, 0.66, locked);
            shield(fx, place.scaled(shown * lean, shown), i, 0.35 + 0.65 * locked, true);
        }
        fx.star(
            up(off(at, way, 0.7, 0.0), MID + 0.9),
            1.9,
            GOLD,
            s.since(LOCKS),
            s.seed + 3,
        );
    } else {
        coins(fx, s, shot);
    }
    fx.star(up(off(at, way, HEAP, 0.0), LOW), 5.0, GOLD, s.age, s.seed + 8);
    // the shooter pushes from behind
    let pushes = s.on(CHARGES - 0.1, CHARGES + 0.2) * (1.0 - s.on(0.6, 1.4));
    let counts = [-4.0, -3.4, -2.8, -2.2]
        .map(|b| fade(s.since(b), 0.25))
        .into_iter()
        .fold(0.0, f64::max);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, 0.45 * pushes),
            squash: -0.16 * fade(s.since(LOCKS), 0.25) + 0.10 * counts,
            size: 1.0 + 0.05 * counts,
            way,
            ..Pose::REST
        },
    );
    // (what rings in the ball later in the bar is not the wall's)
    let rammed = |b: &&Blow| b.slot == 0 && b.landed() && !b.shielded;
    for b in s.blows.iter().filter(rammed).filter(|b| !is_gone(s, b.ball)) {
        // flat against the wall, then it peels off with a boss's print on its glass
        let flat = 1.0 - eio(seg(b.age / s.beat, 0.35, 0.7));
        fx.pose(
            b.ball,
            Pose {
                squash: -0.34 * flat,
                way,
                off: polar((0.0, 0.0), way, 0.35 * flat),
                ..Pose::REST
            },
        );
        let left = 1.0 - s.on(3.0, 3.5);
        if s.b > 0.7 && left > 0.0 {
            let c = off(b.at, way, -0.42, 0.0);
            let pts: Vec<(P, f64)> = (0..=16)
                .map(|i| (polar(c, f64::from(i) * TAU / 16.0, 0.36), 0.07 * left))
                .collect();
            fx.band(
                MID + 0.05,
                pts,
                mix(hex(0x4a2418), HOT, fade(b.age, 1.4)),
                0.0,
                true,
                1.0,
            );
        }
    }
}

/// One round shield on its own page at `place`: painted planks, an iron rim with rivets, a boss that glows by `hot`; from
/// its back (`face` false) bare wood with a grip.
fn shield(fx: &mut Fx, place: Place, kind: usize, hot: f64, face: bool) {
    let r = SHIELD_R;
    let mut t = Tool::new(place);
    let cream = hex(0xf4e6c4);
    let paints = [hex(0xd23a2a), hex(0x2c6fae), hex(0xe9a21e), hex(0x3d8b4a)];
    let paint = paints[kind % 4];
    t.oval((0.0, 0.0), r, r, IRON).metal();
    if face {
        t.oval((0.0, 0.0), 0.86 * r, 0.86 * r, cream).flat();
        let n = [4u32, 6, 8, 4][kind % 4];
        for i in 0..n / 2 {
            // (painted wedges, or a swirl of them)
            let a = f64::from(2 * i) * TAU / f64::from(n) + 0.4;
            let bend = if kind % 2 == 1 { 0.7 } else { 0.0 };
            let edge = |a: f64| -> Vec<P> {
                (0..=4)
                    .map(|j| {
                        let u = f64::from(j) / 4.0;
                        polar((0.0, 0.0), a + bend * u, 0.86 * r * u)
                    })
                    .collect()
            };
            let mut pts = edge(a);
            pts.extend((1..5).map(|j| polar((0.0, 0.0), a + bend + TAU / f64::from(n) * f64::from(j) / 5.0, 0.86 * r)));
            pts.extend(edge(a + TAU / f64::from(n)).into_iter().rev());
            t.slab(&pts, paint).flat();
        }
        for i in 0..8 {
            t.dot(polar((0.0, 0.0), f64::from(i) * TAU / 8.0, 0.93 * r), 0.07, IRON_HI)
                .flat();
        }
        t.dot((0.0, 0.0), 0.34 * r, IRON_HI).metal();
        t.dot((0.0, 0.0), 0.2 * r, mix(IRON, GOLD, hot)).flat();
    } else {
        t.oval((0.0, 0.0), 0.86 * r, 0.86 * r, hex(0xb98550));
        for y in [-0.5, 0.0, 0.5] {
            t.rod((-0.7, y * r), (0.7, y * r), 0.03, hex(0x7a4f2c)).flat();
        }
        t.rod((0.0, -0.6), (0.0, 0.6), 0.1, IRON);
    }
    fx.tool(t);
}

/// The staff lines on the crumpled paper.
const PRINT: Col = hex(0x7a6350);

/// The heap's three folds of paper on the wall's own page (x ahead), as far as `front` before it: each one's outline, its
/// colour, and its staff lines.
fn folds(s: &Strike, front: f64) -> Vec<(Vec<P>, Col, Vec<Vec<P>>)> {
    [(1.0, hex(0xe3cda2)), (0.76, hex(0xf3e4c4)), (0.5, hex(0xfaf1da))]
        .into_iter()
        .enumerate()
        .map(|(j, (k, col))| {
            let edge: Vec<P> = (0..=10u64)
                .map(|i| {
                    let y = lerp(-2.75, 2.75, i as f64 / 10.0) * (0.55 + 0.45 * k);
                    let bow = 1.0 - (y / 3.2).powi(2);
                    (front * k * bow * (0.86 + 0.22 * rnd(s.seed + j as u64, 40 + i)), y)
                })
                .collect();
            let mut pts = vec![(-0.2, -2.4), (-0.2, 2.4)];
            pts.extend(edge.iter().rev());
            let lines = (1..=4)
                .map(|l| {
                    edge.iter()
                        .map(|p| (p.0 * (1.0 - 0.13 * f64::from(l)), p.1 * 0.96))
                        .collect()
                })
                .collect();
            (pts, col, lines)
        })
        .collect()
}

/// What the wall pushes before it: the staves crumpled up like a rug, notes and all, more with every ball of its way.
fn heap(fx: &mut Fx, s: &Strike, shot: &Shot, at: P, way: f64) {
    let grown = eo(seg(s.b, CHARGES, -0.15));
    let (touch, _) = shot.at(1.0);
    let place = Place::along(up(at, LOW), way);
    let mut t = Tool::new(place);
    for (fold, col, lines) in folds(s, lerp(0.8, HEAP, grown)) {
        t.slab(&fold, col);
        for line in lines {
            t.taper(&line, 0.03, 0.03, PRINT).flat();
        }
    }
    // the notes it has swept up stick out of it, thrown about
    for i in 0..5u64 {
        if grown < 0.15 * i as f64 {
            break;
        }
        let y = lerp(-1.9, 1.9, i as f64 / 4.0) + 0.3 * rnd2(s.seed, 50 + i);
        let x = (0.55 + 0.4 * rnd(s.seed, 55 + i)) * lerp(0.8, HEAP, grown) * (1.0 - (y / 3.4).powi(2));
        let a = 1.2 * rnd2(s.seed, 60 + i) + 0.25 * sin(s.t * 21.0 + i as f64);
        let c = |u: f64, v: f64| off((x, y), a, u, v);
        t.rod(c(0.36, 0.1), c(0.42, 1.55), 0.075, INK);
        t.taper(&[c(-0.14, -0.05), c(0.16, 0.05)], 0.33, 0.33, INK).metal();
        if i % 2 == 0 {
            t.slab(
                &[c(0.42, 1.55), c(1.0, 0.95), c(0.86, 0.55), c(0.78, 0.98), c(0.42, 1.2)],
                INK,
            );
        }
    }
    fx.tool(t);
    if s.b < 0.0 {
        fx.scraps(
            up(off(at, way, HEAP * grown, 0.0), 1.6),
            (s.b - CHARGES) * s.beat,
            1.0,
            14,
            9.0,
            SCRAP,
            s.seed + 70,
        );
    } else {
        fx.scraps(up(touch, 1.6), s.age, 1.2, 22, 12.0, SCRAP, s.seed + 71);
        fx.chips(up(touch, 1.6), Some(way), s.age, 1.1, 12, 13.0, INK, s.seed + 72);
    }
}

/// The wall falls apart: its shields roll off like coins; three run off the page, the last one wobbles down and stays.
fn coins(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (at, way) = wall_at(s, shot, 0.45);
    for (i, across) in RANKS.into_iter().enumerate() {
        let from = off(at, way, 0.0, across);
        let u = s.b - 0.45;
        if i == LIES {
            let (c, falls) = (lies(s, shot), seg(s.b, 1.3, 3.2));
            if falls >= 1.0 {
                continue;
            }
            let rolls = eo(seg(s.b, 0.45, 1.3));
            let p = (lerp(from.0, c.0, rolls), lerp(from.1, c.1, rolls));
            // on its edge as it rolls; then round and round, flatter and flatter, faster and faster
            let edge = if falls > 0.0 {
                lerp(0.22, 1.0, falls.powf(0.7))
            } else {
                0.22
            };
            let round = if falls > 0.0 {
                26.0 * falls * falls + 5.0 * falls
            } else {
                0.0
            };
            let place = Place::facing(up(p, 0.7 + 0.9 * (1.0 - edge)), way + round);
            shield(fx, place.scaled(edge, 1.0), i, 0.5 * (1.0 - falls), true);
            continue;
        }
        let a = way + PI + [0.95, 0.35, -0.5, -1.1][i];
        let p = polar(from, a, 1.2 * u + 3.4 * u * u);
        if !(-2.0..s.page.0 + 2.0).contains(&p.0) || !(-2.0..s.page.1 + 2.0).contains(&p.1) {
            continue;
        }
        let place = Place::facing(up(p, LOW), a + 0.35 * sin(7.0 * u + i as f64));
        let turns = cos(9.0 * u + i as f64);
        shield(
            fx,
            place.scaled(1.0, (0.18 + 0.82 * turns.abs()) * 1.0),
            i,
            0.3,
            turns > 0.0,
        );
    }
}

/// The shield that stays, and where it comes to lie: beside the lane, where no ball is near.
const LIES: usize = 1;
fn lies(s: &Strike, shot: &Shot) -> P {
    let (at, way) = wall_at(s, shot, 0.45);
    let mut best = (f64::MIN, at);
    for i in 0..24 {
        let p = off(
            at,
            way,
            -1.6 - 0.5 * f64::from(i / 2),
            if i % 2 == 0 { 2.9 } else { -2.9 },
        );
        if !(1.4..s.page.0 - 1.4).contains(&p.0) || !(1.4..s.page.1 - 1.4).contains(&p.1) {
            continue;
        }
        let room = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p)).fold(3.0, f64::min);
        if room - 0.05 * f64::from(i) > best.0 {
            best = (room - 0.05 * f64::from(i), p);
        }
    }
    best.1
}

/// What SHIELD CHARGE leaves: a lane ploughed bare right across the page, its paper curled up along both sides, rubble at
/// its end, and one of the shields.
fn ploughed(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    if s.b < CHARGES {
        return;
    }
    let (from, way) = wall_at(s, shot, CHARGES);
    let (to, _) = wall_at(s, shot, s.b);
    let far = dist(from, to);
    if far < 0.3 {
        return;
    }
    let side = |w: f64, dir: f64, seed: u64| -> Vec<P> {
        // (what lies under ends a little before what lies on it)
        let far = far - 0.12 * (w - 2.18) / 0.5;
        let n = (far / 0.5).ceil() as u64;
        (0..=n)
            .map(|i| {
                let x = (i as f64 * 0.5).min(far);
                off(
                    from,
                    way,
                    x,
                    dir * (w * seg(x + 0.9, 0.0, 1.4) + 0.13 * rnd2(s.seed + seed, i)),
                )
            })
            .collect()
    };
    let both = |w: f64| -> Vec<P> {
        side(w, 1.0, 5)
            .into_iter()
            .chain(side(w, -1.0, 9).into_iter().rev())
            .collect()
    };
    let mut pen = fx.paper();
    pen.poly(&both(2.72), hex(0x8a6a44), 0.55)
        .poly(&both(2.58), INK, 0.8)
        .poly(&both(2.53), hex(0xfff3d6), 1.0)
        .poly(&both(2.30), hex(0xa98a5c), 1.0)
        .poly(&both(2.18), hex(0xe9d6ae), 1.0);
    // its torn fibres, and what little is left of the staves on it
    for i in 0..(3.2 * far) as u64 {
        let p = (far * rnd(s.seed, 300 + i), 2.0 * rnd2(s.seed, 400 + i));
        let long = 0.25 + 0.75 * rnd(s.seed, 500 + i);
        let col = [hex(0xc9ae7c), hex(0xfdf3d8), hex(0xb7965f)][(i % 3) as usize];
        let (a, z) = (
            off(from, way, p.0, p.1),
            off(from, way, (p.0 + long).min(far), p.1 + 0.08 * rnd2(s.seed, 600 + i)),
        );
        pen.stroke(&[a, z], 0.11, 0.03, col, 0.9);
    }
    if s.b > 0.4 {
        // the heap lies at its end, flattened, with the notes it swept up
        let place = Place::along(up(to, 0.0), way);
        let on = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| place.point(p)).collect() };
        for (fold, col, lines) in folds(s, 0.8 * HEAP) {
            let fold = on(&fold);
            pen.poly(&fold, INK, 0.9);
            let c = on(&[(0.3, 0.0)])[0];
            let inner: Vec<P> = fold
                .iter()
                .map(|p| (lerp(p.0, c.0, 0.045), lerp(p.1, c.1, 0.045)))
                .collect();
            pen.poly(&inner, col, 1.0);
            for line in lines {
                pen.stroke(&on(&line), 0.06, 0.06, PRINT, 0.8);
            }
        }
        for i in 0..6u64 {
            let y = lerp(-2.2, 2.2, i as f64 / 5.0) + 0.3 * rnd2(s.seed, 330 + i);
            let c = place.point((0.3 + 1.1 * rnd(s.seed, 340 + i), y));
            let a = way + 1.6 * rnd2(s.seed, 360 + i);
            pen.oval(c, 0.42, 0.29, a, INK, 1.0);
            if i % 2 == 0 {
                pen.line(off(c, a, 0.36, 0.0), off(c, a, 0.2, -1.4), 0.13, INK, 1.0);
            }
        }
    }
    if s.b >= 3.2 {
        let c = lies(s, shot);
        let r = SHIELD_R;
        let paint = hex(0x2c6fae);
        pen.disc((c.0 + 0.1, c.1 + 0.16), 1.06 * r, INK, 0.35)
            .disc(c, 1.05 * r, INK, 1.0)
            .disc(c, r, IRON, 1.0);
        pen.disc(c, 0.86 * r, hex(0xe9dab6), 1.0);
        for i in 0..3 {
            let a = f64::from(2 * i) * TAU / 6.0 + 0.9;
            let mut pts: Vec<P> = (0..=4)
                .map(|j| polar(c, a - 0.175 * f64::from(j), 0.215 * r * f64::from(j)))
                .collect();
            pts.extend((1..5).map(|j| polar(c, a - 0.7 + TAU / 6.0 * f64::from(j) / 5.0, 0.86 * r)));
            pts.extend(
                (0..=4)
                    .rev()
                    .map(|j| polar(c, a + TAU / 6.0 - 0.175 * f64::from(j), 0.215 * r * f64::from(j))),
            );
            pen.poly(&pts, paint, 1.0);
        }
        for i in 0..8 {
            pen.disc(polar(c, f64::from(i) * TAU / 8.0, 0.93 * r), 0.07, IRON_HI, 1.0);
        }
        pen.disc(c, 0.38 * r, INK, 1.0).disc(c, 0.33 * r, IRON_HI, 1.0).disc(
            (c.0 - 0.05, c.1 - 0.06),
            0.16 * r,
            WHITE,
            0.7,
        );
    }
}

// ---- SPLITTING THE ANVIL

/// When the anvil lands, and when the sword splits it: beats from the one.
const LANDS: f64 = -3.0;
const SPLITS: f64 = -0.55;

/// How much bigger than its drawing below the anvil is.
const HUGE: f64 = 1.25;

/// Where the anvil comes down: in the middle of the page, as far from every ball as there is room.
fn middle(s: &Strike) -> P {
    let (x, h) = (0.5 * s.page.0, s.page.1);
    let mut best = (f64::MIN, (x, 0.5 * h));
    for i in 0..26 {
        let p = (x, lerp(3.4, h - 2.4, f64::from(i) / 25.0));
        let room = (s.foes.iter().chain(&s.mates))
            .map(|b| dist(b.at, p))
            .fold(6.0, f64::min);
        let score = room - 0.25 * (p.1 - 0.5 * h).abs();
        if score > best.0 {
            best = (score, p);
        }
    }
    best.1
}

/// The outline of the anvil's left and right halves on its own page, its foot's middle at the origin, split where the
/// sword goes in.
const LEFT: [P; 14] = [
    (0.12, 2.75),
    (-0.14, 2.3),
    (0.2, 1.85),
    (-0.08, 1.35),
    (0.16, 0.8),
    (-0.06, 0.0),
    (-1.75, 0.0),
    (-1.65, 0.5),
    (-0.95, 0.78),
    (-0.72, 1.22),
    (-0.95, 1.7),
    (-2.1, 1.88),
    (-2.1, 2.75),
    (0.12, 2.75),
];
const RIGHT: [P; 17] = [
    (0.12, 2.75),
    (-0.14, 2.3),
    (0.2, 1.85),
    (-0.08, 1.35),
    (0.16, 0.8),
    (-0.06, 0.0),
    (1.75, 0.0),
    (1.65, 0.5),
    (0.95, 0.78),
    (0.75, 1.22),
    (1.0, 1.62),
    (1.75, 1.82),
    (2.6, 2.1),
    (3.25, 2.46),
    (2.4, 2.62),
    (1.5, 2.75),
    (0.12, 2.75),
];

fn anvil(fx: &mut Fx, s: &Strike) {
    fx.dim(0.5 * eio(s.on(-4.0, -3.0)) * (1.0 - eio(s.on(2.0, 3.4))));
    let c = middle(s);
    let foot = (c.0, c.1 + 1.3);
    // its shadow first, then it: the page jumps
    let falls = s.on(-4.0, LANDS);
    let landed = s.since(LANDS);
    let split = s.since(SPLITS);
    if landed < 0.0 {
        let k = lerp(1.7, 1.0, falls);
        let shade: Vec<P> = (0..24)
            .map(|i| {
                let a = f64::from(i) * TAU / 24.0;
                (foot.0 + 0.3 + 2.4 * k * cos(a), foot.1 + 0.8 * k * sin(a))
            })
            .collect();
        fx.paper().poly(&shade, INK, 0.25 + 0.4 * falls);
    } else {
        thud(fx, foot, 4.6, landed, s.seed + 1);
        fx.shock(foot, 6.5, seg(landed, 0.0, 0.5), GOLD);
        fx.ripple(foot, 14.0 * landed, 1.6, 2.0, 0.35 * fade(landed, 0.9));
    }
    if s.b < 0.0 {
        lava(fx, s);
    }
    let sinks = eio(s.on(1.6, 3.4));
    if falls > 0.0 && sinks < 1.0 {
        let h = LOW + if landed < 0.0 { 6.5 * (1.0 - falls * falls) } else { 0.0 };
        let y = if landed < 0.0 {
            -7.0 * (1.0 - falls * falls)
        } else {
            -0.5 * ring(landed, 5.0, 0.25).abs()
        };
        let open = if split > 0.0 { pop(seg(split, 0.0, 0.3)) } else { 0.0 };
        let hot = s.on(-2.4, SPLITS);
        for (side, half) in [(-1.0, &LEFT[..]), (1.0, &RIGHT[..])] {
            let turned = side * (0.30 * open + 0.22 * sinks);
            let base = (foot.0 + side * (0.55 * open), foot.1 + y + 0.9 * sinks);
            // (it swings about its foot's outer corner)
            let place =
                Place::facing(up(base, h), turned).scaled(HUGE * (1.0 - 0.45 * sinks), HUGE * (1.0 - 0.75 * sinks));
            let mut t = Tool::new(place);
            t.slab(half, mix(IRON, INK, 0.7 * sinks));
            let top: &[P] = if side < 0.0 {
                &[(0.1, 2.75), (-0.06, 2.42), (-2.1, 2.42), (-2.1, 2.75)]
            } else {
                &[
                    (0.1, 2.75),
                    (-0.06, 2.42),
                    (2.85, 2.42),
                    (3.1, 2.49),
                    (2.4, 2.62),
                    (1.5, 2.75),
                ]
            };
            t.slab(top, mix(IRON_HI, INK, 0.6 * sinks)).metal();
            if side < 0.0 {
                t.bar(-1.85, 2.0, -1.45, 2.3, IRON_LO).flat();
            }
            if open > 0.0 {
                // its inside glows
                let cut: Vec<P> = half[..6].to_vec();
                let mut glow = cut.clone();
                glow.extend(cut.iter().rev().map(|p| (p.0 + side * 0.34, p.1)));
                t.slab(&glow, HOT).flat();
                let mut core = cut.clone();
                core.extend(cut.iter().rev().map(|p| (p.0 + side * 0.15, p.1)));
                t.slab(&core, mix(PALE, HOT, sinks)).flat();
            } else if hot > 0.0 && side > 0.0 {
                // where the sword will go in it glows already
                t.taper(&half[..6], 0.09 * hot, 0.02, mix(EMBER, GOLD, hot)).flat();
            }
            fx.tool(t);
        }
    }
    falling_sword(fx, s, foot);
    if split >= 0.0 {
        let top = (foot.0, foot.1 - 2.5);
        fx.star(up(top, LOW + 0.3), 3.8, GOLD, split, s.seed + 4);
        flare(fx, up(top, 2.6), GLOW, 1.3, 5.0, split);
        fx.embers(up(top, 2.4), None, split, 1.1, 26, 14.0, GOLD, s.seed + 5);
        fx.chips(up(top, 2.4), None, split, 1.1, 12, 12.0, IRON, s.seed + 6);
        fx.lit(up(foot, 1.5), GLOW, 1.2 * seg(split, 0.0, 0.15) * (1.0 - sinks), 3.5);
    }
    for b in s.blows.iter().filter(|b| b.landed()) {
        erupts(fx, s, b, foot);
    }
}

/// The sword over the anvil on its long chain: it swings up from the shooter, hangs there and heats, falls, sticks in the
/// page; then the shooter hauls it in.
fn falling_sword(fx: &mut Fx, s: &Strike, foot: P) {
    let split = s.since(SPLITS);
    let rises = eio(s.on(-2.7, -1.7));
    let back = eio(s.on(1.7, 2.8));
    if rises <= 0.0 || back >= 1.0 {
        return;
    }
    let over = (foot.0, foot.1 - 7.6);
    let k = 1.5;
    let aim = if cos(s.way) >= 0.0 { 1.0 } else { -1.0 };
    let falls = seg(s.b, SPLITS - 0.22, SPLITS);
    let stuck = (foot.0 + 0.04, foot.1 + 0.55 - TIP * k);
    let hangs_at = (over.0, over.1 - 0.5 * eo(s.on(-1.1, SPLITS - 0.22)));
    let (mid, points, h) = if falls <= 0.0 {
        // (a wide swing round, over the shooter's head)
        let a = lerp(PI * 0.9, 0.0, rises);
        let p = (
            lerp(s.me.0, hangs_at.0, rises),
            lerp(s.me.1, hangs_at.1, rises) - 2.2 * bump(rises),
        );
        (p, PI / 2.0 + aim * a * 1.3, MID + 2.4)
    } else if back <= 0.0 {
        let u = falls * falls;
        let shiver = 0.06 * ring(split, 16.0, 0.35);
        (
            (stuck.0, lerp(hangs_at.1, stuck.1, u)),
            PI / 2.0 + shiver,
            MID + lerp(2.4, 0.4, u),
        )
    } else {
        (
            (
                lerp(stuck.0, s.me.0, back),
                lerp(stuck.1, s.me.1, back) - 2.0 * bump(back),
            ),
            PI / 2.0 + aim * 4.0 * back,
            MID + 1.0 + bump(back),
        )
    };
    let hot = s.on(-2.4, -0.9) * (1.0 - s.on(0.2, 1.8));
    let pommel = off(mid, points, -POMMEL * k, 0.0);
    let from = polar(s.me, angle(s.me, pommel), 0.95);
    let sag = lerp(1.6, 0.4, seg(s.b, -1.8, SPLITS));
    let bend = (
        0.5 * (from.0 + pommel.0),
        0.5 * (from.1 + pommel.1) + sag - 1.5 * bump(rises) * f64::from(u8::from(rises < 1.0)),
    );
    chain(fx, h - 0.1, &curve(from, bend, pommel, 18), 1.0);
    if falls > 0.0 && split < 0.05 {
        fx.streaks(up(mid, h), PI / 2.0, 4.0, 0.6, PALE, 0.9);
    }
    sword(fx, Sword { mid, points, h }, k * (1.0 - 0.6 * ei(back)), hot);
    fx.lit(up(mid, 2.6), GLOW, hot, 3.4);
    let pulls = s.on(1.4, 1.7) * (1.0 - s.on(2.6, 2.9));
    let heaves = fade(s.since(SPLITS - 0.22), 0.3);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.3 * pulls + 0.3 * heaves + 0.1 * bump(rises)),
            squash: 0.14 * pulls - 0.16 * heaves,
            way: s.way,
            lift: 0.8 * bump(s.on(SPLITS - 0.5, SPLITS)),
            ..Pose::REST
        },
    );
}

/// A lava crack's line from the anvil's foot to the ball the blow `b` strikes, and how far through it the lava has run.
fn crack(s: &Strike, b: &Blow, foot: P) -> (Vec<P>, f64) {
    let to = b.at;
    let long = dist(foot, to);
    let a = angle(foot, to);
    let n = (long / 0.9).round().max(3.0) as u64;
    let line = (0..=n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let wild = if i == 0 || i == n { 0.0 } else { 1.0 };
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            off(
                foot,
                a,
                long * u + 0.2 * wild * rnd2(s.seed, 500 + i),
                wild * side * (0.16 + 0.42 * rnd(s.seed + b.i as u64, 520 + i)),
            )
        })
        .collect();
    (line, seg(s.b, SPLITS, lands(b)).powf(0.8))
}

/// The cracks: black lips, glowing walls, a bright bottom; they cool from yellow to a dark vein, and stay.
fn lava(fx: &mut Fx, s: &Strike) {
    let c = middle(s);
    let foot = (c.0, c.1 + 1.3);
    if s.b > LANDS {
        // the dent it made
        let dent: Vec<P> = (0..18u64)
            .map(|i| {
                let a = i as f64 * TAU / 18.0;
                let r = 1.0 + 0.10 * rnd2(s.seed, 560 + i);
                (foot.0 + 2.2 * r * cos(a), foot.1 + 0.75 * r * sin(a))
            })
            .collect();
        fx.paper().poly(&dent, hex(0x5a3a22), 0.55);
        fx.cracks(foot, 3.6, 7, seg(s.since(LANDS), 0.0, 0.2), 0.9, s.seed + 21);
    }
    if s.b < SPLITS {
        return;
    }
    let hot = 1.0 - s.on(1.6, 5.5);
    // (its embers breathe on the first beat of every bar from then on)
    let breath = 0.25 * fade((s.b.rem_euclid(4.0)) * s.beat, 0.9);
    let glow = hot.max(breath);
    for b in &s.blows {
        let (line, run) = crack(s, b, foot);
        if run <= 0.02 {
            continue;
        }
        let n = 26;
        let pts: Vec<(P, f64)> = (0..=n)
            .map(|i| {
                let u = f64::from(i) / f64::from(n) * run;
                (along_path(&line, u).0, (1.0 - 0.55 * u) * seg(run - u, -0.02, 0.12))
            })
            .collect();
        let long = dist(foot, b.at);
        for (w, col, lit) in [
            (0.92, hex(0x1d100c), false),
            (0.60, mix(hex(0x4a1c10), EMBER, glow), false),
            (0.40, mix(hex(0x6a2410), HOT, glow), true),
            (0.17, mix(hex(0x9a3a14), PALE, hot), true),
        ] {
            let edge = |dir: f64| {
                let pts = &pts;
                (0..pts.len()).map(move |i| {
                    let (p, k) = pts[i];
                    let q = pts[(i + 1).min(pts.len() - 1)].0;
                    let r = pts[i.saturating_sub(1)].0;
                    off(
                        p,
                        angle(r, q),
                        0.0,
                        dir * 0.5 * w * k * (0.8 + 0.4 * rnd(i as u64, 7 + (dir > 0.0) as u64)),
                    )
                })
            };
            let mut poly: Vec<P> = edge(1.0).collect();
            poly.extend(edge(-1.0).collect::<Vec<_>>().into_iter().rev());
            fx.paper().poly(&poly, col, 1.0);
            if lit && glow > 0.05 {
                fx.light().poly(&poly, col, 0.8 * glow);
            }
        }
        // short forks off its bends
        for (i, q) in line.iter().enumerate().skip(1).step_by(2) {
            let u = i as f64 / (line.len() - 1) as f64;
            let grown = seg((run - u) * long, 0.0, 1.4);
            if grown > 0.0 && u < 0.92 {
                let side = if i % 4 == 1 { 1.0 } else { -1.0 };
                let a = angle(foot, b.at) + side * (0.7 + 0.4 * rnd(s.seed, 600 + i as u64));
                let e = polar(*q, a, (0.7 + 0.7 * rnd(s.seed, 610 + i as u64)) * grown);
                let mut pen = fx.paper();
                pen.stroke(&[*q, e], 0.34, 0.05, hex(0x1d100c), 1.0);
                pen.stroke(
                    &[*q, polar(*q, a, 0.6 * dist(*q, e))],
                    0.16,
                    0.03,
                    mix(hex(0x6a2410), HOT, glow),
                    1.0,
                );
            }
        }
        if s.b < lands(b) {
            let head = along_path(&line, run).0;
            fx.pool(head, 2.4, GLOW, 0.8);
            fx.lit(up(head, 1.6), GLOW, 1.0, 2.6);
        }
        // the vent under the ball
        let age = (s.b - lands(b)) * s.beat;
        if age > 0.0 {
            let open = pop(seg(age, 0.0, 0.15));
            let shape = |r: f64| -> Vec<P> {
                (0..16u64)
                    .map(|i| {
                        polar(
                            b.at,
                            i as f64 * TAU / 16.0,
                            r * open
                                * (if i % 2 == 0 { 0.78 } else { 1.08 } + 0.3 * rnd2(s.seed + b.i as u64, 700 + i)),
                        )
                    })
                    .collect()
            };
            fx.paper()
                .poly(&shape(1.5), hex(0x1d100c), 1.0)
                .poly(&shape(1.24), mix(hex(0x4a1c10), EMBER, glow), 1.0)
                .poly(&shape(0.98), mix(hex(0x6a2410), HOT, glow), 1.0);
            if hot > 0.05 {
                fx.light().poly(&shape(0.98), HOT, 0.7 * hot);
            }
        }
    }
}

/// The page blows up under a ball: a geyser of fire, slabs of paper, and the ball thrown up on it and down again.
fn erupts(fx: &mut Fx, s: &Strike, b: &Blow, foot: P) {
    let seed = s.seed + 80 + 13 * b.i as u64;
    let burns = 1.0 - eio(seg(b.age / s.beat, 0.7, 1.6));
    let grown = 0.7 + 0.3 * pop(seg(b.age, 0.0, 0.1));
    blaze(fx, up(b.at, LOW), 3.5 * grown * burns, &FORGE, seed, s.t);
    fx.lit(up(b.at, 2.4), GLOW, 1.6 * seg(b.now, -0.02, 0.06) * burns, 3.6);
    fx.scraps(up(b.at, 0.3), b.age, 1.3, 14, 9.0, SCRAP, seed + 1);
    fx.splash(up(b.at, 0.3), None, b.age, 0.9, 8, 9.0, HOT, seed + 2);
    for i in 0..5u64 {
        let u = seg(
            b.age,
            (0.6 + 0.12 * i as f64) * s.beat,
            (2.0 + 0.15 * i as f64) * s.beat,
        );
        let p = polar(b.at, i as f64 * TAU / 5.0 + rnd(seed, 60 + i), 1.4);
        if u > 0.0 {
            smoke(fx, up((p.0, p.1 - 1.4 * eo(u)), 0.9), 0.75, REEK, u, seed + 20 + i);
        }
    }
    if b.shielded || is_gone(s, b.ball) {
        return;
    }
    let long = 1.35 * s.beat;
    let u = seg(b.age, 0.03, 0.03 + long);
    if u < 1.0 {
        fx.pose(
            b.ball,
            Pose {
                lift: 4.6 * bump(u),
                roll: 360.0 * eio(u) * if b.at.0 > foot.0 { 1.0 } else { -1.0 },
                ..Pose::REST
            },
        );
    }
    thud(fx, b.at, 2.0, b.age - 0.03 - long, seed + 70);
    // it smokes from the head for a while after
    let left = 1.0 - s.on(3.0, 3.6);
    if u >= 1.0 && left > 0.0 {
        let mut t = Tool::new(Place::facing(up((b.at.0, b.at.1 - 0.92), MID + 0.5), 0.0));
        lick(&mut t, (0.0, 0.0), 0.9 * left, lean(seed, s.t), &FORGE[..3]);
        fx.tool(t);
    }
}
