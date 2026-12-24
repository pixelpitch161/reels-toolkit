//! EUPHONIUM's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Human cannonball (curve, area): the comic cannonball.
//! - LV2, MARCHING ORDERS (3 shots): three shells, one a beat.
//! - LV3, IDENTITY CRISIS (trick): copies the enemy's last special and fires it back.
//! - LOW, NOT A TUBA (fan): a barrage over the enemy side.
//!
//! What is drawn, out of its comic book (amber shells, crooked stars, dots of print), its circus, and its trouble that
//! everybody takes it for something else: a circus cannon and the note who flies out of it in a crash helmet and a cape,
//! three times: it goes off with a bang, sticks head down in the page and gives up with a white flag (or, when that comes
//! round again, goes clean through the page, and leaves a hole in its own shape); or it leaves its
//! helmet and its cape on the enemy, who takes off in them, goes once round, up, and looks down, and whose parachute opens
//! when it is far too late; or somebody has put the birthday cake into the same barrel, and the enemy wears it, a pair of legs in it, and at last the cherry; three bombs
//! in the same helmet and cape who march up, bow and blow up, so that only their boots stay, and the capes, which come down
//! last; black glasses, a pink nose and a moustache for the time it plays the enemy; and a balloon that it bends into a
//! horn, shakes its head at, and bends again: a poodle. They jump at the enemies and pop, all but one, who lifts its leg.

use super::horn::{drawing, flare, smoke};
use bf_core::dmath::pow;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, On, P3, Pen, Place, Pose, Shot, Show, Stand, Strike, Tool, WHITE,
    Wants, blob, hex, jagged, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(human_cannonball).hit(SHELLED),
    lv2: Act::new(marching_orders).marks(boots).hit(SHELLED),
    lv3: Act::new(identity_crisis).marks(glasses).hit(SHELLED),
    low: Act::new(not_a_tuba)
        .marks(rubber)
        .hit(BOING)
        .camera(Wants::Shooter((2.2, -0.4), 3.2), -4.0, -2.0),
    ..Show::STUB
};

/// What the shared hit adds: the show's own comic stars are the stars.
const SHELLED: Hit = Hit {
    star: 0.0,
    dust: 0.3,
    ..Hit::SOFT.in_col(GLOW)
};

/// A balloon that jumps at a ball: the jolt and a little light, no star, no dust.
const BOING: Hit = Hit {
    light: 0.5,
    ..Hit::JOLT
};

/// Its brass: lit, plain, dark.
const AMBER_HI: Col = hex(0xffe08a);
const AMBER: Col = hex(0xf0ac20);
const AMBER_LO: Col = hex(0x9c5e0a);
/// What burns in a comic book: the outside of its stars, and their heart.
const MOLTEN: Col = hex(0xff6a14);
/// A fold of a cape of that colour.
const FOLD: Col = hex(0xb63c08);
const CREAM: Col = hex(0xfff4d6);
/// The light it all throws.
const GLOW: Col = hex(0xffa838);
/// Its iron and leather: lit, plain.
const COAL_HI: Col = hex(0x5c5468);
const COAL: Col = hex(0x2a2430);
/// The leather of its bombs' boots.
const LEATHER: Col = hex(0x9a5a28);
/// A note's own black, and the shine on it.
const NOTE: Col = hex(0x1b161d);
const SHINE: Col = hex(0x6d6472);
/// Its smoke.
const REEK: Col = hex(0xb9a48e);
/// A burn in the paper.
const BURN: Col = hex(0x4a2a12);

// ---- What all four are made of

/// A comic book's explosion at `at`, `r` from its middle to its longest points, `age` seconds after it went off (on the
/// video's clock: it plays while the picture stands still): a crooked star with an ink edge in three flat
/// layers that jumps out, stands there, and shrinks away into lumps of smoke, dots of print round it. It lies under the
/// balls.
fn kaboom(fx: &mut Fx, at: P, r: f64, age: f64, seed: u64) {
    if !(0.0..1.1).contains(&age) || !fx.seen(at, 1.7 * r) {
        return;
    }
    // (more than half of it is there with the blow itself)
    let grown = 0.62 + 0.38 * pop(seg(age, 0.0, 0.08)) + 0.05 * seg(age, 0.1, 0.4);
    let gone = ei(seg(age, 0.36, 0.60));
    dots(&mut fx.paper(), at, r * grown, (1.0 - seg(age, 0.30, 0.85)).sqrt());
    if gone < 1.0 {
        let mut t = Tool::new(Place::facing(up(at, LOW), 0.0));
        for (j, (share, col)) in [(1.0, MOLTEN), (0.76, AMBER), (0.46, CREAM)].into_iter().enumerate() {
            let j = j as u64;
            let long = r * grown * share * (1.0 - gone);
            let pts = jagged((0.0, 0.0), long, 11, 0.56, 0.34, 0.13 * j as f64, seed + j);
            t.slab(&pts, col);
            if j > 0 {
                t.flat();
            }
        }
        fx.tool(t);
    }
    for i in 0..5u64 {
        let an = i as f64 * TAU / 5.0 + 0.9 * rnd(seed, 40 + i);
        let p = polar(at, an, r * lerp(0.35, 0.95, eo(seg(age, 0.2, 1.0))));
        let u = seg(age, 0.22, 0.95 + 0.15 * rnd(seed, 50 + i));
        smoke(
            fx,
            up((p.0, p.1 - 0.5 * u), LOW + 0.1),
            0.24 * r,
            REEK,
            u,
            seed + 60 + i,
        );
    }
    flare(fx, up(at, LOW), GLOW, 0.7, 1.9 * r, age);
    fx.shock(at, 1.5 * r, seg(age, 0.0, 0.42), AMBER_HI);
}

/// How far apart the dots of print stand, in balls.
const PITCH: f64 = 0.40;

/// Dots of print round `at`: big at `r`, smaller and smaller outward, `k` of their size.
fn dots(pen: &mut Pen, at: P, r: f64, k: f64) {
    if k <= 0.02 {
        return;
    }
    let n = (1.6 * r / PITCH).ceil() as i32;
    for i in -n..=n {
        for j in -n..=n {
            let p = (
                at.0 + 0.707 * PITCH * f64::from(i + j),
                at.1 + 0.707 * PITCH * f64::from(i - j),
            );
            let d = dist(p, at);
            if (0.72 * r..1.5 * r).contains(&d) {
                let big = 0.19 * (1.0 - seg(d, 0.8 * r, 1.5 * r)) * k;
                if big > 0.02 {
                    pen.disc(p, big, MOLTEN, 0.75);
                }
            }
        }
    }
}

/// A fuse's sparkle at `c` on the page of `t`: a small star, another in every drawing.
fn sparkle(t: &mut Tool, c: P, r: f64, now: f64, seed: u64) {
    let d = drawing(now) + seed;
    t.slab(&jagged(c, r, 6, 0.42, 0.5, rnd(d, 1) * TAU, d), MOLTEN).flat();
    t.slab(&jagged(c, 0.62 * r, 6, 0.45, 0.4, rnd(d, 2) * TAU, d + 1), CREAM)
        .flat();
}

/// Which way a thing that stands upright on the screen faces when it goes `way`: 1 to the right, -1 to the left.
fn faces(way: f64) -> f64 {
    if cos(way) >= 0.0 { 1.0 } else { -1.0 }
}

/// The place `r` from `c` with the most room round it, looked for from the angle `first` on: on the page, no ball near, at
/// most `above` higher than `c`.
fn room(s: &Strike, c: P, r: f64, first: f64, above: f64) -> P {
    let mut best = (f64::MIN, c);
    for i in 0..12 {
        let p = polar(c, first + f64::from(i) * TAU / 12.0, r);
        let on = (1.2..s.page.0 - 1.2).contains(&p.0) && (c.1 - above..s.page.1 - 1.0).contains(&p.1);
        let near = (s.foes.iter().chain(&s.mates))
            .map(|b| dist(b.at, p))
            .fold(2.6, f64::min);
        if on && near > best.0 + 1e-6 {
            best = (near, p);
        }
    }
    best.1
}

// ---- Human cannonball: the human cannonball

/// When the cannon is loaded and when it goes off, beats from the one; and how long after its last bounce the note that flew
/// sticks in the page.
const LOADED: f64 = -3.0;
const THUMP: f64 = -2.0;
const STICKS: f64 = 0.6;
/// How far the cannon's mouth is from the pin its barrel turns on.
const MOUTH: f64 = 1.5;

/// The circus cannon as it stands now.
struct Gun {
    /// The pin its barrel turns on, its height over the page, its size.
    at: P,
    h: f64,
    k: f64,
    /// The angle its barrel points at: up the screen, toward the enemy's side.
    tilt: f64,
    dir: f64,
}

impl Gun {
    fn new(s: &Strike) -> Gun {
        let dir = faces(s.way);
        let out = eo(seg(s.b, -4.0, -3.5)) * (1.0 - ei(seg(s.b, -1.1, -0.7)));
        let at = off(s.me, s.way, lerp(0.4, 1.95, out), 0.0);
        // cranked up in three clicks
        let clicks: f64 = (0..3)
            .map(|i| pop(seg(s.b, -3.7 + 0.2 * f64::from(i), -3.6 + 0.2 * f64::from(i))))
            .sum();
        let raised = 0.25 + 0.27 * clicks;
        let near = (s.foes.iter().chain(&s.mates))
            .filter(|b| b.ball != s.who)
            .any(|b| dist(b.at, at) < 2.2);
        Gun {
            at,
            h: if near { LOW } else { MID },
            k: 0.95 * pop(seg(s.b, -4.0, -3.75)) * (1.0 - ei(seg(s.b, -1.0, -0.7))),
            tilt: if dir > 0.0 { -raised } else { PI + raised },
            dir,
        }
    }

    fn mouth(&self) -> P {
        polar(self.at, self.tilt, MOUTH * self.k)
    }
}

/// The turn: the cannon rolls out and is cranked up; the note jumps out onto the ball, bows, dives into the barrel and is
/// shot up to our nose, where it hangs for a moment, swimming; it comes down on the ball in the painted ring, bounces off,
/// sticks head down in the page and gives up.
fn human_cannonball(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let touch = shot.at(1.0).0;
    let way = angle(s.me, touch);
    let kind = s.nth % 3;
    let heir = heir(s);
    let c = s.blows.first().map_or(touch, |b| b.at);
    target(fx, s, touch);
    fx.no_ring();
    let gun = Gun::new(s);
    if gun.k > 0.05 {
        cannon(fx, s, &gun);
    }
    if s.b >= THUMP && s.b < 0.0 && kind == 2 {
        cake_flies(fx, s, shot, &gun);
    } else if s.b < 0.0 {
        let (at, points, k) = flies(s, shot, &gun);
        daredevil(fx, at, points, k, s.t, 1.0, false);
        if s.b > -0.55 {
            let left = seg(s.b, -0.55, -0.3);
            fx.streaks(at, points, 3.4 * left, 0.7, WHITE, 0.8 * left);
        }
    } else {
        match kind {
            0 => {
                kaboom(fx, along(touch, s.aim.unwrap_or(touch), 0.4), 2.7, s.now, s.seed);
                fx.scorch(touch, 1.7, 0.5 * (1.0 - s.on(2.4, 3.8)), s.seed);
            }
            1 => fx.star(up(c, LOW), 2.5, AMBER, s.now, s.seed),
            _ => {}
        }
        if kind == 2 {
            splat(fx, s, c);
        } else {
            gives_up(fx, s, touch, way, heir.is_some());
        }
    }
    if let Some(b) = heir {
        superhero(fx, s, b);
    }
    // the ball it is shot from: it ducks, is kicked flat, and jumps
    let kick = s.since(THUMP);
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                s.way + PI,
                0.3 * ring(kick, 1.5, 0.5).max(0.0) + 0.12 * s.on(-2.6, THUMP),
            ),
            squash: -0.16 * seg(s.b, -2.6, -2.05) * (1.0 - seg(s.b, THUMP, THUMP + 0.1)) - 0.28 * fade(kick, 0.25),
            way: s.way,
            ..Pose::REST
        },
    );
}

/// Where the note is before the one: the middle of its head, the angle it points at with it, its size.
fn flies(s: &Strike, shot: &Shot, gun: &Gun) -> (P3, f64, f64) {
    const STANDS: f64 = 0.66;
    let up_ = -PI / 2.0;
    let into = gun.tilt + PI;
    if s.b < -3.4 {
        // it hops up onto the ball and bows
        let hop = pop(seg(s.b, -3.95, -3.72));
        let bow = gun.dir * 0.95 * bump(seg(s.b, -3.72, -3.42));
        let foot = (s.me.0, s.me.1 - 0.85);
        let head = polar(foot, up_ + bow, 2.1 * STANDS * hop);
        return (up(head, MID + 0.8), up_ + bow, STANDS * hop);
    }
    let inside = polar(gun.mouth(), into, 0.45);
    if s.b < LOADED {
        // one somersault into the barrel
        let u = seg(s.b, -3.4, LOADED);
        let from = (s.me.0, s.me.1 - 0.85 - 2.1 * STANDS);
        let p = along(from, inside, u);
        let turned = lerp(up_, into - gun.dir * TAU, eio(u));
        return (up((p.0, p.1 - 1.5 * bump(u)), MID + 1.2), turned, STANDS);
    }
    if s.b < THUMP {
        // its legs kick out of the mouth
        let kicks = 0.22 * sin(s.t * 34.0) * (1.0 - 0.6 * seg(s.b, -2.4, THUMP));
        return (up(inside, gun.h - 0.05), into + kicks, STANDS);
    }
    let x = seg(s.b, THUMP, 0.0);
    let w = 2.0 * x - 1.0;
    let u = 0.5 + 0.5 * w.signum() * pow(w.abs(), 1.6);
    let (p, way) = shot.at(u);
    let rises = seg(x, 0.0, 0.28);
    let head = 0.66 * STANDS * seg(x, 0.8, 1.0);
    let p = off(along(gun.mouth(), p, rises), way, -head, 0.0);
    let hang = bump(seg(x, 0.22, 0.80));
    // up there it swims, to and fro, and looks down
    let swims = 0.55 * hang * sin(TAU * 1.5 * x + 1.0) + 0.10 * hang * sin(s.t * 26.0);
    let start = if gun.dir > 0.0 { gun.tilt } else { gun.tilt - TAU };
    let points = turn(start, way, eio(rises)) + swims;
    (
        up(p, lerp(MID + 0.6, 6.4, sin(PI * x).max(0.0))),
        points,
        STANDS * (1.0 + 0.30 * sin(PI * x)),
    )
}

/// The note as a human cannonball: `at` the middle of its head, pointing at the angle `points` with it, `k` its size; its
/// stem its legs, a cape flying behind it as long as `flying`; `bare` with neither cape nor helmet.
fn daredevil(fx: &mut Fx, at: P3, points: f64, k: f64, t: f64, flying: f64, bare: bool) {
    if k < 0.05 {
        return;
    }
    let mut o = Tool::new(Place::along(at, points).scaled(k, k));
    let wave = |i: f64| 0.16 * flying * sin(t * 19.0 - 1.5 * i);
    if !bare {
        // the cape
        o.slab(
            &[
                (-0.30, 0.42),
                (-1.00, 0.72 + wave(1.0)),
                (-1.75, 0.86 + wave(2.0)),
                (-2.20, 0.50 + wave(3.0)),
                (-1.95, 0.14 + wave(3.2)),
                (-2.28, -0.24 + wave(3.6)),
                (-1.90, -0.56 + wave(3.0)),
                (-1.10, -0.50 + wave(2.0)),
                (-0.30, -0.36),
            ],
            MOLTEN,
        );
        o.taper(
            &[(-0.5, 0.1), (-1.2, 0.24 + wave(1.6)), (-1.9, 0.30 + wave(2.6))],
            0.05 * k,
            0.03 * k,
            FOLD,
        )
        .flat();
    }
    // its stem, its head
    o.rod((-0.42, -0.34), (-2.55, -0.10), 0.10 * k, NOTE);
    o.rod((-2.55, -0.10), (-2.62, 0.30), 0.09 * k, NOTE);
    let head: Vec<P> = (0..20)
        .map(|i| f64::from(i) * TAU / 20.0)
        .map(|a| off((0.0, 0.0), 0.28, 0.76 * cos(a), 0.62 * sin(a)))
        .collect();
    o.slab(&head, NOTE);
    o.oval((-0.34, 0.26), 0.15, 0.07, SHINE).flat();
    if !bare {
        // the crash helmet: cream with an amber stripe, a strap
        let shell: Vec<P> = (0..=12)
            .map(|i| -0.5 * PI - 0.15 + f64::from(i) * (PI + 0.3) / 12.0)
            .map(|a| (0.06 + 0.82 * cos(a), 0.74 * sin(a)))
            .collect();
        o.slab(&shell, CREAM);
        o.slab(&[(0.0, -0.16), (0.86, -0.13), (0.86, 0.13), (0.0, 0.16)], AMBER)
            .flat();
        o.bar(-0.10, -0.76, 0.06, 0.76, AMBER_LO);
    }
    fx.tool(o);
}

/// The cannon: an amber barrel with its circus stripes and a euphonium's bell for a mouth, on a red wheel. It swells as it is
/// loaded and as it holds its breath, and is thrown back as it goes off.
fn cannon(fx: &mut Fx, s: &Strike, g: &Gun) {
    let kick = s.since(THUMP);
    let back = 0.55 * fade(kick, 0.45);
    let holds = ei(seg(s.b, -2.6, THUMP)) * (1.0 - seg(s.b, THUMP, THUMP + 0.06));
    let gulp = bump(seg(s.b, LOADED - 0.05, LOADED + 0.3));
    let fat = 1.0 + 0.24 * holds + 0.18 * gulp - 0.16 * fade(kick, 0.2);
    let long = 1.0 - 0.18 * holds - 0.10 * gulp - 0.25 * fade(kick, 0.3) + 0.1 * bump(seg(kick, 0.1, 0.4));
    let shake = if holds > 0.0 {
        0.05 * holds * sin(s.t * 70.0)
    } else {
        0.0
    };
    let pin = polar(g.at, g.tilt, -back);
    let mut o = Tool::new(Place::along(up((pin.0 + shake, pin.1), g.h), g.tilt).scaled(g.k * long, g.k * fat));
    o.dot((-1.02, 0.0), 0.36 * g.k, AMBER_LO).metal();
    o.slab(&[(-0.95, -0.52), (-0.95, 0.52), (0.85, 0.66), (0.85, -0.66)], AMBER)
        .metal();
    for (x, col) in [(-0.62, CREAM), (-0.06, CREAM), (0.50, CREAM)] {
        let w = 0.52 + 0.078 * (x + 0.95) + 0.01;
        o.bar(x, -w, x + 0.26, w, col).flat();
    }
    o.bell(0.72, MOUTH, 0.64, 1.08, 0.55, AMBER);
    // the fuse in its tail
    let lit = s.b < THUMP;
    if lit {
        let left = 1.0 - s.on(-3.6, THUMP);
        let end = (-1.35 - 0.55 * left, 0.10 + 0.55 * left);
        o.taper(
            &smooth(&[(-1.2, 0.0), (-1.4, 0.30 * left), end], 4),
            0.06 * g.k,
            0.05 * g.k,
            CREAM,
        );
        sparkle(&mut o, end, 0.42, s.t, s.seed);
    }
    fx.tool(o);
    // the wheel, rolling out, thrown back by the shot
    let foot = (pin.0 - 0.12 * g.dir, pin.1 + 0.62 * g.k);
    let mut w = Tool::new(
        Place::facing(
            up(foot, g.h + 0.02),
            g.dir * 3.0 * eo(seg(s.b, -4.0, -3.5)) - g.dir * 1.6 * back,
        )
        .scaled(g.k, g.k),
    );
    w.dot((0.0, 0.0), 0.72 * g.k, COAL)
        .dot((0.0, 0.0), 0.58 * g.k, MOLTEN)
        .flat();
    for i in 0..4 {
        let a = f64::from(i) * PI / 4.0;
        w.rod(
            polar((0.0, 0.0), a, 0.56),
            polar((0.0, 0.0), a + PI, 0.56),
            0.06 * g.k,
            CREAM,
        )
        .flat();
    }
    w.dot((0.0, 0.0), 0.17 * g.k, AMBER).metal();
    fx.tool(w);
    // thump: a flat star at the mouth, a smoke ring, smoke
    if kick >= 0.0 {
        let m = g.mouth();
        fx.star(up(m, MID + 0.3), 1.9, AMBER, kick, s.seed + 3);
        fx.flash(up(m, MID), GLOW, 0.9, 4.0, kick);
        let u = seg(kick, 0.0, 0.55);
        if u < 1.0 {
            let c = polar(m, g.tilt, 1.6 * eo(u));
            fx.ring3(up(c, MID + 1.6), 0.6 + 1.0 * eo(u), 0.26 * (1.0 - u), REEK, 1.0 - u * u);
        }
        for i in 0..4u64 {
            let p = polar(
                m,
                g.tilt + 0.9 * rnd2(s.seed, 20 + i),
                0.4 + 0.9 * eo(seg(kick, 0.0, 0.7)),
            );
            smoke(
                fx,
                up(p, g.h + 0.4),
                0.5,
                REEK,
                seg(kick, 0.02 * i as f64, 0.8),
                s.seed + 30 + i,
            );
        }
    }
}

/// The ring somebody paints round where it will come down: eight dashes and four wedges that turn and close in on it.
fn target(fx: &mut Fx, s: &Strike, at: P) {
    let drawn = seg(s.b, -3.3, -2.5);
    let left = if s.b < 0.0 { 1.0 } else { 1.0 - seg(s.age, 0.0, 0.18) };
    if drawn <= 0.0 || left <= 0.0 {
        return;
    }
    let at = s.aim.unwrap_or(at);
    let r = lerp(3.1, 1.95, eio(seg(s.b, -1.6, -0.1)));
    let round = 0.5 * s.b;
    let mut pen = fx.paper();
    for i in 0..8 {
        let a = round + f64::from(i) * TAU / 8.0;
        let on = seg(drawn, f64::from(i) / 10.0, f64::from(i) / 10.0 + 0.2);
        if on > 0.0 {
            pen.arc(at, r, 0.20, a, a + 0.50 * on, INK, 0.85 * left);
            pen.arc(at, r, 0.10, a + 0.03, a + 0.03 + 0.44 * on, MOLTEN, left);
        }
    }
    for i in 0..4 {
        let a = round + 0.64 + f64::from(i) * TAU / 4.0;
        let on = pop(seg(drawn, 0.6 + 0.1 * f64::from(i), 0.8 + 0.1 * f64::from(i)));
        if on > 0.05 {
            let wedge = |k: f64| {
                [
                    polar(at, a, r - 0.55 * k * on),
                    polar(at, a - 0.13 * k, r + 0.25 * k * on),
                    polar(at, a + 0.13 * k, r + 0.25 * k * on),
                ]
            };
            pen.poly(&wedge(1.35), INK, 0.85 * left);
            pen.poly(&wedge(0.85), AMBER, left);
        }
    }
}

// ---- Human cannonball, the second time: the enemy has its helmet and its cape now

/// When the enemy takes off in them, when it has run out of sky, when it looks down, and when it is back on the page: beats
/// after the hit.
const TAKES_OFF: f64 = 0.5;
const UP_THERE: f64 = 1.55;
const LOOKS_DOWN: f64 = 1.85;
const BACK: f64 = 2.1;
/// Its way: once round over its mat, and up; to the side it is shot at, in balls.
const LOOP: [P; 10] = [
    (0.0, 0.0),
    (1.15, -0.15),
    (1.95, -1.05),
    (1.35, -2.15),
    (0.0, -2.4),
    (-1.3, -1.75),
    (-1.15, -0.65),
    (-0.2, -0.55),
    (0.2, -1.6),
    (0.0, -2.9),
];

/// Whom the note leaves its helmet and its cape to: the one it hits, if that one is still there afterwards.
fn heir(s: &Strike) -> Option<&Blow> {
    s.blows.first().filter(|b| s.nth % 3 == 1 && !b.popped && !b.shielded)
}

/// The enemy `b` in the note's helmet and cape. It looks at itself; it takes off, its head first, goes round, goes up, hangs
/// there and swims a little; it looks down, and falls like a stone; and there it lies as its parachute opens.
fn superhero(fx: &mut Fx, s: &Strike, b: &Blow) {
    let lost = (s.blows.iter()).any(|x| x.ball == b.ball && x.popped && x.landed());
    if !b.landed() || lost {
        return;
    }
    let (c, d) = (b.at, s.dir());
    let north = -PI / 2.0;
    let way: Vec<P> = smooth(&LOOP, 6).iter().map(|p| (d * p.0, p.1)).collect();
    let u = s.on(TAKES_OFF, UP_THERE);
    let (p, goes) = along_path(&way, eio(u));
    let falls = ei(s.on(LOOKS_DOWN, BACK));
    let hangs = s.on(UP_THERE, UP_THERE + 0.1) * (1.0 - s.on(LOOKS_DOWN, LOOKS_DOWN + 0.05));
    let by = (p.0, p.1 * (1.0 - falls) + 0.12 * hangs * sin(s.t * 14.0));
    let flies = s.on(TAKES_OFF, TAKES_OFF + 0.15) * (1.0 - s.on(UP_THERE - 0.1, UP_THERE + 0.05));
    // where its head points: up the page, along its way, and up again; it tries the helmet on
    let looks = 0.35 * bump(s.on(0.12, 0.26)) - 0.35 * bump(s.on(0.26, 0.42));
    let swims = 0.2 * hangs * sin(s.t * 21.0);
    let head = turn(north, goes, flies) + d * looks + swims;
    // where the cape hangs or flies: down the page, behind it, and up as it falls
    let drop = s.on(LOOKS_DOWN, LOOKS_DOWN + 0.1) * (1.0 - s.on(BACK + 0.05, BACK + 0.3));
    let trails = if drop > 0.0 {
        lerp(PI / 2.0, north + 2.0 * PI, drop)
    } else {
        turn(PI / 2.0, goes + PI, flies)
    };
    let lands = s.since(BACK);
    let left = 1.0 - ei(s.on(3.5, 3.85));
    let at = |h: f64| up((c.0 + by.0, c.1 + by.1), h + 0.3 * -by.1);
    let worn = pop(s.on(0.02, 0.16)) * left;
    if worn > 0.05 {
        // the cape, behind it
        let wave = |i: f64| (0.10 + 0.16 * flies.max(drop)) * sin(s.t * 19.0 - 1.5 * i);
        let long = lerp(0.82, 1.15, flies.max(drop));
        let mut o = Tool::new(Place::along(at(LOW), trails).scaled(worn * long, worn));
        o.slab(
            &[
                (-0.10, 0.86),
                (0.90, 1.08 + wave(1.0)),
                (1.75, 1.26 + wave(2.0)),
                (2.50, 0.98 + wave(3.0)),
                (2.18, 0.42 + wave(3.2)),
                (2.62, -0.10 + wave(3.4)),
                (2.20, -0.52 + wave(3.6)),
                (2.44, -1.06 + wave(3.0)),
                (1.60, -1.20 + wave(2.0)),
                (0.80, -1.02 + wave(1.0)),
                (-0.10, -0.86),
            ],
            MOLTEN,
        );
        for y in [0.42, -0.36] {
            o.taper(
                &[(0.9, y), (1.6, 1.15 * y + wave(1.6)), (2.1, 1.3 * y + wave(2.6))],
                0.09,
                0.04,
                FOLD,
            )
            .flat();
        }
        fx.tool(o);
        // the crash helmet, on its head: cream with an amber stripe, a strap; askew when it is back
        let askew = 0.42 * d * eo(s.on(BACK, BACK + 0.15));
        let mut o = Tool::new(Place::along(at(MID + 0.55), head + askew).scaled(worn, worn));
        let arc = |x: f64, rx: f64, ry: f64| {
            (0..=12)
                .map(|i| PI * (f64::from(i) / 12.0 - 0.5))
                .map(move |a| (x + rx * cos(a), ry * sin(a)))
        };
        let shell: Vec<P> = arc(0.36, 0.86, 1.12).chain(arc(0.36, 0.16, 1.0).rev()).collect();
        o.slab(&shell, CREAM);
        o.slab(&[(0.54, -0.2), (1.21, -0.17), (1.21, 0.17), (0.54, 0.2)], AMBER)
            .flat();
        let brim: Vec<P> = arc(0.36, 0.18, 1.14).chain(arc(0.24, 0.16, 1.1).rev()).collect();
        o.slab(&brim, AMBER_LO);
        fx.tool(o);
    }
    if s.b < TAKES_OFF {
        // (what a fine helmet)
        let q = at(MID + 1.0);
        fx.star((q.0 + 0.5 * d, q.1 - 0.8, q.2), 0.9, WHITE, s.since(0.26), s.seed + 5);
    }
    fx.dust((c.0, c.1 + 0.8), 1.5, s.on(TAKES_OFF, TAKES_OFF + 0.5), s.seed + 6);
    if flies > 0.0 {
        fx.streaks(at(LOW), goes, 2.6 * flies, 0.8, WHITE, 0.75 * flies);
    }
    fx.pose(
        b.ball,
        Pose {
            off: by,
            lift: 0.3 * -by.1,
            roll: (head - north).to_degrees(),
            squash: 0.14 * flies + 0.16 * bump(s.on(LOOKS_DOWN, BACK)) - 0.34 * fade(lands, 0.18),
            way: if lands >= 0.0 { PI / 2.0 } else { head },
            ..Pose::REST
        },
    );
    if lands >= 0.0 {
        thud(fx, c, 1.5, lands, s.seed + 7);
        fx.cracks((c.0, c.1 + 0.6), 1.9, 7, 1.0, 0.75 * (1.0 - s.on(3.6, 4.2)), s.seed + 8);
        fx.star(up(c, LOW), 1.9, AMBER, lands, s.seed + 9);
        too_late(fx, s, (c.0, c.1 - 0.95), BACK, 1.25 * left);
    }
}

// ---- Human cannonball, the third time: somebody has put the cake into the same barrel

const ICING: Col = hex(0xfff8ee);
const PINK: Col = hex(0xff7fb0);
const SPONGE: Col = hex(0xf0bd58);
const CHERRY: Col = hex(0xe5173c);
/// When the cherry comes.
const PLOP: f64 = 1.5;

/// One layer of it on the page of `t`: `w` to each side, from `y0` up to `y1`, and icing that runs down from its top.
fn layer(t: &mut Tool, w: f64, y0: f64, y1: f64, col: Col, runs: Col) {
    t.slab(&[(-w, y0), (w, y0), (0.97 * w, y1), (-0.97 * w, y1)], col);
    let mut drip = vec![
        (-1.03 * w, y1 - 0.12),
        (-0.9 * w, y1 + 0.14),
        (0.9 * w, y1 + 0.14),
        (1.03 * w, y1 - 0.12),
    ];
    for i in 0..=8 {
        let x = w * (1.0 - 0.25 * f64::from(i));
        let deep = if i % 2 == 0 { 0.52 } else { 0.2 };
        drip.push((x, y1 - deep * (y1 - y0).min(1.0)));
    }
    t.slab(&drip, runs);
}

/// A cherry on its stalk at `c`.
fn cherry(t: &mut Tool, c: P, r: f64) {
    t.taper(
        &[(c.0, c.1 + 0.7 * r), (c.0 + 0.5 * r, c.1 + 2.0 * r)],
        0.13 * r,
        0.09 * r,
        hex(0x4a8f2a),
    )
    .flat();
    t.dot(c, r, CHERRY);
    t.oval((c.0 - 0.35 * r, c.1 + 0.35 * r), 0.26 * r, 0.18 * r, WHITE)
        .flat();
}

/// The cake in the air: three storeys of it, two candles alight, and the note looking out at the top, who had not expected company.
fn cake_flies(fx: &mut Fx, s: &Strike, shot: &Shot, gun: &Gun) {
    let x = seg(s.b, THUMP, 0.0);
    let w = 2.0 * x - 1.0;
    let u = 0.5 + 0.5 * w.signum() * pow(w.abs(), 1.6);
    let (p, way) = shot.at(u);
    let rises = seg(x, 0.0, 0.3);
    let p = off(along(gun.mouth(), p, rises), way, -1.3 * seg(x, 0.75, 1.0), 0.0);
    let k = lerp(0.35, 0.92, eo(rises)) * (1.0 + 0.28 * sin(PI * x));
    let h = lerp(MID + 0.8, 6.0, sin(PI * x).max(0.0));
    let tips = 0.2 * sin(TAU * 1.3 * x) - 0.45 * gun.dir * seg(x, 0.72, 1.0);
    let place = Place::facing(up(p, h), tips).scaled(k, k);
    daredevil(
        fx,
        up(place.point((0.0, 2.05)), h - 0.1),
        -PI / 2.0 + tips + 0.12 * sin(s.t * 21.0),
        0.72 * k,
        s.t,
        0.8,
        false,
    );
    let mut t = Tool::new(place);
    t.oval((0.0, -1.45), 2.15, 0.26, hex(0xdfe7f2)).metal();
    layer(&mut t, 1.8, -1.4, -0.4, PINK, ICING);
    layer(&mut t, 1.25, -0.4, 0.5, ICING, PINK);
    layer(&mut t, 0.78, 0.5, 1.25, PINK, ICING);
    for x in [-1.0, 1.0] {
        // the candles
        t.bar(x * 1.02 - 0.1, 0.55, x * 1.02 + 0.1, 1.15, ICING);
        t.oval((x * 1.02, 1.38 + 0.05 * sin(s.t * 40.0 + x)), 0.15, 0.25, MOLTEN)
            .hot();
        cherry(&mut t, (x * 1.5, -0.2), 0.2);
    }
    fx.tool(t);
    fx.streaks(up(p, h - 0.3), way, 4.0 * bump(x), 1.6, WHITE, 0.8 * bump(x));
}

/// SPLAT, on the ball at `c`: cream in all directions, slices that land on their backs, blobs of it for whoever else is hit; the ball
/// wears the top storey, in which somebody kicks with his legs; and when all is quiet the cherry comes down.
fn splat(fx: &mut Fx, s: &Strike, c: P) {
    let gone = 1.0 - ei(s.on(3.3, 3.75));
    let d = s.dir();
    let grown = 0.55 + 0.45 * pop(seg(s.now, 0.0, 0.12));
    // what lies round it
    if gone > 0.05 {
        let mut t = Tool::new(Place::page(LOW - 0.3));
        for i in 0..11u64 {
            let a = TAU * (i as f64 + 0.35 * rnd(s.seed, 30 + i)) / 11.0;
            let big = (0.62 + 0.2 * rnd(s.seed, 50 + i)) * gone;
            let col = if i % 2 == 0 { ICING } else { PINK };
            t.dot(
                polar(c, a, (1.45 + 0.45 * rnd(s.seed, 70 + i)) * grown * gone),
                big,
                col,
            );
        }
        fx.tool(t);
    }
    let u = 0.16 + 0.84 * seg(s.now, 0.0, 0.75);
    fx.crown(up(c, LOW - 0.2), 4.0, u, PINK, s.seed);
    fx.crown(up(c, LOW - 0.1), 3.1, u, ICING, s.seed + 1);
    fx.splash(up(c, MID), None, s.age, 0.9, 12, 9.0, ICING, s.seed);
    fx.chips(up(c, MID), None, s.age, 1.0, 9, 7.0, SPONGE, s.seed + 2);
    // three slices of it
    for i in 0..3u64 {
        let a = PI / 2.0 + d * (0.75 + 0.85 * i as f64) + 0.2 * rnd2(s.seed, i);
        let v = seg(s.age, 0.0, 0.5 + 0.06 * i as f64);
        let p = polar(c, a, 2.0 + 1.5 * eo(v));
        let mut t = Tool::new(
            Place::facing(
                up(p, MID + 0.2 + 2.6 * bump(v) - 1.4 * v),
                9.0 * d * (1.0 - v) + 0.5 * rnd2(s.seed, 10 + i),
            )
            .scaled(gone, gone),
        );
        t.slab(&[(-0.85, -0.5), (0.8, -0.5), (0.8, 0.45), (-0.85, 0.3)], SPONGE);
        t.bar(-0.85, -0.14, 0.8, 0.08, PINK).flat();
        t.slab(&[(-0.92, 0.26), (0.86, 0.38), (0.86, 0.68), (-0.8, 0.52)], ICING);
        fx.tool(t);
    }
    // a blob for everybody else who is hit
    for b in s.blows.iter().filter(|b| b.slot > 0) {
        let since = b.age;
        let flown = seg(since, -0.24, 0.0);
        if flown <= 0.0 || (b.popped && b.landed()) {
            continue;
        }
        let on = (b.at.0, b.at.1 - 0.72);
        let p = along(c, on, flown);
        let flat = 0.5 * pop(seg(since, 0.0, 0.12)) * if b.landed() { 1.0 } else { 0.0 };
        let mut t = Tool::new(
            Place::facing(up(p, MID + 0.6 + 2.2 * bump(flown)), 0.0)
                .scaled(gone * (1.0 + 0.7 * flat), gone * (1.0 - 0.25 * flat)),
        );
        t.slab(&blob((0.0, 0.0), 0.62, 0.3, s.seed + b.slot as u64), ICING);
        if b.landed() {
            t.slab(
                &[
                    (-0.5, -0.1),
                    (-0.35, -0.75),
                    (-0.2, -0.2),
                    (0.1, -0.95),
                    (0.3, -0.2),
                    (0.42, -0.6),
                    (0.55, 0.0),
                ],
                ICING,
            )
            .flat();
        }
        cherry(&mut t, (0.02, 0.36), 0.26);
        fx.tool(t);
    }
    // its new hat
    let gone_ball = s.blows.first().is_none_or(|b| b.popped);
    let sinks = if gone_ball { 0.9 * ei(s.on(0.3, 0.7)) } else { 0.0 };
    let wobble = 0.14 * ring(s.age, 4.0, 0.7) + 0.12 * ring(s.since(PLOP), 5.0, 0.6);
    let hat = (c.0, c.1 - 0.78 + sinks);
    let place = Place::facing(up(hat, MID + 0.7), wobble).scaled(gone, gone * (0.8 + 0.2 * grown));
    // (head first in it, and he kicks: less and less, and once more when the cherry comes)
    let kicks = 0.42 * sin(s.t * 23.0) * (1.0 - 0.75 * s.on(1.0, 1.4) + 0.75 * fade(s.since(PLOP), 0.5));
    daredevil(
        fx,
        up(place.point((0.1 * d, 0.95)), MID + 0.6),
        PI / 2.0 + 0.2 * d + kicks,
        0.66 * gone * grown,
        s.t,
        0.5,
        false,
    );
    let mut t = Tool::new(place);
    layer(&mut t, 1.1, -0.05, 0.85, PINK, ICING);
    t.slab(
        &[
            (-1.12, 0.12),
            (-0.8, -0.42),
            (-0.5, 0.0),
            (-0.12, -0.5),
            (0.2, 0.0),
            (0.62, -0.36),
            (1.12, 0.12),
        ],
        ICING,
    );
    fx.tool(t);
    let falls = s.on(PLOP - 0.4, PLOP);
    if falls > 0.0 && gone > 0.05 {
        let on = place.point((-0.62 * d, 1.22));
        let hops = 0.35 * bump(s.on(PLOP, PLOP + 0.3));
        let mut t = Tool::new(
            Place::facing(up((on.0, on.1 - hops), MID + 0.9 + 7.0 * (1.0 - ei(falls))), wobble).scaled(gone, gone),
        );
        cherry(&mut t, (0.0, 0.0), 0.42);
        fx.tool(t);
        fx.splash(up(on, MID + 1.0), None, s.since(PLOP), 0.45, 7, 4.0, ICING, s.seed + 9);
    }
}

/// The note after the one: it bounces off, on the head of whoever else the blast reaches, turns over, and sticks head down in the
/// page and quivers; it waves a white flag, or only then its parachute opens, and comes down over it like a tent; or it goes
/// clean through the page. (`bare`, with nothing on, it has only its legs to wave.)
fn gives_up(fx: &mut Fx, s: &Strike, touch: P, way: f64, bare: bool) {
    const K: f64 = 0.72;
    // where it is on which beat: its hops, and its grave
    let mut hops = vec![(0.0, off(touch, way, -0.5, 0.0))];
    let mut last = s.aim.unwrap_or(touch);
    let mut later: Vec<&Blow> = s.blows.iter().filter(|b| b.slot > 0).collect();
    later.sort_by_key(|b| b.slot);
    for b in later {
        let (left, from) = hops[hops.len() - 1];
        let at = 0.5 * b.slot as f64;
        if at > left + 0.2 {
            hops.push((at, polar(b.at, angle(b.at, from), 1.45)));
            last = b.at;
        }
    }
    let sticks = hops[hops.len() - 1].0 + STICKS;
    // (with the bang the flag, and when that comes again the hole; the parachute where nobody took its cape)
    let which = match s.nth % 6 {
        0 => 0,
        3 => 2,
        _ => 1,
    };
    // (the parachute and the hole need room: they are back beside the one it hit)
    let (by, far) = if which == 0 {
        (last, 2.7)
    } else {
        (s.aim.unwrap_or(touch), 3.0)
    };
    let grave = room(s, by, far, PI / 2.0 + 1.1 * faces(way), 0.3);
    hops.push((sticks, grave));
    let hop = (hops.windows(2).rev())
        .find(|h| s.b >= h[0].0)
        .map_or([hops[0], hops[1]], |h| [h[0], h[1]]);
    let u = s.on(hop[0].0, hop[1].0);
    let dir = if grave.0 >= touch.0 { 1.0 } else { -1.0 };
    let stuck = s.since(sticks);
    let p = along(hop[0].1, hop[1].1, if hop[1].0 < sticks { u } else { eo(u) });
    let high = if which == 2 { 2.4 } else { 1.6 } * bump(u);
    let quiver = 0.30 * ring(stuck, 5.0, 0.7);
    // flat on its belly, its head up the page, or head down
    let ends = if which == 2 { -PI / 2.0 + 0.35 * dir } else { PI / 2.0 };
    let points = lerp(way, ends + dir * TAU, eio(s.on(0.0, sticks))) + quiver;
    if which == 2 && stuck >= 0.0 {
        falls_through(fx, s, grave, ends, sticks);
        return;
    }
    let limp = if stuck < 0.0 { 1.0 } else { 0.35 };
    // the hole its head is in
    if stuck >= 0.0 {
        let fades = 1.0 - s.on(3.6, 4.2);
        fx.paper()
            .oval((grave.0, grave.1 + 0.42), 0.85, 0.34, 0.0, INK, 0.75 * fades);
        thud(fx, grave, 1.0, stuck, s.seed + 7);
        fx.cracks((grave.0, grave.1 + 0.4), 1.2, 6, 1.0, 0.7 * fades, s.seed + 8);
    }
    let sinks = 0.45 * seg(stuck, 0.0, 0.05);
    daredevil(
        fx,
        up((p.0, p.1 - high + sinks), MID + if stuck < 0.0 { 0.4 } else { 0.0 }),
        points
            + if bare && stuck > 0.4 {
                0.16 * sin(s.t * 17.0)
            } else {
                0.0
            },
        K,
        s.t,
        limp,
        bare,
    );
    if stuck < 0.0 {
        return;
    }
    // the paper it went through, crumpled up before its helmet
    let mut rim = Tool::new(Place::facing(up((grave.0, grave.1 + 0.62), MID + 0.45), 0.0));
    let ragged = |i: usize| {
        0.10 + if i.is_multiple_of(2) {
            0.0
        } else {
            0.24 + 0.14 * rnd(s.seed, 70 + i as u64)
        }
    };
    let mut heap: Vec<P> = (0..9).map(|i| (-1.0 + 0.25 * i as f64, ragged(i))).collect();
    heap.extend([
        (1.02, -0.26),
        (0.55, -0.50),
        (0.0, -0.56),
        (-0.55, -0.50),
        (-1.02, -0.26),
    ]);
    rim.slab(&heap, hex(0xe2c898));
    for x in [-0.5, 0.05, 0.55] {
        rim.rod((x, -0.05), (x + 0.12, -0.34), 0.03, hex(0xa98a5c)).flat();
    }
    fx.tool(rim);
    if bare {
        return;
    }
    let top = (grave.0 + 0.1 * dir, grave.1 + sinks - 2.55 * K);
    if which == 1 {
        too_late(fx, s, top, sticks, 1.0);
        return;
    }
    // the white flag on the end of its stem
    let raised = pop(seg(s.b, sticks + 0.7, sticks + 0.95));
    if raised > 0.05 {
        let sway = 0.35 * sin(TAU * (s.b - sticks - 0.7));
        let mut f = Tool::new(Place::facing(up(top, MID + 0.6), sway).scaled(dir * raised, raised));
        f.rod((0.0, -0.1), (0.0, 1.55), 0.06, hex(0x8a5a2a));
        let w = |x: f64| 0.10 * sin(s.t * 13.0 - 3.0 * x);
        f.slab(
            &[
                (0.05, 1.50),
                (0.50, 1.50 + w(0.5)),
                (1.00, 1.50 + w(1.0)),
                (1.40, 1.46 + w(1.4)),
                (1.40, 0.62 + w(1.4)),
                (1.00, 0.66 + w(1.0)),
                (0.50, 0.66 + w(0.5)),
                (0.05, 0.66),
            ],
            WHITE,
        );
        fx.tool(f);
    }
}

/// The parachute of the note that sticks head down in the page since the beat `sticks`: it shoots up out of its back, over
/// the end of its stem at `top`, opens with a pop, hangs there in all its glory, and comes down over it like a tent, in which
/// somebody looks for the way out.
fn too_late(fx: &mut Fx, s: &Strike, top: P, sticks: f64, k: f64) {
    const SEAMS: [f64; 6] = [-1.0, -0.64, -0.22, 0.22, 0.64, 1.0];
    let when = |u: f64| lerp(sticks, 3.75, u);
    let shot = eo(s.on(when(0.13), when(0.18)));
    if shot <= 0.0 || k < 0.05 {
        return;
    }
    let open = pop(s.on(when(0.18), when(0.27)));
    let down = eio(s.on(when(0.46), when(0.74)));
    let inside = s.since(when(0.76));
    let wide = lerp(0.20, lerp(1.95, 1.45, down), open);
    let tall = lerp(lerp(0.8, 1.35, open), 2.25, down);
    let hem = lerp(lerp(0.5 * shot, 1.35, open), -1.55, down);
    let sway = 0.16 * open * (1.0 - down) * sin(TAU * 0.75 * (s.b - when(0.18))) + 0.10 * ring(inside, 4.0, 0.9);
    let mut o = Tool::new(Place::facing(up(top, MID + 0.9), sway).scaled(k, k));
    if down < 0.55 {
        for f in SEAMS {
            o.rod((0.0, 0.05), (wide * f, hem + 0.05), 0.045, CREAM).flat();
        }
    }
    // (the one inside pushes the cloth out, here and there)
    let bulge = 0.34 * ring(inside, 2.6, 1.1);
    let seam = |f: f64, u: f64| {
        let a = u * PI / 2.0;
        (wide * f * cos(a) + bulge * sin(2.0 * a), hem + tall * sin(a))
    };
    for (i, two) in SEAMS.windows(2).enumerate() {
        let mut gore: Vec<P> = (0..=7).map(|j| seam(two[0], f64::from(j) / 7.0)).collect();
        gore.extend((0..7).rev().map(|j| seam(two[1], f64::from(j) / 7.0)));
        gore.push((0.5 * wide * (two[0] + two[1]), hem + 0.22 * open));
        o.slab(&gore, if i.is_multiple_of(2) { MOLTEN } else { CREAM });
    }
    o.dot((0.0, hem + tall), 0.16, AMBER);
    fx.tool(o);
    if (0.0..0.35).contains(&s.since(when(0.18))) {
        fx.streaks(up((top.0, top.1 - 1.0), MID + 0.8), -PI / 2.0, 2.2, 1.4, WHITE, 0.7);
    }
}

/// The hole that the note leaves at `c`, which went clean through the page on the beat `at`, its head at the angle `way`: its
/// helmet, its cape, its stem. For a while nothing; far below, a thud; dust; and two eyes that look up.
fn falls_through(fx: &mut Fx, s: &Strike, c: P, way: f64, at: f64) {
    let age = s.since(at);
    // the page is whole again when the turn is over
    let k = 1.22 * eo(seg(age, -0.01, 0.04)) * (1.0 - ei(s.on(3.65, 4.15)));
    if k < 0.05 {
        return;
    }
    let spot = |x: f64, y: f64| off(c, way, k * x, k * y);
    let mut shape: Vec<P> = (0..=10)
        .map(|i| lerp(-2.35, 2.35, f64::from(i) / 10.0))
        .map(|a| spot(0.85 + 0.64 * cos(a), 0.64 * sin(a)))
        .collect();
    let half = [
        (0.24, 0.40),
        (-0.52, 1.18),
        (-0.42, 0.72),
        (-0.72, 0.62),
        (-0.52, 0.17),
        (-1.62, 0.17),
    ];
    shape.extend(half.iter().map(|p| spot(p.0, p.1)));
    shape.extend(half.iter().rev().map(|p| spot(p.0, -p.1)));
    fx.hole(&shape, s.seed + 5);
    thud(fx, c, 1.2, age, s.seed + 7);
    fx.scraps(up(c, 0.3), age, 1.0, 11, 9.0, CREAM, s.seed + 90);
    // it is a long way down
    let lands = lerp(at, 3.6, 0.36);
    let fell = s.since(lands);
    if fell >= 0.0 {
        fx.ripple(c, 1.6 + 9.0 * fell, 1.2, 1.4, 0.55 * fade(fell, 0.5));
        for i in 0..5u64 {
            let p = spot(0.9 - 0.45 * i as f64, 0.35 * rnd2(s.seed, 110 + i));
            fx.puff(
                up((p.0, p.1 - 0.9 * eo(seg(fell, 0.0, 0.8))), MID),
                0.62,
                REEK,
                seg(fell, 0.03 * i as f64, 0.9),
                s.seed + 120 + i,
            );
        }
    }
    let wakes = lerp(at, 3.6, 0.62);
    let open = pop(s.on(wakes, wakes + 0.15)) * (1.0 - bump(s.on(wakes + 0.42, wakes + 0.62)));
    if open > 0.05 {
        let looks = 0.09 * sin(TAU * 0.8 * (s.b - wakes));
        let mut pen = fx.paper();
        for side in [-0.24, 0.24] {
            let eye = spot(0.88, side);
            pen.oval(eye, 0.21 * k, 0.27 * k * open, 0.0, WHITE, 1.0);
            pen.disc((eye.0 + looks, eye.1 - 0.05), 0.10 * k * open.min(1.0), INK, 1.0);
        }
    }
}

// ---- MARCHING ORDERS: three daredevils with a fuse

/// When the first bomb sets off (each later one a beat after the one before), and how long before its blow it is there and
/// bows: in beats.
const SETS_OFF: f64 = -2.0;
const BOWS: f64 = 0.6;
/// How long a cape is in the air before it lies on its boots, in beats.
const CAPE_SAILS: f64 = 1.9;
/// A bomb's boot from the side: its sole at 0, its toe ahead.
const BOOT: [P; 8] = [
    (-0.20, 0.0),
    (-0.21, 0.34),
    (-0.17, 0.66),
    (0.17, 0.66),
    (0.16, 0.34),
    (0.36, 0.28),
    (0.50, 0.14),
    (0.50, 0.0),
];
/// A bomb's cape with nobody in it: its collar up, its hem in waves over the boots.
const CAPE: [P; 13] = [
    (0.32, 2.10),
    (0.62, 1.62),
    (0.92, 1.05),
    (1.14, 0.50),
    (0.70, 0.64),
    (0.34, 0.44),
    (-0.02, 0.62),
    (-0.42, 0.42),
    (-0.80, 0.60),
    (-1.18, 0.46),
    (-0.94, 1.08),
    (-0.62, 1.66),
    (-0.32, 2.12),
];
/// Its folds, and its collar.
const FOLDS: [[P; 2]; 2] = [[(0.14, 1.86), (0.50, 0.78)], [(-0.14, 1.86), (-0.52, 0.76)]];
const COLLAR: [P; 2] = [(-0.34, 2.10), (0.34, 2.10)];

/// One of the three bombs: which it is, its shot, when it goes off, where its feet stand when it does, what it stands before,
/// its size.
struct Bomb<'a> {
    i: usize,
    shot: &'a Shot,
    lands: f64,
    feet: P,
    before: P,
    k: f64,
    dir: f64,
}

/// The turn's bombs.
fn bombs(s: &Strike) -> Vec<Bomb<'_>> {
    (s.shots.iter().filter(|shot| !shot.from_hit).enumerate())
        .map(|(i, shot)| {
            let lands = (2.0 * (s.age - shot.age) / s.beat).round() / 2.0;
            let k = [0.95, 0.95, 1.25][i.min(2)];
            let touch = shot.at(1.0).0;
            let way = angle(s.me, touch);
            // they fan out round the ball, so that each has room for its boots
            let turned = [0.0, 1.25, -1.25][i.min(2)];
            let (before, body) = match s.aim.filter(|_| shot.on != On::Note) {
                Some(c) => (c, polar(c, way + PI + turned, 1.0 + 0.72 * k)),
                None => (touch, polar(touch, way + PI, 0.6)),
            };
            Bomb {
                i,
                shot,
                lands,
                feet: (body.0, body.1 + 1.02 * k),
                before,
                k,
                dir: faces(way),
            }
        })
        .collect()
}

/// How a bomb holds itself: how far through its step it is (radians) and how much it steps, how far its cape flies out behind
/// it, how far it looks up at whom it stands before, how much of its fuse is left.
struct Drill {
    step: f64,
    walks: f64,
    flies: f64,
    looks: f64,
    fuse: f64,
}

/// The turn: one after another the bombs are set down, march off in step, come to a stand before the enemy, bow, and blow up;
/// their capes sail down, slowly, on the boots that are left.
fn marching_orders(fx: &mut Fx, s: &Strike) {
    let all = bombs(s);
    for bomb in &all {
        let set = -4.0 + bomb.i as f64;
        let leaves = SETS_OFF + bomb.i as f64;
        let there = bomb.lands - BOWS;
        if s.b >= bomb.lands {
            blown(fx, s, bomb);
            continue;
        }
        if s.b < set {
            continue;
        }
        // the file it waits in: as one leaves, the next steps up
        let left = (0..bomb.i)
            .map(|j| eio(seg(s.b, SETS_OFF + j as f64, SETS_OFF + 0.45 + j as f64)))
            .sum::<f64>();
        let ahead = 3.7 - 1.75 * (bomb.i as f64 - left);
        let waits = off(s.me, s.way, ahead, 0.0);
        let waits = (waits.0, waits.1 + 1.02 * bomb.k);
        let u = pow(eio(seg(s.b, leaves, there)), 0.9);
        let q = bomb.shot.at(u).0;
        let on_way = (q.0, q.1 + 1.02 * bomb.k);
        let p = along(
            along(waits, on_way, seg(u, 0.0, 0.25)),
            bomb.feet,
            eio(seg(u, 0.72, 1.0)),
        );
        let marches = seg(s.b, leaves - 0.05, leaves + 0.1) * (1.0 - seg(s.b, there - 0.12, there));
        // nobody left to bow to: it looks about first
        let gone = (s.blows.iter()).any(|b| b.popped && 0.5 * (b.slot as f64) < bomb.lands - 0.1);
        let looks = gone && (0.12..0.36).contains(&(s.b - there));
        let drill = Drill {
            step: TAU * 2.5 * s.b,
            walks: (0.45 + 0.55 * marches) * seg(s.b, set + 0.3, set + 0.4) * (1.0 - seg(s.b, there - 0.05, there)),
            flies: 0.35 + 0.65 * marches,
            looks: eo(seg(s.b, there + 0.2, there + 0.35)),
            fuse: 1.0 - 0.85 * seg(s.b, set, bomb.lands),
        };
        let swells = 1.0 + 0.16 * ei(seg(s.b, bomb.lands - 0.3, bomb.lands));
        let shakes = 0.05 * seg(s.b, bomb.lands - 0.35, bomb.lands) * sin(s.t * 80.0);
        let k = bomb.k * pop(seg(s.b, set, set + 0.25)) * swells;
        let dir = if looks { -bomb.dir } else { bomb.dir };
        let bob = 0.10 * drill.walks * sin(2.0 * drill.step).abs();
        // (it bows before it goes)
        let bows = if gone {
            0.0
        } else {
            bump(seg(s.b, there + 0.02, there + 0.30))
        };
        let lean = 0.16 * marches * bomb.dir + 0.62 * bomb.dir * bows;
        let near = (s.foes.iter().chain(&s.mates)).any(|b| dist(b.at, (p.0, p.1 - bomb.k)) < 1.0 + 0.8 * bomb.k - 0.25);
        let h = if near && s.b < there - 0.1 { LOW } else { MID };
        bombardier(
            fx,
            up((p.0 + shakes, p.1 - bob), h),
            lean,
            dir,
            k,
            &drill,
            bomb.i == 2,
            s.t,
            s.seed + bomb.i as u64,
        );
        // dust from its boots
        if marches > 0.5 {
            for j in 0..3u64 {
                let u = (s.b * 5.0 + j as f64 / 3.0).rem_euclid(1.0);
                let back = bomb
                    .shot
                    .at((eio(seg(s.b - 0.10 - 0.12 * j as f64, leaves, there))).max(0.0))
                    .0;
                fx.dust((back.0, back.1 + 0.9 * bomb.k), 0.42, u, s.seed + 90 + j);
            }
        }
    }
    // the ball that sends them: it nods them off, one after the other
    let nod: f64 = (0..3).map(|i| ring(s.since(SETS_OFF + f64::from(i)), 2.0, 0.35)).sum();
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, 0.22 * nod),
            ..Pose::REST
        },
    );
}

/// One of the bombs, standing on `at`, leaning by `lean`, facing `dir`, `k` of its size: round and striped, on two big boots,
/// in a crash helmet with goggles and an orange cape, a fuse for a plume.
#[allow(clippy::too_many_arguments)]
fn bombardier(fx: &mut Fx, at: P3, lean: f64, dir: f64, k: f64, d: &Drill, chief: bool, t: f64, seed: u64) {
    if k < 0.05 {
        return;
    }
    let mut o = Tool::new(Place::facing(at, lean).scaled(dir * k, k));
    let mid = (0.0, 1.10);
    // the cape, from its neck
    let far = d.flies;
    let wave = |i: f64| 0.12 * (0.4 + far) * sin(t * 17.0 - 1.4 * i);
    let hem = |x: f64, y: f64, i: f64| {
        // (it hangs down behind it, or flies out)
        let hangs = (-0.55 - 0.30 * x, 1.45 - 1.25 * x);
        let out = (-0.45 - 1.75 * x, 1.60 - 0.55 * x);
        let p = along(hangs, out, far);
        (p.0 - 0.10 * y, p.1 + y * lerp(0.25, 0.62, x) + wave(i))
    };
    let cape = [
        (0.10, 1.72),
        hem(0.30, 0.8, 1.0),
        hem(0.70, 0.9, 2.0),
        hem(1.05, 0.8, 3.0),
        hem(0.90, 0.25, 3.2),
        hem(1.10, -0.3, 3.6),
        hem(0.88, -0.7, 3.4),
        hem(0.95, -1.2, 3.0),
        hem(0.45, -1.1, 2.0),
        (0.0, 1.20),
    ];
    o.slab(&cape, MOLTEN);
    for y in [0.25, -0.45] {
        let fold = [hem(0.10, 0.6 * y, 0.6), hem(0.5, y, 1.8), hem(0.85, y, 3.0)];
        o.taper(&smooth(&fold, 3), 0.05 * k, 0.03 * k, FOLD).flat();
    }
    // legs and boots
    for (side, tone) in [(PI, mix(LEATHER, INK, 0.35)), (0.0, LEATHER)] {
        let (c, w) = (cos(d.step + side), sin(d.step + side));
        let foot = (
            0.46 * d.walks * w + if side > 0.0 { -0.14 } else { 0.10 },
            0.30 * d.walks * c.max(0.0),
        );
        o.rod((0.04, 0.72), (foot.0, foot.1 + 0.5), 0.12 * k, COAL_HI);
        let boot: Vec<P> = BOOT.iter().map(|p| (foot.0 + p.0, foot.1 + p.1)).collect();
        o.slab(&boot, tone);
    }
    // its round body with two stripes
    o.dot(mid, 0.68 * k, AMBER).metal();
    for (from, to) in [(-0.34, -0.12), (0.14, 0.36)] {
        o.slab(&belt(mid, 0.66, from, to, 0.5), COAL).flat();
    }
    // the fuse, out of the top of its helmet
    let long = 0.30 + 0.80 * d.fuse;
    let sways = 0.06 * sin(t * 20.0);
    let end = (-0.10 - 0.62 * long, 1.98 + 0.62 * long + sways);
    o.taper(
        &smooth(&[(0.0, 1.80), (0.06, 2.02 + 0.25 * long), end], 4),
        0.09 * k,
        0.08 * k,
        CREAM,
    );
    // the crash helmet: cream with an amber stripe over it, and big goggles
    let c = (0.02, 1.26);
    let shell: Vec<P> = (0..=14)
        .map(|i| -0.12 + f64::from(i) * (PI + 0.30) / 14.0)
        .map(|a| (c.0 + 0.78 * cos(a), c.1 + 0.72 * sin(a)))
        .collect();
    o.slab(&shell, INK).flat();
    let shell: Vec<P> = (0..=14)
        .map(|i| -0.06 + f64::from(i) * (PI + 0.20) / 14.0)
        .map(|a| (c.0 + 0.70 * cos(a), c.1 + 0.64 * sin(a)))
        .collect();
    o.slab(&shell, CREAM);
    let stripe: Vec<P> = (1..=9)
        .map(|i| 0.25 + f64::from(i) * (PI - 0.35) / 10.0)
        .map(|a| (c.0 + 0.44 * cos(a), c.1 + 0.42 * sin(a)))
        .collect();
    o.taper(
        &smooth(&stripe, 2),
        0.10 * k,
        0.10 * k,
        if chief { MOLTEN } else { AMBER },
    )
    .flat();
    o.rod((-0.62, 1.10), (0.30, 1.10), 0.07 * k, COAL);
    for (x, r) in [(0.62, 0.20), (0.28, 0.25)] {
        o.oval((x, 1.12), r, 0.27, INK).flat();
        o.oval((x, 1.12), 0.72 * r, 0.20, hex(0xd8f0f4)).flat();
        o.dot((x + 0.05, 1.08 + 0.08 * d.looks), 0.07 * k, INK).flat();
    }
    sparkle(&mut o, end, if chief { 0.52 } else { 0.42 }, t, seed);
    fx.tool(o);
}

/// The part of a disc round `c`, `r` in radius, between two parallel lines `from` and `to` from its middle, turned by
/// `turned`: a stripe painted round a ball.
fn belt(c: P, r: f64, from: f64, to: f64, turned: f64) -> Vec<P> {
    let edge = |d: f64, side: f64| {
        let half = (r * r - d * d).max(0.0).sqrt();
        off(c, turned, d, side * half)
    };
    let mid = 0.5 * (from + to);
    vec![
        edge(from, -1.0),
        edge(mid, -1.0),
        edge(to, -1.0),
        edge(to, 1.0),
        edge(mid, 1.0),
        edge(from, 1.0),
    ]
}

/// The cape of the bomb `bomb` on its own, `b` beats after it went off: thrown up by the blast, it sails down, to and fro, and
/// comes down over the boots, as if somebody were in it.
fn cape_sails(fx: &mut Fx, s: &Strike, bomb: &Bomb, b: f64) {
    let (k, d) = (bomb.k, bomb.dir);
    let up_ = eo(seg(b, 0.0, 0.28));
    let down = eio(seg(b, 0.28, CAPE_SAILS));
    let swing = TAU * 1.5 * seg(b, 0.28, CAPE_SAILS);
    let calm = up_ * (1.0 - seg(b, 0.86 * CAPE_SAILS, CAPE_SAILS));
    let p = (
        bomb.feet.0 - 1.5 * d * sin(swing) * calm,
        bomb.feet.1 - 3.4 * up_ * (1.0 - down) - 0.45 * calm * cos(2.0 * swing).abs(),
    );
    let tilt = -0.42 * d * cos(swing) * calm;
    let place = Place::facing(up(p, MID + 0.6 + 1.6 * up_ * (1.0 - down)), tilt).scaled(d * k, k);
    // full of air it spreads, its hem waving
    let own = |i: usize| {
        let p = CAPE[i];
        let low = 1.0 - seg(p.1, 0.4, 2.0);
        (
            p.0 * (1.0 + 0.22 * calm * low),
            p.1 + 0.14 * calm * low * sin(s.t * 13.0 + 1.3 * i as f64),
        )
    };
    let mut o = Tool::new(place);
    let pts: Vec<P> = (0..CAPE.len()).map(own).collect();
    o.slab(&pts, MOLTEN);
    for fold in &FOLDS {
        o.taper(fold, 0.04 * k, 0.07 * k, FOLD).flat();
    }
    o.rod(COLLAR[0], COLLAR[1], 0.13 * k, CREAM);
    fx.tool(o);
}

/// A bomb that has gone off: the star, its cogs, its cape high in the air and slowly down again on its boots, which smoke.
fn blown(fx: &mut Fx, s: &Strike, bomb: &Bomb) {
    let (age, b) = (s.since(bomb.lands), s.b - bomb.lands);
    let body = (bomb.feet.0, bomb.feet.1 - 1.02 * bomb.k);
    let seed = s.seed + 100 * (1 + bomb.i as u64);
    kaboom(
        fx,
        along(body, bomb.before, 0.45),
        if bomb.i == 2 { 3.2 } else { 2.3 },
        if bomb.lands == 0.0 { s.now } else { age },
        seed,
    );
    fx.chips(
        up(body, MID),
        Some(bomb.shot.at(1.0).1 + PI),
        age,
        1.0,
        7,
        7.0,
        AMBER,
        seed + 1,
    );
    if b < CAPE_SAILS {
        cape_sails(fx, s, bomb, b);
    }
    // the boots smoke
    for j in 0..2u64 {
        let x = bomb.feet.0 + bomb.k * if j == 0 { -0.12 } else { 0.22 } * bomb.dir;
        for n in 0..3u64 {
            let u = (b - 0.35 - 0.7 * n as f64 - 0.3 * j as f64) / 1.0;
            if (0.0..1.0).contains(&u) {
                let p = (x + 0.12 * sin(5.0 * u + j as f64), bomb.feet.1 - bomb.k * 0.7 - 1.5 * u);
                smoke(fx, up(p, LOW + 0.25), 0.30, REEK, u, seed + 20 + 3 * j + n);
            }
        }
    }
}

/// A painted shape with an ink edge.
fn painted(pen: &mut Pen, pts: &[P], col: Col, a: f64) {
    let mut round = pts.to_vec();
    round.push(pts[0]);
    pen.poly(pts, col, a);
    pen.stroke(&round, 0.09, 0.09, INK, a);
}

/// The mark: the prints of the boots all the way from the ball that sent them, three burnt stars, and three pairs of boots
/// that stand there with a cape over them.
fn boots(fx: &mut Fx, s: &Strike) {
    let all = bombs(s);
    if let Some(first) = all.first() {
        let far = dist(s.me, first.feet);
        let n = (far / 0.75) as usize;
        for i in 3..n {
            let u = i as f64 / n as f64;
            let (p, way) = first.shot.at(u);
            let side = if i.is_multiple_of(2) { 0.24 } else { -0.24 };
            let c = off((p.0, p.1 + 0.7), way, 0.0, side);
            fx.stain()
                .oval(c, 0.20, 0.10, way, BURN, 0.42)
                .oval(off(c, way, -0.25, 0.0), 0.08, 0.08, way, BURN, 0.42);
        }
    }
    for bomb in &all {
        let b = s.b - bomb.lands;
        if b < 0.0 {
            continue;
        }
        let body = (bomb.feet.0, bomb.feet.1 - 1.02 * bomb.k);
        let r = if bomb.i == 2 { 1.9 } else { 1.4 };
        let seed = s.seed + 100 * (1 + bomb.i as u64);
        let star = jagged(along(body, bomb.before, 0.3), r, 9, 0.5, 0.3, 0.0, seed);
        fx.stain().poly(&star, BURN, 0.34);
    }
    for bomb in &all {
        let b = s.b - bomb.lands;
        if b < 0.0 {
            continue;
        }
        let (k, dir) = (bomb.k, bomb.dir);
        let mut pen = fx.paper();
        for (x, col) in [(-0.18, mix(LEATHER, INK, 0.35)), (0.18, LEATHER)] {
            let boot: Vec<P> = (BOOT.iter())
                .map(|p| (bomb.feet.0 + dir * k * (p.0 + x), bomb.feet.1 - k * p.1))
                .collect();
            painted(&mut pen, &boot, col, 1.0);
            let sole =
                [(x - 0.19, 0.05), (x + 0.48, 0.05)].map(|p| (bomb.feet.0 + dir * k * p.0, bomb.feet.1 - k * p.1));
            pen.line(sole[0], sole[1], 0.10 * k, INK, 1.0);
        }
        if b >= CAPE_SAILS {
            let own = |p: P| (bomb.feet.0 + dir * k * p.0, bomb.feet.1 - k * p.1);
            painted(&mut pen, &CAPE.map(own), MOLTEN, 1.0);
            for fold in &FOLDS {
                pen.stroke(&fold.map(own), 0.08 * k, 0.14 * k, FOLD, 1.0);
            }
            let collar = COLLAR.map(own);
            pen.line(collar[0], collar[1], 0.36 * k, INK, 1.0)
                .line(collar[0], collar[1], 0.24 * k, CREAM, 1.0);
        }
    }
}

// ---- IDENTITY CRISIS: a disguise for the time it plays the enemy

/// When the glasses drop on, when the nose and the moustache do, when they slip, and when they lie on the page: beats.
const GLASSES: f64 = -4.0;
const NOSE: f64 = -3.0;
const SLIPS: f64 = 2.0;
const LIES: f64 = 3.0;

/// The turn, over the enemy's own show, which plays what was copied: black glasses fall onto the ball, a pink nose and a
/// moustache follow, the ball takes the enemy's looks; the moustache twitches on every beat, and a bar later all of it slips
/// off.
fn identity_crisis(fx: &mut Fx, s: &Strike) {
    let falls = ei(seg(s.b, GLASSES, GLASSES + 0.35));
    let slips = eio(seg(s.b, SLIPS, SLIPS + 0.6));
    let off_ = ei(seg(s.b, LIES - 0.4, LIES));
    if s.b >= LIES {
        return;
    }
    let like = eo(seg(s.b, NOSE, NOSE + 0.3)) * (1.0 - seg(s.b, SLIPS + 0.2, SLIPS + 0.6));
    fx.ghost(1 - s.side, up(s.me, MID - 0.4), 0.98, 0.85 * like);
    let ends = lies(s);
    let c = (s.me.0, s.me.1 - 0.12 - 3.6 * (1.0 - falls) + 0.45 * slips);
    let c = along(c, ends, off_);
    let nose = pop(seg(s.b, NOSE, NOSE + 0.25));
    let beat = s.b - s.b.floor();
    let twitch = if s.b < SLIPS {
        0.30 * ring(beat * s.beat, 3.0, 0.3)
    } else {
        0.0
    };
    let tips = lerp(
        0.14 * ring(s.since(GLASSES + 0.35), 3.0, 0.5) + 0.30 * slips,
        lies_at(s),
        off_,
    );
    let mut o = Tool::new(Place::facing(up((c.0, c.1 - 0.8 * bump(off_)), MID + 0.6), tips));
    disguise(&mut o, 1.0, nose, twitch);
    fx.tool(o);
    fx.star(
        up((s.me.0, s.me.1 - 0.2), MID + 0.5),
        1.3,
        CREAM,
        s.since(GLASSES + 0.35),
        s.seed,
    );
    fx.star(
        up((s.me.0, s.me.1 + 0.3), MID + 0.5),
        1.6,
        CREAM,
        s.since(NOSE),
        s.seed + 1,
    );
    if s.b > LIES - 0.02 {
        fx.dust(ends, 0.8, seg(s.b, LIES, LIES + 0.5), s.seed + 2);
    }
    let jumps = ring(s.since(NOSE), 2.0, 0.3) + ring(s.since(GLASSES + 0.35), 2.0, 0.3);
    fx.pose(
        s.who,
        Pose {
            squash: -0.12 * jumps.max(0.0),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// Where the disguise ends up on the page.
fn lies(s: &Strike) -> P {
    room(s, s.me, 2.1, PI / 2.0, 1.2)
}

/// The angle it lies at.
fn lies_at(s: &Strike) -> f64 {
    0.25 + 0.25 * rnd(s.seed, 5)
}

/// The glasses with their nose and moustache (`nose` of its size, the moustache cocked by `twitch`) round (0, 0) of `o`.
fn disguise(o: &mut Tool, k: f64, nose: f64, twitch: f64) {
    const TASH: Col = hex(0x2a1a16);
    if nose > 0.05 {
        for x in [-1.0, 1.0] {
            let half = [(0.04, -0.48), (0.42, -0.63), (0.82, -0.53), (1.12, -0.20)];
            let half = half.map(|(on, up_)| (x * on * nose, up_ + x * on * twitch));
            o.taper(&smooth(&half, 4), 0.20 * k * nose, 0.045 * k, TASH);
        }
    }
    for x in [-0.44, 0.44] {
        o.oval((x, 0.06), 0.42, 0.40, INK);
        o.oval((x, 0.06), 0.29, 0.27, hex(0xcfe6ea)).flat();
        o.slab(
            &[(x - 0.20, 0.02), (x - 0.04, 0.26), (x + 0.06, 0.26), (x - 0.10, 0.02)],
            WHITE,
        )
        .flat();
    }
    o.rod((-0.12, 0.12), (0.12, 0.12), 0.07 * k, INK);
    for x in [-1.0, 1.0] {
        o.taper(
            &[(x * 0.12, 0.56), (x * 0.52, 0.72), (x * 0.92, 0.50)],
            0.13 * k,
            0.08 * k,
            TASH,
        );
    }
    if nose > 0.05 {
        o.taper(
            &[(0.0, 0.06), (0.02, -0.22), (0.0, -0.38)],
            0.13 * k * nose,
            0.26 * k * nose,
            hex(0xf4a48e),
        );
        o.oval((-0.09, -0.30), 0.07 * nose, 0.05 * nose, hex(0xffd6c8)).flat();
    }
}

/// The mark: the glasses with their nose, lying where they fell.
fn glasses(fx: &mut Fx, s: &Strike) {
    if s.b < LIES {
        return;
    }
    let c = lies(s);
    let at = |p: P| off(c, lies_at(s), p.0, -p.1);
    let mut pen = fx.paper();
    for x in [-1.0, 1.0] {
        let tash = [(0.04, -0.48), (0.42, -0.63), (0.82, -0.53), (1.12, -0.20)].map(|p| at((x * p.0, p.1)));
        pen.stroke(&smooth(&tash, 4), 0.38, 0.12, hex(0x2a1a16), 1.0);
        let brow = [(x * 0.12, 0.56), (x * 0.52, 0.72), (x * 0.92, 0.50)].map(at);
        pen.stroke(&brow, 0.26, 0.17, hex(0x2a1a16), 1.0);
        pen.disc(at((x * 0.44, 0.06)), 0.41, INK, 1.0);
        pen.disc(at((x * 0.44, 0.06)), 0.28, hex(0xcfe6ea), 1.0);
    }
    pen.line(at((-0.12, 0.12)), at((0.12, 0.12)), 0.14, INK, 1.0);
    let nose = [(0.0, 0.06), (0.02, -0.22), (0.0, -0.38)].map(at);
    pen.stroke(&nose, 0.30, 0.58, INK, 1.0);
    pen.stroke(&nose, 0.20, 0.46, hex(0xf4a48e), 1.0);
}

// ---- NOT A TUBA: balloon poodles

/// Their colours: the first is meant for the ball it aims at, the last one gets away.
const RUBBER: [Col; 5] = [
    hex(0xff8ac4),
    hex(0xffe45c),
    hex(0x7fe06a),
    hex(0xffa04c),
    hex(0x62bcff),
];
/// When the long balloon is bent into a horn, when the ball shakes its head at that, when it is a poodle: beats.
const HORN: f64 = -3.5;
const NO: f64 = -3.0;
const POODLE: f64 = -2.5;
/// How long the first poodle is on its way, another that jumps at a ball, and one that is left over (the picture of the first
/// one's leap is its own); how long it stands on its forepaws before it pops: in beats.
const PRANCES: f64 = 2.0;
const FOLLOWS: f64 = 1.5;
const STRAYS: f64 = 1.0;
const HOLDS: f64 = 0.28;
/// How big those that jump at a ball are, the others, and the one that is left; how far their feet are below their middle, of
/// that.
const POOCH: f64 = 1.22;
const SMALL: f64 = 0.95;
const STRAY: f64 = 1.12;
const FEET: f64 = 1.44;

/// How a balloon poodle holds itself: how far its fore and its hind legs are swung ahead (radians), its tail wags, how far
/// it has sat down, has lifted a hind leg, and lets its head hang.
#[derive(Clone, Copy, Default)]
struct Dog {
    fore: f64,
    hind: f64,
    wag: f64,
    sits: f64,
    leg: f64,
    nod: f64,
}

/// One bubble of a balloon: from where to where, how thick, how far it lies in the shade.
type Bubble = (P, P, f64, f64);

/// A poodle twisted out of one long balloon, seen from the side, its head to the right, y up, round the middle of its body:
/// pompoms on its head, its feet and its tail.
fn bubbles(d: &Dog) -> Vec<Bubble> {
    let swung = |p: P, a: f64, r: f64| (p.0 + r * sin(a), p.1 - r * cos(a));
    let sits = d.sits;
    // its rump goes down as it sits, its chest stays up
    let rump = (-0.72, -0.62 * sits);
    let rears = 0.62 * sits;
    let chest = (rump.0 + 1.24 * cos(rears), rump.1 + 1.24 * sin(rears));
    let mut all = Vec::with_capacity(20);
    let leg = |all: &mut Vec<Bubble>, from: P, a: f64, shade: f64| {
        let (hip, ankle, foot) = (swung(from, a, 0.42), swung(from, a, 0.98), swung(from, a, 1.27));
        all.push((hip, swung(from, a, 0.66), 0.17, shade));
        all.push((foot, (foot.0 + 0.10, foot.1), 0.17, shade));
        all.push((ankle, ankle, 0.29, shade));
    };
    let fore = |x: f64| (chest.0 + x, chest.1 - 0.02);
    let folds = 1.15 * sits;
    leg(&mut all, fore(0.20), d.fore + 0.22, 0.30);
    leg(
        &mut all,
        (rump.0 - 0.12, rump.1 + 0.10 * sits),
        d.hind - 0.22 + folds,
        0.30,
    );
    // the tail
    let up_ = 0.45 - 0.45 * d.leg + d.wag;
    let tip = (rump.0 - 0.34 - 0.62 * sin(up_), rump.1 + 0.30 + 0.62 * cos(up_));
    all.push(((rump.0 - 0.34, rump.1 + 0.28), tip, 0.085, 0.0));
    let puff = (tip.0 - 0.20 * sin(up_), tip.1 + 0.20 * cos(up_));
    all.push((puff, puff, 0.30, 0.0));
    // the body
    all.push((rump, rump, 0.40, 0.0));
    all.push((along(rump, chest, 0.42), along(rump, chest, 0.62), 0.25, 0.0));
    all.push((chest, chest, 0.46, 0.0));
    // the near legs
    leg(&mut all, fore(0.02), d.fore, 0.0);
    leg(&mut all, rump, lerp(d.hind + folds, -1.80, d.leg), 0.0);
    // its neck and its head
    let tilt = 0.5 * sits - 0.9 * d.nod;
    let own = |x: f64, y: f64| {
        let (c, n) = (cos(tilt), sin(tilt));
        let sinks = 0.55 * d.nod;
        (chest.0 + x * c - y * n, chest.1 + x * n + y * c - sinks)
    };
    let level = |x: f64, y: f64| {
        let n = own(0.40, 1.02);
        let a = -0.35 * d.nod;
        (n.0 + x * cos(a) - y * sin(a), n.1 + x * sin(a) + y * cos(a))
    };
    all.push((own(0.20, 0.42), own(0.36, 0.84), 0.19, 0.0));
    all.push((level(0.32, 0.12), level(0.86, 0.02), 0.20, 0.0));
    all.push((level(0.08, 0.46), level(0.08, 0.46), 0.37, 0.0));
    all.push((level(-0.24, 0.30), level(-0.46, -0.22), 0.17, 0.12));
    all
}

/// Where its nose and its eye are.
fn face(d: &Dog) -> (P, P) {
    let all = bubbles(d);
    let (p, q, ..) = all[all.len() - 3];
    let way = angle(p, q);
    (off(q, way, 0.27, 0.0), off(p, way, 0.02, -0.17))
}

/// The balloon poodle `d` on the page `place`, whose size is `k`, in the colour `col`.
fn poodle(fx: &mut Fx, place: Place, k: f64, col: Col, d: &Dog) {
    if k < 0.06 {
        return;
    }
    let mut t = Tool::new(place);
    for (p, q, r, shade) in bubbles(d) {
        bubble(&mut t, k, p, q, r, mix(col, INK, shade));
    }
    let (nose, eye) = face(d);
    t.dot(nose, 0.11 * k, INK).flat();
    t.dot(eye, 0.075 * k, INK).flat();
    fx.tool(t);
}

/// One bubble of a balloon on `t` from `p` to `q`: a dark edge, its colour, the lamp on its skin.
fn bubble(t: &mut Tool, k: f64, p: P, q: P, r: f64, col: Col) {
    let edge = mix(col, INK, 0.86);
    let gleam = |p: P| (p.0 - 0.30 * r, p.1 + 0.42 * r);
    if dist(p, q) < 0.02 {
        t.dot(p, (r + 0.07) * k, edge).flat();
        t.dot(p, r * k, col);
        t.dot(gleam(p), 0.26 * r * k, WHITE).flat();
    } else {
        t.rod(p, q, (r + 0.07) * k, edge).flat();
        t.rod(p, q, r * k, col);
        t.rod(gleam(p), gleam(along(p, q, 0.5)), 0.22 * r * k, WHITE).flat();
    }
}

/// The same balloon bent into a small horn, its bell up: a tube, a flare, three valves, and very proud.
fn balloon_horn(t: &mut Tool, k: f64, col: Col) {
    let parts: [Bubble; 7] = [
        ((-0.66, 0.42), (-1.12, 0.80), 0.13, 0.0),
        ((-0.62, 0.20), (-0.62, -0.62), 0.22, 0.0),
        ((-0.34, -0.98), (0.40, -0.98), 0.24, 0.0),
        ((-0.12, 0.30), (-0.12, 0.30), 0.13, 0.0),
        ((-0.12, -0.04), (-0.12, -0.04), 0.13, 0.0),
        ((-0.12, -0.38), (-0.12, -0.38), 0.13, 0.0),
        ((0.60, -0.62), (0.60, 0.10), 0.27, 0.0),
    ];
    for (p, q, r, _) in parts {
        bubble(t, k, p, q, r, col);
    }
    let edge = mix(col, INK, 0.86);
    t.taper(&[(0.60, 0.42), (0.60, 1.02)], 0.33 * k, 0.62 * k, edge).flat();
    t.taper(&[(0.60, 0.42), (0.60, 1.02)], 0.26 * k, 0.55 * k, col);
    bubble(t, k, (0.02, 1.36), (1.18, 1.36), 0.20, col);
}

/// One of the poodles: its colour, the beat it comes down on, where the middle of its body is then, its size, the ball it
/// jumps at, and its own seed.
struct Pooch {
    col: Col,
    lands: f64,
    mid: P,
    k: f64,
    on: Option<Stand>,
    seed: u64,
}

/// Those that pop: one for every ball the turn strikes, on that ball's own beat; if there are fewer than three, the others
/// come down on bare paper round the first, an eighth apart.
fn pooches(s: &Strike) -> Vec<Pooch> {
    let mut own: Vec<&Blow> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
    own.sort_by_key(|b| (b.slot, b.ball));
    let mut all: Vec<Pooch> = Vec::with_capacity(4);
    for b in own.into_iter().take(4) {
        let i = all.len();
        all.push(Pooch {
            col: RUBBER[i],
            lands: 0.5 * b.slot as f64,
            // (its forepaws are on the near rim, its head stays below the number)
            mid: (b.at.0 - s.dir() * (0.90 + 1.98 * POOCH), b.at.1 - 0.12),
            k: POOCH,
            on: Some(Stand {
                ball: b.ball,
                at: b.at,
                domed: b.shielded,
            }),
            seed: s.seed + 10 * i as u64,
        });
    }
    let first = all.first().and_then(|one| one.on).map_or(s.to, |ball| ball.at);
    while all.len() < 3 {
        let i = all.len();
        // (below it: over it hang the number and the bars)
        let round = (0..6).map(|j| polar(first, PI / 2.0 + s.dir() * (-0.45 + 0.26 * f64::from(j)), 3.9));
        let feet = roomiest(s, &all, round);
        all.push(Pooch {
            col: RUBBER[i],
            lands: all.last().map_or(0.0, |one| one.lands + 0.5),
            mid: (feet.0, feet.1 - FEET * SMALL),
            k: SMALL,
            on: None,
            seed: s.seed + 10 * i as u64,
        });
    }
    all
}

/// The one of `places` with the most room round it: on the page, away from every ball and from the poodles in `all`.
fn roomiest(s: &Strike, all: &[Pooch], places: impl Iterator<Item = P>) -> P {
    let space = |p: P| {
        let edge = p.0.min(s.page.0 - p.0).min(p.1).min(s.page.1 - p.1);
        let balls = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p));
        balls
            .chain(
                all.iter()
                    .filter(|one| one.on.is_none())
                    .map(|one| dist((one.mid.0, one.mid.1 + FEET * one.k), p)),
            )
            .fold(1.5 * edge, f64::min)
            .min(3.4)
    };
    places
        .map(|p| (space(p), p))
        .reduce(|best, one| if one.0 > best.0 + 1e-6 { one } else { best })
        .map_or(s.to, |(_, p)| p)
}

/// Where the balloon is twisted: beside the ball, before it.
fn bench(s: &Strike) -> P {
    (s.me.0 + 3.35 * s.dir(), s.me.1 - 0.30)
}

/// The turn: it blows up a long pink balloon and bends it into a horn; no; twists it again, and it is a poodle. That and its
/// friends prance over the page and come down on the enemies, each on its beat: boing, and pop. One is left.
fn not_a_tuba(fx: &mut Fx, s: &Strike) {
    let all = pooches(s);
    twists(fx, s);
    for one in &all {
        prances(fx, s, one);
    }
    gets_away(fx, s, &all);
}

/// How the ball blows and twists, up to where the pink poodle is ready.
fn twists(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    let c = bench(s);
    let col = RUBBER[0];
    let h = MID + 0.6;
    if s.b < HORN {
        // fffff: out it comes, long and thin
        let u = eo(seg(s.b, -4.0, HORN - 0.08));
        let long = 5.0 * u;
        let from = (s.me.0 + 0.95 * d, s.me.1 - 0.15);
        let line: Vec<P> = (0..=10)
            .map(|i| f64::from(i) / 10.0)
            .map(|v| {
                (
                    from.0 + d * long * v,
                    from.1 - 0.9 * v * u + 0.14 * sin(9.0 * v - 26.0 * s.t) * v,
                )
            })
            .collect();
        let fat = 0.24 + 0.18 * u;
        let mut t = Tool::new(Place::page(h));
        t.taper(&line, fat + 0.08, fat + 0.06, mix(col, INK, 0.86)).flat();
        t.taper(&line, fat, 0.92 * fat, col);
        let gleam: Vec<P> = line[2..9].iter().map(|p| (p.0, p.1 - 0.42 * fat)).collect();
        t.taper(&gleam, 0.07, 0.05, WHITE).flat();
        let end = line[line.len() - 1];
        t.dot((end.0 + 0.98 * fat * d, end.1), 0.13, col);
        fx.tool(t);
    } else if s.b < POODLE {
        // squeak, squeak: a horn; it hangs its bell as the ball shakes its head
        let up_ = 1.25 * pop(seg(s.b, HORN, HORN + 0.22));
        let hangs = 0.55 * eio(seg(s.b, NO + 0.1, POODLE - 0.05));
        let wring = squeezed(seg(s.b, POODLE - 0.16, POODLE));
        let mut t = Tool::new(Place::facing(up(c, h), d * (0.10 + hangs)).scaled(d * up_ * wring.0, up_ * wring.1));
        balloon_horn(&mut t, up_, col);
        fx.tool(t);
    }
    for on in [HORN, POODLE] {
        squeak(fx, up(c, h + 0.4), s.since(on), if on == HORN { 2.2 } else { 3.0 });
    }
    // the ball: it blows, shakes its head, nods
    let blows = bump(seg(s.b, -4.0, HORN));
    let no = seg(s.b, NO, NO + 0.1) * (1.0 - seg(s.b, POODLE - 0.12, POODLE));
    let nods = bump(seg(s.b, POODLE + 0.05, POODLE + 0.4));
    fx.pose(
        s.who,
        Pose {
            off: (0.16 * no * sin(TAU * 2.6 * (s.b - NO)), 0.14 * nods),
            size: 1.0 - 0.10 * blows + 0.12 * fade(s.since(-4.0), 0.12),
            squash: -0.10 * blows,
            way: s.way,
            roll: 24.0 * no * sin(TAU * 2.6 * (s.b - NO)),
            ..Pose::REST
        },
    );
}

/// How a balloon that is wrung at `u` of its twist looks: thin and tall, then fat.
fn squeezed(u: f64) -> (f64, f64) {
    let k = ei(u);
    (1.0 - 0.75 * k, 1.0 + 0.10 * k)
}

/// The squeak of rubber on rubber at `at`, `age` seconds after the twist: three short strokes each side.
fn squeak(fx: &mut Fx, at: P3, age: f64, r: f64) {
    let u = seg(age, 0.0, 0.26);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    for a in [-0.45, 0.0, 0.45, PI - 0.45, PI, PI + 0.45] {
        let far = r + 0.7 * eo(u);
        let (p, q) = (
            polar((at.0, at.1), a, far),
            polar((at.0, at.1), a, far + 0.75 * (1.0 - u)),
        );
        fx.band(at.2, vec![(p, 0.05), (q, 0.10)], WHITE, 0.6, true, 1.0);
    }
}

/// A prancing poodle: where the middle of its body is after `x` of its way from `from` to `to`, in `n` hops, how far it is
/// tilted, and how it holds itself. The last hop is a leap `at_you`, its forepaws ahead.
fn hops(from: P, to: P, x: f64, n: f64, at_you: bool) -> (P, f64, Dog) {
    let u = (x * n).fract();
    let last = x * n >= n - 1.0;
    let high = if last { 1.9 } else { 1.15 };
    let p = along(from, to, x);
    // it takes off with its legs thrown out and gathers them for the landing
    let leap = sin(PI * u);
    let stays = if last && at_you { seg(u, 0.35, 0.7) } else { 0.0 };
    let dog = Dog {
        fore: lerp(1.05 * leap - 0.15, 1.22, stays),
        hind: lerp(0.12 - 1.05 * leap, -1.02, stays),
        wag: 0.35 * sin(TAU * 2.0 * u),
        ..Dog::default()
    };
    (
        (p.0, p.1 - high * 4.0 * u * (1.0 - u)),
        lerp(-0.32 * cos(PI * u), 0.10, stays),
        dog,
    )
}

/// One poodle from the ball to where it pops, and its pop.
fn prances(fx: &mut Fx, s: &Strike, one: &Pooch) {
    let d = s.dir();
    let first = one.lands == 0.0;
    let sets_off = one.lands
        - match one.on {
            _ if first => PRANCES,
            Some(_) => FOLLOWS,
            None => STRAYS,
        };
    let pops = one.lands + HOLDS;
    let h = MID + 0.7;
    if s.b < sets_off {
        // the first one stands there, wags, and looks proud
        if first && s.b >= POODLE {
            let k = one.k * pop(seg(s.b, POODLE, POODLE + 0.25));
            let dog = Dog {
                wag: 0.5 * sin(TAU * 3.0 * s.b),
                ..Dog::default()
            };
            poodle(
                fx,
                Place::facing(up(bench(s), h), 0.0).scaled(d * k, k),
                k,
                one.col,
                &dog,
            );
        }
        return;
    }
    if s.b < one.lands {
        let x = seg(s.b, sets_off, one.lands);
        let from = if first {
            bench(s)
        } else {
            (s.me.0 + 0.8 * d, s.me.1 - 0.6)
        };
        let n = if one.on.is_some() { 4.0 } else { 2.0 };
        let (p, roll, dog) = hops(from, one.mid, x, n, one.on.is_some());
        let k = one.k
            * if first {
                1.0
            } else {
                0.35 + 0.65 * pop(seg(x, 0.0, 0.16))
            };
        poodle(fx, Place::facing(up(p, h), d * roll).scaled(d * k, k), k, one.col, &dog);
        return;
    }
    let now = if first { s.now } else { s.since(one.lands) };
    if s.b < pops {
        // boing: with all its length against the ball, or down on its feet
        let press = eo(seg(now, 0.0, 0.10));
        let k = one.k;
        let (sx, sy, mid, dog) = if one.on.is_some() {
            let (sx, sy) = (1.0 - 0.30 * press, 1.0 + 0.16 * press);
            let dog = Dog {
                fore: 1.22,
                hind: -1.02 - 0.5 * press,
                wag: -0.9 * press,
                ..Dog::default()
            };
            (sx, sy, (one.mid.0 + d * 2.0 * k * (1.0 - sx), one.mid.1), dog)
        } else {
            let (sx, sy) = (1.0 + 0.20 * press, 1.0 - 0.26 * press);
            let dog = Dog {
                fore: 0.35 * press,
                hind: -0.35 * press,
                wag: 0.8 * press,
                ..Dog::default()
            };
            (sx, sy, (one.mid.0, one.mid.1 + FEET * k * (1.0 - sy)), dog)
        };
        let roll = if one.on.is_some() { 0.10 * d } else { 0.0 };
        poodle(
            fx,
            Place::facing(up(mid, h), roll).scaled(d * k * sx, k * sy),
            k,
            one.col,
            &dog,
        );
        if let Some(ball) = one.on {
            fx.pose(
                ball.ball,
                Pose {
                    squash: -0.24 * press,
                    way: 0.0,
                    off: (0.20 * d * press, 0.0),
                    ..Pose::REST
                },
            );
        }
        return;
    }
    let age = s.since(pops);
    let c = one.on.map_or(one.mid, |ball| (ball.at.0 - 2.1 * d, one.mid.1));
    burst(fx, c, age, one.col, one.seed);
    if let Some(ball) = one.on {
        // it leaps back into its shape
        fx.pose(
            ball.ball,
            Pose {
                squash: 0.22 * ring(age, 3.0, 0.5),
                way: 0.0,
                ..Pose::REST
            },
        );
    }
}

/// How many scraps of rubber a poodle leaves, and how long they are in the air.
const SCRAPS_: u64 = 8;
const FLUTTERS: f64 = 0.55;

/// Scrap `j` of the poodle that popped at `c`, `u` of its way through the air: its bent line, and how thick it is.
fn scrap(c: P, j: u64, u: f64, seed: u64) -> (Vec<P>, f64) {
    let a = (j as f64 + 0.6 * rnd(seed, j)) * TAU / SCRAPS_ as f64;
    let far = 1.1 + (1.0 + 1.5 * rnd(seed, 20 + j)) * eo(u);
    let p = polar(c, a, far);
    let p = (p.0, p.1 + 0.9 * ei(u) - 0.8 * bump(u));
    let turned = a + (3.0 + 5.0 * rnd(seed, 40 + j)) * eo(u);
    let long = 0.34 + 0.30 * rnd(seed, 60 + j);
    let bend = 0.30 * rnd2(seed, 80 + j);
    let line = [
        off(p, turned, -long, bend),
        off(p, turned, 0.0, -bend),
        off(p, turned, long, bend),
    ];
    (smooth(&line, 3), 0.15 + 0.08 * rnd(seed, 100 + j))
}

/// Pop: a white star for a moment, and its rubber flies in scraps.
fn burst(fx: &mut Fx, c: P, age: f64, col: Col, seed: u64) {
    if age < 0.0 {
        return;
    }
    if age < 0.12 {
        let k = eo(seg(age, -0.02, 0.05));
        let mut t = Tool::new(Place::facing(up(c, MID + 0.5), 0.0));
        t.slab(&jagged((0.0, 0.0), 2.35 * k, 12, 0.50, 0.30, 0.1, seed), col)
            .flat();
        t.slab(&jagged((0.0, 0.0), 1.75 * k, 12, 0.50, 0.30, 0.2, seed), WHITE)
            .flat();
        fx.tool(t);
    }
    let u = seg(age, 0.0, FLUTTERS);
    let mut t = Tool::new(Place::page(if u < 1.0 { MID + 0.5 + 0.8 * bump(u) } else { LOW - 0.4 }));
    for j in 0..SCRAPS_ {
        // (every other one stays where it falls)
        let left = if j % 2 == 0 { 1.0 } else { 1.0 - seg(u, 0.6, 1.0) };
        if left > 0.05 {
            let (line, r) = scrap(c, j, u, seed);
            t.taper(&line, 1.25 * r * left, 0.7 * r * left, col);
        }
    }
    fx.tool(t);
}

/// The last one: yellow, and it does not pop. It trots up to the ball, sniffs at it, turns round and lifts its leg; but there
/// is only air in it, and off it goes with it. If the ball is gone it sits down on the empty mat.
fn gets_away(fx: &mut Fx, s: &Strike, all: &[Pooch]) {
    let d = s.dir();
    let col = RUBBER[4];
    let k = STRAY;
    let Some(home) = Home::new(s, all) else { return };
    let sets_off = home.arrives - 1.25;
    if s.b < sets_off {
        return;
    }
    let h = MID + 0.65;
    if s.b < home.arrives {
        let x = seg(s.b, sets_off, home.arrives);
        let from = (s.me.0 + 0.8 * d, s.me.1 - 0.6);
        let (p, roll, dog) = hops(from, (home.feet.0, home.feet.1 - FEET * k), x, 3.0, false);
        let k = k * (0.35 + 0.65 * pop(seg(x, 0.0, 0.16)));
        poodle(fx, Place::facing(up(p, h), d * roll).scaled(d * k, k), k, col, &dog);
        return;
    }
    let t = s.b - home.arrives;
    if home.gone {
        let (place, dog) = lives_here(s, &home, t);
        poodle(fx, place, k, col, &dog);
        return;
    }
    // sniffs, turns round, up goes the leg
    let sniffs = bump(seg(t, 0.0, 0.5));
    let turned = seg(t, 0.5, 0.68);
    let leg = pop(seg(t, 0.72, 0.92));
    let lets = seg(t, LETS_GO, FLIES_OFF);
    let faces_ = d * cos(PI * eio(turned));
    let k = k * (1.0 - 0.34 * lets);
    let mid = (home.feet.0 + 0.5 * d * lets, home.feet.1 - FEET * k);
    if t < FLIES_OFF {
        let dog = Dog {
            wag: 0.30 * sin(TAU * 4.0 * t) * (1.0 - leg),
            nod: 0.75 * sniffs,
            leg,
            ..Dog::default()
        };
        let shake = 0.05 * lets * sin(s.t * 70.0);
        poodle(
            fx,
            Place::facing(up((mid.0 + shake, mid.1), h), 0.0).scaled(faces_ * k, k),
            k,
            col,
            &dog,
        );
        // air, nothing but air
        if t > LETS_GO {
            let from = (mid.0 + 1.35 * d * k, mid.1 - 0.05);
            fx.streaks(
                up((from.0 + 1.4 * d, from.1), h),
                PI * f64::from(u8::from(d > 0.0)),
                1.5,
                0.5,
                WHITE,
                0.9,
            );
            for i in 0..5u64 {
                let u = ((t - LETS_GO) * 3.4 + i as f64 / 5.0).fract();
                let p = (from.0 + 1.9 * d * u, from.1 + 0.55 * rnd2(s.seed, 300 + i) * u);
                fx.puff(up(p, h), 0.20 + 0.42 * u, WHITE, 0.15 + 0.8 * u, s.seed + 310 + i);
            }
            if let Some(ball) = home.ball {
                let sways = seg(t, LETS_GO, LETS_GO + 0.15) * (1.0 - seg(t, FLIES_OFF, FLIES_OFF + 0.3));
                fx.pose(
                    ball,
                    Pose {
                        off: (d * sways * (0.16 + 0.05 * sin(s.t * 60.0)), 0.0),
                        squash: -0.09 * sways,
                        ..Pose::REST
                    },
                );
            }
        }
        return;
    }
    // and away it whistles, round and round, smaller and smaller
    let u = seg(t, FLIES_OFF, FLIES_OFF + 0.95);
    if u >= 1.0 {
        return;
    }
    let path = |u: f64| -> P {
        let run = 9.5 * u * (0.35 + 0.65 * u);
        let a = -0.25 + TAU * 1.6 * u;
        (
            mid.0 - d * (run + 1.3 * sin(a) + 0.32),
            mid.1 - 1.5 * (1.0 - cos(a)) - 1.2 * u,
        )
    };
    let (p, q) = (path(u), path((u + 0.02).min(1.0)));
    let k = k * (1.0 - 0.62 * u);
    let way = angle(p, q);
    let place = Place::along(up(p, h + 1.6 * u), way).scaled(k, k);
    let dog = Dog {
        fore: 0.9,
        hind: -0.9,
        wag: 0.7 * sin(s.t * 50.0),
        ..Dog::default()
    };
    poodle(fx, place, k, col, &dog);
    for i in 0..6u64 {
        let v = u - 0.035 * (i as f64 + 1.0);
        if v > 0.0 {
            fx.puff(
                up(path(v), h),
                0.34 - 0.03 * i as f64,
                WHITE,
                0.25 + 0.12 * i as f64,
                s.seed + 330 + i,
            );
        }
    }
}

/// When it lets the air out and when it takes off, beats after it has come.
const LETS_GO: f64 = 1.0;
const FLIES_OFF: f64 = 1.7;

/// Where the last poodle goes: when it is there, where its feet are, the ball it goes to and whether that is gone.
struct Home {
    arrives: f64,
    feet: P,
    ball: Option<usize>,
    gone: bool,
}

impl Home {
    fn new(s: &Strike, all: &[Pooch]) -> Option<Home> {
        let first = all.first()?;
        let last = all.iter().map(|one| one.lands).fold(0.0, f64::max);
        let c = first.on.map_or(first.mid, |ball| ball.at);
        let ball = first.on.map(|ball| ball.ball);
        let gone = (s.blows.iter())
            .filter(|b| b.popped && Some(b.ball) == ball)
            .map(|b| 0.5 * b.slot as f64)
            .reduce(f64::min);
        Some(match gone {
            Some(beat) => Home {
                arrives: (beat + 1.0).max(1.25),
                feet: (c.0, c.1 + 1.0),
                ball,
                gone: true,
            },
            None => Home {
                arrives: last.max(1.0) + 0.5,
                feet: (c.0 - 3.45 * s.dir(), c.1 + 1.25),
                ball,
                gone: false,
            },
        })
    }
}

/// How the last poodle settles down on an empty mat `t` beats after it has come: once round itself, as they do; then it sits
/// and wags.
fn lives_here(s: &Strike, home: &Home, t: f64) -> (Place, Dog) {
    let k = STRAY;
    let round = cos(TAU * eio(seg(t, 0.1, 0.7)));
    let lands = ring(t * s.beat, 3.0, 0.4);
    let place = Place::facing(up((home.feet.0, home.feet.1 - FEET * k), MID + 0.65), 0.0).scaled(
        -s.dir() * k * if round.abs() < 0.12 { 0.12 } else { round },
        k * (1.0 - 0.12 * lands),
    );
    let dog = Dog {
        wag: 0.55 * sin(TAU * 2.0 * s.b),
        sits: pop(seg(t, 0.72, 0.95)),
        ..Dog::default()
    };
    (place, dog)
}

/// The mark: scraps of coloured rubber wherever one popped.
fn rubber(fx: &mut Fx, s: &Strike) {
    let all = pooches(s);
    for one in &all {
        if s.since(one.lands + HOLDS) < FLUTTERS {
            continue;
        }
        let c = one.on.map_or(one.mid, |ball| (ball.at.0 - 2.1 * s.dir(), one.mid.1));
        let mut pen = fx.paper();
        for j in (0..SCRAPS_).step_by(2) {
            let (line, r) = scrap(c, j, 1.0, one.seed);
            pen.stroke(&line, 2.5 * r + 0.10, 1.4 * r + 0.10, INK, 1.0);
            pen.stroke(&line, 2.5 * r, 1.4 * r, one.col, 1.0);
        }
    }
}
