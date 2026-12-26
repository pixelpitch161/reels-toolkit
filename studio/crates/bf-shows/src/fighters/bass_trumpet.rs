//! BASS TRUMPET's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Hammer throw (boomerang, plain hit): hits going and coming back, with three things on the chain by turns.
//! - LV2, VALKYRIE RIDE (swarm): riders charge, one at each enemy ball.
//! - LV3, SHIELD CHARGE (giant): a shield wall rams through cover into one ball.
//! - LOW, SPLITTING THE ANVIL (every ball): the anvil lands; its cracks race out to every ball.
//!
//! What is drawn, out of its Boxing forge (red-hot steel on black iron) and the opera that goes with it: a chain that it
//! whirls overhead until it nearly takes off, with a sword on it, a red-hot horseshoe that comes down round the ball like a
//! ringer, or, by mistake, its lunch: a string of sausages with a ham on the end, which slaps him, winds itself round him, and
//! he eats it up and gets fat; and in the end it gets the same itself; riders in silver, helmets shut,
//! on white horses with manes of fire; three great shields side by side, spears between them, and all there is behind them is
//! one pig in a winged helmet, which finds that out when they fall flat; and an anvil split by the sword, whose cracks run out full of white-hot
//! metal and dip everybody in silver.

use super::horn::{blaze, drawing, flare, is_gone, lick, smoke};
use bf_core::dmath::pow;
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
    light: 0.7,
    dust: 0.2,
    ..Hit::SOFT.in_col(hex(0xffe7a6))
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

/// What hangs on the end of the chain: three things out of the forge, by turns.
#[derive(Clone, Copy, PartialEq)]
enum Made {
    /// The sword, which goes right through.
    Sword,
    /// A red-hot horseshoe, which comes down round the ball: a ringer.
    Shoe,
    /// Its lunch, by mistake: the chain is a string of sausages, and on its end is a ham.
    Ham,
}

impl Made {
    fn of(s: &Strike) -> Made {
        match s.nth % 3 {
            0 => Made::Sword,
            1 => Made::Shoe,
            _ => Made::Ham,
        }
    }

    /// How far from the thrower's middle its near end is while it is whirled (so that one sees some of the sausages).
    fn arm(self) -> f64 {
        if self == Made::Ham { 2.9 } else { 0.75 }
    }

    /// How far ahead of where the sword's middle would be its own middle is while it is whirled.
    fn rest(self) -> f64 {
        match self {
            Made::Sword => 0.0,
            Made::Shoe => 0.3,
            Made::Ham => 0.3,
        }
    }
}

/// Where the sword is: its middle, the angle it points at, its height.
#[derive(Clone, Copy)]
struct Sword {
    mid: P,
    points: f64,
    h: f64,
}

/// The sword's whole way: what it needs of the turn, worked out once a frame.
struct Swing {
    made: Made,
    me: P,
    way: f64,
    /// Which way round it whirls: 1 clockwise on the screen.
    spin: f64,
    touch: P,
    /// Where it is at which beat once the chain is taut: the angle round the thrower, how far out, how high.
    keys: Vec<(f64, f64, f64, f64)>,
}

impl Swing {
    fn new(s: &Strike, shot: &Shot, made: Made) -> Swing {
        let touch = shot.at(1.0).0;
        let way = angle(s.me, touch);
        let ends = match made {
            Made::Sword if shot.on == On::Ball => 4.1,
            Made::Sword => 0.9,
            // (the ham bounces off him)
            Made::Ham => -TIP - 0.5,
            // (the horseshoe stays round what it has caught until the chain is taut)
            _ => -TIP,
        };
        let ends = off(touch, way, ends, 0.0);
        let (a, r) = (angle(s.me, ends), dist(s.me, ends));
        let mut later: Vec<&Blow> = s.blows.iter().filter(|b| b.slot > 0).collect();
        later.sort_by_key(|b| b.slot);
        let first = later.first().map(|b| turn(0.0, angle(s.me, b.at) - a, 1.0));
        let spin = first.map_or(if cos(way) >= 0.0 { 1.0 } else { -1.0 }, f64::signum);
        let mut keys = vec![(TAUT, a, r, MID + 1.0), (TAUT + 0.18, a, r - 0.2, MID + 1.0)];
        let mut last = a;
        for b in later {
            let far = (dist(s.me, b.at) - made.rest()).max(2.6);
            // (its edge is at the ball's rim as the blow lands, and it goes on through)
            let at = last + spin * (spin * (turn(last, angle(s.me, b.at), 1.0) - last)).max(0.0);
            keys.push((lands(b), at - spin * 1.25 / far, far, MID + 0.8));
            last = at + spin * 1.7 / far;
            keys.push((lands(b) + 0.16, last, far, MID + 0.9));
        }
        let (b, _, r, _) = keys[keys.len() - 1];
        // home: round behind the thrower, high over everybody, closer and closer
        keys.push((b + 0.45, last + spin * 1.5, lerp(r, 2.6, 0.5), MID + 2.6));
        let round = match made {
            Made::Sword => [2.5, 2.0, 1.55],
            Made::Shoe => [2.5, 1.7, 0.0],
            Made::Ham => [2.9, 2.4, 1.9],
        };
        keys.push((b + 0.9, last + spin * 4.2, round[0], MID + 1.4));
        keys.push((b + 1.35, last + spin * 9.0, round[1], MID + 1.0));
        keys.push((b + 1.8, last + spin * 14.2, round[2], MID + 0.9));
        Swing {
            made,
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

    /// How far ahead of that sword's middle the middle of a horseshoe is at the beat `b`: right in the ball while it is round
    /// it. (A ham's stays where it is.)
    fn ahead(&self, b: f64) -> f64 {
        if self.made == Made::Ham {
            return self.made.rest();
        }
        let home = match self.made {
            Made::Shoe => 1.0 - eio(seg(b, self.wound() - 0.9, self.wound())),
            _ => 1.0,
        };
        let on = if b < 0.0 {
            ei(seg(b, LETS_GO, 0.0))
        } else {
            1.0 - eio(seg(b, TAUT, TAUT + 0.18))
        };
        lerp(self.made.rest() * home, TIP + 1.0, on)
    }

    /// Where the sword is at the beat `b`.
    fn at(&self, b: f64) -> Sword {
        if b < LETS_GO {
            // two turns and a half overhead, faster and faster, and it points at its target as it is let go
            let u = seg(b, -3.55, LETS_GO);
            let a = self.way - self.spin * TAU * 2.5 * (1.0 - pow(u, 1.8));
            return Sword {
                mid: polar(self.me, a, self.made.arm() + TIP - 0.35 * (1.0 - u)),
                points: a,
                h: MID + 1.0 + 1.4 * u * u,
            };
        }
        let let_go = self.made.arm() + 2.0 * TIP;
        if b < TAUT {
            let far = dist(self.me, self.touch);
            let u = seg(b, LETS_GO, 0.0);
            let tip = if b < 0.0 {
                lerp(let_go.min(far), far, pow(u, 1.35))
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
    let made = Made::of(s);
    let w = Swing::new(s, shot, made);
    let wound = w.wound();
    let gone = s.on(wound + 1.1, wound + 1.5);
    let hot = eio(s.on(-3.4, -1.2)) * (1.0 - s.on(wound, wound + 1.0)) * if made == Made::Ham { 0.0 } else { 1.0 };
    let drops = 1.0 - ei(s.on(-4.0, -3.6));
    let mut at = w.at(s.b.min(wound));
    at.h += 5.0 * drops;
    // it drops off at last, and is gone
    let falls = match made {
        Made::Sword => seg(s.b, wound + 0.12, wound + 0.5),
        Made::Shoe => 0.0,
        Made::Ham => seg(s.b, wound + 0.12, wound + 0.5),
    };
    if made == Made::Shoe && s.b > wound {
        // round and round its own thrower like a hoop, and down it drops
        at.points += 12.0 * w.spin * (s.b - wound).min(1.1);
        at.mid = off(
            s.me,
            s.t * 11.0 + PI,
            0.24 * (1.0 - s.on(wound + 0.9, wound + 1.1)),
            0.0,
        );
        at.h = lerp(at.h, 0.5, ei(s.on(wound + 0.85, wound + 1.1)));
    }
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
                    let b = s.b - back * (1.0 - u);
                    let q = w.at(b);
                    let x = if made == Made::Sword { 0.55 } else { w.ahead(b) };
                    (off(q.mid, q.points, x, 0.0), 0.62 * fast * pow(u, 0.7))
                })
                .collect();
            let col = if made == Made::Ham { RIND } else { HOT };
            fx.band(at.h - 0.05, pts, col, 0.38, false, 0.75);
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
        let c = off(at.mid, at.points, w.ahead(s.b), 0.0);
        let k = 1.0 - gone;
        let pommel = match made {
            Made::Sword => off(at.mid, at.points, -POMMEL, 0.0),
            Made::Shoe => off(c, at.points, -1.6, 0.0),
            Made::Ham => off(c, at.points, -2.15, 0.0),
        };
        hangs(fx, s, &w, pommel, at.h - 0.1);
        match made {
            Made::Sword => sword(fx, at, k, hot),
            Made::Shoe => {
                let mut t = Tool::new(Place::along(up(c, at.h), at.points));
                iron_shoe(&mut t, 1.42 * k, k, hot);
                fx.tool(t);
            }
            Made::Ham => {
                // (it wobbles at every slap)
                let slap = (s.blows.iter())
                    .filter(|b| b.landed())
                    .map(|b| ring(b.age, 7.0, 0.5))
                    .fold(0.0, |m: f64, x| if x.abs() > m.abs() { x } else { m });
                let flat = 0.3 * f64::from(s.age == 0.0 && s.b >= 0.0);
                let place = Place::along(up(c, at.h), at.points);
                ham(
                    fx,
                    place.scaled(k * (1.0 - 0.2 * slap - flat), k * (1.0 + 0.24 * slap + 0.6 * flat)),
                    k,
                );
            }
        }
        fx.lit(up(c, 2.0), GLOW, 0.9 * hot, 2.8);
        // sparks off its tip as it whirls
        if s.b < LETS_GO && fast > 0.1 && made != Made::Ham {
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
            let col = if made == Made::Ham { SKIN_HI } else { IRON_HI };
            fx.star(up(p, MID + 0.9), 0.9, col, taut, s.seed + i as u64);
        }
    }
    thrower(fx, s, &w);
    for b in s.blows.iter().filter(|b| b.landed()) {
        match made {
            Made::Sword => cut(fx, s, b, &w),
            Made::Shoe => branded(fx, s, b, &w),
            Made::Ham => fed(fx, s, b, &w),
        }
    }
}

/// A ham's rind, its fat and its meat; the skin of a sausage, and where the lamp falls on it.
const RIND: Col = hex(0xe8785c);
const FAT: Col = hex(0xfff1dc);
const MEAT: Col = hex(0xff9c98);
const SKIN: Col = hex(0xf0655a);
const SKIN_HI: Col = hex(0xffd9c4);

/// A ham at `place`, its middle at the origin, its cut face ahead, its bone behind, `k` of its size.
fn ham(fx: &mut Fx, place: Place, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(place);
    for y in [-0.21, 0.21] {
        t.dot((-2.08, y), 0.27, FAT);
    }
    t.taper(&[(-2.0, 0.0), (-0.9, 0.0)], 0.2, 0.26, FAT);
    t.taper(&[(-1.15, 0.0), (0.3, 0.0)], 0.46, 1.14, RIND);
    t.oval((0.32, 0.0), 1.02, 1.17, RIND);
    // scored crosswise, as one does it for the oven
    for i in 0..3 {
        let x = -0.7 + 0.42 * f64::from(i);
        let h = 0.62 + 0.18 * f64::from(i);
        for side in [-1.0, 1.0] {
            t.taper(
                &[(x - 0.2, -side * h * 0.85), (x + 0.42, side * h * 0.85)],
                0.05,
                0.05,
                hex(0xa8402f),
            )
            .flat();
        }
    }
    t.oval((0.92, 0.0), 0.56, 1.0, FAT);
    t.oval((0.97, 0.0), 0.42, 0.78, MEAT).flat();
    t.oval((0.98, 0.02), 0.15, 0.24, FAT);
    t.oval((-0.05, 0.72), 0.42, 0.13, SKIN_HI).flat();
    fx.tool(t);
}

/// One sausage of a string round `c`, lying along `a`.
fn sausage(t: &mut Tool, c: P, a: f64, k: f64, up_: f64) {
    let q = |on: f64, side: f64| off(c, a, on * k, side * k);
    t.taper(&[q(-0.32, 0.0), q(0.0, 0.07), q(0.32, 0.0)], 0.27 * k, 0.27 * k, SKIN);
    t.taper(
        &[q(-0.24, -0.1 * up_), q(0.22, -0.1 * up_)],
        0.07 * k,
        0.07 * k,
        SKIN_HI,
    )
    .flat();
}

/// A string of sausages along `pts` at the height `h`, `k` big.
fn sausages(fx: &mut Fx, h: f64, pts: &[P], k: f64) {
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    if long < 0.4 {
        return;
    }
    let n = (long / (0.92 * k)).round().max(1.0) as u32;
    let mut t = Tool::new(Place::page(h));
    for i in 0..n {
        let (c, a) = along_path(pts, (f64::from(i) + 0.5) / f64::from(n));
        if i > 0 {
            let (p, _) = along_path(pts, f64::from(i) / f64::from(n));
            t.dot(p, 0.13 * k, FAT);
        }
        sausage(&mut t, c, a, k, cos(a).signum());
    }
    fx.tool(t);
}

/// How many sausages stay round a ball, and the beat it eats the first of them on, one a sixteenth.
const LINKS: usize = 8;
const EATS: f64 = 1.5;

/// What the string does to the first ball: it winds itself round him like a garland; he looks at it, and eats it up, and gets
/// fatter with every one. (Where there is no ball any more it lies on the mat.)
fn fed(fx: &mut Fx, s: &Strike, b: &Blow, w: &Swing) {
    if b.shielded || b.slot > 0 {
        return;
    }
    let gone = is_gone(s, b.ball);
    let eaten = if gone {
        0.0
    } else {
        ((s.b - EATS) / 0.25 + 1.0).max(0.0).floor()
    };
    let left = LINKS.saturating_sub(eaten as usize);
    let wraps = s.on(0.04, 0.5);
    let small = if gone { 1.0 - ei(s.on(3.0, 3.5)) } else { 1.0 };
    let n = ((LINKS as f64 * wraps).ceil() as usize).min(left);
    if n > 0 && small > 0.05 && wraps > 0.0 {
        let r = if gone { 1.0 } else { 1.22 };
        let mut t = Tool::new(Place::page(MID + 0.35));
        for i in 0..n {
            // from where it hit him, round and round
            let a = w.way + PI + w.spin * TAU * (i as f64 + 0.5) / LINKS as f64;
            let c = polar(b.at, a, r * small);
            sausage(
                &mut t,
                c,
                a + 0.5 * PI,
                1.05 * small,
                if sin(a) > 0.0 { 1.0 } else { -1.0 },
            );
        }
        fx.tool(t);
    }
    if gone {
        return;
    }
    let bites = eaten.min(LINKS as f64);
    let done = EATS + 0.25 * LINKS as f64;
    let bite = if s.b >= EATS && s.b < done {
        fade(s.since(EATS + 0.25 * ((s.b - EATS) / 0.25).floor()), 0.1)
    } else {
        0.0
    };
    let thin = ei(s.on(done, done + 0.3));
    fx.pose(
        b.ball,
        Pose {
            size: 1.0 + 0.048 * bites * (1.0 - thin),
            squash: -0.2 * bite - 0.2 * ring(s.age, 5.0, 0.4) + 0.12 * ring(s.since(done), 3.0, 0.4),
            way: if s.b < EATS { w.way } else { PI / 2.0 },
            ..Pose::REST
        },
    );
    // the crumbs
    if s.b >= EATS && s.b < done + 0.3 {
        for i in 0..LINKS {
            let at = EATS + 0.25 * i as f64;
            fx.chips(
                up(b.at, MID + 0.8),
                None,
                s.since(at),
                0.4,
                3,
                5.0,
                SKIN,
                s.seed + 70 + i as u64,
            );
        }
    }
}

/// What the horseshoe does to a ball: it has been round it, and its print glows on the glass and steams until it is cold;
/// where there is no ball any more, on the mat.
fn branded(fx: &mut Fx, s: &Strike, b: &Blow, w: &Swing) {
    if b.shielded {
        return;
    }
    let first = b.slot == 0;
    let since = b.age / s.beat - if first { TAUT } else { 0.0 };
    fx.embers(
        up(b.at, 1.9),
        None,
        b.age,
        0.6,
        12,
        10.0,
        GOLD,
        s.seed + 40 + b.i as u64,
    );
    let left = 1.0 - s.on(3.2, 3.6);
    if since <= 0.0 || left <= 0.0 {
        return;
    }
    let an = if first { w.way } else { angle(s.me, b.at) } - 0.5 * PI;
    let cools = seg(since, 0.2, 2.4);
    let col = if cools < 0.5 {
        mix(PALE, HOT, 2.0 * cools)
    } else {
        mix(HOT, hex(0x4a2a24), 2.0 * cools - 1.0)
    };
    let gone = is_gone(s, b.ball);
    if gone {
        let mut pen = fx.paper();
        pen.stroke(&shoe(b.at, 1.0, an), 0.62, 0.62, INK, 0.9 * left);
        pen.stroke(&shoe(b.at, 1.0, an), 0.42, 0.42, col, left);
    } else {
        let line = |w: f64| -> Vec<(P, f64)> { shoe(b.at, 0.58, an).into_iter().map(|p| (p, w * left)).collect() };
        fx.band(MID + 0.05, line(0.23), INK, 0.0, false, 1.0);
        fx.band(MID + 0.06, line(0.16), col, 0.0, false, 1.0);
        // (with the holes of its nails)
        let print = shoe(b.at, 0.58, an);
        let mut t = Tool::new(Place::page(MID + 0.07));
        for u in [0.1, 0.24, 0.38, 0.62, 0.76, 0.9] {
            t.dot(along_path(&print, u).0, 0.075 * left, INK).flat();
        }
        fx.tool(t);
    }
    for i in 0..6u64 {
        let u = seg(since, 0.28 * i as f64, 0.28 * i as f64 + 0.9);
        let x = 0.7 * rnd2(s.seed + b.i as u64, 90 + i);
        if u > 0.0 {
            smoke(
                fx,
                up((b.at.0 + x + 0.3 * u, b.at.1 - 0.5 - 2.0 * u), MID + 0.6),
                0.62,
                hex(0xf4f1ee),
                u,
                s.seed + 90 + i,
            );
        }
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
    let lift = 1.5 * pow(whirl, 4.0) * (1.0 - ei(drop))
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
            if w.made == Made::Shoe {
                break;
            }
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
                let line = &line[..n.min(line.len())];
                if w.made == Made::Ham {
                    sausages(fx, MID + 0.3 + 0.05 * i as f64, line, 0.8);
                } else {
                    chain(fx, MID + 0.3 + 0.05 * i as f64, line, 0.72);
                }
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
    } else if w.made != Made::Shoe {
        fx.chips(
            up(c, MID + 0.5),
            None,
            s.since(wound + 1.1),
            0.7,
            12,
            8.0,
            if w.made == Made::Ham { SKIN } else { IRON },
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
    let line = curve(from, mid, pommel, 18);
    if w.made == Made::Ham {
        sausages(fx, h, &line, 1.0);
    } else {
        chain(fx, h, &line, 1.0);
    }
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
    let w = 0.25 * r;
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
    // a red cloth under it, its breastplate, and a leg down the horse's side
    let cloth = [(-0.55, 0.5), (0.5, 0.5), (0.58, -0.3), (0.0, -0.42), (-0.62, -0.3)];
    o.slab(&cloth, hex(0xc4302a));
    o.taper(&[(0.58, -0.28), (0.0, -0.4), (-0.62, -0.28)], 0.06 * k, 0.06 * k, GOLD)
        .flat();
    o.taper(&[(-0.02, 0.25), (0.28, -0.35)], 0.2 * k, 0.15 * k, steel)
        .metal();
    o.taper(&[(-0.05, 0.45), (0.02, 1.0)], 0.36 * k, 0.42 * k, steel)
        .metal();
    o.rod((-0.2, 0.62), (0.3, 0.55), 0.06 * k, GOLD).flat();
    // the lance, and its guard over the hand that is not there
    o.rod((-0.9, 0.62), (2.4, 0.92), 0.12 * k, hex(0xe8b56c));
    o.taper(&[(0.5, 0.73), (0.88, 0.77)], 0.34 * k, 0.12 * k, IRON_HI)
        .metal();
    o.slab(&[(2.14, 0.6), (2.8, 0.96), (2.12, 1.22)], steel).metal();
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

// ---- SHIELD CHARGE: three great shields side by side, spears between them, and who runs behind them

/// When the wall is locked, when it goes, beats from the one; how far the heap before it reaches as it arrives.
const LOCKS: f64 = -1.5;
const CHARGES: f64 = -1.0;
const HEAP: f64 = 1.9;
/// Where in the wall each of its shields stands, across its way, and how big one is.
const RANKS: [f64; 3] = [-1.95, 0.0, 1.95];
const SHIELD_R: f64 = 1.5;
/// How far behind the wall the pig runs.
const BEHIND: f64 = 1.9;
/// When the first of them falls flat, how long after it the next one does, and when the pig takes to its heels.
const TUMBLES: f64 = 0.45;
const NEXT: f64 = 0.13;
const BOLTS: f64 = 2.35;

/// The wall's middle and way at the beat `b`.
fn wall_at(s: &Strike, shot: &Shot, b: f64) -> (P, f64) {
    let touch = shot.at(1.0).0;
    let way = angle(s.me, touch);
    let far = dist(s.me, touch) - HEAP;
    let start = 2.5f64.min(0.6 * far);
    let u = seg(b, CHARGES, 0.0);
    let past = 0.7 * eo(seg(b, 0.0, 0.3));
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
            let p = off(at, way, -3.2 - 1.6 * u, 1.6 * rnd2(s.seed + drawing(s.t) / 3, 20 + i));
            smoke(fx, up(p, 0.8), 0.8, hex(0xd9c7a8), u, s.seed + i);
        }
    }
    if !apart {
        let shake = 0.35 * ring(s.since(LOCKS), 9.0, 0.25);
        // who runs behind it, its helmet's wings over the edge of the shields
        let there = pop(s.on(LOCKS - 0.1, LOCKS + 0.25));
        if there > 0.05 {
            let trots = s.t * 5.0 * f64::from(s.b > CHARGES);
            let hop = 0.35 * sin(TAU * trots).abs() * f64::from(s.b < 0.0) + 0.6 * bump(s.on(LOCKS, LOCKS + 0.4));
            let p = off(at, way, -BEHIND, 0.0);
            let bangs = 0.3 * fade(s.age, 0.25) * f64::from(s.b >= 0.0);
            let looks = cos(way);
            piglet(
                fx,
                up((p.0, p.1 - 0.35 * hop), LOW + hop),
                PIG * there,
                looks,
                bangs,
                trots,
            );
        }
        spears(fx, s, at, way);
        for (i, across) in RANKS.into_iter().enumerate() {
            // one comes up every half beat, and joins the others going round the shooter
            let comes = -4.0 + 0.5 * i as f64;
            let shown = pop(s.on(comes, comes + 0.35));
            if shown <= 0.0 {
                continue;
            }
            let round = way + PI + TAU * i as f64 / 3.0 + 2.2 * (s.b + 4.0);
            let circles = polar(s.me, round, 2.0);
            let stands = off(at, way, 0.0, across * (1.0 + 0.4 * shake));
            let c = (lerp(circles.0, stands.0, locked), lerp(circles.1, stands.1, locked));
            let hop = 1.6 * fade(s.since(comes), 0.4);
            let place = Place::facing(
                up(c, MID + 0.5 + hop + 0.06 * i as f64),
                turn(0.0, way, locked) + (1.0 - locked) * (s.t * 3.0 + i as f64),
            );
            let lean = lerp(1.0, 0.72, locked);
            shield(fx, place.scaled(shown * lean, shown), i, true);
        }
        fx.chips(
            up(off(at, way, 0.7, 0.0), MID + 0.9),
            None,
            s.since(LOCKS),
            0.5,
            9,
            8.0,
            GOLD,
            s.seed + 3,
        );
    } else {
        tumbles(fx, s, shot);
    }
    // the shooter pushes from behind
    let pushes = s.on(CHARGES - 0.1, CHARGES + 0.2) * (1.0 - s.on(0.6, 1.4));
    let counts = [-4.0, -3.5, -3.0]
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

/// One round shield on its own page at `place`: planks painted red or cream, an iron rim with rivets, a great iron boss;
/// from its back (`face` false) bare wood with a grip.
fn shield(fx: &mut Fx, place: Place, kind: usize, face: bool) {
    let r = SHIELD_R;
    let mut t = Tool::new(place);
    let (field, line) = if kind.is_multiple_of(2) {
        (hex(0xd8402c), hex(0x8f2016))
    } else {
        (hex(0xfaf0d8), hex(0xc4ab7c))
    };
    let (field, line) = if face {
        (field, line)
    } else {
        (hex(0xb98550), hex(0x7a4f2c))
    };
    t.oval((0.0, 0.0), r, r, IRON).metal();
    t.oval((0.0, 0.0), 0.82 * r, 0.82 * r, field);
    for x in [-0.48f64, -0.16, 0.16, 0.48] {
        let y = (0.66 - x * x).sqrt() * r;
        t.rod((x * r, -y), (x * r, y), 0.028, line).flat();
    }
    for i in 0..8 {
        t.dot(polar((0.0, 0.0), f64::from(i) * TAU / 8.0, 0.91 * r), 0.075, IRON_HI)
            .flat();
    }
    if face {
        t.dot((0.0, 0.0), 0.44 * r, IRON);
        t.dot((0.0, 0.0), 0.31 * r, IRON_HI).metal();
    } else {
        t.rod((0.0, -0.6), (0.0, 0.6), 0.1, IRON);
    }
    fx.tool(t);
}

/// The spears between the shields: they shoot out as the wall locks, and are pushed back as it strikes.
fn spears(fx: &mut Fx, s: &Strike, at: P, way: f64) {
    let out = pop(s.on(LOCKS - 0.05, LOCKS + 0.3));
    if out <= 0.0 {
        return;
    }
    let mut t = Tool::new(Place::along(up(at, MID + 0.44), way));
    let back = 1.0 * eo(seg(s.b, 0.0, 0.2));
    for (i, w) in RANKS.windows(2).enumerate() {
        let shakes = 0.07 * sin(s.t * 23.0 + 2.0 * i as f64) * seg(s.b, CHARGES, CHARGES + 0.2);
        let x = lerp(-1.6, 0.0, out) - back + shakes;
        spear(&mut t, (x, 0.5 * (w[0] + w[1])), 0.0);
    }
    fx.tool(t);
}

/// One spear on `t`, turned by `a`: its point 2.1 ahead of `p`.
fn spear(t: &mut Tool, p: P, a: f64) {
    let c = |x: f64, y: f64| off(p, a, x, y);
    t.rod(c(-1.0, 0.0), c(1.3, 0.0), 0.085, hex(0xa9743f));
    t.slab(
        &[c(1.1, -0.1), c(1.36, -0.27), c(2.1, 0.0), c(1.36, 0.27), c(1.1, 0.1)],
        hex(0xf1f4fa),
    )
    .metal();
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
                    let y = lerp(-3.1, 3.1, i as f64 / 10.0) * (0.55 + 0.45 * k);
                    let bow = 1.0 - pow(y / 3.6, 2.0);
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

/// What the wall pushes before it: the staves crumpled up like a rug, more with every ball of its way.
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
    fx.tool(t);
    if s.b < 0.0 {
        fx.scraps(
            up(off(at, way, HEAP * grown, 0.0), 1.6),
            (s.b - CHARGES) * s.beat,
            1.0,
            7,
            9.0,
            SCRAP,
            s.seed + 70,
        );
    } else {
        fx.scraps(up(touch, 1.6), s.age, 1.2, 9, 12.0, SCRAP, s.seed + 71);
    }
}

/// The wall falls flat, one shield after the other, and there stands all there is behind it: one pig in a helmet much
/// too big for it. It looks round for its wall, loses sight of everything, and bolts; the shields roll after it.
fn tumbles(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (at, way) = wall_at(s, shot, TUMBLES);
    // the way home, on the side with more room
    let clear = |a: f64| {
        (2..9)
            .map(|i| {
                let p = polar(at, a, 1.4 * f64::from(i));
                (s.foes.iter().chain(&s.mates))
                    .map(|b| dist(b.at, p))
                    .fold(9.0, f64::min)
            })
            .fold(9.0, f64::min)
    };
    let home = [0.45, -0.45, 0.2, -0.2]
        .map(|d| way + PI + d)
        .into_iter()
        .fold(None::<f64>, |best, a| match best {
            Some(o) if clear(o) >= clear(a) - 0.2 => Some(o),
            _ => Some(a),
        })
        .unwrap_or(way + PI);
    let runs = |b: f64| {
        let u = (s.b - b).max(0.0);
        1.6 * u + 9.0 * u * u
    };
    let on_page = |p: P| (-2.0..s.page.0 + 2.0).contains(&p.0) && (-2.0..s.page.1 + 2.0).contains(&p.1);
    for (i, across) in RANKS.into_iter().enumerate() {
        let t0 = TUMBLES + NEXT * i as f64;
        let falls = seg(s.b, t0, t0 + 0.3);
        let clang = s.since(t0 + 0.3);
        // they fan out over the crumpled paper before them
        let (from, lies) = (off(at, way, 0.0, across), off(at, way, 0.4, 1.3 * across));
        let u = ei(falls);
        let p = (lerp(from.0, lies.0, u), lerp(from.1, lies.1, u));
        let t1 = BOLTS + 0.22 + 0.1 * i as f64;
        let rolls = s.on(t1 - 0.12, t1);
        let gone = runs(t1);
        let q = polar(p, turn(angle(p, at), home, seg(gone, 0.0, 2.5)), gone);
        if !on_page(q) {
            continue;
        }
        if rolls <= 0.0 {
            // the wall's own spears lie under it
            if i < RANKS.len() - 1 {
                let y = 0.5 * (across + RANKS[i + 1]);
                let slides = eo(falls);
                let c = off(at, way, -1.0 + 0.7 * slides, y * (1.0 + 0.3 * slides));
                let mut t = Tool::new(Place::along(up(c, lerp(MID + 0.4, 0.25, u)), way));
                spear(&mut t, (0.0, 0.0), 0.5 * rnd2(s.seed, 90 + i as u64) * slides);
                fx.tool(t);
            }
            let rings = 0.12 * ring(clang, 7.0, 0.18) * f64::from(falls >= 1.0);
            let place = Place::facing(
                up(p, lerp(MID + 0.5, 0.35, u) + 0.05 * i as f64 + 0.9 * bump(falls)),
                turn(0.0, way, 1.0) + 0.5 * rnd2(s.seed, 95 + i as u64) * u,
            );
            shield(fx, place.scaled(lerp(0.72, 1.0, u) - rings.abs(), 1.0), i, true);
            fx.dust(p, 1.3, clang / 0.5, s.seed + 100 + i as u64);
        } else {
            // up on its rim, and after the pig
            let edge = lerp(1.0, 0.26, eio(rolls));
            let spin = gone / SHIELD_R;
            shield(
                fx,
                Place::facing(up(q, 0.6), home + 0.12 * sin(5.0 * spin)).scaled(1.0, edge),
                i,
                (spin / PI) as i64 % 2 == 0,
            );
        }
    }
    let bolts = runs(BOLTS);
    let steps = lerp(-BEHIND, -0.55, eio(s.on(TUMBLES + 0.1, 0.95)));
    let p = polar(off(at, way, steps, 0.0), home, bolts);
    if on_page(p) {
        let trots = if bolts > 0.0 { s.t * 7.0 } else { 0.0 };
        let hop = if bolts > 0.0 {
            0.5 * sin(TAU * trots).abs()
        } else {
            0.9 * bump(s.on(BOLTS - 0.25, BOLTS)) + 0.5 * bump(s.on(0.95, 1.15))
        };
        // left... right... and down comes the helmet
        let looks = keyed(
            s.b,
            &[
                (0.9, cos(way)),
                (1.15, -1.0),
                (1.4, -1.0),
                (1.55, 1.0),
                (1.8, 1.0),
                (1.92, 0.0),
            ],
        );
        let slips = eo(s.on(1.95, 2.05)) - 0.12 * bump(s.on(2.05, 2.2));
        piglet(fx, up((p.0, p.1 - 0.35 * hop), LOW + hop), PIG, looks, slips, trots);
        if bolts > 0.3 {
            for i in 0..4u64 {
                let u = (s.t * 3.4 + i as f64 / 4.0).fract();
                let q = polar(p, home + PI, 0.6 + 1.8 * u);
                smoke(
                    fx,
                    up((q.0, q.1 + 0.9 - 0.4 * u), 0.5),
                    0.6,
                    hex(0xd9c7a8),
                    u,
                    s.seed + 120 + i,
                );
            }
        }
    }
}

/// Where a thing is at `b` that goes from key to key (each a beat and a place), gently.
fn keyed(b: f64, keys: &[(f64, f64)]) -> f64 {
    let mut at = keys[0].1;
    for w in keys.windows(2) {
        if b >= w[0].0 {
            at = lerp(w[0].1, w[1].1, eio(seg(b, w[0].0, w[1].0)));
        }
    }
    at
}

/// How big the pig is.
const PIG: f64 = 1.32;

/// The one behind the wall, its middle at `at`: a round pink pig in a winged silver helmet as big as itself. `looks` to which
/// side (-1 to 1), `slips` how far the helmet is down over its eyes, `trots` its steps.
fn piglet(fx: &mut Fx, at: bf_picture::page::strike::P3, k: f64, looks: f64, slips: f64, trots: f64) {
    let (pink, rose, dark) = (hex(0xffc2cc), hex(0xf58ea3), hex(0x7a3f4c));
    let mut t = Tool::new(Place::facing(at, 0.07 * sin(TAU * trots)).scaled(k, k));
    // its tail, a corkscrew
    let tail: Vec<P> = (0..=14)
        .map(|i| {
            let a = f64::from(i) * 0.62;
            (0.78 + 0.036 * f64::from(i), -0.12 + 0.15 * sin(a) + 0.02 * f64::from(i))
        })
        .collect();
    t.taper(&tail, 0.07 * k, 0.05 * k, rose);
    // four short legs
    for (x, step, near) in [
        (-0.62, 0.5, false),
        (0.62, 0.0, false),
        (-0.36, 0.0, true),
        (0.36, 0.5, true),
    ] {
        let lift = 0.3 * sin(TAU * (trots + step)).max(0.0) * f64::from(trots > 0.0);
        let y = if near { -1.12 } else { -0.98 } + lift;
        t.taper(&[(x, -0.5), (x, y)], 0.2 * k, 0.16 * k, if near { pink } else { rose });
        t.dot((x, y - 0.05), 0.17 * k, dark);
    }
    t.oval((0.0, -0.28), 0.92, 0.68, mix(pink, rose, 0.35));
    // its head, turned
    let x = 0.17 * looks;
    t.oval((x, 0.32), 0.7, 0.58, pink);
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                (x + side * 0.5, 0.62),
                (x + side * 1.08, 0.6),
                (x + side * 1.0, 0.24),
                (x + side * 0.62, 0.22),
            ],
            rose,
        );
        let e = (x + side * 0.27 + 0.07 * looks, 0.42);
        t.dot(e, 0.16 * k, WHITE);
        t.dot((e.0 + 0.07 * looks, e.1 - 0.01), 0.085 * k, INK).flat();
        t.dot((x + side * 0.46, 0.1), 0.1 * k, rose).flat();
    }
    // the helmet: much too big
    let (hx, hy) = (0.55 * x, lerp(0.8, 0.26, slips));
    let steel = hex(0xe6ebf5);
    for side in [-1.0, 1.0] {
        let w = |x: f64, y: f64| (hx + side * x, hy + y);
        t.slab(
            &[
                w(0.6, 0.2),
                w(0.98, 0.32),
                w(1.62, 0.86),
                w(1.34, 0.92),
                w(1.5, 1.32),
                w(1.16, 1.18),
                w(1.12, 1.62),
                w(0.62, 0.95),
            ],
            WHITE,
        );
        for (p, q) in [((0.8, 0.5), (1.3, 0.8)), ((0.76, 0.7), (1.2, 1.1))] {
            t.rod(w(p.0, p.1), w(q.0, q.1), 0.04 * k, hex(0xaab4cc)).flat();
        }
    }
    let mut dome: Vec<P> = (0..=12)
        .map(|i| {
            let a = PI * f64::from(i) / 12.0;
            (hx + 0.9 * cos(a), hy + 0.98 * sin(a))
        })
        .collect();
    dome.push((hx - 0.88, hy - 0.06));
    dome.push((hx + 0.88, hy - 0.06));
    t.slab(&dome, steel).metal();
    t.rod((hx, hy + 0.1), (hx, hy + 0.9), 0.05 * k, GOLD).flat();
    t.taper(&[(hx - 0.92, hy), (hx + 0.92, hy)], 0.14 * k, 0.14 * k, GOLD)
        .metal();
    t.dot((hx, hy + 1.02), 0.15 * k, GOLD).metal();
    // and its snout, before everything
    let n = (1.5 * x, 0.08);
    t.oval(n, 0.32, 0.23, rose);
    for side in [-1.0, 1.0] {
        t.dot((n.0 + 0.12 * side, n.1), 0.06 * k, dark).flat();
    }
    fx.tool(t);
}

/// What SHIELD CHARGE leaves: a lane ploughed bare right across the page, its paper curled up along both sides, and rubble at
/// its end.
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
}

// ---- SPLITTING THE ANVIL

/// When the anvil lands, and when the sword splits it: beats from the one.
const LANDS: f64 = -3.0;
const SPLITS: f64 = -0.55;

/// How much bigger than its drawing below the anvil is, and the sword that splits it.
const HUGE: f64 = 0.98;
const CLEAVER: f64 = 1.25;

/// What runs out of it: metal nearly white with heat, from its edge to its heart, and what it is when it has gone cold.
const MOLTEN: [Col; 4] = [hex(0xd9a441), hex(0xffd978), hex(0xfff0bf), hex(0xfffdf2)];
const SILVER: Col = hex(0xdfe5f0);
const LEAD: Col = hex(0x8b91a4);
/// The anvil: brighter than its other iron, for the lamp is down as it lands.
const BLOCK: Col = hex(0xa7b1ca);
const BLOCK_HI: Col = hex(0xe9eefa);

/// Where the anvil's middle comes down: on the shooter's side of those it strikes, as near to them as there is room, where
/// the camera has them all; and which way its horn points, away from them.
fn middle(s: &Strike) -> (P, f64) {
    let struck: Vec<P> = if s.blows.is_empty() {
        s.foes.iter().map(|b| b.at).collect()
    } else {
        s.blows.iter().map(|b| b.at).collect()
    };
    let n = struck.len().max(1) as f64;
    let c = struck.iter().fold((0.0, 0.0), |c, p| (c.0 + p.0 / n, c.1 + p.1 / n));
    let to_me = if s.me.0 >= c.0 { 1.0 } else { -1.0 };
    let mut best = (f64::MIN, (0.5 * s.page.0, 0.5 * s.page.1));
    for i in 0..11 {
        for j in 0..13 {
            let (dx, dy) = (2.0 + 0.5 * f64::from(i), -1.6 + 0.5 * f64::from(j));
            let p = (c.0 + to_me * dx, c.1 + dy);
            if !(3.4..s.page.0 - 3.4).contains(&p.0) || !(4.2..s.page.1 - 2.2).contains(&p.1) {
                continue;
            }
            // (from the ball's middle to the iron, which lies 6 wide once it is split, more of it on its horn's side)
            let room = (s.foes.iter().chain(&s.mates))
                .map(|b| {
                    let out = |d: f64, half: f64| (d.abs() - half).max(0.0);
                    dist(
                        (0.0, 0.0),
                        (out(b.at.0 - p.0 - 0.5 * to_me, 3.2), out(b.at.1 - p.1, 1.4)),
                    )
                })
                .fold(1.4, f64::min);
            let score = room - 0.22 * (dx - 2.5).abs() - 0.08 * (dy - 1.0).abs();
            if score > best.0 {
                best = (score, p);
            }
        }
    }
    (best.1, to_me)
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
    let (c, horn) = middle(s);
    let foot = (c.0, c.1 + 1.35);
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
        fx.shock(foot, 5.6, seg(landed, 0.0, 0.5), WHITE);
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
            let out = side * horn;
            let turned = out * (0.30 * open + 0.22 * sinks);
            let base = (foot.0 + out * (0.55 * open), foot.1 + y + 0.9 * sinks);
            // (it swings about its foot's outer corner)
            let place = Place::facing(up(base, h), turned)
                .scaled(horn * HUGE * (1.0 - 0.45 * sinks), HUGE * (1.0 - 0.75 * sinks));
            let mut t = Tool::new(place);
            t.slab(half, mix(BLOCK, INK, 0.7 * sinks));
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
            t.slab(top, mix(BLOCK_HI, INK, 0.6 * sinks)).metal();
            if side < 0.0 {
                t.bar(-1.85, 2.0, -1.45, 2.3, IRON_LO).flat();
            }
            if open > 0.0 {
                // its inside glows
                let cut: Vec<P> = half[..6].to_vec();
                let mut glow = cut.clone();
                glow.extend(cut.iter().rev().map(|p| (p.0 + side * 0.34, p.1)));
                t.slab(&glow, mix(MOLTEN[1], LEAD, sinks)).flat();
                let mut core = cut.clone();
                core.extend(cut.iter().rev().map(|p| (p.0 + side * 0.15, p.1)));
                t.slab(&core, mix(MOLTEN[3], SILVER, sinks)).flat();
            } else if hot > 0.0 && side > 0.0 {
                // where the sword will go in it glows already
                t.taper(&half[..6], 0.09 * hot, 0.02, mix(MOLTEN[0], MOLTEN[2], hot))
                    .flat();
            }
            fx.tool(t);
        }
    }
    falling_sword(fx, s, foot);
    if split >= 0.0 {
        let top = (foot.0, foot.1 - 2.5 * HUGE);
        fx.star(up(top, LOW + 0.3), 2.6, MOLTEN[2], split, s.seed + 4);
        flare(fx, up(top, 2.6), MOLTEN[1], 1.0, 4.0, split);
        fx.splash(up(top, 2.4), None, split, 0.8, 9, 9.0, MOLTEN[2], s.seed + 5);
        fx.chips(up(top, 2.4), None, split, 1.1, 12, 12.0, IRON, s.seed + 6);
        fx.lit(
            up(foot, 1.5),
            MOLTEN[1],
            1.0 * seg(split, 0.0, 0.15) * (1.0 - sinks),
            3.5,
        );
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
    let over = (foot.0, foot.1 - 7.0);
    let k = CLEAVER;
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
    (line, pow(seg(s.b, SPLITS, lands(b)), 0.8))
}

/// The cracks: black lips, and metal running in them that is white with heat; it cools to a silver vein, and stays.
fn lava(fx: &mut Fx, s: &Strike) {
    let (c, _) = middle(s);
    let foot = (c.0, c.1 + 1.35);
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
            (0.92, hex(0x2a2430), false),
            (0.66, mix(LEAD, MOLTEN[0], hot), false),
            (0.50, mix(SILVER, MOLTEN[2], hot), hot > 0.05),
            (0.22, mix(WHITE, MOLTEN[3], hot), hot > 0.05),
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
            if lit {
                fx.light().poly(&poly, col, 0.6 * glow);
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
                pen.stroke(&[*q, e], 0.34, 0.05, hex(0x2a2430), 1.0);
                pen.stroke(
                    &[*q, polar(*q, a, 0.6 * dist(*q, e))],
                    0.18,
                    0.03,
                    mix(SILVER, MOLTEN[2], hot),
                    1.0,
                );
            }
        }
        if s.b < lands(b) {
            let head = along_path(&line, run).0;
            fx.pool(head, 2.2, MOLTEN[1], 0.7);
            fx.lit(up(head, 1.6), MOLTEN[1], 0.8, 2.6);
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
            // (a splat of metal: white, and silver when it is cold)
            fx.paper()
                .poly(&shape(1.75), hex(0x2a2430), 1.0)
                .poly(&shape(1.58), mix(LEAD, MOLTEN[0], hot), 1.0)
                .poly(&shape(1.4), mix(SILVER, MOLTEN[2], hot), 1.0);
        }
    }
}

/// The page bursts under a ball: a crown of white-hot metal, the ball thrown up on it and down again into what is left, and
/// out it comes dipped in silver to the middle, like a strawberry in chocolate.
fn erupts(fx: &mut Fx, s: &Strike, b: &Blow, foot: P) {
    let seed = s.seed + 80 + 13 * b.i as u64;
    let u = b.age / (1.1 * s.beat);
    fx.crown(up(b.at, LOW), 2.5, u, MOLTEN[2], seed);
    fx.splash(up(b.at, 0.6), None, b.age, 0.9, 12, 10.0, MOLTEN[3], seed + 2);
    fx.splash(up(b.at, 0.6), None, b.age, 0.8, 8, 7.5, SILVER, seed + 3);
    fx.scraps(up(b.at, 0.3), b.age, 1.2, 8, 9.0, SCRAP, seed + 1);
    fx.lit(
        up(b.at, 2.4),
        MOLTEN[1],
        1.2 * seg(b.now, -0.02, 0.06) * (1.0 - eio(seg(u, 0.5, 1.2))),
        3.4,
    );
    // it steams as it cools
    for i in 0..5u64 {
        let u = seg(b.age, (0.6 + 0.16 * i as f64) * s.beat, (1.9 + 0.2 * i as f64) * s.beat);
        let p = polar(b.at, i as f64 * TAU / 5.0 + rnd(seed, 60 + i), 1.35);
        if u > 0.0 {
            smoke(
                fx,
                up((p.0, p.1 - 1.4 * eo(u)), 0.9),
                0.75,
                hex(0xf2f4f8),
                u,
                seed + 20 + i,
            );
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
        return;
    }
    let lands = b.age - 0.03 - long;
    fx.splash(up(b.at, 0.8), None, lands, 0.6, 9, 6.5, SILVER, seed + 71);
    // set hard, until it shakes the shell off
    let cracks = 3.0 - 0.12 * (b.i % 3) as f64;
    let shakes = s.on(cracks - 0.45, cracks) * f64::from(s.b < cracks);
    if shakes > 0.0 {
        fx.pose(
            b.ball,
            Pose {
                off: (0.07 * sin(s.t * 50.0) * shakes, 0.0),
                ..Pose::REST
            },
        );
    }
    if s.b < cracks {
        let sets = seg(lands, 0.0, 0.5 * s.beat);
        let n = 14;
        // (its wavy upper edge, and drops running down from it)
        let edge =
            |x: f64| -0.02 + 0.13 * sin(5.2 * x + rnd(seed, 40) * 6.0) - 0.12 * (1.0 - pop(seg(lands, 0.0, 0.2)));
        let r = 1.07;
        let mut pts: Vec<P> = (0..=n)
            .map(|i| {
                let x = lerp(-1.0, 1.0, f64::from(i) / f64::from(n));
                (r * x, edge(x) * (1.0 - x.abs().min(1.0) * 0.3))
            })
            .collect();
        pts.extend((1..n).map(|i| polar((0.0, 0.0), -PI * f64::from(i) / f64::from(n), r)));
        let c = (b.at.0 + 0.07 * sin(s.t * 50.0) * shakes, b.at.1);
        let mut t = Tool::new(Place::facing(up(c, MID + 0.12), 0.0));
        t.slab(&pts, mix(MOLTEN[2], SILVER, sets)).metal();
        // (one long light down its side)
        t.taper(&[(-0.74, -0.24), (-0.6, -0.55), (-0.36, -0.78)], 0.08, 0.04, WHITE)
            .flat();
        fx.tool(t);
    } else {
        fx.chips(
            up(b.at, MID + 0.4),
            None,
            s.since(cracks),
            0.7,
            14,
            8.0,
            SILVER,
            seed + 72,
        );
    }
}
