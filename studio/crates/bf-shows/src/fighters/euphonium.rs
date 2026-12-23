//! EUPHONIUM's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Bell mortar (curve, area): the comic cannonball.
//! - LV2, MARCHING ORDERS (3 shots): three shells, one a beat.
//! - LV3, IDENTITY CRISIS (trick): copies the enemy's last special and fires it back.
//! - LOW, NOT A TUBA (fan): a barrage of fourteen small shells over the enemy side.
//!
//! What is drawn, out of its comic book (amber shells, crooked stars, dots of print) and its trouble that everybody takes it
//! for something else: a circus cannon and the note who flies out of it in a crash helmet and a cape, and gives up; three
//! striped bombs in shakos who march up, salute and blow up, so that only their boots stay; black glasses, a pink nose and a
//! moustache for the time it plays the enemy; and five toy tubas with fuses, coughed up in a rage because somebody hung a
//! label with a tuba on it.

use super::horn::{drawing, flare, smoke};
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Pen, Place, Pose, Shot, Show, Strike, Tool, WHITE, hex, jagged,
    mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(human_cannonball).hit(SHELLED),
    lv2: Act::new(marching_orders).marks(boots).hit(SHELLED),
    lv3: Act::new(identity_crisis).marks(glasses).hit(SHELLED),
    low: Act::new(not_a_tuba).marks(burnt_tubas).hit(SHELLED),
    ..Show::STUB
};

/// What the shared hit adds: the show's own comic stars are the stars.
const SHELLED: Hit = Hit {
    star: 0.0,
    dust: 0.3,
    ..Hit::SOFT.in_col(GLOW)
};

/// Its brass: lit, plain, dark.
const AMBER_HI: Col = hex(0xffe08a);
const AMBER: Col = hex(0xf0ac20);
const AMBER_LO: Col = hex(0x9c5e0a);
/// What burns in a comic book: the outside of its stars, and their heart.
const MOLTEN: Col = hex(0xff6a14);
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

// ---- Bell mortar: the human cannonball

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
    target(fx, s, touch);
    fx.no_ring();
    let gun = Gun::new(s);
    if gun.k > 0.05 {
        cannon(fx, s, &gun);
    }
    if s.b < 0.0 {
        let (at, points, k) = flies(s, shot, &gun);
        daredevil(fx, at, points, k, s.t, 1.0);
        if s.b > -0.55 {
            let left = seg(s.b, -0.55, -0.3);
            fx.streaks(at, points, 3.4 * left, 0.7, WHITE, 0.8 * left);
        }
    } else {
        kaboom(fx, along(touch, s.aim.unwrap_or(touch), 0.4), 2.7, s.now, s.seed);
        gives_up(fx, s, touch, way);
        fx.scorch(touch, 1.7, 0.5 * (1.0 - s.on(2.4, 3.8)), s.seed);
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
    let u = 0.5 + 0.5 * w.signum() * w.abs().powf(1.6);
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
/// stem its legs, a cape flying behind it as long as `flying`.
fn daredevil(fx: &mut Fx, at: P3, points: f64, k: f64, t: f64, flying: f64) {
    if k < 0.05 {
        return;
    }
    let mut o = Tool::new(Place::along(at, points).scaled(k, k));
    let wave = |i: f64| 0.16 * flying * sin(t * 19.0 - 1.5 * i);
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
        hex(0xb63c08),
    )
    .flat();
    // its stem, its head
    o.rod((-0.42, -0.34), (-2.55, -0.10), 0.10 * k, NOTE);
    o.rod((-2.55, -0.10), (-2.62, 0.30), 0.09 * k, NOTE);
    let head: Vec<P> = (0..20)
        .map(|i| f64::from(i) * TAU / 20.0)
        .map(|a| off((0.0, 0.0), 0.28, 0.76 * cos(a), 0.62 * sin(a)))
        .collect();
    o.slab(&head, NOTE);
    o.oval((-0.34, 0.26), 0.15, 0.07, SHINE).flat();
    // the crash helmet: cream with an amber stripe, a strap
    let shell: Vec<P> = (0..=12)
        .map(|i| -0.5 * PI - 0.15 + f64::from(i) * (PI + 0.3) / 12.0)
        .map(|a| (0.06 + 0.82 * cos(a), 0.74 * sin(a)))
        .collect();
    o.slab(&shell, CREAM);
    o.slab(&[(0.0, -0.16), (0.86, -0.13), (0.86, 0.13), (0.0, 0.16)], AMBER)
        .flat();
    o.bar(-0.10, -0.76, 0.06, 0.76, AMBER_LO);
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

/// The note after the one: it bounces off, on the head of whoever else the blast reaches, turns over, sticks head down in the
/// page, quivers, and waves a white flag.
fn gives_up(fx: &mut Fx, s: &Strike, touch: P, way: f64) {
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
    let grave = room(s, last, 2.7, PI / 2.0 + 1.1 * faces(way), 0.3);
    hops.push((sticks, grave));
    let hop = (hops.windows(2).rev())
        .find(|h| s.b >= h[0].0)
        .map_or([hops[0], hops[1]], |h| [h[0], h[1]]);
    let u = s.on(hop[0].0, hop[1].0);
    let dir = if grave.0 >= touch.0 { 1.0 } else { -1.0 };
    let stuck = s.since(sticks);
    let p = along(hop[0].1, hop[1].1, if hop[1].0 < sticks { u } else { eo(u) });
    let high = 1.6 * bump(u);
    let quiver = 0.30 * ring(stuck, 5.0, 0.7);
    let points = lerp(way, PI / 2.0 + dir * TAU, eio(s.on(0.0, sticks))) + quiver;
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
        points,
        K,
        s.t,
        limp,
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
    // the white flag on the end of its stem
    let raised = pop(seg(s.b, sticks + 0.7, sticks + 0.95));
    if raised > 0.05 {
        let sway = 0.35 * sin(TAU * (s.b - sticks - 0.7));
        let top = (grave.0 + 0.1 * dir, grave.1 + sinks - 2.55 * K);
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

// ---- MARCHING ORDERS: three bombs on boots

/// When the first bomb sets off (each later one a beat after the one before), and how long before its blow it is there and
/// salutes: in beats.
const SETS_OFF: f64 = -2.0;
const SALUTES: f64 = 0.6;
/// How long a shako is in the air before it comes down on its boots, in beats.
const HAT_FLIES: f64 = 1.05;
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
/// Its shako from the side, the visor ahead.
const SHAKO: [P; 6] = [
    (-0.42, 0.0),
    (-0.50, 0.84),
    (0.46, 0.84),
    (0.40, 0.10),
    (0.72, -0.04),
    (0.40, -0.06),
];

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
            let k = [0.82, 0.82, 1.12][i.min(2)];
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

/// How a bomb holds itself: how far through its step it is (radians) and how much it steps, how far its hand is at its hat,
/// how far its key has turned, how much of its fuse is left.
struct Drill {
    step: f64,
    walks: f64,
    salutes: f64,
    key: f64,
    fuse: f64,
}

/// The turn: one after another the bombs are set down and wound up, march off in step, come to a stand before the enemy,
/// salute, and blow up; their shakos go up and come down again on the boots that are left.
fn marching_orders(fx: &mut Fx, s: &Strike) {
    let all = bombs(s);
    for bomb in &all {
        let set = -4.0 + bomb.i as f64;
        let leaves = SETS_OFF + bomb.i as f64;
        let there = bomb.lands - SALUTES;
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
        let u = eio(seg(s.b, leaves, there)).powf(0.9);
        let q = bomb.shot.at(u).0;
        let on_way = (q.0, q.1 + 1.02 * bomb.k);
        let p = along(
            along(waits, on_way, seg(u, 0.0, 0.25)),
            bomb.feet,
            eio(seg(u, 0.72, 1.0)),
        );
        let marches = seg(s.b, leaves - 0.05, leaves + 0.1) * (1.0 - seg(s.b, there - 0.12, there));
        let winds = seg(s.b, set + 0.15, set + 0.75);
        // nobody left to salute: it looks about first
        let gone = (s.blows.iter()).any(|b| b.popped && 0.5 * (b.slot as f64) < bomb.lands - 0.1);
        let looks = gone && (0.12..0.36).contains(&(s.b - there));
        let drill = Drill {
            step: TAU * 2.5 * s.b,
            walks: (0.45 + 0.55 * marches) * seg(s.b, set + 0.8, set + 0.9) * (1.0 - seg(s.b, there - 0.05, there)),
            salutes: eo(seg(
                s.b,
                there + if gone { 0.34 } else { 0.06 },
                there + if gone { 0.46 } else { 0.22 },
            )),
            key: 16.0 * eio(winds) + 3.0 * (s.b - set),
            fuse: 1.0 - 0.85 * seg(s.b, set, bomb.lands),
        };
        let swells = 1.0 + 0.16 * ei(seg(s.b, bomb.lands - 0.3, bomb.lands));
        let shakes = 0.05 * seg(s.b, bomb.lands - 0.35, bomb.lands) * sin(s.t * 80.0);
        let k = bomb.k * pop(seg(s.b, set, set + 0.25)) * swells;
        let dir = if looks { -bomb.dir } else { bomb.dir };
        let bob = 0.10 * drill.walks * sin(2.0 * drill.step).abs();
        let lean = 0.16 * marches * bomb.dir - 0.12 * bomb.dir * bump(seg(s.b, there - 0.1, there + 0.2));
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
/// a key in its back, a fuse for a tail, a shako on top; the last one, `chief`, has gold on its shoulders and two plumes.
#[allow(clippy::too_many_arguments)]
fn bombardier(fx: &mut Fx, at: P3, lean: f64, dir: f64, k: f64, d: &Drill, chief: bool, t: f64, seed: u64) {
    if k < 0.05 {
        return;
    }
    let mut o = Tool::new(Place::facing(at, lean).scaled(dir * k, k));
    let mid = (0.0, 1.10);
    // the fuse
    let long = 0.35 + 0.75 * d.fuse;
    let end = (
        -0.52 - 0.72 * long,
        0.62 + 0.30 * sin(4.0 * long) + 0.05 * sin(t * 20.0),
    );
    o.taper(
        &smooth(&[(-0.44, 0.76), (-0.62 - 0.2 * long, 0.50), end], 4),
        0.07 * k,
        0.06 * k,
        CREAM,
    );
    sparkle(&mut o, end, 0.40, t, seed);
    // the key, turning
    let wide = cos(d.key);
    o.rod((-0.55, mid.1), (-0.98, mid.1), 0.07 * k, COAL_HI);
    for up_ in [-1.0, 1.0] {
        o.oval(
            (-1.06, mid.1 + 0.22 * up_ * wide),
            0.17,
            0.20 * wide.abs().max(0.25),
            AMBER_HI,
        )
        .metal();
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
    // the far arm swings, the near one swings or salutes
    let swing = 0.45 * d.walks * sin(d.step);
    o.taper(&[(0.1, 1.30), (0.42 - swing, 0.92)], 0.10 * k, 0.09 * k, AMBER_LO);
    // its round body with two stripes
    o.dot(mid, 0.64 * k, AMBER).metal();
    for (from, to) in [(-0.34, -0.12), (0.14, 0.36)] {
        o.slab(&belt(mid, 0.62, from, to, 0.5), COAL).flat();
    }
    if chief {
        for x in [-0.44, 0.40] {
            o.oval((x, 1.52), 0.24, 0.12, AMBER_HI).metal();
        }
    }
    let hand = along((0.34 + swing, 0.90), (0.50, 1.72), d.salutes);
    let elbow = along((0.36 + 0.5 * swing, 1.06), (0.92, 1.24), d.salutes);
    o.taper(&smooth(&[(0.08, 1.30), elbow, hand], 3), 0.10 * k, 0.09 * k, AMBER_HI);
    o.dot(hand, 0.14 * k, AMBER_HI);
    fx.tool(o);
    shako(
        fx,
        Place::facing((at.0, at.1, at.2 + 0.02), lean).scaled(dir * k, k),
        (0.0, 1.62),
        k,
        chief,
        t,
    );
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

/// A shako on the page `place`, its brim at `foot`: black, banded with brass, a plume (two on the `chief`'s).
fn shako(fx: &mut Fx, place: Place, foot: P, k: f64, chief: bool, t: f64) {
    let mut o = Tool::new(place);
    let own = |p: P| (foot.0 + p.0, foot.1 + p.1);
    let sway = 0.08 * sin(t * 11.0);
    for (i, back) in [0.0, 0.42].into_iter().enumerate().take(if chief { 2 } else { 1 }) {
        let plume = [
            own((0.06 - back, 0.80)),
            own((0.04 - back + sway, 1.25)),
            own((-0.22 - back + 2.0 * sway, 1.55)),
            own((-0.66 - back + 3.0 * sway, 1.46)),
        ];
        o.taper(
            &smooth(&plume, 4),
            0.13 * k,
            0.17 * k,
            if i == 0 { CREAM } else { MOLTEN },
        );
    }
    let hat: Vec<P> = SHAKO.iter().map(|&p| own(p)).collect();
    o.slab(&hat, COAL);
    o.slab(
        &[
            own((-0.49, 0.66)),
            own((-0.51, 0.86)),
            own((0.47, 0.86)),
            own((0.45, 0.66)),
        ],
        AMBER,
    )
    .metal();
    o.dot(own((0.06, 0.38)), 0.15 * k, AMBER_HI).metal();
    fx.tool(o);
}

/// A bomb that has gone off: the star, its cogs, its shako high in the air and down again on its boots, which smoke.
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
    if b < HAT_FLIES {
        let u = seg(b, 0.0, HAT_FLIES);
        let from = (body.0, body.1 - 0.6 * bomb.k);
        let to = (bomb.feet.0, bomb.feet.1 - 0.60 * bomb.k);
        let p = along(from, to, u);
        let high = 4.0 * u * (1.0 - u);
        let turned = bomb.dir * (0.12 - 2.0 * TAU * u);
        let place =
            Place::facing(up((p.0, p.1 - 2.6 * high), MID + 3.0 * high), turned).scaled(bomb.dir * bomb.k, bomb.k);
        shako(fx, place, (0.0, -0.4), bomb.k, bomb.i == 2, s.t);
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
/// that stand there with a shako on top.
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
        if b >= HAT_FLIES {
            let sits = 0.12 * dir;
            let own = |p: P| off((bomb.feet.0, bomb.feet.1 - 0.62 * k), sits, dir * k * p.0, -k * p.1);
            let plume: Vec<P> = [(0.06, 0.80), (0.0, 1.22), (-0.26, 1.42), (-0.62, 1.28)]
                .map(own)
                .to_vec();
            pen.stroke(&smooth(&plume, 4), 0.20 * k, 0.24 * k, INK, 1.0);
            pen.stroke(&smooth(&plume, 4), 0.11 * k, 0.15 * k, CREAM, 1.0);
            painted(&mut pen, &SHAKO.map(own), COAL, 1.0);
            pen.poly(
                &[(-0.49, 0.66), (-0.50, 0.82), (0.45, 0.82), (0.44, 0.66)].map(own),
                AMBER,
                1.0,
            );
            pen.disc(own((0.06, 0.38)), 0.14 * k, AMBER_HI, 1.0);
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

// ---- NOT A TUBA: five toy tubas with fuses

/// When the label is crossed out, when the bell gags for the first and the second time, when it all comes up: beats.
const CROSSED: f64 = -3.0;
const GAGS: [f64; 2] = [-2.0, -1.5];
const COMES_UP: f64 = -1.0;
/// When the dud gives up.
const PFF: f64 = 3.0;
/// How many toy tubas it coughs up, whoever is left to throw them at; and how far from the middle of the ball it is meant
/// for one lies until its beat, in balls.
const TOYS: usize = 5;
const BESIDE: f64 = 2.0;

/// One of the toy tubas: where it comes down, the beat it goes off on and how many seconds ago that was (none for the dud),
/// and its own seed.
struct Toy {
    at: P,
    goes: Option<(f64, f64)>,
    seed: u64,
}

/// The five of them. Every blow of the turn has its own, which goes off with it: on the rim of its ball what strikes on the
/// one, beside it what comes later. Those left over come down on bare paper round the first and go off between the beats,
/// but the last one, which is a dud.
fn toys(s: &Strike) -> Vec<Toy> {
    let seed = |i: usize| s.seed + 10 * i as u64;
    let mut all: Vec<Toy> = Vec::with_capacity(TOYS);
    let mut blows: Vec<&Blow> = s.blows.iter().collect();
    blows.sort_by_key(|b| (b.slot, b.ball));
    for b in blows.into_iter().take(TOYS - 1) {
        let at = if b.slot == 0 && dist(b.rim, b.at) > 0.5 {
            b.rim
        } else {
            let round = (0..12).map(|j| polar(b.at, angle(b.at, s.me) + f64::from(j) * TAU / 12.0, BESIDE));
            roomiest(s, &all, round)
        };
        all.push(Toy {
            at,
            goes: Some((0.5 * b.slot as f64, b.now)),
            seed: seed(all.len()),
        });
    }
    let (meant, first) = (all.len(), all.first().map_or(s.to, |toy| toy.at));
    for i in meant..TOYS {
        let bare = (0..20).map(|j| polar(first, TAU * rnd(seed(i), 20 + j), lerp(3.0, 5.2, rnd(seed(i), 50 + j))));
        let at = roomiest(s, &all, bare);
        let beat = 0.5 + (i - meant) as f64;
        all.push(Toy {
            at,
            goes: (i + 1 < TOYS).then(|| (beat, s.since(beat))),
            seed: seed(i),
        });
    }
    all
}

/// The one of `places` with the most room round it: on the page, away from every ball and from the toys in `all`.
fn roomiest(s: &Strike, all: &[Toy], places: impl Iterator<Item = P>) -> P {
    let space = |p: P| {
        let edge = p.0.min(s.page.0 - p.0).min(p.1).min(s.page.1 - p.1);
        let balls = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p));
        balls
            .chain(all.iter().map(|toy| dist(toy.at, p)))
            .fold(1.5 * edge, f64::min)
    };
    places
        .map(|p| (space(p), p))
        .reduce(|best, one| if one.0 > best.0 + 1e-6 { one } else { best })
        .map_or(s.to, |(_, p)| p)
}

/// The turn: a label with a tuba on it is hung on the ball; it crosses that out, blows up its bell in a rage, gags twice and
/// coughs up five toy tubas, which tumble over the page, lie there with their fuses burning and go off one after the other
/// as comic stars; whom they hit wears one for a hat; the last was a dud, and says so late.
fn not_a_tuba(fx: &mut Fx, s: &Strike) {
    fx.dim(0.35 * seg(s.b, -4.0, -3.0) * (1.0 - s.on(3.0, 4.0)));
    label(fx, s);
    retches(fx, s);
    let all = toys(s);
    for (i, toy) in all.iter().enumerate() {
        if s.b < 0.0 {
            comes_up(fx, s, toy, if i.is_multiple_of(2) { 1.0 } else { -1.0 });
        } else {
            match toy.goes {
                Some((_, ago)) if ago >= 0.0 => {
                    kaboom(fx, toy.at, 2.35, ago, toy.seed + 3);
                    fx.scorch(toy.at, 1.5, 0.45, toy.seed);
                }
                _ => lies_there(fx, s, toy),
            }
        }
    }
    // what is left of the fourteen crackles in the gaps
    if s.b >= 0.0 {
        for i in 0..9u64 {
            // (between the big ones)
            let at = 0.625 + 0.25 * i as f64;
            let near = &all[(3 * i as usize + 1) % all.len()];
            let p = polar(near.at, TAU * rnd(s.seed, 200 + i), 2.2 + 1.1 * rnd(s.seed, 220 + i));
            let age = s.since(at);
            fx.star(up(p, LOW), 1.0, AMBER, age, s.seed + 240 + i);
            fx.puff(up(p, LOW + 0.1), 0.4, REEK, seg(age, 0.08, 0.7), s.seed + 260 + i);
        }
    }
    let mut hats: Vec<usize> = Vec::new();
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped && !b.shielded) {
        if !hats.contains(&b.ball) {
            hats.push(b.ball);
            hat(fx, s, b);
        }
    }
}

/// A toy tuba on its way: out of the bell, up in an arc, tumbling, `spin` which way round. All of them part at once and hang
/// over their places before they come down.
fn comes_up(fx: &mut Fx, s: &Strike, toy: &Toy, spin: f64) {
    if s.b < COMES_UP {
        return;
    }
    let u = seg(s.b, COMES_UP, 0.0);
    let p = along(off(s.me, s.way, 3.0, 0.0), toy.at, eo(u));
    let turned = angle(s.me, toy.at) + (5.0 + 3.0 * rnd(toy.seed, 1)) * u * spin;
    let k = 0.85 * (0.5 + 0.5 * pop(seg(u, 0.0, 0.2)));
    let h = lerp(MID + 0.6, 5.0, sin(PI * u).max(0.0));
    let mut o = Tool::new(Place::facing(up(p, h), turned).scaled(k, k));
    toy_tuba(&mut o, k, Some(1.0 - 0.5 * u), s.t, toy.seed);
    fx.tool(o);
}

/// A toy tuba lying along the page of `o`, its bell ahead: a fat flared bell, one fat coil, three valves, its mouthpiece; a
/// fuse in it with `fuse` of it left, burning.
fn toy_tuba(o: &mut Tool, k: f64, fuse: Option<f64>, t: f64, seed: u64) {
    if let Some(left) = fuse {
        let end = (-0.30 - 0.5 * left, 1.02 + 0.45 * left);
        o.taper(
            &smooth(&[(0.06, 0.86), (-0.12, 1.10), end], 4),
            0.07 * k,
            0.06 * k,
            CREAM,
        );
        sparkle(o, end, 0.46, t, seed);
    }
    let coil: Vec<P> = (0..=22)
        .map(|i| f64::from(i) * TAU / 22.0 + 0.5)
        .map(|a| (-0.38 + 0.68 * cos(a), 0.10 + 0.56 * sin(a)))
        .collect();
    o.taper(&coil, 0.22 * k, 0.22 * k, AMBER).metal();
    for i in 0..3 {
        let x = -0.62 + 0.24 * f64::from(i);
        o.rod((x, -0.12), (x, 0.36), 0.085 * k, AMBER_HI).metal();
        o.dot((x, 0.40), 0.11 * k, CREAM);
    }
    o.taper(&[(-0.05, 0.62), (0.10, 0.82)], 0.09 * k, 0.09 * k, AMBER_LO);
    o.oval((0.12, 0.86), 0.17, 0.10, CREAM);
    o.bell(-0.34, 0.95, 0.24, 0.86, 0.34, AMBER);
}

/// The outline of a tuba lying along the angle `turned` on the page round `at`, `k` of its size, painted in `col`: what it
/// burns into the paper, and what is on the label.
fn tuba_shape(pen: &mut Pen, at: P, turned: f64, k: f64, col: Col, a: f64) {
    let own = |p: P| off(at, turned, k * p.0, -k * p.1);
    let coil: Vec<P> = (0..=22)
        .map(|i| f64::from(i) * TAU / 22.0 + 0.5)
        .map(|a| own((-0.38 + 0.68 * cos(a), 0.10 + 0.56 * sin(a))))
        .collect();
    pen.stroke(&coil, 0.20 * k, 0.20 * k, col, a);
    let bell = [
        (-0.36, -0.22),
        (0.20, -0.28),
        (0.62, -0.46),
        (0.90, -0.88),
        (1.06, -0.88),
        (1.06, 0.88),
        (0.90, 0.88),
        (0.62, 0.46),
        (0.20, 0.28),
        (-0.36, 0.22),
    ];
    pen.poly(&bell.map(own), col, a);
    for i in 0..3 {
        let x = -0.62 + 0.24 * f64::from(i);
        pen.line(own((x, -0.1)), own((x, 0.42)), 0.09 * k, col, a);
    }
    pen.line(own((-0.05, 0.62)), own((0.14, 0.88)), 0.10 * k, col, a);
}

/// Two strokes of a brush across `at`, `r` long each way, `u` of them done.
fn crossed(pen: &mut Pen, at: P, r: f64, u: f64, col: Col) {
    for (i, a) in [0.7, PI - 0.75].into_iter().enumerate() {
        let u = seg(u, 0.5 * i as f64, 0.5 * i as f64 + 0.4);
        if u > 0.0 {
            let (p, q) = (polar(at, a + PI, r), polar(at, a + PI, r - 2.0 * r * u));
            pen.stroke(&[p, along(p, q, 0.5), q], 0.30, 0.21, INK, 0.9);
            pen.stroke(&[p, along(p, q, 0.5), q], 0.21, 0.13, col, 1.0);
        }
    }
}

/// The label on its string: a tuba. It is crossed out, stroke by stroke, and bursts.
fn label(fx: &mut Fx, s: &Strike) {
    const BURSTS: f64 = -2.35;
    let above = if s.me.1 > 3.4 { -1.0 } else { 1.0 };
    let c = (s.me.0, s.me.1 + 2.15 * above);
    let torn = s.since(BURSTS);
    if torn >= 0.0 {
        fx.scraps(up(c, MID + 0.5), torn, 0.9, 9, 5.5, CREAM, s.seed + 11);
        return;
    }
    let on = pop(seg(s.b, -4.0, -3.75));
    let sway = 0.16 * ring(s.since(-3.75), 4.0, 0.9) + 0.05 * sin(s.t * 60.0) * seg(s.b, -2.75, BURSTS);
    let place = |h: f64, turned: f64, k: f64| Place::facing(up(c, h), sway + turned).scaled(k * on, k * on);
    let mut card = Tool::new(place(MID + 0.5, 0.0, 1.0));
    card.taper(&[(0.0, 0.7 * -above), (0.0, 1.3 * -above)], 0.05, 0.05, AMBER_LO);
    card.slab(&[(-1.15, -1.05), (-1.15, 1.05), (1.15, 1.05), (1.15, -1.05)], AMBER_LO)
        .flat();
    card.slab(&[(-1.03, -0.93), (-1.03, 0.93), (1.03, 0.93), (1.03, -0.93)], CREAM)
        .flat();
    fx.tool(card);
    // the tuba on it, its bell up
    let mut tuba = Tool::new(place(MID + 0.52, -PI / 2.0, 0.78));
    toy_tuba(&mut tuba, 0.78 * on, None, s.t, s.seed);
    fx.tool(tuba);
    let mut brush = Tool::new(place(MID + 0.54, 0.0, 1.0));
    for (i, up_) in [1.0, -1.0].into_iter().enumerate() {
        let u = seg(s.b, CROSSED + 0.25 * i as f64, CROSSED + 0.12 + 0.25 * i as f64);
        if u > 0.0 {
            let q = (lerp(-0.98, 0.98, u), lerp(0.88, -0.88, u) * up_);
            brush.taper(&[(-0.98, 0.88 * up_), q], 0.17, 0.11, MOLTEN).flat();
        }
    }
    fx.tool(brush);
}

/// The ball and its bell: the bell grows out of it, gags twice with the ball blown up behind it, and lets go; then it hangs
/// there, limp, and is pulled in.
fn retches(fx: &mut Fx, s: &Strike) {
    let grown = pop(seg(s.b, -2.6, -2.25)) * (1.0 - ei(seg(s.b, 1.0, 1.4)));
    let gag: f64 = GAGS
        .iter()
        .map(|&at| bump(seg(s.b, at - 0.18, at + 0.12)) - 0.8 * bump(seg(s.b, at + 0.02, at + 0.30)))
        .sum();
    let holds = eio(seg(s.b, GAGS[1] + 0.25, COMES_UP - 0.05)) * (1.0 - seg(s.b, COMES_UP, COMES_UP + 0.05));
    let lets = s.since(COMES_UP);
    let blown = fade(lets, 0.5);
    let limp = seg(s.b, -0.4, 0.2);
    if grown > 0.05 {
        let long = grown * (1.9 - 0.45 * gag + 0.5 * blown - 0.35 * holds - 0.5 * limp);
        let wide =
            grown * (1.75 - 0.5 * gag.max(0.0) + 0.35 * (-gag).max(0.0) + 0.55 * blown - 0.75 * holds - 0.35 * limp);
        let mut o = Tool::new(Place::along(up(off(s.me, s.way, 0.7, 0.0), MID + 0.1), s.way));
        o.bell(0.0, long, 0.42, wide.max(0.5), 0.55 - 0.4 * holds, AMBER);
        o.tint(MOLTEN, (0.25 * seg(s.b, -2.4, COMES_UP) + 0.35 * holds) * (1.0 - limp));
        fx.tool(o);
    }
    if lets >= 0.0 {
        let m = off(s.me, s.way, 2.6, 0.0);
        fx.blast(up(m, MID + 0.5), s.way, 4.2, 0.9, AMBER, seg(lets, 0.0, 0.5), 7);
        fx.flash(up(m, MID), GLOW, 0.9, 5.0, lets);
        fx.ripple(m, 9.0 * lets, 1.0, 2.0, 0.10 * fade(lets, 0.7));
        for i in 0..5u64 {
            let p = polar(
                m,
                s.way + 1.0 * rnd2(s.seed, 30 + i),
                0.5 + 1.8 * eo(seg(lets, 0.0, 0.8)),
            );
            smoke(
                fx,
                up(p, MID + 0.6),
                0.55,
                REEK,
                seg(lets, 0.03 * i as f64, 0.9),
                s.seed + 40 + i,
            );
        }
    }
    let rage = seg(s.b, -3.0, -2.4) * (1.0 - seg(s.b, COMES_UP, COMES_UP + 0.1));
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.05 * rage * sin(s.t * 61.0), 0.0),
                s.way + PI,
                0.25 * gag + 0.6 * blown,
            ),
            size: 1.0 + 0.10 * gag + 0.34 * holds - 0.12 * blown,
            squash: 0.10 * gag,
            way: s.way,
            glow: 0.7 * rage,
            ..Pose::REST
        },
    );
}

/// A toy tuba that has come down and not gone off: it hops to rest, its fuse burns down, and the nearer its beat the more it
/// shakes and swells. The dud's burns down too; nothing; then *pff*, and it falls over.
fn lies_there(fx: &mut Fx, s: &Strike, toy: &Toy) {
    let (end, seed) = (toy.at, toy.seed);
    let burnt = toy.goes.map_or(2.3, |(beat, _)| beat);
    let bursts = toy.goes.map_or(0.0, |(beat, _)| seg(s.b, beat - 0.45, beat));
    let gone = if toy.goes.is_none() { s.since(PFF) } else { -1.0 };
    let gives_up = if toy.goes.is_none() { s.b - PFF } else { -1.0 };
    let hop = 0.9 * bump(s.on(0.0, 0.4)) + 0.3 * bump(s.on(0.4, 0.65)) + 0.5 * bump(seg(gives_up, 0.0, 0.35));
    let rocks = 0.35 * ring(s.age, 3.0, 0.9) + 0.10 * bursts * sin(s.t * 67.0);
    let falls = 1.35 * eio(seg(gives_up, 0.05, 0.4));
    let k = 0.95 * (1.0 + 0.22 * ei(bursts));
    let mut o =
        Tool::new(Place::facing(up((end.0, end.1 - hop), MID + hop), stands(seed) + rocks + falls).scaled(k, k));
    toy_tuba(
        &mut o,
        k,
        (s.b < burnt).then(|| 0.5 * (1.0 - seg(s.b, 0.0, burnt))),
        s.t,
        seed,
    );
    o.tint(MOLTEN, 0.45 * bursts);
    fx.tool(o);
    thud(fx, end, 1.1, s.age, seed);
    if gone >= 0.0 {
        for i in 0..3u64 {
            let p = (end.0 + 0.2 + 0.25 * i as f64, end.1 - 0.9 - 1.1 * seg(gone, 0.0, 1.0));
            smoke(
                fx,
                up(p, MID + 0.7),
                0.34 + 0.08 * i as f64,
                REEK,
                seg(gone, 0.05 * i as f64, 0.9),
                seed + 5 + i,
            );
        }
    }
}

/// How a toy tuba stands where it came down: its bell nearly up.
fn stands(seed: u64) -> f64 {
    -PI / 2.0 + 0.35 * rnd2(seed, 9)
}

/// A toy tuba on a struck ball's head, bell down like a hat: it comes down over it, sits askew, and slides off before the turn
/// is over. If the ball is popped under it, it hangs there for a moment, drops on the empty mat, and is what is left.
fn hat(fx: &mut Fx, s: &Strike, b: &Blow) {
    /// How long the hat hangs over nobody, beats, and how far it drops then.
    const HANGS: f64 = 0.45;
    const DROP: f64 = 1.05;
    let on = b.age / s.beat;
    let sits = seg(on, 0.0, 0.14);
    let popped = (s.blows.iter().filter(|o| o.popped && o.ball == b.ball)).map(|o| 0.5 * o.slot as f64);
    let alone = s.b - popped.fold(f64::MAX, f64::min) - HANGS;
    let drops = seg(alone, 0.0, 0.3);
    let falls = if alone > -HANGS { 0.0 } else { ei(seg(on, 2.7, 3.2)) };
    let stays = 1.0 - ei(seg(on, 3.5, 3.9));
    if falls >= 1.0 || stays <= 0.05 {
        return;
    }
    let side = if rnd(s.seed, b.ball as u64) < 0.5 { 1.0 } else { -1.0 };
    let wob = 0.22 * ring(b.age - 0.14 * s.beat, 3.0, 0.8) + 0.3 * ring((alone - 0.3) * s.beat, 4.0, 0.5);
    let askew = side * (0.24 + wob + 1.5 * falls);
    let head = (
        b.at.0 + side * 1.6 * falls,
        b.at.1 - 0.42 + 1.2 * falls + DROP * drops * drops,
    );
    let k = 0.86 * stays;
    let c = polar(head, -PI / 2.0 + askew, 0.95 * k + 1.5 * (1.0 - sits));
    let mut o = Tool::new(Place::facing(up(c, MID + 0.5), PI / 2.0 + askew).scaled(k, k * side));
    toy_tuba(&mut o, k, None, s.t, s.seed);
    fx.tool(o);
}

/// The mark: a burn in the shape of a tuba wherever one went off, each of them crossed out; the dud lies where it fell.
fn burnt_tubas(fx: &mut Fx, s: &Strike) {
    for toy in toys(s) {
        let Some((beat, ago)) = toy.goes else {
            if s.b > PFF + 0.4 {
                let lies = stands(toy.seed) + 1.35;
                tuba_shape(&mut fx.paper(), toy.at, lies, 1.06, INK, 1.0);
                tuba_shape(&mut fx.paper(), toy.at, lies, 0.92, AMBER, 1.0);
            }
            continue;
        };
        let turned = -PI / 2.0 + 0.5 * rnd2(toy.seed, 7);
        tuba_shape(&mut fx.stain(), toy.at, turned, 1.45, BURN, 0.72 * seg(ago, 0.0, 0.2));
        crossed(
            &mut fx.paper(),
            toy.at,
            1.45,
            seg(s.b, beat + 1.25, beat + 1.65),
            MOLTEN,
        );
    }
}
