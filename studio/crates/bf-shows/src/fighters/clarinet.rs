//! CLARINET's show ([`Show`]): the four attacks of its kit as Bar Fight's page draws them. It is the cat, as in every
//! orchestra's tale of a wolf: black wood for fur, silver keys for a collar, eyes in the lavender of its side. From its
//! Boxing it keeps the claw cuts in threes and the leaps that are over before one sees them; the cat is new.
//!
//! - Ordinary, Twelfth jump (steps): a small black cat wiggles, leaps from step to step, lands on the ball with its
//!   claws out, sits down beside it and licks its paw as if nothing had been. The second time it walks up, sits down,
//!   looks at us and pushes the ball off its mat, slowly, as cats do with every glass on every table. The third time it
//!   leaps too far, slides past on its belly, comes back as if it had meant to, and sits down on the ball: out that
//!   shoots, and the cat rolls itself up on the warm mat. The ball would like its place back. No.
//! - LV2, SQUEAK (freeze): a tin mouse is wound up, whirrs over the steps and runs into the enemy at full tilt. It goes to
//!   pieces, and now the enemy has its ears, its whiskers and its tail, and likes them; until beside it two yellow eyes
//!   open. That is why it misses its turn.
//! - LV3, CLARION (2 shots): the real cat has seen the ball: a huge paw steps over the page, pats it, and swats it.
//! - LOW, RHAPSODY (chain): the whole cat lies down with its chin on the page and plays with a ball of blue yarn, from
//!   one enemy to the next, until they are all tied up in it.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Pen, Place, Pose, SILVER, Shot, Show, Strike, Tool, WHITE,
    Wants, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(jumps).hit(CLAWS),
    lv2: Act::new(squeak).marks(tracks).hit(Hit { star: 0.0, ..CLAWS }),
    lv3: Act::new(clarion).marks(swatted).hit(CLAWS),
    // (the cat with its chin on the page's edge pulls the yarn tight)
    low: Act::new(rhapsody)
        .marks(slack)
        .hit(CLAWS)
        .camera(Wants::Foot(10.0), 2.0, 3.0),
    wears: Some(costume),
};

const LAVENDER: Col = hex(0xbea4ff);
const CLAWS: Hit = Hit::FULL.in_col(LAVENDER);
/// Its fur, its edge against the light, and the pink of its nose and pads.
const FUR: Col = hex(0x26222f);
const EDGE: Col = hex(0xa79ede);
/// Its fur where a layer is painted flat (the lamp does not shade it).
const NIGHT_FUR: Col = hex(0x17141d);
const PADS: Col = hex(0xf0a0b4);

// ---- the small cat

/// How the small cat stands, seen from its side: it looks to its right, up is up, its feet at 0; balls.
#[derive(Clone, Copy)]
struct Cat {
    hip: P,
    chest: P,
    head: P,
    /// Its feet, the near one and the far one.
    hind: [P; 2],
    fore: [P; 2],
    /// Its tail's two bends and tip.
    tail: [P; 3],
}

/// Low in front, behind up: about to leap.
const CROUCH: Cat = Cat {
    hip: (-0.75, 0.74),
    chest: (0.35, 0.42),
    head: (0.98, 0.62),
    hind: [(-0.5, 0.08), (-0.95, 0.08)],
    fore: [(1.0, 0.08), (0.7, 0.08)],
    tail: [(-1.3, 1.05), (-1.5, 1.6), (-1.15, 2.0)],
};
const LEAP: Cat = Cat {
    hip: (-0.85, 0.55),
    chest: (0.55, 0.75),
    head: (1.28, 1.0),
    hind: [(-1.95, 0.1), (-1.7, -0.08)],
    fore: [(1.85, 0.6), (1.6, 0.32)],
    tail: [(-1.5, 0.95), (-2.05, 1.2), (-2.6, 1.0)],
};
/// Short and flat, as it comes down on a step.
const LANDS: Cat = Cat {
    hip: (-0.62, 0.55),
    chest: (0.32, 0.4),
    head: (0.9, 0.5),
    hind: [(-0.75, 0.08), (-0.45, 0.08)],
    fore: [(0.85, 0.08), (0.6, 0.08)],
    tail: [(-1.1, 1.0), (-1.15, 1.65), (-0.8, 2.0)],
};
/// Both paws forward, claws out.
const POUNCE: Cat = Cat {
    hip: (-0.9, 0.62),
    chest: (0.4, 0.74),
    head: (0.95, 1.12),
    hind: [(-1.45, 0.1), (-1.15, -0.05)],
    fore: [(1.5, 0.5), (1.42, 0.92)],
    tail: [(-1.4, 1.15), (-1.45, 1.8), (-1.85, 2.15)],
};
const SITS: Cat = Cat {
    hip: (-0.28, 0.5),
    chest: (0.12, 1.12),
    head: (0.32, 1.76),
    hind: [(0.36, 0.1), (-0.1, 0.1)],
    fore: [(0.5, 0.08), (0.28, 0.08)],
    tail: [(-0.98, 0.22), (-0.75, -0.05), (0.05, -0.1)],
};
const LICKS: Cat = Cat {
    head: (0.42, 1.7),
    fore: [(0.92, 1.5), (0.28, 0.08)],
    ..SITS
};

impl Cat {
    /// From how it stands to how `to` stands, `u` of the way.
    fn to(&self, to: &Cat, u: f64) -> Cat {
        let two = |a: [P; 2], b: [P; 2]| [along(a[0], b[0], u), along(a[1], b[1], u)];
        Cat {
            hip: along(self.hip, to.hip, u),
            chest: along(self.chest, to.chest, u),
            head: along(self.head, to.head, u),
            hind: two(self.hind, to.hind),
            fore: two(self.fore, to.fore),
            tail: [0, 1, 2].map(|i| along(self.tail[i], to.tail[i], u)),
        }
    }

    /// Its behind and tail moved by `x`: the wiggle.
    fn wiggle(mut self, x: f64) -> Cat {
        self.hip = (self.hip.0 + 0.3 * x, self.hip.1 + 0.07 * x.abs());
        self.tail[0].0 += 0.35 * x;
        self.tail[1].0 -= 0.35 * x;
        self.tail[2].0 -= 0.8 * x;
        self
    }
}

/// Where a cat is drawn: its feet's middle on the page, how high, how big, which way it looks (1 right, -1 left), and
/// how far it is rolled.
#[derive(Clone, Copy)]
struct Spot {
    at: P,
    h: f64,
    k: f64,
    dir: f64,
    roll: f64,
}

/// The small cat, its eyes `open` (0 shut) and `lit`.
fn cat(fx: &mut Fx, spot: Spot, c: &Cat, open: f64, lit: f64) {
    let k = spot.k;
    let place = Place::facing(up(spot.at, spot.h), spot.roll).scaled(spot.dir * k, k);
    let far = hex(0x1c1924);
    let mut t = Tool::new(place);
    // the far legs, the tail, the body, the near legs
    t.taper(&[c.hip, c.hind[1]], 0.24 * k, 0.15 * k, far)
        .taper(&[c.chest, c.fore[1]], 0.2 * k, 0.14 * k, far)
        .taper(
            &[(c.hip.0 - 0.2, c.hip.1 + 0.1), c.tail[0], c.tail[1], c.tail[2]],
            0.16 * k,
            0.12 * k,
            FUR,
        )
        .taper(&[c.hip, along(c.hip, c.chest, 0.5), c.chest], 0.5 * k, 0.4 * k, FUR)
        .taper(&[c.chest, c.head], 0.36 * k, 0.32 * k, FUR)
        .taper(&[(c.hip.0 + 0.08, c.hip.1 - 0.08), c.hind[0]], 0.32 * k, 0.17 * k, FUR)
        .taper(&[c.chest, c.fore[0]], 0.24 * k, 0.16 * k, FUR);
    let at = |x: f64, y: f64| (c.head.0 + x, c.head.1 + y);
    t.slab(&[at(-0.42, 0.2), at(-0.36, 0.82), at(0.02, 0.4)], FUR)
        .slab(&[at(0.06, 0.4), at(0.4, 0.84), at(0.46, 0.16)], FUR)
        .slab(&[at(-0.32, 0.36), at(-0.3, 0.66), at(-0.1, 0.42)], mix(PADS, FUR, 0.35))
        .flat()
        .slab(&[at(0.16, 0.42), at(0.36, 0.68), at(0.38, 0.32)], mix(PADS, FUR, 0.35))
        .flat()
        .oval(c.head, 0.52, 0.45, FUR);
    fx.tool(t);
    // the light along its back, and its silver collar with a key on it
    let edge = |pts: &[P], w: f64| -> Vec<(P, f64)> { pts.iter().map(|&p| (place.point(p), w * k)).collect() };
    let mid = along(c.hip, c.chest, 0.5);
    let back = [
        (c.hip.0 - 0.28, c.hip.1 + 0.32),
        (mid.0, mid.1 + 0.36),
        (c.chest.0 - 0.1, c.chest.1 + 0.3),
    ];
    fx.band(spot.h, edge(&back, 0.06), EDGE, 0.0, false, 1.0);
    let neck = along(c.chest, c.head, 0.42);
    let across = angle(c.chest, c.head) + PI / 2.0;
    let ring_ = [polar(neck, across, 0.34), polar(neck, across, -0.34)];
    fx.band(spot.h, edge(&ring_, 0.075), SILVER, 0.4, false, 1.0);
    let bell = polar(neck, across, -0.36);
    let mut t = Tool::new(place);
    t.dot((bell.0, bell.1 - 0.06), 0.11 * k, SILVER).metal();
    // eyes, nose
    let eye = |x: f64| at(x, 0.06);
    let glow = mix(EYES, WHITE, 0.35 * lit);
    if open > 0.12 {
        for x in [-0.14, 0.26] {
            t.oval(eye(x), 0.13, 0.15 * open, glow).flat();
            t.oval(eye(x + 0.02), 0.045, 0.13 * open, hex(0x120f18)).flat();
        }
    }
    t.oval(at(0.08, -0.16), 0.075, 0.05, PADS).flat();
    fx.tool(t);
    if open <= 0.12 {
        for x in [-0.14, 0.26] {
            let lid = [at(x - 0.12, 0.08), at(x, 0.02), at(x + 0.12, 0.08)];
            fx.band(spot.h, edge(&lid, 0.035), LAVENDER, 0.2, false, 1.0);
        }
    }
    for (x, y) in [(0.62, -0.04), (0.6, -0.24), (-0.46, -0.06), (-0.44, -0.24)] {
        let from = if x > 0.0 { 0.22 } else { -0.08 };
        fx.band(
            spot.h,
            edge(&[at(from, -0.13), at(x, y)], 0.02),
            hex(0xd8d2ea),
            0.0,
            false,
            0.9,
        );
    }
    if lit > 0.0 && open > 0.5 {
        fx.glow(up(place.point(at(0.06, 0.06)), spot.h), 1.1, EYES, 0.45 * lit);
    }
}

/// A paw's print at `at` with its toes along `way`, `k` big.
fn print(pen: &mut Pen, at: P, way: f64, k: f64, col: Col, a: f64) {
    pen.oval(off(at, way, -0.12 * k, 0.0), 0.42 * k, 0.5 * k, way, col, a);
    for (x, y) in [(0.38, -0.56), (0.66, -0.2), (0.66, 0.2), (0.38, 0.56)] {
        pen.oval(off(at, way, x * k, y * k), 0.21 * k, 0.15 * k, way, col, a);
    }
}

/// Three claw cuts through the air round `c`, along `way`, `long` balls long: one after the other within a sixteenth.
fn cuts(fx: &mut Fx, c: P, way: f64, long: f64, age: f64, seed: u64) {
    for i in 0..3u32 {
        let age = age - 0.022 * f64::from(i);
        if !(0.0..0.34).contains(&age) {
            continue;
        }
        let grown = eo(seg(age, 0.0, 0.05));
        let thin = 1.0 - eio(seg(age, 0.08, 0.34));
        let side = (f64::from(i) - 1.0) * 0.2 * long;
        let len = long * (1.0 - 0.14 * (f64::from(i) - 1.0).abs()) * (0.94 + 0.12 * rnd(seed, u64::from(i)));
        let pts: Vec<(P, f64)> = (0..=12)
            .map(|j| {
                let u = f64::from(j) / 12.0;
                let x = (u - 0.5) * len;
                let bow = 0.13 * long * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0));
                let w = 0.075 * long * thin * sin(PI * (0.06 + 0.9 * u)) * if u <= grown { 1.0 } else { 0.0 };
                (off(c, way, x, side - bow), w.max(0.001))
            })
            .collect();
        fx.band(HIGH, pts, LAVENDER, 0.55, true, 1.0);
    }
}

// ---- Twelfth jump: wiggle, three leaps, claws; and nobody has seen anything

/// How big the small cat is.
const SMALL: f64 = 1.18;

fn leaps(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = if shot.at(1.0).0.0 >= s.me.0 { 1.0 } else { -1.0 };
    let (touch, way) = shot.at(1.0);
    let home = (s.me.0 + 2.55 * dir, s.me.1 + 0.95);
    let feet = |u: f64| {
        let p = shot.at(u).0;
        (p.0, p.1 + 0.5)
    };
    let steps = [home, feet(0.36), feet(0.68)];
    // it lands with both paws on the rim, wherever that is
    let dive = (0.5 * sin(way)).clamp(-0.5, 0.5);
    let paws = (1.45 * SMALL * dir, -0.72 * SMALL);
    let turned = |p: P, a: f64| (p.0 * cos(a) - p.1 * sin(a), p.0 * sin(a) + p.1 * cos(a));
    let reach = turned(paws, dive * dir);
    let last = (touch.0 - reach.0, touch.1 - reach.1);
    prints(fx, s, &steps, dir);
    shooter_wiggles(fx, s);
    let spot = |at: P, h: f64, roll: f64| Spot {
        at,
        h,
        k: SMALL,
        dir,
        roll: roll * dir,
    };
    if s.b < -4.0 {
        return;
    }
    if s.b < 0.0 {
        let beat = (s.b + 3.0).floor();
        if beat < 0.0 {
            // out from behind the ball, down in front, and the famous wiggle
            let come = eo(s.on(-4.0, -3.75));
            let at = (lerp(s.me.0, home.0, come), home.1);
            let wag = s.on(-3.75, -3.05);
            let x = if wag > 0.0 && wag < 1.0 {
                sin(TAU * 3.0 * wag)
            } else {
                0.0
            };
            let lit = s.on(-3.4, -3.1);
            cat(
                fx,
                spot(at, LOW, 0.0),
                &LANDS.to(&CROUCH, come).wiggle(x),
                pop(s.on(-3.8, -3.6)),
                lit,
            );
            return;
        }
        let i = (beat as usize).min(2);
        let f = s.b + 3.0 - i as f64;
        let (from, to, high) = match i {
            0 => (steps[0], steps[1], 1.5),
            1 => (steps[1], steps[2], 1.9),
            _ => (steps[2], last, 2.5),
        };
        // it gathers itself on the step, and goes
        let wait = if i == 0 { 0.0 } else { 0.3 };
        if f < wait {
            let u = f / wait;
            cat(fx, spot(from, LOW, 0.0), &LANDS.to(&CROUCH, eio(u)), 1.0, 0.6);
            return;
        }
        let u = seg(f, wait, 1.0);
        let end = if i == 2 { &POUNCE } else { &LANDS };
        let how = CROUCH.to(&LEAP, eo(seg(u, 0.0, 0.3))).to(end, eio(seg(u, 0.6, 0.98)));
        let p = along(from, to, u);
        let p = (p.0, p.1 - high * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)));
        let end_roll = if i == 2 { dive } else { 0.0 };
        let roll = lerp(-0.5, 0.5, u) * bump(seg(u, -0.1, 1.1)) + end_roll * eio(seg(u, 0.5, 1.0));
        cat(fx, spot(p, MID + 0.4 + 1.8 * bump(u), roll), &how, 1.0, 1.0);
        return;
    }
    // claws
    let hit = s.blows.first().filter(|b| b.landed());
    let claw = way - 0.9 * dir;
    if let Some(b) = hit {
        cuts(fx, b.at, claw, 3.1, s.since(0.0), s.seed);
        if !b.popped && !b.shielded {
            let age = b.age;
            fx.pose(
                b.ball,
                Pose {
                    squash: -0.12 * fade(age, 0.3),
                    way,
                    roll: dir * 90.0 * bump(seg(age, 0.0, 0.5)),
                    ..Pose::REST
                },
            );
            let left = 1.0 - s.on(1.8, 2.3);
            if s.b > 0.35 && left > 0.0 {
                for i in 0..3 {
                    let side = 0.34 * (f64::from(i) - 1.0);
                    let line = [(-0.5, 0.004), (-0.1, 0.05), (0.45, 0.004)];
                    let pts: Vec<(P, f64)> = line.map(|(x, w)| (off(b.at, claw, x, side - 0.1 * x * x), w)).to_vec();
                    fx.band(MID, pts, WHITE, 0.3, false, 0.85 * left);
                }
            }
        }
    }
    // it hops off, sits down (beside what it landed on), and washes
    let by = lands_by(s, shot);
    let seat = (by.0 - 2.75 * dir, by.1 + 1.15);
    if s.b < 0.75 {
        let u = s.on(0.12, 0.75);
        let how = POUNCE.to(&LEAP, 0.35 * bump(u)).to(&LANDS, eio(seg(u, 0.5, 1.0)));
        let p = along(last, seat, u);
        let p = (p.0, p.1 - 1.3 * bump(u));
        cat(
            fx,
            spot(p, MID + 0.8 * bump(u), dive * (1.0 - u) - 0.3 * bump(u)),
            &how,
            1.0,
            1.0 - u,
        );
        return;
    }
    let gone = s.since(2.45);
    if gone < 0.0 {
        let down = eio(s.on(0.75, 1.0));
        let lick = eio(s.on(1.0, 1.15)) * (1.0 - eio(s.on(2.0, 2.15)));
        let mut how = LANDS.to(&SITS, down).to(&LICKS, lick);
        let lap = bump(4.0 * s.b - (4.0 * s.b).floor()) * lick;
        how.head.1 -= 0.12 * lap;
        how.head.0 += 0.06 * lap;
        how.tail[2].0 += 0.25 * sin(PI * s.b);
        // (it sees that it is seen)
        let open = if lick > 0.5 || (2.25..2.33).contains(&s.b) {
            0.0
        } else {
            1.0
        };
        cat(fx, spot(seat, LOW, 0.0), &how, open, 0.0);
        if lick > 0.5 {
            let k = SMALL;
            let mut t = Tool::new(Place::facing(up(seat, LOW), 0.0).scaled(dir * k, k));
            t.oval(
                (how.head.0 + 0.32, how.head.1 - 0.24 - 0.08 * lap),
                0.09,
                0.14,
                hex(0xff7d96),
            )
            .flat();
            fx.tool(t);
        }
        return;
    }
    // gone; only its eyes stay a moment
    let mid = (seat.0 + 0.2 * dir, seat.1 - 1.3);
    fx.puff(
        up(mid, MID),
        1.7,
        mix(LAVENDER, WHITE, 0.45),
        seg(gone, 0.0, 0.45),
        s.seed + 7,
    );
    let open = if (0.3..0.36).contains(&gone) || gone > 0.55 {
        0.0
    } else {
        1.0
    };
    if open > 0.0 {
        let p = (seat.0 + 0.38 * dir * SMALL, seat.1 - 1.82 * SMALL);
        let mut t = Tool::new(Place::facing(up(p, HIGH), 0.0));
        for x in [-0.24, 0.24] {
            t.oval((x, 0.0), 0.17, 0.19, EYES).flat();
            t.oval((x, 0.0), 0.055, 0.17, hex(0x120f18)).flat();
        }
        fx.tool(t);
    }
}

/// The three: it leaps on them; it walks up and pushes them off their mat, as cats do with every glass on every table;
/// it leaps too far.
fn jumps(fx: &mut Fx, s: &Strike) {
    let meant = s.shots.first().is_some_and(|x| x.on == On::Ball);
    match s.nth % 3 {
        1 if meant => pushes(fx, s),
        2 if meant => skids(fx, s),
        _ => leaps(fx, s),
    }
}

/// Four legs at a stroll, `v` steps on, its tail straight up: nobody has called it.
fn stroll(v: f64) -> Cat {
    let (a, b) = (sin(TAU * v), cos(TAU * v));
    let up_ = |x: f64| 0.08 + 0.22 * x.max(0.0);
    Cat {
        hip: (-0.72, 0.92 + 0.04 * a),
        chest: (0.42, 0.9 - 0.04 * a),
        head: (0.98, 1.42 + 0.05 * b),
        hind: [(-0.72 + 0.42 * a, up_(b)), (-0.72 - 0.42 * a, up_(-b))],
        fore: [(0.55 - 0.42 * a, up_(-b)), (0.55 + 0.42 * a, up_(b))],
        tail: [(-1.12, 1.4), (-1.1, 2.1), (-1.32 + 0.18 * b, 2.65)],
    }
}

/// How big the cat is that pushes.
const GRAND: f64 = 1.55;

/// It walks up, sits down before them, looks at us, and pushes them off their mat: a little; a little more; and off.
fn pushes(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = lands_by(s, shot);
    let dir = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let hit = s.blows.first().copied();
    let gone = hit.is_none_or(|b| b.popped || b.shielded);
    // its paw is this far out as it touches them, in its own measure
    let touch = 1.2;
    let seat = (c.0 - dir * (0.98 + touch * GRAND), c.1 + 1.12 * GRAND);
    let home = (s.me.0 + 0.6 * dir, s.me.1 + 1.6);
    let went = 1.0 - ei(s.on(3.45, 3.75));
    let spot = |at: P, h: f64| Spot {
        at,
        h,
        k: GRAND * went.max(0.02),
        dir,
        roll: 0.0,
    };
    // the shooter whistles after it, and looks away
    fx.pose(
        s.who,
        Pose {
            roll: 12.0 * sin(PI * s.b) * (1.0 - s.on(-0.5, 0.0)),
            off: (-0.15 * dir * eo(s.on(-4.0, -3.6)) * (1.0 - s.on(2.5, 3.0)), 0.0),
            ..Pose::REST
        },
    );
    if s.b < -1.1 {
        let u = s.on(-4.0, -1.1);
        let go = lerp(u, eio(u), 0.5);
        let p = along(home, seat, go);
        let come = pop(s.on(-4.0, -3.7));
        let v = dist(home, seat) * go / 2.3;
        cat(
            fx,
            Spot {
                k: GRAND * come.max(0.05),
                ..spot(p, LOW)
            },
            &stroll(v),
            1.0,
            0.5,
        );
        return;
    }
    // three pushes, on the eighths, and off they go
    let far = [(0.5, 0.78), (1.0, 1.25), (1.5, 1.72)]
        .iter()
        .map(|&(a, b)| 0.64 * eio(s.on(a, b)))
        .sum::<f64>();
    let far = if gone { 0.0 } else { far };
    let sits = eio(s.on(-1.1, -0.75));
    let lifts = eio(s.on(-0.6, -0.12));
    let down = eio(s.on(1.85, 2.1));
    let reach = if gone { eo(s.on(1.05, 1.3)) } else { down };
    let lean = 0.42 * far / 1.92;
    let paw = (touch + far / GRAND, 1.12);
    let mut how = stroll(0.0).to(&SITS, sits);
    // it takes aim with a paw in the air, and puts it there
    let ready = (0.85, 1.55);
    let fore = along(
        along(SITS.fore[0], ready, eo(s.on(-0.6, -0.3))),
        paw,
        ei(s.on(-0.3, 0.0)),
    );
    let fore = along(fore, SITS.fore[0], reach);
    how.fore[0] = along(how.fore[0], fore, lifts.max(f64::from(s.b > -0.12)));
    how.chest.0 += lean * (1.0 - reach);
    how.head.0 += 0.7 * lean * (1.0 - reach);
    how.tail[2].0 += 0.4 * sin(PI * s.b);
    // it has seen where they went; and it was not the cat
    let peers = bump(s.on(1.95, 2.5));
    how.head = (how.head.0 + 0.3 * peers, how.head.1 - 0.22 * peers);
    let lick = if gone {
        eio(s.on(1.35, 1.5))
    } else {
        eio(s.on(2.55, 2.7))
    };
    if lick > 0.0 {
        let lap = bump(4.0 * s.b - (4.0 * s.b).floor()) * lick;
        how = how.to(&LICKS, lick);
        how.head.1 -= 0.12 * lap;
    }
    // (all the while it looks at us)
    let stares = if lick > 0.5 {
        0.0
    } else {
        1.0 + 0.35 * s.on(-0.75, -0.6)
    };
    if s.b >= 3.45 {
        let mid = (seat.0, seat.1 - 1.8);
        fx.puff(
            up(mid, MID),
            2.2,
            mix(LAVENDER, WHITE, 0.45),
            s.on(3.45, 4.0),
            s.seed + 7,
        );
    }
    if went > 0.03 {
        cat(fx, spot(seat, LOW), &how, stares, 0.6);
        // (its paw lies on the glass, not under it)
        if s.b > -0.3 && reach < 0.5 {
            let place = Place::facing(up(seat, MID + 0.1), 0.0).scaled(dir * GRAND, GRAND);
            let mut t = Tool::new(place);
            let p = how.fore[0];
            t.taper(&[along(how.chest, p, 0.55), p], 0.2 * GRAND, 0.19 * GRAND, FUR)
                .oval((p.0 + 0.03, p.1), 0.25, 0.23, FUR);
            fx.tool(t);
            let line: Vec<(P, f64)> = [(-0.05, 0.2), (0.14, 0.18), (0.25, 0.05)]
                .map(|(x, y)| (place.point((p.0 + x, p.1 + y)), 0.05))
                .to_vec();
            fx.band(MID + 0.1, line, EDGE, 0.0, false, 1.0);
        }
    }
    if gone {
        return;
    }
    let Some(b) = hit.filter(|b| b.landed()) else { return };
    // off the mat, plonk; and back up on it before anybody has seen
    let falls = ei(s.on(1.72, 1.95));
    let back = eio(s.on(2.85, 3.25));
    let x = (far + 0.55 * falls) * (1.0 - back);
    let plonk = s.since(1.95);
    fx.pose(
        b.ball,
        Pose {
            off: (dir * x, 0.3 * falls * (1.0 - back)),
            lift: 1.7 * bump(s.on(2.85, 3.25)),
            roll: dir * (52.0 * (far + 0.55 * falls) * (1.0 - back) + 14.0 * bump(s.on(0.2, 0.5))),
            size: 1.0 - 0.1 * falls * (1.0 - back),
            squash: -0.26 * fade(plonk, 0.3) * f64::from(plonk > 0.0)
                - 0.16 * fade(s.since(3.25), 0.25) * f64::from(s.b > 3.25),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let at = (b.at.0 + dir * 2.47, b.at.1 + 0.3);
    fx.dust(at, 2.0, seg(plonk, 0.0, 0.5), s.seed + 11);
    if (0.0..0.4).contains(&plonk) {
        fx.ripple(at, 12.0 * plonk, 0.9, 3.0, 0.25 * fade(plonk, 0.4));
    }
}

/// Flat on its belly, all fours out.
const FLAT: Cat = Cat {
    hip: (-0.8, 0.36),
    chest: (0.5, 0.32),
    head: (1.15, 0.5),
    hind: [(-1.95, 0.3), (-1.7, -0.12)],
    fore: [(1.85, -0.05), (1.75, 0.3)],
    tail: [(-1.35, 0.7), (-1.9, 1.0), (-2.4, 0.75)],
};
/// One paw out to slap.
const SLAPS: Cat = Cat {
    head: (0.5, 1.72),
    chest: (0.25, 1.1),
    fore: [(1.35, 1.05), (0.28, 0.08)],
    ..SITS
};

/// It leaps too far: right over them, and past them on its belly. It comes back as if it had meant to; and theirs is the
/// warm place.
fn skids(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = lands_by(s, shot);
    let dir = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let home = (s.me.0 + 2.55 * dir, s.me.1 + 0.95);
    let k = 1.3;
    // where it comes down, where it stops, and where it sits to slap: on their far side
    let lands = (c.0 + 0.7 * dir, c.1 + 2.0);
    let stops = (c.0 + 3.4 * dir, c.1 + 2.15);
    let seat = (c.0 + dir * (0.95 + 1.35 * k), c.1 + 1.05 * k);
    let spot = |at: P, h: f64, way: f64, roll: f64| Spot {
        at,
        h,
        k,
        dir: way,
        roll: roll * dir,
    };
    shooter_wiggles(fx, s);
    // the marks of its claws where it slid
    let slid = eo(s.on(-2.0, -1.3));
    let dry = 1.0 - s.on(1.0, 2.6);
    if slid > 0.0 && dry > 0.0 {
        let mut pen = fx.paper();
        for y in [-0.42, -0.14, 0.2, 0.46] {
            let q = along(lands, stops, slid);
            pen.stroke(
                &[(lands.0 + 0.5 * dir * y, lands.1 + y), (q.0 + 0.9 * dir, q.1 + y)],
                0.05,
                0.12,
                hex(0xf4ead4),
                0.9 * dry,
            );
        }
    }
    if s.b < -4.0 {
        return;
    }
    if s.b < -3.0 {
        let come = eo(s.on(-4.0, -3.75));
        let at = (lerp(s.me.0, home.0, come), home.1);
        let wag = s.on(-3.75, -3.05);
        let x = if wag > 0.0 && wag < 1.0 {
            sin(TAU * 4.0 * wag)
        } else {
            0.0
        };
        cat(
            fx,
            spot(at, LOW, dir, 0.0),
            &LANDS.to(&CROUCH, come).wiggle(1.3 * x),
            pop(s.on(-3.8, -3.6)),
            s.on(-3.4, -3.1),
        );
        return;
    }
    if s.b < -2.0 {
        // high, and much too far
        let u = s.on(-3.0, -2.0);
        let how = CROUCH.to(&LEAP, eo(seg(u, 0.0, 0.25))).to(&FLAT, eio(seg(u, 0.7, 1.0)));
        let p = along(home, lands, u);
        let high = 4.2 * (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0));
        let roll = lerp(-0.55, 0.5, u) * bump(seg(u, -0.05, 1.1));
        cat(
            fx,
            spot((p.0, p.1 - high), MID + 0.6 + 3.0 * bump(u), dir, roll),
            &how,
            1.0,
            1.0,
        );
        return;
    }
    if s.b < -0.95 {
        // on its belly, past them, and a moment of thought
        let p = along(lands, stops, slid);
        let flat = ring(s.since(-2.0), 3.0, 0.3);
        fx.dust(p, 1.6, s.on(-2.0, -1.2), s.seed + 3);
        let mut how = FLAT;
        how.head.1 += 0.5 * eio(s.on(-1.35, -1.15)) - 0.1 * flat;
        let open = if (-1.1..-1.03).contains(&s.b) {
            0.0
        } else {
            1.0 + 0.3 * s.on(-1.35, -1.2)
        };
        cat(fx, spot(p, LOW, dir, 0.0), &how, open, 0.4);
        return;
    }
    // back it comes, its tail up; it sits down; slap
    let goes = eio(s.on(3.0, 3.6));
    if s.b < -0.35 {
        let u = s.on(-0.95, -0.35);
        let v = 1.6 * u;
        let how = FLAT.to(&stroll(v), eo(seg(u, 0.0, 0.2)));
        cat(fx, spot(along(stops, seat, eio(u)), LOW, -dir, 0.0), &how, 1.0, 0.4);
        return;
    }
    if let Some(b) = s.blows.first().filter(|b| !b.shielded) {
        takes_place(fx, s, b, seat, dir);
        return;
    }
    let sits = eo(s.on(-0.35, -0.2));
    let draws = eo(s.on(-0.3, -0.1)) * (1.0 - ei(s.on(-0.1, 0.0)));
    let slap = ei(s.on(-0.1, 0.0)) * (1.0 - eio(s.on(0.3, 0.6)));
    let mut how = stroll(0.0).to(&SITS, sits).to(&SLAPS, slap);
    how.fore[0] = along(how.fore[0], (0.75, 1.85), draws);
    let lick = eio(s.on(0.95, 1.1)) * (1.0 - goes);
    let lap = bump(4.0 * s.b - (4.0 * s.b).floor()) * lick;
    how = how.to(&LICKS, lick);
    how.head.1 -= 0.12 * lap;
    how.tail[2].0 += 0.3 * sin(PI * s.b);
    if goes < 1.0 {
        let k = 1.0 - ei(goes);
        cat(
            fx,
            Spot {
                k: 1.3 * k.max(0.02),
                ..spot(seat, if slap > 0.2 { MID + 0.2 } else { LOW }, -dir, 0.0)
            },
            &how,
            if lick > 0.5 { 0.0 } else { 1.0 },
            0.5 * slap,
        );
    }
    if s.b > 3.0 {
        fx.puff(
            up((seat.0, seat.1 - 1.5), MID),
            1.9,
            mix(LAVENDER, WHITE, 0.45),
            s.on(3.0, 3.6),
            s.seed + 7,
        );
    }
    let Some(b) = s.blows.first().filter(|b| b.landed()) else {
        return;
    };
    cuts(fx, b.at, PI / 2.0 + 0.5 * dir, 2.9, s.since(0.0), s.seed);
    if !b.popped && !b.shielded {
        // it spins on its mat like a coin
        let u = eo(seg(b.age, 0.0, 0.9));
        fx.pose(
            b.ball,
            Pose {
                roll: -dir * 720.0 * u,
                off: (-0.5 * dir * bump(seg(b.age, 0.0, 0.5)), 0.0),
                ..Pose::REST
            },
        );
    }
}

/// The beats the cat's tail comes down on whoever wants his place back.
const TAPS: [f64; 2] = [1.5, 2.5];

/// Up on the ball `b` it hops from its `seat`, its behind first: the ball shoots out from under it, and the cat rolls
/// itself up on the mat, as they do wherever it is warm. The ball would like to have its place back; and does not get it.
fn takes_place(fx: &mut Fx, s: &Strike, b: &Blow, seat: P, dir: f64) {
    let c = b.at;
    const K: f64 = 1.45;
    let goes = ei(s.on(3.0, 3.35));
    // on the ball, and as that is gone, on the mat
    let hops = s.on(-0.35, 0.0);
    let drops = if b.popped {
        ei(s.on(0.02, 0.3))
    } else {
        ei(s.on(0.12, 0.42))
    };
    let top = (c.0, c.1 - 0.72);
    let mat = (c.0, c.1 + 0.85);
    let at = along(along(seat, top, eio(hops)), mat, drops);
    let at = (at.0, at.1 - 2.0 * bump(hops) * (1.0 - hops));
    let curls = s.on(0.62, 0.85);
    let k = K * (1.0 - goes).max(0.02);
    if goes < 1.0 {
        if curls < 0.5 {
            let how = LEAP.to(&SITS, eo(seg(hops, 0.3, 1.0))).to(&CROUCH, 0.7 * curls * 2.0);
            let spot = Spot {
                at,
                h: MID + 0.4,
                k: lerp(1.3, k, hops),
                dir: -dir,
                roll: 0.0,
            };
            cat(fx, spot, &how, 1.0, 0.4);
        } else {
            let tap =
                |b: f64| eo(s.on(b - 0.3, b - 0.12)) * (1.0 - ei(s.on(b - 0.1, b))) - 0.4 * bump(s.on(b, b + 0.2));
            let tail = TAPS.iter().map(|&b| tap(b)).sum();
            loaf(
                fx,
                (mat.0, mat.1 - 0.1),
                k * (0.86 + 0.14 * pop(seg(curls, 0.5, 1.0))),
                -dir,
                sin(PI * s.b),
                tail,
            );
        }
    }
    if s.b > 3.0 {
        fx.puff(
            up((mat.0, mat.1 - 1.2), MID),
            2.1,
            mix(LAVENDER, WHITE, 0.45),
            s.on(3.0, 3.6),
            s.seed + 7,
        );
    }
    if b.popped || !b.landed() {
        return;
    }
    // out it shoots, plonk; it hops up to its mat, and is shown off it, twice; and in the end it has it again
    let out = eo(s.on(0.06, 0.45));
    let back = eio(s.on(3.2, 3.6));
    let tries = TAPS.map(|b| (s.on(b - 0.45, b), eo(s.on(b, b + 0.3))));
    let near: f64 = tries.iter().map(|&(comes, off_)| eio(comes) * (1.0 - off_)).sum();
    let hop: f64 = tries
        .iter()
        .map(|&(comes, off_)| bump(comes) + 0.8 * bump(off_))
        .sum::<f64>()
        + 1.5 * bump(s.on(3.2, 3.6))
        + 1.2 * bump(out);
    let taps: f64 = TAPS.iter().map(|&b| fade(s.since(b), 0.25)).sum();
    let rolls: f64 = tries.iter().map(|&(_, off_)| off_).sum();
    // (where there is room: not into the next one's lap)
    let crowd: f64 = (s.foes.iter().filter(|f| f.ball != b.ball))
        .map(|f| (f.at.0 - c.0) * (1.0 - seg(dist(f.at, (c.0, c.1 + 2.6)), 0.0, 4.5)))
        .sum();
    let aside = if crowd > 0.0 { -1.15 } else { 1.15 };
    let away = out * (1.0 - back);
    let far = 2.5 * away - 0.75 * near;
    fx.pose(
        b.ball,
        Pose {
            off: (aside * away * (1.0 - 0.75 * near), far),
            lift: 1.2 * hop,
            roll: aside.signum() * (360.0 * out + 360.0 * rolls),
            squash: -0.24 * fade(s.since(0.45), 0.25) * f64::from(s.b > 0.45)
                - 0.26 * taps
                - 0.16 * fade(s.since(3.6), 0.25) * f64::from(s.b > 3.6),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    fx.dust((c.0 + aside, c.1 + 2.6), 1.7, seg(s.since(0.45), 0.0, 0.5), s.seed + 11);
}

/// The cat rolled up, its feet's middle at `at`, looking `dir`, asleep: a loaf with ears. It breathes, and its tail goes up
/// by `tail` and comes down.
fn loaf(fx: &mut Fx, at: P, k: f64, dir: f64, breath: f64, tail: f64) {
    let h = MID + 0.4;
    let place = Place::facing(up(at, h), 0.0).scaled(dir * k, k);
    let mut t = Tool::new(place);
    let y = 0.05 * breath;
    t.oval((-0.05, 0.72 + 0.5 * y), 1.42, 0.84 + y, FUR)
        .oval((-0.8, 0.56), 0.74, 0.62 + 0.5 * y, FUR);
    // its head on its paws
    let c = (0.86, 0.56 + 0.4 * y);
    let q = |x: f64, y: f64| (c.0 + x, c.1 + y);
    t.taper(&[(0.5, 0.12), (1.3, 0.1)], 0.2 * k, 0.17 * k, FUR);
    t.slab(&[q(-0.5, 0.2), q(-0.46, 0.92), q(0.0, 0.42)], FUR)
        .slab(&[q(0.06, 0.42), q(0.5, 0.92), q(0.54, 0.16)], FUR)
        .slab(&[q(-0.38, 0.38), q(-0.37, 0.74), q(-0.12, 0.44)], mix(PADS, FUR, 0.35))
        .flat()
        .slab(&[q(0.18, 0.44), q(0.44, 0.74), q(0.45, 0.34)], mix(PADS, FUR, 0.35))
        .flat()
        .oval(c, 0.62, 0.52, FUR)
        .oval(q(0.02, -0.14), 0.09, 0.06, PADS)
        .flat();
    // its tail round it, the tip up before it comes down
    let up_ = 1.5 * tail.max(-0.2);
    let line = smooth(
        &[
            (-1.4, 0.55),
            (-1.35, 0.05),
            (-0.6, -0.16),
            (0.1, -0.2 + 0.25 * up_),
            (0.5 - 0.2 * up_, -0.16 + up_),
        ],
        4,
    );
    t.taper(&line, 0.2 * k, 0.14 * k, FUR);
    fx.tool(t);
    let edge = |pts: &[P], w: f64| -> Vec<(P, f64)> { pts.iter().map(|&p| (place.point(p), w * k)).collect() };
    fx.band(
        h,
        edge(&smooth(&[(-1.25, 1.0), (-0.75, 1.34 + y), (-0.05, 1.46 + y)], 4), 0.06),
        EDGE,
        0.0,
        false,
        1.0,
    );
    fx.band(h, edge(&line[4..], 0.045), EDGE, 0.0, false, 1.0);
    for x in [-0.24, 0.28] {
        fx.band(
            h,
            edge(&[q(x - 0.15, 0.06), q(x, -0.02), q(x + 0.15, 0.06)], 0.045),
            LAVENDER,
            0.2,
            false,
            1.0,
        );
    }
    for (x, y, from) in [
        (0.78, 0.0, 0.26),
        (0.76, -0.22, 0.26),
        (-0.66, 0.0, -0.22),
        (-0.64, -0.22, -0.22),
    ] {
        fx.band(
            h,
            edge(&[q(from, -0.12), q(x, y)], 0.022),
            hex(0xd8d2ea),
            0.0,
            false,
            0.9,
        );
    }
}

/// The middle of what a shot lands on: the ball it hits, or whatever stopped it on its way.
fn lands_by(s: &Strike, shot: &Shot) -> P {
    if let Some(b) = s.blows.iter().find(|b| b.landed() && (b.age - shot.age).abs() < 0.05) {
        return b.at;
    }
    let (touch, way) = shot.at(1.0);
    match shot.on {
        On::Ball | On::Dome => s.aim.unwrap_or(touch),
        On::Note | On::Page => polar(touch, way, 0.7),
    }
}

/// Its prints on the steps it has been on: wet ink that dries away.
fn prints(fx: &mut Fx, s: &Strike, steps: &[P; 3], dir: f64) {
    for (i, at) in steps.iter().enumerate().skip(1) {
        let age = s.since(i as f64 - 2.7);
        let a = 0.85 * (1.0 - seg(age, 1.2, 2.2));
        if age < 0.0 || a <= 0.0 {
            continue;
        }
        let mut pen = fx.paper();
        for (j, (x, y)) in [(0.95, -0.12), (0.55, 0.2), (-0.45, -0.1), (-0.95, 0.16)]
            .into_iter()
            .enumerate()
        {
            let way = if dir > 0.0 { 0.0 } else { PI };
            let way = way + 0.25 * rnd2(s.seed, 10 * i as u64 + j as u64);
            print(&mut pen, (at.0 + dir * x, at.1 + y), way, 0.36, FUR, a);
        }
    }
}

/// The shooter does as its cat does: it wiggles, and hops with every leap.
fn shooter_wiggles(fx: &mut Fx, s: &Strike) {
    let wag = s.on(-3.75, -3.05);
    let x = if wag > 0.0 && wag < 1.0 {
        sin(TAU * 3.0 * wag)
    } else {
        0.0
    };
    let hop = bump(s.on(-3.05, -2.7));
    fx.pose(
        s.who,
        Pose {
            off: (0.16 * x, -0.25 * hop + 0.08 * bump(wag)),
            squash: -0.12 * bump(wag),
            way: PI / 2.0,
            roll: 9.0 * x,
            ..Pose::REST
        },
    );
}

// ---- SQUEAK: a tin mouse, wound up; and now you are the mouse

/// How big the mouse is.
const MOUSE: f64 = 1.3;
/// Its tin, and the yellow of a cat's eyes.
const TIN: Col = hex(0xd9d0ff);
const EYES: Col = hex(0xffdb2e);
/// When the eyes open beside the new mouse, beats from the one; and when, where there is no mouse any more.
const SEEN: f64 = 3.0;

fn squeak(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (end, way) = shot.at(1.0);
    let nose = 1.24 * MOUSE;
    let stop = polar(end, way, -nose);
    winds_up(fx, s);
    if s.b < 0.0 {
        let (p, w, key, shake) = if s.b < -3.0 {
            // click, click, click
            let w0 = shot.at(0.02).1;
            let turned = (s.b * 4.0 + 16.0).floor().clamp(0.0, 4.0);
            let click = fade(s.since(turned / 4.0 - 4.0), 0.1);
            let at = polar(s.me, w0, 1.0 + 0.95 * MOUSE);
            fx.embers(
                up(at, MID),
                None,
                s.since(turned / 4.0 - 4.0),
                0.14,
                3,
                6.0,
                LAVENDER,
                s.seed + turned as u64,
            );
            (
                at,
                w0 + 0.1 * click * if turned.rem_euclid(2.0) < 0.5 { 1.0 } else { -1.0 },
                0.5 * PI * turned,
                click,
            )
        } else {
            // it whirrs to the next corner, looks left, looks right, and whirrs on; the last way at full tilt
            let v = s.b + 3.0;
            let (k, f) = (v.floor().min(2.0), v - v.floor().min(2.0));
            let run = seg(f, if k > 0.0 { 0.34 } else { 0.0 }, 1.0);
            let u = (k + if k > 1.0 { ei(run) } else { run }) / 3.0;
            let (p, w) = shot.at(u);
            // (its way starts at the shooter's rim, and ends with its nose at the ball's)
            let p = polar(p, w, lerp(0.95 * MOUSE, -nose, u));
            let look = if k > 0.0 && f < 0.34 {
                0.6 * sin(TAU * f / 0.34)
            } else {
                0.0
            };
            let ahead = shot.at((u + 0.02).min(1.0)).1;
            let buzz = if run > 0.0 { 0.06 * cos(130.0 * s.now) } else { 0.0 };
            if run > 0.0 && run < 1.0 {
                fx.dust(polar(p, w, -1.5), 0.8, (5.0 * f).fract(), s.seed + (15.0 * v) as u64);
            }
            if k > 1.0 && run > 0.3 {
                fx.streaks(up(polar(p, w, -1.6), LOW), w, 3.4, 0.9, WHITE, 0.9 * run);
            }
            (p, turn(w, ahead, 0.5) + look + buzz, 14.0 * v * run.ceil(), 0.0)
        };
        mouse(
            fx,
            up(p, LOW),
            w,
            MOUSE * (0.4 + 0.6 * pop(s.on(-4.0, -3.8))) * (1.0 + 0.1 * shake),
            key,
            1.0,
        );
        return;
    }
    // into it, nose first: it is pressed flat for a moment, and squeaks
    let age = s.since(0.0);
    shriek(fx, s, end, way, age);
    if s.b < BURSTS {
        mouse(fx, up(polar(stop, way, 0.35), LOW), way, MOUSE, 14.0 * 3.0, 0.7);
        return;
    }
    // and goes to pieces: two halves of tin, its key and its spring
    let own = s.since(BURSTS);
    let at = polar(end, way, -1.4);
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let u = seg(own, 0.0, 0.5);
        let k = MOUSE * (1.0 - ei(s.on(0.85, 1.2)));
        let p = off(at, way, -1.5 * eo(u), side * 1.5 * eo(u));
        if k > 0.05 {
            half(
                fx,
                up((p.0, p.1 - 1.3 * bump(u)), LOW + 0.1),
                way + side * (0.4 + 5.5 * eo(u)),
                k,
                side,
            );
        }
        fx.dust(p, 0.9, seg(own, 0.38, 0.8), s.seed + 50 + i as u64);
    }
    spring(fx, s, at, own);
    fx.dust(end, 1.7, seg(own, 0.0, 0.5), s.seed + 53);
    // nobody left to be a mouse: two ears and a tail lie on the mat. The eyes come all the same, look, and shut again
    let Some(b) = s.blows.first().filter(|b| b.landed() && b.popped) else {
        return;
    };
    let c = b.at;
    let u = s.on(BURSTS, 0.75);
    let k = 1.0 - ei(s.on(2.3, 2.7));
    if k > 0.05 {
        for x in [-1.0, 1.0] {
            let p = (c.0 - 0.1 + 0.72 * x * u, c.1 - 0.15 - 1.8 * bump(u) + 0.3 * x);
            ear(fx, up(p, LOW + 0.2), 0.5 * x + 5.0 * x * (1.0 - u), 0.56 * k);
        }
        tail(fx, LOW, (c.0 + 0.1, c.1 + 0.75), 1.0, k * u, 0.12 * sin(TAU * s.b));
    }
    let open = pop(s.on(0.8, 0.95)) * (1.0 - eo(s.on(1.9, 2.05)));
    let looks =
        [(0.7 * s.dir(), -0.4), (-0.7 * s.dir(), -0.2), (0.0, 0.1)][((s.b - 0.8) / 0.42).clamp(0.0, 2.0) as usize];
    stare(fx, lurk(c, s.dir(), s.page.1), open, looks);
}

/// When the mouse goes to pieces, beats from the one.
const BURSTS: f64 = 0.2;

/// Where a cat's eyes open beside `c`: below, on the side it came from, on the page.
fn lurk(c: P, dir: f64, low: f64) -> P {
    (c.0 - 2.7 * dir, (c.1 + 2.0).min(low - 1.4))
}

/// Two yellow eyes in black fur, the middle between them at `c`, `open` so far; `look` is where they look, -1 to 1 each
/// way, down too.
fn stare(fx: &mut Fx, c: P, open: f64, look: P) {
    if open < 0.04 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, LOW + 0.2), 0.0));
    for x in [-1.0, 1.0] {
        let e = |a: f64, b: f64| (x * (0.98 + a), b);
        let y = open.min(1.1);
        t.slab(
            &[
                e(-0.98, -0.12 * y),
                e(-0.6, 0.62 * y),
                e(0.1, 0.92 * y),
                e(0.85, 0.72 * y),
                e(1.12, 0.1 * y),
                e(0.7, -0.6 * y),
                e(0.0, -0.8 * y),
                e(-0.7, -0.62 * y),
            ],
            NIGHT_FUR,
        )
        .flat();
        t.slab(
            &[
                e(-0.8, -0.16 * y),
                e(-0.42, 0.36 * y),
                e(0.15, 0.62 * y),
                e(0.68, 0.5 * y),
                e(0.86, 0.1 * y),
                e(0.5, -0.4 * y),
                e(-0.05, -0.58 * y),
                e(-0.52, -0.46 * y),
            ],
            EYES,
        )
        .flat();
        let p = (0.98 * x + 0.04 * x + 0.34 * look.0, 0.02 - 0.16 * look.1 * y);
        t.oval(p, 0.15, 0.5 * y, hex(0x120f18)).flat();
        t.oval((p.0 - 0.22, p.1 + 0.22 * y), 0.1, 0.1 * y, WHITE).flat();
    }
    fx.tool(t);
}

/// One round ear of the mouse, its middle at `at`, `r` big.
fn ear(fx: &mut Fx, at: P3, roll: f64, r: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.oval((0.0, 0.0), r, r, TIN)
        .oval((0.0, -0.06 * r), 0.66 * r, 0.66 * r, PADS)
        .flat();
    fx.tool(t);
}

/// Its tail from `from` out to the side `x`: a long pink curl, `k` of it, moved by `wag`; it stands out straight when it is
/// `stiff`.
fn tail(fx: &mut Fx, h: f64, from: P, x: f64, k: f64, wag: f64) {
    if k < 0.05 {
        return;
    }
    let line = [
        (0.0, 0.0),
        (0.9, 0.42 + 0.5 * wag),
        (1.75, 0.1 + wag),
        (2.1, -0.75 + 1.6 * wag),
        (1.7, -1.3 + 2.0 * wag),
        (1.35, -0.95 + 2.0 * wag),
    ];
    let pts: Vec<P> = line.iter().map(|p| (from.0 + x * k * p.0, from.1 + k * p.1)).collect();
    let pts = smooth(&pts, 5);
    let n = pts.len() as f64;
    let pts: Vec<(P, f64)> = pts
        .iter()
        .enumerate()
        .map(|(i, &p)| (p, lerp(0.2, 0.09, i as f64 / n) * k.max(0.6)))
        .collect();
    fx.pipe(h, &pts, PADS, 0.3);
}

/// One half of the tin mouse, empty, on its side `side`.
fn half(fx: &mut Fx, at: P3, way: f64, k: f64, side: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.slab(
        &[
            (1.15, 0.0),
            (0.78, 0.36 * side),
            (0.2, 0.6 * side),
            (-0.45, 0.6 * side),
            (-0.92, 0.32 * side),
            (-0.98, 0.0),
        ],
        TIN,
    )
    .slab(
        &[
            (0.9, 0.05 * side),
            (0.2, 0.4 * side),
            (-0.45, 0.4 * side),
            (-0.8, 0.05 * side),
        ],
        hex(0x6d5fa8),
    )
    .flat()
    .bar(-0.66, 0.6 * side - 0.12, -0.08, 0.6 * side + 0.12, hex(0x2c2838));
    fx.tool(t);
}

/// The ball that has got the mouse's ears, whiskers and tail, until the turn it misses is over: it likes them; until two
/// eyes open beside it.
fn costume(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let b = w.age / w.beat;
    let off_ = w.ended.map_or(0.0, |e| seg(e, 0.0, 0.6));
    if off_ >= 1.0 {
        return;
    }
    let h = 1.0 - off_;
    // the parts fly up out of the crash and down on it, one after the other
    let from = polar(w.at, if dir > 0.0 { PI } else { 0.0 }, 1.0);
    let sees = pop(seg(b, SEEN + 0.1, SEEN + 0.25));
    let happy = eo(seg(b, 1.0, 1.2)) * (1.0 - sees.min(1.0));
    let dance = sin(TAU * b) * happy;
    let shake = 0.045 * sees * sin(88.0 * w.t);
    if w.ended.is_none() {
        fx.pose(
            w.ball,
            Pose {
                off: (0.1 * dance + shake, 0.0),
                roll: 9.0 * dance,
                squash: 0.14 * bump(seg(b, SEEN + 0.1, SEEN + 0.45)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let c = (w.at.0 + 0.1 * dance + shake, w.at.1);
    let lean = 0.16 * dance;
    // what flies off again at the end
    let away = |x: f64, p: P| (p.0 + 1.6 * x * off_, p.1 - 2.4 * bump(0.8 * off_) + 0.6 * off_);
    for (i, x) in [-1.0, 1.0].into_iter().enumerate() {
        let u = seg(b, BURSTS, 0.55 + 0.2 * i as f64);
        if b < BURSTS {
            continue;
        }
        let lands = ring(w.age - (0.55 + 0.2 * i as f64) * w.beat, 4.0, 0.3);
        // (frightened, they lie back)
        let to = polar(c, -PI / 2.0 + lean + x * (0.72 + 0.22 * sees), 1.36);
        let p = along(from, to, u);
        let p = away(x, (p.0, p.1 - 2.3 * bump(u)));
        ear(
            fx,
            up(p, LOW + 0.2),
            lean + 6.0 * x * (1.0 - u) + 4.0 * x * off_,
            0.68 * (1.0 + 0.3 * lands) * lerp(0.5, 1.0, u) * h,
        );
    }
    // the tail: it wags it; then it stands out behind like a wire
    let u = pop(seg(b, 0.85, 1.05));
    if u > 0.05 {
        let wag = 0.3 * sin(TAU * b) * happy - 0.55 * sees;
        tail(fx, LOW, away(1.0, (c.0 + 0.7 * dir, c.1 + 0.62)), dir, u * h, wag);
    }
    // the face: whiskers, a nose, two teeth, and eyes that say it all
    let u = pop(seg(b, 0.98, 1.14)) * h;
    if u > 0.05 {
        let p = away(0.0, c);
        let place = Place::facing(up(p, MID + 0.3), lean + 3.0 * off_).scaled(u, u);
        for x in [-1.0, 1.0] {
            for (y, out, dy) in [(-0.16, 1.62, 0.28), (-0.27, 1.72, -0.1), (-0.38, 1.6, -0.5)] {
                let tremble = 0.05 * sees * sin(70.0 * w.t + 9.0 * y);
                let pts = [
                    (0.3 * x, y),
                    (0.95 * x, 0.5 * (y + dy) + 0.05),
                    (out * x, dy + tremble + 0.12 * dance * x),
                ];
                fx.band(
                    MID + 0.3,
                    pts.map(|q| (place.point(q), 0.04)).to_vec(),
                    WHITE,
                    0.0,
                    true,
                    1.0,
                );
            }
        }
        let mut t = Tool::new(place);
        for x in [-1.0, 1.0] {
            let r = 0.2 + 0.12 * sees;
            let e = (0.4 * x, 0.3 + 0.05 * sees);
            let shut = happy > 0.5 && (b * 2.0).fract() > 0.86;
            if shut {
                t.taper(
                    &[(e.0 - 0.18, e.1), (e.0, e.1 + 0.07), (e.0 + 0.18, e.1)],
                    0.05,
                    0.05,
                    INK,
                )
                .flat();
            } else {
                t.oval(e, r + 0.06, r + 0.06, INK).flat().oval(e, r, r, WHITE).flat();
                let look = (-0.12 * dir * sees, -0.1 * sees);
                t.oval((e.0 + look.0, e.1 + look.1), 0.1 - 0.03 * sees, 0.12 - 0.04 * sees, INK)
                    .flat();
            }
        }
        t.slab(&[(-0.17, -0.42), (0.17, -0.42), (0.15, -0.72), (-0.15, -0.72)], WHITE);
        t.taper(&[(0.0, -0.44), (0.0, -0.7)], 0.022, 0.022, INK).flat();
        t.oval((0.0, -0.26), 0.2, 0.15, hex(0xff7d9a));
        fx.tool(t);
    }
    // and beside it, two eyes as big as itself: on the mouse; at us; on the mouse. They blink. It does not
    let open = pop(seg(b, SEEN, SEEN + 0.16)) * (1.0 - eo(seg(off_, 0.0, 0.3)));
    if open > 0.0 {
        let beat = (b - SEEN).max(0.0);
        let blink = bump(seg((beat - 1.4).rem_euclid(2.0), 0.0, 0.24)) * f64::from(beat > 1.4);
        let at_us = f64::from((2.0..3.0).contains(&(beat.rem_euclid(4.0))));
        let look = along((0.8 * dir, -0.7), (0.0, 0.1), at_us);
        stare(fx, lurk(w.at, dir, w.page.1), open * (1.0 - blink), look);
    }
}

/// The shooter winds: a jerk to each click, and a nod as the mouse is off.
fn winds_up(fx: &mut Fx, s: &Strike) {
    let turned = (s.b * 4.0 + 16.0).floor().clamp(0.0, 4.0);
    let click = if s.b < -2.9 {
        fade(s.since(turned / 4.0 - 4.0), 0.12)
    } else {
        0.0
    };
    fx.pose(
        s.who,
        Pose {
            roll: 16.0 * click * s.dir(),
            squash: -0.08 * click,
            way: PI / 2.0,
            size: 1.0 + 0.1 * fade(s.since(-3.0), 0.2),
            ..Pose::REST
        },
    );
}

/// The tin mouse from above, the middle of its body at `at`, its nose along `way`; its key turned by `key`; pressed
/// `flat` (1 whole).
fn mouse(fx: &mut Fx, at: P3, way: f64, k: f64, key: f64, flat: f64) {
    let place = Place::along(at, way).scaled(k * (1.0 + 0.3 * (1.0 - flat)), k * (1.0 + 0.25 * (1.0 - flat)));
    let tin = TIN;
    let dark = hex(0x4a3f73);
    // a wire tail that shakes behind it
    let tail: Vec<(P, f64)> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 8.0;
            (
                place.point((-0.9 - 1.3 * u, 0.24 * u * sin(5.0 * u + 1.3 * key))),
                0.055 * k,
            )
        })
        .collect();
    fx.band(at.2, tail, hex(0x9aa0b8), 0.2, true, 1.0);
    let mut t = Tool::new(place);
    for y in [-0.6, 0.6] {
        t.bar(-0.66, y - 0.12, -0.08, y + 0.12, hex(0x2c2838));
    }
    t.slab(
        &[
            (1.2, 0.0),
            (0.78, 0.36),
            (0.2, 0.6),
            (-0.45, 0.6),
            (-0.92, 0.32),
            (-0.98, 0.0),
            (-0.92, -0.32),
            (-0.45, -0.6),
            (0.2, -0.6),
            (0.78, -0.36),
        ],
        tin,
    )
    .metal();
    for y in [-1.0, 1.0] {
        t.oval((0.3, 0.52 * y), 0.27, 0.29, tin)
            .oval((0.32, 0.52 * y), 0.16, 0.18, PADS)
            .flat();
        t.oval((0.86, 0.17 * y), 0.075, 0.075, hex(0x17131f)).flat();
    }
    t.oval((1.2, 0.0), 0.11, 0.11, PADS);
    fx.tool(t);
    let line = |pts: &[P], w: f64| -> Vec<(P, f64)> { pts.iter().map(|&p| (place.point(p), w * k)).collect() };
    fx.band(at.2, line(&[(0.62, 0.0), (-0.9, 0.0)], 0.028), dark, 0.0, false, 1.0);
    for x in [0.02, -0.72] {
        fx.band(
            at.2,
            line(&[(x, -0.5), (x + 0.05, 0.0), (x, 0.5)], 0.04),
            dark,
            0.0,
            false,
            0.8,
        );
    }
    if flat < 0.9 {
        return;
    }
    // the key in its back, seen narrow and wide as it turns
    let wide = cos(key).abs().max(0.16);
    let mut t = Tool::new(Place::along(up((at.0, at.1), at.2 + 0.4), way).scaled(k, k));
    t.oval((-0.35, 0.34 * wide), 0.22, 0.3 * wide, SILVER)
        .metal()
        .oval((-0.35, -0.34 * wide), 0.22, 0.3 * wide, SILVER)
        .metal()
        .oval((-0.35, 0.34 * wide), 0.09, 0.13 * wide, hex(0x5a5f78))
        .flat()
        .oval((-0.35, -0.34 * wide), 0.09, 0.13 * wide, hex(0x5a5f78))
        .flat()
        .oval((-0.35, 0.0), 0.12, 0.12, hex(0x8f95ad));
    fx.tool(t);
}

/// The squeak: long uneven spikes from where its nose met him along `way`, never the same for two frames; none over him.
fn shriek(fx: &mut Fx, s: &Strike, c: P, way: f64, age: f64) {
    if !(0.0..0.24).contains(&age) {
        return;
    }
    let on = 1.0 - ei(seg(age, 0.08, 0.24));
    let flick = (s.now * 20.0) as u64;
    let n = 9u32;
    for i in 0..n {
        let j = 40 * flick + u64::from(i);
        let an = way + PI + 2.35 * ((f64::from(i) + 0.45 * rnd2(s.seed, j)) / f64::from(n - 1) * 2.0 - 1.0);
        let long = (1.7 + 2.4 * rnd(s.seed, j + 11)) * on;
        // (each spike is bent once, like a scratch)
        let bend = off(c, an, 0.55 * long, 0.2 * rnd2(s.seed, j + 23));
        let pts = vec![
            (polar(c, an, 0.6), 0.02),
            (polar(c, an, 0.9), 0.13 * on),
            (bend, 0.09 * on),
            (polar(c, an, long), 0.01),
        ];
        fx.band(LOW, pts, LAVENDER, 0.7, true, 1.0);
    }
    fx.ripple(c, 14.0 * age, 0.45, 6.0, 0.22 * fade(age, 0.34));
    fx.glow(up(c, HIGH), 2.4, LAVENDER, 0.8 * fade(age, 0.3));
}

/// Its spring and its key, out through its back.
fn spring(fx: &mut Fx, s: &Strike, c: P, age: f64) {
    let u = seg(age, 0.0, 0.55);
    if age <= 0.0 || u >= 1.0 {
        return;
    }
    let dir = -s.dir();
    let p = (c.0 + dir * (0.6 + 2.0 * u), c.1 - 0.3 - 2.2 * bump(u));
    let mut t = Tool::new(Place::facing(up(p, MID + 1.0), 14.0 * u));
    t.oval((-0.26, 0.0), 0.26, 0.17, SILVER)
        .metal()
        .oval((0.26, 0.0), 0.26, 0.17, SILVER)
        .metal()
        .oval((0.0, 0.0), 0.1, 0.1, hex(0x8f95ad));
    fx.tool(t);
    let q = (c.0 + dir * (0.9 + 0.9 * u), c.1 - 0.2 - 1.5 * bump(u));
    let coil: Vec<(P, f64)> = (0..=24)
        .map(|i| {
            let v = f64::from(i) / 24.0;
            (
                off(q, -0.9 * dir + 3.0 * u * dir, 1.3 * v - 0.65, 0.24 * sin(v * TAU * 4.0)),
                0.045,
            )
        })
        .collect();
    fx.band(MID + 1.0, coil, hex(0xb9bfd2), 0.3, true, 1.0);
}

/// What the mouse leaves: the tracks of its two wheels.
fn tracks(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let n = (shot.len * 2.0) as u32;
    let mut pen = fx.paper();
    for side in [-0.5, 0.5] {
        let mut last: Option<P> = None;
        for i in 1..n {
            let (p, way) = shot.at(f64::from(i) / f64::from(n));
            let q = off(p, way, 0.0, side);
            if let Some(p) = last {
                pen.line(p, q, 0.07, hex(0x6d6392), 0.55);
            }
            last = Some(q);
        }
    }
}

// ---- CLARION: the real cat has seen the ball

/// How the big paw is held: flat, or turned so that its pads show (0 to 1); its toes spread, its claws out (0 to 1).
#[derive(Clone, Copy)]
struct Paw {
    turned: f64,
    spread: f64,
    claws: f64,
}

/// A big piece of fur with the corners `pts` on the page, `h` high: dark all over, and lit along its upper left by
/// `rim`.
fn fur(fx: &mut Fx, h: f64, pts: &[P], rim: f64) {
    let mut t = Tool::new(Place::page(h));
    t.slab(pts, hex(0x57516e));
    fx.tool(t);
    let inner: Vec<P> = pts.iter().map(|p| (p.0 + 0.7 * rim, p.1 + rim)).collect();
    let mut t = Tool::new(Place::page(h));
    t.slab(&inner, NIGHT_FUR).flat();
    fx.tool(t);
}

/// The big paw, the middle of its foot at `at`, on a furry arm that comes from `from` outside the page; its toes point
/// along `way`; `k` 1 is four balls wide.
fn big_paw(fx: &mut Fx, at: P3, from: P, way: f64, k: f64, paw: Paw) {
    let (p, h) = ((at.0, at.1), at.2);
    // the arm, with an elbow, and tufts of fur down both its sides
    let wrist = polar(p, way, -0.9 * k);
    let bent = 0.9 * k * sin(turn(0.0, way - angle(from, wrist), 1.0));
    let elbow = off(along(from, wrist, 0.6), angle(from, wrist), 0.0, bent);
    let arm = curve(from, elbow, wrist, 14);
    let side = |s: f64| -> Vec<P> {
        let mut out = Vec::new();
        for (i, w) in arm.windows(2).enumerate() {
            let an = angle(w[0], w[1]);
            let wide = lerp(1.5, 1.18, i as f64 / 14.0) * k;
            let j = i as u64 * 2 + u64::from(s > 0.0);
            let long = dist(w[0], w[1]);
            let tuft = (0.16 + 0.2 * rnd(17, j)) * k;
            out.push(off(w[0], an, 0.18 * long, s * (wide + tuft)));
            out.push(off(w[0], an, 0.62 * long, s * wide));
        }
        out
    };
    let mut skin = side(-1.0);
    skin.extend(side(1.0).into_iter().rev());
    fur(fx, h, &skin, 0.12 * k);
    // the foot, and its four toes
    let place = Place::along(at, way).scaled(k, k);
    let toes =
        [(1.05, -1.3), (1.62, -0.48), (1.62, 0.48), (1.05, 1.3)].map(|(x, y): P| (x, y * (1.0 + 0.14 * paw.spread)));
    let mut t = Tool::new(place);
    if paw.claws > 0.0 {
        for (x, y) in toes {
            let out = 0.95 * paw.claws;
            t.taper(
                &[
                    (x + 0.35, y),
                    (x + 0.6 + 0.6 * out, 1.08 * y),
                    (x + 0.5 + out, 1.04 * y),
                ],
                0.17 * k,
                0.03 * k,
                hex(0xf3eeff),
            );
        }
    }
    t.oval((-0.2, 0.0), 1.6, 1.62, FUR);
    for (x, y) in toes {
        t.oval((x, y), 0.72, 0.56 + 0.05 * paw.spread, FUR);
    }
    if paw.turned > 0.5 {
        t.oval((-0.25, 0.0), 0.78, 0.92, PADS)
            .oval((0.12, 0.0), 0.42, 0.55, mix(PADS, WHITE, 0.25))
            .flat();
        for (x, y) in toes {
            t.oval((x + 0.08, y), 0.34, 0.3, PADS);
        }
    }
    fx.tool(t);
    // the light along its toes and its back
    let lit = |pts: &[P], w: f64| -> Vec<(P, f64)> { pts.iter().map(|&p| (place.point(p), w * k)).collect() };
    for (x, y) in toes {
        let bow: Vec<P> = (0..=6)
            .map(|i| {
                let a = -1.1 + 0.32 * f64::from(i);
                (x + 0.6 * cos(a), y + 0.44 * sin(a))
            })
            .collect();
        fx.band(h, lit(&bow, 0.045), EDGE, 0.1, false, 1.0);
    }
    if paw.turned <= 0.5 {
        for y in [-0.88, 0.0, 0.88] {
            fx.band(
                h,
                lit(&[(0.7, 0.92 * y), (1.5, y)], 0.06),
                hex(0x0f0d15),
                0.0,
                false,
                1.0,
            );
        }
    }
}

fn clarion(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = s.dir();
    let c = s.aim.unwrap_or(s.to);
    let low = s.page.1;
    let mid = lerp(s.me.0, c.0, 0.52);
    // it sits in front of the page: its arm comes over the lower edge, between the two sides
    let from = (mid - 1.5 * dir, low + 9.0);
    let first = (mid - 0.8 * dir, low - 1.2);
    let third = (c.0 - 4.2 * dir, c.1 + 1.0);
    let steps = [first, along(first, third, 0.55), third];
    let hit = shot.at(1.0).0;
    let toes = angle((0.0, 0.0), (dir, -0.32));
    // where its foot is when its toes are on him
    let pat = (hit.0 - 2.0 * dir, hit.1 + 0.55);
    let creep = |i: usize| angle(from, steps[i]);
    let calm = Paw {
        turned: 0.0,
        spread: 0.0,
        claws: 0.0,
    };
    leans(fx, s, c, low);
    let two = s.since(1.0);
    // (a note that stops the second one gets the swat)
    let second = s.shots.get(1).map_or(c, |shot| lands_by(s, shot));
    let c = along(c, second, eio(s.on(0.12, 0.7)));
    let (at, h, way, paw) = if s.b < -1.0 {
        // on the first step, on the second, on the third: soft, slower and lower
        let v = s.b + 4.0;
        let i = (v.floor() as usize).min(2);
        let f = eio(seg(v - i as f64, 0.25, 1.0));
        let (p, a0) = if i == 0 {
            ((from.0, low + 3.0), creep(0))
        } else {
            (steps[i - 1], creep(i - 1))
        };
        let at = along(p, steps[i], f);
        let set = fade(s.since(v.floor() - 4.0), 0.4) * f64::from(i > 0);
        (
            at,
            0.8 + (2.4 - 0.7 * i as f64) * bump(f),
            turn(a0, creep(i), f),
            Paw { spread: set, ..calm },
        )
    } else if s.b < 0.0 {
        // up, over him, and down
        let f = s.on(-1.0, 0.0);
        let g = eio(seg(f, 0.15, 0.85));
        let at = along(steps[2], pat, g);
        let high = if f < 0.7 {
            eio(f / 0.7)
        } else {
            1.0 - ei((f - 0.7) / 0.3)
        };
        (
            (at.0 - 0.5 * dir * high, at.1 - 0.7 * high),
            1.0 + 2.6 * high + 0.8 * f,
            turn(creep(2), toes, g),
            Paw {
                spread: 1.0 - f,
                ..calm
            },
        )
    } else if two < 0.0 {
        // pat. it lifts its paw, looks at it, and turns it for the other thing
        let f = s.on(0.12, 0.98);
        let away = (c.0 - 3.0 * dir, c.1 - 2.6);
        let g = eio(seg(f, 0.0, 0.6));
        let at = along(pat, away, g);
        let show = (0.3..0.78).contains(&f);
        (
            at,
            2.2 + 2.6 * g,
            turn(toes, angle(away, c) - 0.2 * dir, g),
            Paw {
                turned: f64::from(show),
                spread: g,
                claws: seg(f, 0.6, 0.85),
            },
        )
    } else {
        // swat: through him, claws first; then it lies there, and goes
        let away = (c.0 - 3.0 * dir, c.1 - 2.6);
        let past = (c.0 - 2.3 * dir, c.1 + 2.7);
        let g = eo(s.on(1.0, 1.35));
        let sweep = curve(away, (c.0 - 0.9 * dir, c.1 - 0.7), past, 12);
        let (p, _) = along_path(&sweep, 0.35 + 0.65 * g);
        let goes = ei(s.on(2.3, 3.7));
        let at = along(p, (from.0, low + 5.0), goes);
        let way = turn(angle(away, c) + 0.5 * dir, creep(2), eio(s.on(1.1, 1.7)));
        (
            at,
            lerp(4.0, 0.8, g),
            way,
            Paw {
                turned: 0.0,
                spread: 1.0 - s.on(1.6, 2.2),
                claws: 1.0 - eio(s.on(1.7, 2.1)),
            },
        )
    };
    if s.b < 3.75 {
        big_paw(fx, up(at, h), from, way, 1.12, paw);
    }
    // what it does to him
    if let Some(b) = s.blows.first().filter(|b| b.landed() && !b.popped && !b.shielded) {
        let press = bump(seg(b.age, 0.0, 0.35));
        fx.pose(
            b.ball,
            Pose {
                squash: -0.3 * press,
                way: PI / 2.0,
                roll: 20.0 * dir * ring(b.age, 2.5, 0.5) * f64::from(two < 0.0),
                ..Pose::REST
            },
        );
    }
    if let Some(b) = s.blows.get(1).filter(|b| b.landed()) {
        let claw = angle((0.0, 0.0), (0.35 * dir, 1.0));
        cuts(fx, b.at, claw, 4.6, two, s.seed + 5);
        if !b.popped && !b.shielded {
            // batted out and back, spinning
            let out = bump(seg(b.age, 0.0, 0.4));
            fx.pose(
                b.ball,
                Pose {
                    off: (0.45 * dir * out, 0.75 * out),
                    roll: 360.0 * dir * eo(seg(b.age, 0.0, 0.55)),
                    ..Pose::REST
                },
            );
        }
    }
}

/// Who stands near the arm leans away from it, and the shooter looks on.
fn leans(fx: &mut Fx, s: &Strike, c: P, low: f64) {
    let on = eio(s.on(-3.6, -2.6)) * (1.0 - eio(s.on(2.6, 3.4)));
    for b in s.foes.iter().chain(&s.mates) {
        if dist(b.at, c) < 0.5 {
            continue;
        }
        let near = 1.0 - seg((low - b.at.1).max(0.0), 0.0, 12.0);
        let away = if b.at.0 > lerp(s.me.0, c.0, 0.5) { 1.0 } else { -1.0 };
        let shiver = 0.03 * cos(70.0 * s.now + b.ball as f64);
        fx.pose(
            b.ball,
            Pose {
                off: ((0.1 + 0.2 * near) * away * on + shiver * on, 0.0),
                roll: 9.0 * away * on,
                ..Pose::REST
            },
        );
    }
}

/// What it leaves: the print of a paw as wide as four balls, and three deep scratches.
fn swatted(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first().filter(|m| m.age >= 0.0) else {
        return;
    };
    let dir = s.dir();
    let c = s.aim.unwrap_or(s.to);
    let wet = 1.0 - 0.35 * seg(m.age, 0.0, 5.0);
    let at = (c.0 - 4.2 * dir, c.1 + 1.0);
    let way = angle((0.0, 0.0), (0.55 * dir, -1.0));
    print(&mut fx.stain(), at, way, 1.5, hex(0x8d84a6), 0.75 * wet);
    print(&mut fx.paper(), at, way, 1.36, hex(0x3a3448), 0.5 * wet);
    if m.age < s.beat {
        return;
    }
    let claw = angle((0.0, 0.0), (0.35 * dir, 1.0));
    for i in 0..3 {
        let side = 0.85 * (f64::from(i) - 1.0);
        let long = 2.2 - 0.35 * (f64::from(i) - 1.0).abs();
        let line: Vec<P> = (0..=8)
            .map(|j| {
                let u = f64::from(j) / 8.0 * 2.0 - 1.0;
                off(c, claw, long * u, side - 0.5 * (1.0 - u * u))
            })
            .collect();
        let mut pen = fx.paper();
        pen.stroke(&line, 0.2, 0.05, hex(0xf4ead4), 0.9)
            .stroke(&line, 0.1, 0.02, hex(0x54402f), 0.9);
        fx.ridge(&line, 0.3, 0.12);
    }
}

// ---- RHAPSODY: the whole cat, its chin on the page, and a ball of blue yarn

const YARN: Col = hex(0x2c6eec);
const YARN_LIT: Col = hex(0x7fb0ff);
const YARN_DEEP: Col = hex(0x173f9e);

fn rhapsody(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let low = s.page.1;
    // the last ball it strikes, and on the next beat both paws come down
    let last_b = s
        .shots
        .iter()
        .filter(|x| x.on == On::Ball || x.on == On::Dome)
        .count()
        .max(1) as f64
        * 0.5
        - 0.5;
    let slam = (last_b + 0.5).ceil();
    let tight = s.since(slam);
    fx.dim(0.34 * eio(s.on(-4.0, -2.8)) * (1.0 - eio(s.on(slam, slam + 2.0))));
    // where the yarn is
    let side = lerp(s.me.0, s.to.0, 0.5);
    let paws = [side - 4.4, side + 4.4].map(|x| (x, low - 0.5));
    let near = if s.dir() > 0.0 { 1 } else { 0 };
    let under = (paws[near].0 - 0.35 * s.dir(), paws[near].1 - 1.3);
    let end = s.shots.last().map_or(first.end(), Shot::end);
    let around = s.blows.last().map_or(end, |b| b.at);
    let (yarn, high) = yarn_at(s, first, last_b, around, under, slam);
    // everything it has wound so far
    thread(fx, s, yarn, last_b, tight);
    if s.b > -3.95 && tight < 0.0 {
        let size = pop(s.on(-3.9, -3.6));
        let rolled = 1.1 * (yarn.0 - s.me.0) + 0.6 * (yarn.1 - s.me.1);
        ball_of_yarn(fx, up(yarn, MID + 0.2 + high), 0.92 * size, rolled);
    }
    // the cat
    let rise = 7.0 * (1.0 - eo(s.on(-4.0, -3.1))) + 8.0 * ei(s.on(3.35, 4.2));
    let head = (side, low + 1.5 + rise + 0.12 * sin(PI * s.b));
    let wide = eio(s.on(-2.4, -0.4)) * (1.0 - 0.8 * eio(s.on(slam + 0.45, slam + 0.8)));
    let look = if s.b < slam + 0.45 {
        let d = (yarn.0 - head.0, yarn.1 - head.1);
        (d.0 / 8.0, d.1 / 12.0)
    } else {
        (0.0, 0.1)
    };
    let blink = bump(s.on(slam + 0.85, slam + 1.15)) + 0.45 * bump(s.on(slam - 0.05, slam + 0.4));
    // it sways its behind before it strikes, as cats do
    let sway = 0.35 * sin(TAU * s.b) * bump(s.on(-2.0, 0.0));
    big_cat(fx, (head.0 + sway, head.1), look, wide, 1.0 - blink.min(1.0));
    for (i, p) in paws.iter().enumerate() {
        let lift = eo(s.on(slam - 0.5, slam - 0.18)) * (1.0 - ei(s.on(slam - 0.18, slam)));
        let kneads = if s.b < slam - 0.5 {
            0.3 * bump(0.5 * s.b + 0.5 * i as f64 - (0.5 * s.b + 0.5 * i as f64).floor())
        } else {
            0.0
        };
        let at = (p.0, p.1 - 1.3 * lift - kneads + rise);
        let from = (p.0 + 1.2 * (i as f64 - 0.5), low + 9.0 + rise);
        let paw = Paw {
            turned: 0.0,
            spread: lift.max(fade(tight, 0.4)),
            claws: 0.8 * lift.max(fade(tight, 0.5)),
        };
        big_paw(
            fx,
            up(at, 0.9 + 2.6 * lift),
            from,
            -PI / 2.0 + 0.12 * (0.5 - i as f64),
            0.74,
            paw,
        );
        if (0.0..0.8).contains(&tight) {
            fx.dust((p.0, p.1 - 0.8), 1.8, tight / 0.8, s.seed + 20 + i as u64);
            fx.ripple((p.0, p.1), 18.0 * tight, 2.0, 2.0, 0.4 * fade(tight, 0.7));
        }
    }
    tied(fx, s, tight);
}

/// Where the ball of yarn is, and how high off the page: dropped before the shooter, up the steps, from ball to ball,
/// once round the last, and under the paw.
fn yarn_at(s: &Strike, first: &Shot, last_b: f64, around: P, under: P, slam: f64) -> (P, f64) {
    if s.b < -3.0 {
        let u = s.on(-3.9, -3.25);
        let p = first.at(0.0).0;
        let start = polar(p, first.at(0.02).1, 1.0);
        return (start, 5.0 * (1.0 - ei(u.min(0.6) / 0.6)) + 0.9 * bump(seg(u, 0.6, 1.0)));
    }
    for (i, shot) in s.shots.iter().enumerate() {
        if shot.gone >= 0.0 && shot.age < 0.0 {
            let (p, way) = shot.at(shot.u);
            if i == 0 {
                // it hops from step to step
                let v = 3.0 * shot.u;
                return (polar(p, way, 1.0 - 1.9 * shot.u), 1.4 * bump(v - v.floor()));
            }
            // off one glass and onto the next, over the page
            return (p, 1.6 * bump(shot.u));
        }
    }
    // round the last one, and off to where the paw will be
    let u = s.on(last_b, slam);
    let a0 = s.shots.last().map_or(0.0, |x| angle(around, x.at(1.0).0));
    let turns = 1.25 * (slam - last_b);
    let a = a0 + TAU * turns * s.dir() * eio(seg(u, 0.0, 0.7));
    let p = polar(around, a, 1.9);
    (along(p, under, ei(seg(u, 0.55, 1.0))), 0.8 * bump(u))
}

/// The thread behind it: loose while it runs, and tight from ball to ball as the paws come down on it.
fn thread(fx: &mut Fx, s: &Strike, yarn: P, last_b: f64, tight: f64) {
    if s.b < -3.0 {
        return;
    }
    let gone = eio(s.on(3.3, 3.9));
    if gone >= 1.0 {
        return;
    }
    let mut knots: Vec<P> = vec![s.me];
    knots.extend(s.blows.iter().filter(|b| b.landed()).map(|b| b.at));
    let pull = if tight >= 0.0 { eo(seg(tight, 0.0, 0.07)) } else { 0.0 };
    let mut line: Vec<P> = Vec::new();
    if let Some(first) = s.shots.first() {
        // (up the steps it lies as it ran)
        let far = first.u.clamp(0.0, 1.0);
        let n = 26;
        for i in 0..=n {
            let u = far * f64::from(i) / f64::from(n);
            let (p, way) = first.at(u);
            let loose = off(p, way, 0.0, 0.3 * sin(9.0 * u * first.len * 0.24 + 1.0));
            let to = knots.get(1).copied().unwrap_or(yarn);
            line.push(along(loose, along(s.me, to, u), pull));
        }
    }
    for w in knots.windows(2).skip(1) {
        for i in 0..=8 {
            let u = f64::from(i) / 8.0;
            let sag = 0.55 * bump(u) * (1.0 - pull);
            let p = along(w[0], w[1], u);
            line.push(off(p, angle(w[0], w[1]), 0.0, sag * sin(7.0 * u)));
        }
    }
    if s.b >= last_b && s.blows.iter().any(|b| b.landed()) {
        let from = knots[knots.len() - 1];
        line.push(along(from, yarn, 0.5));
        line.push(yarn);
    } else if s.b < 0.0 {
        line.push(yarn);
    } else {
        line.push(along(knots[knots.len() - 1], yarn, 0.5));
        line.push(yarn);
    }
    let hum = if tight >= 0.0 {
        0.07 * fade(tight, 0.4) * cos(160.0 * tight)
    } else {
        0.0
    };
    let pts: Vec<(P, f64)> = line
        .into_iter()
        .map(|p| ((p.0, p.1 + hum), 0.1 * (1.0 - gone)))
        .collect();
    fx.band(LOW, pts, YARN, 0.0, true, 1.0);
}

/// A ball of yarn, `r` big, rolled by `rolled`.
fn ball_of_yarn(fx: &mut Fx, at: P3, r: f64, rolled: f64) {
    if r < 0.05 {
        return;
    }
    let place = Place::facing(at, rolled);
    let mut t = Tool::new(place);
    t.dot((0.0, 0.0), r, YARN);
    fx.tool(t);
    for (j, (col, turn_)) in [(YARN_DEEP, 0.0), (YARN_LIT, 1.1), (YARN_DEEP, 2.2)]
        .into_iter()
        .enumerate()
    {
        for i in 0..3 {
            let x = 0.32 * (f64::from(i) - 1.0) + 0.05 * j as f64;
            let half = (0.86 - x * x).max(0.02).sqrt();
            let pts: Vec<(P, f64)> = (0..=6)
                .map(|k| {
                    let u = f64::from(k) / 6.0 * 2.0 - 1.0;
                    let q = (half * u, x + 0.2 * (1.0 - u * u));
                    let (c, s) = (cos(turn_), sin(turn_));
                    (
                        place.point((r * (q.0 * c - q.1 * s) * 0.94, r * (q.0 * s + q.1 * c) * 0.94)),
                        0.04 * r,
                    )
                })
                .collect();
            fx.band(at.2, pts, col, 0.0, false, 1.0);
        }
    }
}

/// Whoever it has struck is wound in blue: a loop as the yarn goes by, and three, tight, from the slam on.
fn tied(fx: &mut Fx, s: &Strike, tight: f64) {
    let off_ = eio(s.on(3.3, 3.9));
    for (i, b) in s
        .blows
        .iter()
        .enumerate()
        .filter(|(_, b)| b.landed() && !b.popped && !b.shielded)
    {
        let pull = if tight >= 0.0 { eo(seg(tight, 0.0, 0.08)) } else { 0.0 };
        let first = eo(seg(b.age, 0.02, 0.16));
        if off_ < 1.0 {
            for j in 0..3 {
                let on = if j == 1 { first } else { pull };
                if on < 0.05 {
                    continue;
                }
                let slope = [0.5, -0.12, -0.6][j] + 0.2 * rnd2(s.seed, 30 + (3 * i + j) as u64);
                let y: f64 = [-0.34, 0.12, 0.42][j];
                let half = (1.0 - y * y).max(0.1).sqrt() * (1.12 - 0.06 * pull);
                let pts: Vec<(P, f64)> = (0..=10)
                    .map(|k| {
                        let u = (f64::from(k) / 10.0 * 2.0 - 1.0) * on;
                        let q = off(b.at, slope, half * u, y + (0.32 - 0.1 * pull) * (1.0 - u * u));
                        (q, 0.085 * (1.0 - off_))
                    })
                    .collect();
                fx.band(MID, pts, YARN, 0.0, true, 1.0);
            }
        }
        if tight >= 0.0 {
            let wriggle = 0.05 * sin(38.0 * s.now + i as f64) * (1.0 - s.on(3.0, 3.4)) * eio(seg(tight, 0.2, 0.5));
            fx.pose(
                b.ball,
                Pose {
                    off: (wriggle, 0.0),
                    squash: -0.22 * fade(tight, 0.35) - 0.08 * (1.0 - off_),
                    way: 0.0,
                    roll: 60.0 * wriggle,
                    ..Pose::REST
                },
            );
        }
    }
}

/// The big cat's face, its middle at `c`: `look` is where its eyes are turned (-1 to 1 each way), `wide` how wide its
/// pupils are, `open` how far its eyes are open.
fn big_cat(fx: &mut Fx, c: P, look: P, wide: f64, open: f64) {
    let half = [
        (0.0, -3.0),
        (1.3, -2.9),
        (3.35, -4.5),
        (3.8, -1.7),
        (4.3, 0.1),
        (4.95, 0.75),
        (4.25, 0.95),
        (4.6, 1.75),
        (3.7, 1.9),
        (2.7, 2.75),
        (0.0, 3.3),
    ];
    let mut face: Vec<P> = half.iter().map(|p| (c.0 + p.0, c.1 + p.1)).collect();
    face.extend(half[1..10].iter().rev().map(|p| (c.0 - p.0, c.1 + p.1)));
    // its shoulders behind it
    let back = [
        (-3.2, 1.0),
        (-6.2, 3.4),
        (-7.4, 12.0),
        (7.4, 12.0),
        (6.2, 3.4),
        (3.2, 1.0),
    ];
    fur(fx, 0.5, &back.map(|p| (c.0 + p.0, c.1 + p.1)), 0.14);
    fur(fx, 0.62, &face, 0.16);
    let h = 0.66;
    let place = Place::page(h);
    let at = |x: f64, y: f64| (c.0 + x, c.1 + y);
    let mut t = Tool::new(place);
    for x in [-1.0, 1.0] {
        t.slab(
            &[at(3.1 * x, -3.7), at(3.3 * x, -1.95), at(1.75 * x, -2.7)],
            hex(0x8d5a70),
        )
        .flat();
        if open > 0.1 {
            // (an eye: bright, its lid straight over it)
            t.oval(at(1.85 * x, -0.15), 1.22, 1.12 * open, hex(0x0c0a10)).flat();
            t.oval(at(1.85 * x, -0.15), 1.08, 0.98 * open, hex(0xe0a31c)).flat();
            t.oval(at(1.85 * x, 0.12), 0.88, 0.68 * open, EYES).flat();
            let p = at(
                1.85 * x + 0.42 * look.0.clamp(-1.0, 1.0),
                -0.12 + 0.3 * look.1.clamp(-1.0, 1.0) * open,
            );
            t.oval(p, lerp(0.17, 0.76, wide), 0.82 * open, hex(0x0c0a10)).flat();
            t.oval((p.0 - 0.3, p.1 - 0.34 * open), 0.21, 0.19 * open, WHITE).flat();
        }
    }
    t.slab(&[at(-0.42, 1.05), at(0.42, 1.05), at(0.0, 1.5)], PADS);
    fx.tool(t);
    let line = |pts: &[P], w: f64| -> Vec<(P, f64)> { pts.iter().map(|&p| (at(p.0, p.1), w)).collect() };
    fx.band(
        h,
        line(&[(0.0, 1.5), (0.0, 1.85), (-0.55, 2.2), (-1.1, 2.0)], 0.06),
        EDGE,
        0.0,
        false,
        1.0,
    );
    fx.band(
        h,
        line(&[(0.0, 1.85), (0.55, 2.2), (1.1, 2.0)], 0.06),
        EDGE,
        0.0,
        false,
        1.0,
    );
    for x in [-1.0, 1.0] {
        if open <= 0.1 {
            fx.band(
                h,
                line(&[(0.85 * x, -0.1), (1.85 * x, 0.2), (2.85 * x, -0.2)], 0.09),
                LAVENDER,
                0.2,
                false,
                1.0,
            );
        }
        for (y, to, dy) in [(1.25, 6.4, 0.5), (1.55, 6.6, 1.4), (1.85, 6.0, 2.4)] {
            let mid = 0.55 * (1.4 + to);
            fx.band(
                h + 0.04,
                line(&[(1.4 * x, y), (mid * x, 0.5 * (y + dy) - 0.25), (to * x, dy)], 0.045),
                hex(0xd8d2ea),
                0.0,
                false,
                0.95,
            );
        }
    }
    if open > 0.4 {
        for x in [-1.85, 1.85] {
            fx.glow(up(at(x, -0.1), h), 2.0, EYES, 0.2 * open);
        }
    }
}

/// What it leaves: the yarn, slack on the page from place to place, with its loose end, and one paw's print.
fn slack(fx: &mut Fx, s: &Strike) {
    let marks: Vec<P> = s.marks.iter().filter(|m| m.age >= 0.0).map(|m| m.at).collect();
    if s.b < 3.4 && s.since(0.0) < 3.4 * s.beat {
        return;
    }
    let Some(&last) = marks.last() else { return };
    let mut line: Vec<P> = Vec::new();
    let begin = (marks[0].0 - 3.4 * s.dir(), marks[0].1 + 0.7);
    let mut stops = vec![begin];
    stops.extend(&marks);
    stops.push((last.0 - 2.2 * s.dir(), last.1 + 1.6));
    for w in stops.windows(2) {
        let an = angle(w[0], w[1]);
        for i in 0..12 {
            let u = f64::from(i) / 12.0;
            let side = 0.5 * sin(TAU * u * 1.5) * bump(u).max(0.25);
            line.push(off(along(w[0], w[1], u), an, 0.0, side));
        }
    }
    let mut pen = fx.paper();
    pen.stroke(&line, 0.2, 0.2, YARN_DEEP, 0.9)
        .stroke(&line, 0.12, 0.12, YARN, 1.0);
    for (i, m) in marks.iter().enumerate() {
        let r = 1.35 + 0.12 * rnd2(s.seed, 90 + i as u64);
        pen.arc(*m, r, 0.2, 0.4 + i as f64, 5.6 + i as f64, YARN_DEEP, 0.9).arc(
            *m,
            r,
            0.12,
            0.4 + i as f64,
            5.6 + i as f64,
            YARN,
            1.0,
        );
    }
}
