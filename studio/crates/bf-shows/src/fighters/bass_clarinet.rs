//! BASS CLARINET's show ([`Show`]): the four attacks of its kit as Bar Fight's page draws them. So low a voice comes out
//! of the deep, and so does all that it throws: under the page there is sea.
//!
//! - Ordinary, Endpin anchor (straight, sticky), from its Boxing: a ship's anchor on its chain is swung round, ploughs
//!   through the paper and hooks the ball from behind; then heave, ho, heave, until a piece of the glass comes home
//!   with it.
//! - LV2, SLAP TONGUE (giant), new: a wet flatfish as long as two balls (the sort is called a tongue) jumps out of the
//!   page and slaps the ball round with its tail; it falls on its belly, leaves its print in ink, and dives.
//! - LV3, MULTIPHONICS (2 shots), new: a submarine under the paper. A periscope, bent like the instrument's own neck,
//!   comes up with an eye in it and looks round; two torpedoes; and it comes up again to see what they did.
//! - LOW, LIGHTS OUT (trick), its Boxing's dark: it pulls the lamp's cord. In the dark a friendly little light floats
//!   over, the ball leans toward it, and behind the light are the teeth of an anglerfish as big as a room.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix,
    thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(anchor).hit(DEEP),
    lv2: Act::new(slap).marks(printed).hit(Hit { star: 0.0, ..DEEP }),
    lv3: Act::new(torpedoes).marks(course).hit(DEEP),
    low: Act::new(lights_out).marks(bitten).hit(COLD),
    wears: Some(hooked),
};

/// The light of what it does: the sea with the sun on it.
const SEA: Col = hex(0x7cc4ff);
const DEEP: Hit = Hit::FULL.in_col(SEA);
/// In the dark a bite needs less light.
const COLD: Hit = Hit {
    light: 0.5,
    star: 0.0,
    ..DEEP
};
const STEEL: Col = hex(0x7f8db4);
const LINKS: Col = hex(0xb4bed6);
const FOAM: Col = hex(0xe9f6ff);

/// What a shot's blow is, by the time it lands.
fn blow<'a>(s: &'a Strike, shot: &Shot) -> Option<&'a bf_picture::page::strike::Blow> {
    s.blows.iter().find(|b| (b.age - shot.age).abs() < 0.05)
}

/// Rings in the paper, as round a thing that comes up out of water or goes down in it.
fn plop(fx: &mut Fx, at: P, r: f64, age: f64, seed: u64) {
    if !(0.0..0.9).contains(&age) {
        return;
    }
    let u = age / 0.9;
    fx.ripple(at, r * (0.4 + 2.2 * u), 0.55 * r.max(0.8), 2.5, 0.3 * (1.0 - u));
    for i in 0..2 {
        let v = seg(u, 0.12 * f64::from(i), 0.75 + 0.12 * f64::from(i));
        if v > 0.0 && v < 1.0 {
            let mut pen = fx.paper();
            pen.ring(at, r * (0.5 + 1.5 * v), 0.13, hex(0x5a7fae), 0.55 * (1.0 - v));
            pen.ring(at, r * (0.5 + 1.5 * v) - 0.09, 0.09, FOAM, 0.9 * (1.0 - v));
        }
    }
    fx.splash(up(at, 0.3), None, age, 0.55, 9, 4.2 * r.sqrt(), hex(0x9fd4ff), seed);
}

/// The shooter feels what it does: it hops on the beats `on` and turns with `roll`.
fn at_work(fx: &mut Fx, s: &Strike, on: &[f64], lean: P, roll: f64) {
    let hop: f64 = on.iter().map(|&b| bump(s.on(b, b + 0.4))).sum();
    fx.pose(
        s.who,
        Pose {
            off: (lean.0, lean.1 - 0.16 * hop),
            squash: -0.09 * hop,
            way: PI / 2.0,
            roll,
            ..Pose::REST
        },
    );
}

// ---- the anchor

/// How big the anchor is: its arms have to go round a ball.
const ANCHOR: f64 = 1.36;
/// Where a hooked ball's middle lies in it.
const HOOK: f64 = 0.82 * ANCHOR - 1.02;
/// How far out it is swung: at first, and as it lets go.
const SWING: (f64, f64) = (2.8, 3.95);

fn anchor(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let to = angle(s.me, touch);
    let hit = blow(s, shot).filter(|b| b.landed());
    // it holds on to what stays there to be held
    let holds = shot.on == On::Ball && hit.is_none_or(|b| !b.popped && !b.shielded);
    let ball = lands_by(s, shot);
    let stop = polar(touch, way, -1.07 * ANCHOR);
    let hook = polar(ball, way, -HOOK);
    let first = (to + PI / 2.0, polar(s.me, to + PI / 2.0, SWING.0));
    let leaves = polar(s.me, to - PI / 2.0, SWING.1);
    let line = curve(leaves, off(leaves, to, 0.3 * dist(leaves, stop), 0.0), stop, 20);
    // it pulls on these beats, harder each time, and on the last the piece comes out
    let heave = |b0: f64, k: f64| k * eo(s.on(b0, b0 + 0.16)) * (1.0 - eio(s.on(b0 + 0.3, b0 + 0.85)));
    let pull = if holds {
        heave(1.0, 0.42) + heave(2.0, 0.62) + heave(3.0, 0.9)
    } else {
        0.0
    };
    let (at, turned, taut) = if s.b < -3.0 {
        // it falls out of the air, and the page jumps
        let u = ei(s.on(-4.0, -3.72));
        (
            up(first.1, 6.0 * (1.0 - u) + 0.4 * bump(s.on(-3.72, -3.4))),
            first.0 + 0.5,
            0.0,
        )
    } else if s.b < -1.0 {
        // round and round
        let u = s.on(-3.0, -1.0);
        let go = 0.3 * u + 0.7 * u * u;
        let phi = to - PI / 2.0 - 1.5 * TAU * (1.0 - go);
        let lead = lerp(0.5, 0.0, eo(seg(u, 0.0, 0.25)));
        let h = 0.35 + 1.5 * eio(seg(u, 0.1, 0.6));
        let out = lerp(SWING.0, SWING.1, eio(seg(u, 0.05, 0.7)));
        (up(polar(s.me, phi, out), h), phi + lead, eo(seg(u, 0.0, 0.1)))
    } else if s.b < 0.0 {
        let u = s.on(-1.0, 0.0);
        let u = 0.75 * u + 0.25 * u * u;
        let (p, _) = along_path(&line, u);
        let h = 1.85 * (1.0 - eio(seg(u, 0.0, 0.3)));
        (
            up(p, h),
            turn(to - PI / 2.0, way, eo(seg(u, 0.0, 0.45))) + 0.07 * sin(26.0 * u),
            0.25,
        )
    } else if holds {
        // over him, and round him from behind
        let u = s.on(0.12, 0.55);
        let p = along(stop, hook, eio(u));
        let p = polar(p, way, -pull);
        let out = seg(s.b, 4.0, 4.5);
        let p = along(p, s.me, ei(out));
        let h = if out > 0.0 {
            MID + 1.5 * bump(out)
        } else {
            2.4 * bump(u) + 0.06
        };
        (
            up(p, h),
            way + 0.5 * bump(u) + 6.0 * out,
            (2.4 * pull).min(1.0).max(seg(s.b, 3.9, 4.0)),
        )
    } else {
        // nothing to hold: it lies there, and is dragged home
        let u = s.on(1.0, 2.6);
        let p = along(polar(stop, way, 0.3 * eo(s.on(0.0, 0.4))), polar(s.me, to, 2.2), eio(u));
        (
            up(p, 0.1 + 0.8 * bump(s.on(0.1, 0.6))),
            way + 0.35 * eo(s.on(0.1, 0.6)),
            eo(s.on(0.9, 1.0)),
        )
    };
    let put_away = if holds {
        1.0 - s.on(4.35, 4.5)
    } else {
        1.0 - s.on(2.6, 2.9)
    };
    // ---- the furrow
    if s.b > -0.72 && s.b < 3.4 {
        let u = s.on(-1.0, 0.0);
        let u = 0.75 * u + 0.25 * u * u;
        let heal = 1.0 - s.on(1.6, 3.2);
        let n = 16;
        let cut: Vec<P> = (0..=n)
            .map(|i| lerp(0.27, 1.0, f64::from(i) / f64::from(n)))
            .take_while(|v| *v <= u)
            .map(|v| polar(along_path(&line, v).0, way, 0.9 * ANCHOR))
            .collect();
        furrow(fx, &cut, heal, s.seed);
        if s.b < 0.0 && cut.len() > 1 {
            let p = cut[cut.len() - 1];
            fx.ridge(
                &[off(p, way, 0.5, -0.8), off(p, way, 0.75, 0.0), off(p, way, 0.5, 0.8)],
                0.55,
                0.7,
            );
            for i in 0..3u64 {
                let age = s.since(-0.68 + 0.2 * i as f64);
                let v = 0.3 + 0.2 * i as f64;
                fx.chips(
                    up(polar(along_path(&line, v).0, way, 0.9), 0.3),
                    Some(way + PI),
                    age,
                    0.5,
                    7,
                    6.0,
                    hex(0xf0ddb8),
                    s.seed + 40 + i,
                );
            }
        }
    }
    if s.b < -3.0 {
        thud(fx, first.1, 1.5, s.since(-3.72), s.seed);
        fx.press(&blob_of_anchor(first.1, first.0 + 0.5), 0.8 * (1.0 - s.on(-3.4, -3.0)));
    }
    if holds && s.b > 0.5 {
        thud(fx, hook, 1.2, s.since(0.55), s.seed + 3);
    }
    if put_away <= 0.0 {
        return;
    }
    // ---- the chain, from the rim it comes out of to the anchor's ring
    let eye = polar((at.0, at.1), turned, -1.3 * ANCHOR);
    let toward = angle(s.me, eye);
    let hole = polar(s.me, toward, 0.93);
    let long = dist(hole, eye);
    let slack = (1.0 - taut) * (0.16 * long).min(0.95);
    let quiver = if pull > 0.05 { 0.05 * sin(90.0 * s.now) } else { 0.0 };
    let laid: Vec<P> = (0..=28)
        .map(|i| {
            let v = f64::from(i) / 28.0;
            off(
                along(hole, eye, v),
                toward,
                0.0,
                (slack * sin(v * TAU) + quiver * sin(v * PI * 3.0)) * bump(v).sqrt(),
            )
        })
        .collect();
    let h = if at.2 >= MID && s.b < 0.0 { 0.9 } else { LOW - 0.1 };
    if s.b > -3.55 {
        let shown = if s.b < -3.0 { eo(s.on(-3.55, -3.05)) } else { 1.0 };
        chain(fx, h, &laid, shown);
    }
    if pull > 0.3 {
        // the page smokes along it as it goes tight
        for (i, b0) in [1.0, 2.0, 3.0].into_iter().enumerate() {
            let u = s.on(b0, b0 + 0.5);
            if u > 0.0 && u < 1.0 {
                for j in 1..5u64 {
                    let v = j as f64 / 5.0;
                    fx.dust(along(hole, eye, v), 0.55, u, s.seed + 10 * i as u64 + j);
                }
            }
        }
    }
    draw_anchor(fx, at, turned, put_away);
    // ---- who is hit, and who pulls
    if let Some(b) = hit.filter(|_| holds) {
        let out = fade(s.since(4.0), 0.3);
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), way, -pull),
                squash: -0.22 * pull.min(0.6),
                way,
                roll: 14.0 * ring(s.since(0.55), 3.0, 0.5) + 10.0 * pull * cos(way).signum(),
                size: 1.0 + 0.08 * out,
                ..Pose::REST
            },
        );
    }
    let tug = if s.b < -1.0 && s.b > -3.0 {
        // it leans out against what it swings
        let phi = angle(s.me, (at.0, at.1));
        polar((0.0, 0.0), phi, -0.26 * eo(s.on(-3.0, -2.6)))
    } else {
        let back = if holds { pull } else { bump(s.on(0.9, 1.6)) * 0.5 };
        polar((0.0, 0.0), to, 0.35 * bump(s.on(-1.0, -0.6)) - 0.55 * back)
    };
    let spun = if s.b < -1.0 && s.b > -3.0 {
        let u = s.on(-3.0, -1.0);
        540.0 * (0.3 * u + 0.7 * u * u)
    } else {
        0.0
    };
    at_work(fx, s, &[-3.72, 4.42], tug, spun);
}

/// The middle of what a shot lands on: the ball it hits, or whatever stopped it on its way.
fn lands_by(s: &Strike, shot: &Shot) -> P {
    if let Some(b) = blow(s, shot) {
        return b.at;
    }
    let (touch, way) = shot.at(1.0);
    match shot.on {
        On::Ball | On::Dome => s.aim.unwrap_or(touch),
        On::Note | On::Page => polar(touch, way, 0.7),
    }
}

/// The print an anchor falling flat leaves for a moment.
fn blob_of_anchor(at: P, way: f64) -> Vec<P> {
    [
        (-1.3, 0.2),
        (0.0, 1.35),
        (1.0, 0.9),
        (1.2, 0.0),
        (1.0, -0.9),
        (0.0, -1.35),
        (-1.3, -0.2),
    ]
    .map(|(x, y)| off(at, way, x * ANCHOR, y * ANCHOR))
    .to_vec()
}

/// A furrow torn through the paper along `cut`: dark in its middle, both lips curled up pale; `a` of it is still open.
fn furrow(fx: &mut Fx, cut: &[P], a: f64, seed: u64) {
    if cut.len() < 2 || a <= 0.0 {
        return;
    }
    let n = cut.len();
    let edge = |side: f64, out: f64| -> Vec<P> {
        (0..n)
            .map(|i| {
                let p = cut[i];
                let way = angle(cut[i.saturating_sub(1)], cut[(i + 1).min(n - 1)]);
                let ends = if i == 0 { 0.1 } else { 1.0 };
                let w = (0.2 + 0.09 * rnd(seed, 70 + i as u64) + out) * a.sqrt() * ends;
                off(p, way, 0.0, side * w)
            })
            .collect()
    };
    let mut hole = edge(-1.0, 0.0);
    hole.extend(edge(1.0, 0.0).into_iter().rev());
    fx.paper().poly(&hole, hex(0x4a3020), 0.85 * a.sqrt());
    for side in [-1.0, 1.0] {
        let lip = edge(side, 0.1);
        let mut pen = fx.paper();
        pen.stroke(&lip, 0.22, 0.3, hex(0x8a6a48), 0.6 * a);
        pen.stroke(&edge(side, 0.07), 0.14, 0.2, hex(0xfff6e0), 0.95 * a);
    }
}

/// The anchor lying along `way`, its crown foremost.
fn draw_anchor(fx: &mut Fx, at: P3, way: f64, size: f64) {
    let k = ANCHOR * size;
    let place = Place::along(at, way).scaled(k, k);
    let mut t = Tool::new(place);
    t.rod((-0.84, -0.6), (-0.84, 0.6), 0.09 * k, hex(0x9a7a56))
        .dot((-0.84, -0.62), 0.14 * k, LINKS)
        .dot((-0.84, 0.62), 0.14 * k, LINKS)
        .taper(&[(-1.05, 0.0), (0.95, 0.0)], 0.1 * k, 0.16 * k, STEEL)
        .metal();
    let arc = |r: f64, x: f64, i: i32| {
        let a = f64::from(i) * 0.14;
        (x + r * cos(a), r * sin(a))
    };
    let mut arms: Vec<P> = (-10..=10).map(|i| arc(1.1, -0.05, i)).collect();
    arms.extend((-10..=10).rev().map(|i| arc(0.95, -0.13, i)));
    t.slab(&arms, STEEL).metal();
    for y in [-1.0, 1.0] {
        t.slab(
            &[(-0.32, 1.2 * y), (0.02, 1.36 * y), (0.42, 1.12 * y), (0.02, 0.72 * y)],
            STEEL,
        )
        .metal();
    }
    t.slab(&[(0.86, 0.26), (1.24, 0.0), (0.86, -0.26), (0.7, 0.0)], LINKS)
        .metal();
    fx.tool(t);
    let ring: Vec<(P, f64)> = (0..=12)
        .map(|i| {
            let a = f64::from(i) * TAU / 12.0;
            (place.point((-1.22 + 0.19 * cos(a), 0.19 * sin(a))), 0.055 * k)
        })
        .collect();
    fx.band(at.2, ring, LINKS, 0.2, true, 1.0);
}

/// A chain lying along `line`: its links flat and on edge by turns, paid out from the line's start; `shown` of it.
fn chain(fx: &mut Fx, h: f64, line: &[P], shown: f64) {
    const LINK: f64 = 0.4;
    let long: f64 = line.windows(2).map(|q| dist(q[0], q[1])).sum();
    let n = (long * shown / LINK).ceil() as u32;
    for i in (0..n).rev() {
        let d = if shown < 1.0 {
            long * shown - LINK * (f64::from(i) + 0.5)
        } else {
            long - LINK * (f64::from(i) + 0.5)
        };
        if d < 0.0 {
            continue;
        }
        let (p, way) = along_path(line, d / long);
        if i % 2 == 0 {
            fx.band(
                h,
                vec![(polar(p, way, -0.2), 0.085), (polar(p, way, 0.2), 0.085)],
                LINKS,
                0.3,
                true,
                1.0,
            );
        } else {
            let link: Vec<(P, f64)> = (0..=10)
                .map(|j| {
                    let a = f64::from(j) * TAU / 10.0;
                    (off(p, way, 0.29 * cos(a), 0.17 * sin(a)), 0.058)
                })
                .collect();
            fx.band(h, link, LINKS, 0.0, true, 1.0);
        }
    }
}

/// While its hook is in a ball: the ball aches where it holds, and at the last pull a piece of its glass goes.
fn hooked(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    if let Some(age) = w.ended {
        if w.blow.is_some() || w.b > 3.5 {
            let toward = if w.at.0 > 12.9 { PI } else { 0.0 };
            fx.chips(up(w.at, MID), Some(toward), age, 0.7, 12, 8.0, FOAM, w.seed);
            fx.cracks(w.at, 1.6, 6, seg(age, 0.0, 0.1), fade(age, 0.6), w.seed);
        }
        return;
    }
    // lines of ache that beat with every pull
    for b0 in [1.0, 2.0, 3.0] {
        let u = seg(w.b, b0, b0 + 0.4);
        if u > 0.0 && u < 1.0 {
            for i in 0..5 {
                let an = -PI * (0.1 + 0.2 * f64::from(i));
                let p = polar(w.at, an, 1.35 + 0.5 * eo(u));
                fx.band(
                    HIGH,
                    vec![
                        (p, 0.02),
                        (polar(p, an, 0.25), 0.07 * (1.0 - u)),
                        (polar(p, an, 0.55), 0.01),
                    ],
                    WHITE,
                    0.0,
                    true,
                    1.0,
                );
            }
        }
    }
}

// ---- SLAP TONGUE: a flatfish, wet, in the face

/// How big the fish is: from its nose to its tail's end it is 4.2 times that long.
const FISH: f64 = 1.12;
const BACK: Col = hex(0x4c6a9e);
const FINS: Col = hex(0x9dbde0);
const SPOTS: Col = hex(0xff9340);
const BELLY: Col = hex(0xf6efe2);

/// How a flatfish lies.
#[derive(Clone, Copy)]
struct Fish {
    /// It bends into a C (its nose and its tail to its right).
    bend: f64,
    /// How far it has turned over about its length: 0 its back up, 1 its white belly.
    over: f64,
    /// Where its eyes look, seen from it, and how open they are.
    look: P,
    open: f64,
    gape: f64,
}

const LIES: Fish = Fish {
    bend: 0.0,
    over: 0.0,
    look: (0.4, 0.0),
    open: 1.0,
    gape: 0.0,
};

/// A flatfish as one sees it from above, its middle at `at` and its nose along `way`.
fn fish(fx: &mut Fx, at: P3, way: f64, k: f64, f: Fish, wave: f64) {
    if k < 0.05 {
        return;
    }
    let k = k * FISH;
    let turned = cos(PI * f.over);
    let thin = turned.abs().max(0.12);
    let belly = turned < 0.0;
    let place = Place::along(at, way).scaled(k, k);
    // its backbone, and a point `y` out from it
    let bone = |x: f64| f.bend * 0.3 * (x + 0.1) * (x + 0.1) + 0.07 * sin(2.2 * x - wave);
    let from = |x: f64, y: f64| {
        let slope = f.bend * 0.6 * (x + 0.1) + 0.15 * cos(2.2 * x - wave);
        let len = (1.0 + slope * slope).sqrt();
        (x - slope / len * y * thin, bone(x) + y / len * thin)
    };
    let wide = |x: f64| {
        let u = (x - 0.15) / 1.62;
        0.86 * (1.0 - u * u).max(0.0).powf(0.62) + 0.13
    };
    let skin = if belly { BELLY } else { BACK };
    let mut t = Tool::new(place);
    // the tail
    t.slab(
        &[
            from(-1.35, 0.15),
            from(-1.75, 0.34),
            from(-2.38, 0.74),
            from(-2.5, 0.3),
            from(-2.36, 0.0),
            from(-2.5, -0.3),
            from(-2.38, -0.74),
            from(-1.75, -0.34),
            from(-1.35, -0.15),
        ],
        FINS,
    );
    // the fringe of its fins, all round
    let mut fringe = Vec::new();
    for side in [1.0, -1.0] {
        let row = (0..=22).map(|i| {
            let x = 1.25 - 2.75 * f64::from(i) / 22.0;
            let tooth = if i % 2 == 0 { 0.3 } else { 0.17 };
            let ends = sin(PI * f64::from(i) / 22.0).max(0.0).sqrt();
            from(x, side * (wide(x) + (tooth + 0.04 * sin(3.0 * x + 2.0 * wave)) * ends))
        });
        if side > 0.0 {
            fringe.extend(row);
        } else {
            fringe.extend(row.collect::<Vec<P>>().into_iter().rev());
        }
    }
    t.slab(&fringe, FINS);
    // its body
    let mut body: Vec<P> = (0..=24)
        .map(|i| {
            let x = 1.76 - 3.3 * f64::from(i) / 24.0;
            from(x, wide(x) - if i == 0 { 0.1 } else { 0.0 })
        })
        .collect();
    body.extend((0..=24).rev().map(|i| {
        let x = 1.76 - 3.3 * f64::from(i) / 24.0;
        from(x, -wide(x) + if i == 0 { 0.1 } else { 0.0 })
    }));
    t.slab(&body, skin);
    // (painted flat inside its lit edge, so that its spots lie on it as on skin)
    let inner: Vec<P> = body
        .iter()
        .map(|&(x, y)| (0.06 + 0.93 * (x - 0.06), 0.9 * y + 0.035))
        .collect();
    t.slab(&inner, mix(skin, INK, if belly { 0.05 } else { 0.12 })).flat();
    if thin > 0.3 {
        if !belly {
            for (x, y, r) in [
                (0.35, 0.45, 0.13),
                (0.1, -0.42, 0.15),
                (-0.35, 0.3, 0.14),
                (-0.75, -0.2, 0.12),
                (-0.45, -0.6, 0.1),
                (0.62, -0.62, 0.09),
                (-0.95, 0.24, 0.09),
                (-0.1, 0.72, 0.09),
            ] {
                t.oval(from(x, y), r + 0.045, (r + 0.045) * thin, hex(0x35507f)).flat();
                t.oval(from(x, y), r, r * thin, SPOTS).flat();
            }
        }
        // the fin behind its cheek
        t.slab(
            &[from(0.72, 0.1), from(0.3, 0.26), from(0.22, 0.06), from(0.3, -0.12)],
            if belly { hex(0xd9cfc0) } else { FINS },
        )
        .flat();
        // its mouth, crooked
        let m = 0.05 + 0.13 * f.gape;
        t.oval(from(1.62, 0.3), 0.21 + 0.04 * f.gape, m + 0.09, FINS);
        t.oval(from(1.64, 0.3), 0.13 + 0.03 * f.gape, m, hex(0x5a2436)).flat();
    }
    // both its eyes, on the one side of its head
    if !belly && thin > 0.3 {
        for (x, y) in [(1.12, -0.34), (1.24, 0.1)] {
            let c = from(x, y);
            t.oval(c, 0.29, 0.29 * thin, hex(0x35507f));
            t.oval(
                c,
                0.23,
                0.23 * thin * f.open.max(0.12),
                if f.open < 0.2 { hex(0x35507f) } else { WHITE },
            )
            .flat();
            if f.open > 0.2 {
                t.oval(
                    (c.0 + 0.09 * f.look.0, c.1 + 0.09 * f.look.1 * thin),
                    0.115,
                    0.115 * thin,
                    hex(0x14121c),
                )
                .flat();
            }
        }
    }
    fx.tool(t);
}

fn slap(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let to = angle(s.me, touch);
    let side = if sin(to) > 0.25 { -1.0 } else { 1.0 };
    let hit = blow(s, shot).filter(|b| b.landed());
    let ball = lands_by(s, shot);
    let long = dist(s.me, touch);
    // where it lies before, where its tail meets him, where it falls after
    let lies = off(s.me, to, 3.3_f64.min(0.5 * long).max(2.6), 0.5 * side);
    let meets = polar(touch, way, -2.42 * FISH);
    let falls = falls(s, shot);
    // its nose looks at him till it goes; it comes with its tail foremost
    let nose = to;
    let wave = 5.0 * s.now;
    let look_at = |p: P, from: P, way: f64| {
        let a = angle(from, p) - way;
        (cos(a), sin(a))
    };
    // ---- the page it comes out of
    plop(fx, lies, 1.5, s.since(-3.9), s.seed);
    plop(fx, lies, 1.7, s.since(-3.0), s.seed + 1);
    plop(fx, lies, 1.0, s.since(-2.0), s.seed + 2);
    plop(fx, lies, 1.2, s.since(-0.98), s.seed + 3);
    plop(fx, falls.0, 1.9, s.since(1.0), s.seed + 4);
    plop(fx, falls.0, 1.0, s.since(1.75), s.seed + 5);
    plop(fx, falls.0, 1.0, s.since(2.25), s.seed + 6);
    plop(fx, polar(falls.0, falls.1, 1.2), 1.5, s.since(3.2), s.seed + 7);
    if s.b < -3.9 {
        // a shadow under the paper first
        let u = s.on(-4.0, -3.9);
        fx.stain().oval(lies, 1.9 * u, 0.9 * u, to, hex(0x34507c), 0.5);
    } else if s.b < -3.0 {
        // out it jumps, over on its back and round, and flat down on the one of the next beat
        let u = s.on(-3.9, -3.0);
        let h = 3.4 * bump(u);
        let f = Fish {
            bend: 0.9 * sin(u * TAU),
            over: 2.0 * eio(seg(u, 0.15, 0.8)),
            ..LIES
        };
        fish(
            fx,
            up((lies.0, lies.1 - 0.9 * bump(u)), 0.25 + h),
            nose,
            pop(seg(u, 0.0, 0.3)),
            f,
            wave,
        );
        fx.splash(
            up(lies, 0.5 + h),
            None,
            s.since(-3.75),
            0.5,
            7,
            3.5,
            hex(0x9fd4ff),
            s.seed + 9,
        );
    } else if s.b < -1.0 {
        // it lies and looks at us; it looks at him; flop; and it draws itself together
        let flop = bump(s.on(-2.0, -1.6));
        let ready = eio(s.on(-1.5, -1.08));
        let sees = eio(s.on(-2.25, -2.1));
        let him = look_at(touch, lies, nose);
        let us = (0.0, 0.25);
        let f = Fish {
            bend: 0.5 * fade(s.since(-3.0), 0.25) - 0.9 * flop + 1.25 * ready,
            open: if (-2.6..-2.48).contains(&s.b) || (-3.0..-2.9).contains(&s.b) {
                0.0
            } else {
                1.0
            },
            look: along(us, him, sees),
            gape: bump(s.on(-2.9, -2.6)) + bump(s.on(-2.45, -2.2)),
            ..LIES
        };
        let p = polar(lies, nose, -0.45 * ready);
        fish(
            fx,
            up(p, 0.25 + 0.9 * flop),
            nose - 0.35 * flop + 0.05 * ready * sin(70.0 * s.now),
            1.0,
            f,
            wave * 0.6,
        );
    } else if s.b < 0.0 {
        // through the air, spinning, and its tail comes round
        let u = s.on(-1.0, 0.0);
        let p = along(polar(lies, nose, -0.45), meets, 0.85 * u + 0.15 * u * u);
        let spins = eio(seg(u, 0.05, 0.72));
        let swing = ei(seg(u, 0.72, 1.0));
        let turned = nose + lerp(0.0, 1.0, spins) * (TAU + PI - 1.5) * side + 1.5 * side * swing;
        let end = way + PI;
        let turned = turn(turned, end, seg(u, 0.8, 1.0));
        let f = Fish {
            bend: -side * (0.8 * bump(seg(u, 0.0, 0.7)) + 1.0 * bump(seg(u, 0.62, 1.0))),
            ..LIES
        };
        fish(
            fx,
            up((p.0, p.1 - 1.3 * bump(u)), MID + 0.2 + 2.3 * bump(u)),
            turned,
            1.0,
            f,
            2.0 * wave,
        );
        // its tail's way through the air
        if u > 0.74 {
            let v = seg(u, 0.74, 1.0);
            let tail: Vec<(P, f64)> = (0..=8)
                .map(|i| {
                    let w = f64::from(i) / 8.0;
                    let a = way - side * 1.7 * (1.0 - v) - side * 1.1 * (1.0 - w);
                    (polar(p, a, 2.35 * FISH), 0.02 + 0.34 * w * w)
                })
                .collect();
            fx.band(MID + 0.1, tail, FOAM, 0.4, false, 0.55);
        }
    } else if s.b < 1.0 {
        // slap; it bounces off, over on its belly, and falls
        let u = s.on(0.14, 1.0);
        let p = along(meets, falls.0, eo(u) * 0.4 + 0.6 * u);
        let turned = turn(
            way + PI + 0.5 * side * eo(s.on(0.0, 0.3)),
            falls.1,
            eio(seg(u, 0.2, 1.0)),
        );
        let f = Fish {
            bend: side * (0.9 * fade(s.since(0.1), 0.25) + 0.7 * bump(u)),
            over: 2.0 * eio(seg(u, 0.25, 0.95)),
            open: 0.0,
            ..LIES
        };
        fish(
            fx,
            up((p.0, p.1 - 1.6 * bump(u)), lerp(MID + 0.2, 0.25, u) + 2.4 * bump(u)),
            turned,
            1.0,
            f,
            wave,
        );
    } else if s.b < 3.2 {
        // flat on the page: flop, flop; it looks at what it did; it looks at us
        let flop = bump(s.on(1.35, 1.75)) + bump(s.on(1.85, 2.25));
        let ready = eio(s.on(2.85, 3.2));
        let him = look_at(ball, falls.0, falls.1);
        let us = (0.0, 0.25);
        let f = Fish {
            bend: 0.6 * fade(s.since(1.0), 0.2) + side * 1.2 * flop - side * 0.8 * ready,
            open: if (2.62..2.72).contains(&s.b) || s.b < 1.12 {
                0.0
            } else {
                1.0
            },
            look: along(him, us, eio(s.on(2.4, 2.5))),
            gape: bump(s.on(2.3, 2.6)),
            ..LIES
        };
        fish(
            fx,
            up(falls.0, 0.25 + 0.8 * flop),
            falls.1 + 0.3 * side * flop,
            1.0,
            f,
            0.6 * wave,
        );
    } else if s.b < 3.75 {
        // and it dives, nose first
        let u = s.on(3.2, 3.75);
        let p = polar(falls.0, falls.1, 1.6 * u);
        let f = Fish {
            bend: -side * 0.8 * (1.0 - u) + 0.8 * sin(9.0 * u),
            ..LIES
        };
        fish(
            fx,
            up(p, 0.25 + 1.0 * bump(seg(u, 0.0, 0.5))),
            falls.1,
            1.0 - 0.85 * ei(u),
            f,
            2.0 * wave,
        );
    }
    // ---- the slap
    let age = s.since(0.0);
    if s.b >= 0.0 {
        fx.crown(
            up(polar(touch, way, 0.1), 0.5),
            3.0,
            seg(age, -0.05, 0.42),
            hex(0xa9dcff),
            s.seed,
        );
        fx.splash(up(touch, 1.4), Some(way), age, 0.8, 16, 9.0, hex(0x9fd4ff), s.seed + 21);
        if age < 0.3 {
            // lines round where it went off, on both sides of the tail
            for i in [-2.4, -1.5, 1.5, 2.4] {
                let an = way + PI + 0.62 * i;
                let p = polar(touch, an, 1.0 + 1.6 * eo(age / 0.3));
                fx.band(
                    HIGH,
                    vec![
                        (p, 0.03),
                        (polar(p, an, 0.35), 0.11 * fade(age, 0.3)),
                        (polar(p, an, 0.9), 0.02),
                    ],
                    WHITE,
                    0.0,
                    true,
                    1.0,
                );
            }
        }
    }
    if let Some(b) = hit.filter(|b| !b.popped && !b.shielded) {
        // round and round he goes, and the water flies off him
        let spin = eo(s.on(0.0, 2.2));
        fx.pose(
            b.ball,
            Pose {
                roll: -side * 1080.0 * spin * cos(way).signum(),
                squash: -0.26 * fade(b.age, 0.3) + 0.1 * ring(b.age, 4.0, 0.9),
                way: way + PI / 2.0,
                ..Pose::REST
            },
        );
        for i in 0..5u64 {
            let t0 = 0.1 + 0.09 * i as f64;
            let an = way + 1.3 * i as f64 * side;
            fx.splash(
                up(polar(b.at, an, 1.0), 1.4),
                Some(an + 1.0 * side),
                age - t0,
                0.45,
                3,
                6.0,
                hex(0x9fd4ff),
                s.seed + 50 + i,
            );
        }
        let dry = 1.0 - s.on(2.0, 3.6);
        if dry > 0.0 {
            fx.soak(
                b.at,
                1.55 * eo(seg(age, 0.0, 0.4)),
                hex(0xb9c4c4),
                0.5 * dry,
                s.seed + 2,
            );
        }
    }
    at_work(
        fx,
        s,
        &[-3.9, -3.0, -2.0, -1.0, 1.0],
        (0.0, 0.0),
        12.0 * bump(s.on(-1.0, -0.5)) * cos(to).signum(),
    );
}

/// Where the fish falls, and which way its nose lies then: before him, on the side where there is more page.
fn falls(s: &Strike, shot: &Shot) -> (P, f64) {
    let (touch, way) = shot.at(1.0);
    let free = |side: f64| {
        let p = off(touch, way, -2.4, 2.0 * side);
        let room = (p.1.min(s.page.1 - p.1) - 1.2).min(1.0);
        let near = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p)).fold(9.0, f64::min);
        room.min(0.4 * near)
    };
    let side = if free(1.0) >= free(-1.0) { 1.0 } else { -1.0 };
    let lies = if cos(way) >= 0.0 { 0.25 } else { PI - 0.25 };
    (off(touch, way, -2.4, 2.0 * side), lies)
}

/// Its print, as fishers make one of a good catch: ink, and every fin in it.
fn printed(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let age = s.since(1.0);
    if age < 0.0 {
        return;
    }
    let (at, way) = falls(s, shot);
    let k = FISH;
    let ink = hex(0x24386b);
    let a = 0.52;
    let to = |x: f64, y: f64| off(at, way, k * x, k * y);
    let wide = |x: f64| {
        let u = (x - 0.15) / 1.62;
        0.86 * (1.0 - u * u).max(0.0).powf(0.62) + 0.13
    };
    let mut body: Vec<P> = (0..=20)
        .map(|i| {
            let x = 1.76 - 3.3 * f64::from(i) / 20.0;
            to(x, wide(x))
        })
        .collect();
    body.extend((0..=20).rev().map(|i| {
        let x = 1.76 - 3.3 * f64::from(i) / 20.0;
        to(x, -wide(x))
    }));
    let mut pen = fx.paper();
    pen.poly(&body, ink, 0.3 * a);
    body.push(body[0]);
    pen.stroke(&body, 0.1, 0.1, ink, a);
    for side in [1.0, -1.0] {
        for i in 1..20 {
            let x = 1.25 - 2.75 * f64::from(i) / 20.0;
            let ends = sin(PI * f64::from(i) / 20.0).sqrt();
            pen.line(
                to(x, side * (wide(x) + 0.06)),
                to(x - 0.08, side * (wide(x) + 0.08 + 0.24 * ends)),
                0.055,
                ink,
                a,
            );
        }
    }
    for i in -3..=3 {
        let y = f64::from(i);
        pen.line(to(-1.5, 0.05 * y), to(-2.4, 0.22 * y), 0.06, ink, a);
    }
    // its bones, and its two eyes
    pen.line(to(1.0, 0.0), to(-1.5, 0.0), 0.06, ink, a);
    for i in 0..8 {
        let x = 0.75 - 0.27 * f64::from(i);
        for side in [1.0, -1.0] {
            pen.line(to(x, 0.0), to(x - 0.2, side * 0.72 * wide(x)), 0.045, ink, 0.8 * a);
        }
    }
    for (x, y) in [(1.12, -0.34), (1.24, 0.1)] {
        pen.disc(to(x, y), 0.24 * k, hex(0xf2e2c0), 0.8);
        pen.ring(to(x, y), 0.24 * k, 0.07, ink, a);
        pen.disc(to(x + 0.05, y), 0.1 * k, ink, a);
    }
}

// ---- MULTIPHONICS: two at once, from under the page

/// How big the periscope is.
const SCOPE: f64 = 1.25;
const NOSE: Col = hex(0xff8a2e);

/// Where the submarine lies as it looks, and the way the torpedo of `shot` runs from there to the ball.
fn run(s: &Strike, shot: &Shot) -> (P, Vec<P>) {
    let (touch, way) = shot.at(1.0);
    let to = angle(s.me, touch);
    let long = dist(s.me, touch);
    // its periscope stands three balls high: where it hides nobody
    let clear = |p: P| {
        s.foes
            .iter()
            .chain(&s.mates)
            .map(|b| {
                let y = b.at.1.clamp(p.1 - 3.2, p.1);
                dist(b.at, (p.0, y))
            })
            .fold(9.0, f64::min)
            .min(2.1)
    };
    let mut lies = off(s.me, to, (0.42 * long).clamp(1.9, 3.1), 0.0);
    let mut best = clear(lies);
    for on in [2.4, 3.1, 1.7, 3.9] {
        for across in [0.7, -0.7, 1.5, -1.5] {
            let p = off(s.me, to, on, across);
            let now = clear(p) - 0.12 * f64::abs(across) - 0.1 * f64::abs(on - 2.6);
            if now > best + 0.05 && on < 0.6 * long && p.1 > 1.0 && p.1 < s.page.1 - 0.5 {
                (lies, best) = (p, now);
            }
        }
    }
    let side = if shot.i == 0 { -1.0 } else { 1.0 };
    let from = off(lies, to, 1.0, 0.55 * side);
    let end = polar(touch, way, -1.12);
    let mid = off(along(from, end, 0.45), to, 0.0, 0.75 * side);
    (lies, curve(from, mid, end, 18))
}

fn torpedoes(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = s.dir();
    let (lies, _) = run(s, shot);
    let ball = s.shots.last().map_or(lies, |shot| lands_by(s, shot));
    let to = angle(s.me, ball);
    // ---- the boat itself, dark under the paper
    let there = eio(s.on(-4.0, -3.1));
    let deep = seg(s.b, -4.0, -3.6) * (1.0 - eio(s.on(-1.6, -0.6)));
    let boat = along(s.me, lies, there);
    if deep > 0.0 {
        hull(fx, boat, to, deep);
    }
    // it calls, and listens
    ping(fx, s.me, s.since(-4.0), s.beat);
    ping(fx, lies, s.since(-2.0), s.beat);
    // ---- up it comes: it looks at us; the other way; and there he is
    plop(fx, lies, 0.9, s.since(-3.05), s.seed);
    plop(fx, lies, 0.8, s.since(-1.5), s.seed + 1);
    let rise = pop(s.on(-3.05, -2.75)) * (1.0 - ei(s.on(-1.72, -1.45)));
    if rise > 0.02 {
        let sees = eio(s.on(-2.18, -2.0));
        let faces = lerp(lerp(0.0, -1.0, eio(s.on(-2.65, -2.45))), 1.0, sees);
        let blink = (-2.76..-2.68).contains(&s.b) || (-2.36..-2.3).contains(&s.b);
        let eye = Eye {
            faces: faces * dir,
            wide: 1.0 + 0.45 * pop(s.on(-2.0, -1.85)),
            open: if blink { 0.0 } else { 1.0 },
        };
        periscope(fx, lies, rise, eye, s.now);
    }
    // ---- and there they go
    for shot in &s.shots {
        let (_, line) = run(s, shot);
        let gone = shot.gone;
        if gone <= 0.0 {
            continue;
        }
        let u = 0.8 * shot.u + 0.2 * shot.u * shot.u;
        wake(fx, &line, u, shot.age, s.now);
        if shot.age < 0.0 {
            let (p, way) = along_path(&line, u);
            let sway = 0.1 * sin(9.0 * gone);
            torpedo(fx, up(p, 0.45), way + sway, pop(seg(gone, 0.0, 0.18)), s.now);
        }
        // the sea stands up where it hits
        let (touch, _) = shot.at(1.0);
        if shot.age >= 0.0 {
            let seed = s.seed + 60 * shot.i as u64;
            fx.crown(up(touch, 0.4), 3.3, seg(shot.age, -0.05, 0.5), hex(0xb9e3ff), seed);
            fx.splash(up(touch, 1.2), None, shot.age, 0.9, 16, 9.0, hex(0xa9dcff), seed + 1);
            for i in 0..4u64 {
                let an = TAU * (i as f64 + 0.6 * rnd(seed, i)) / 4.0;
                let out = 0.9 + 1.3 * eo(seg(shot.age, 0.0, 0.6));
                fx.puff(
                    up(polar(touch, an, out), 0.6),
                    0.8,
                    hex(0x767d90),
                    seg(shot.age, 0.03 * i as f64, 0.6 + 0.05 * i as f64),
                    seed + 7 + i,
                );
            }
        }
    }
    // ---- he goes up, comes down on the next one, goes up again, and floats
    let hits: Vec<_> = s.blows.iter().filter(|b| b.landed()).collect();
    if let Some(b) = hits.last().filter(|b| !b.popped && !b.shielded) {
        let two = s.shots.get(1).map_or(1.0, |x| s.b - x.age / s.beat);
        let one = bump(s.on(0.08, two));
        let far = bump(s.on(two + 0.08, two + 1.1));
        let floats = seg(s.b, two + 1.1, two + 1.2) * (1.0 - s.on(3.4, 4.0));
        let bob = floats * sin(TAU * 1.0 * (s.b - two - 1.1));
        fx.pose(
            b.ball,
            Pose {
                lift: 1.5 * one + 2.3 * far + 0.12 * bob.max(0.0),
                roll: dir * (25.0 * one + 360.0 * eio(s.on(two + 0.05, two + 1.05)) + 13.0 * bob),
                off: (0.0, 0.1 * bob),
                ..Pose::REST
            },
        );
        plop(fx, b.at, 1.35, s.since(two + 1.1), s.seed + 90);
        if floats > 0.0 {
            let mut pen = fx.paper();
            for i in 0..3 {
                let r = 1.18 + 0.22 * f64::from(i) + 0.07 * bob;
                pen.ring(
                    b.at,
                    r,
                    0.09,
                    if i % 2 == 0 { FOAM } else { hex(0x5a7fae) },
                    0.6 * floats,
                );
            }
        }
    }
    // ---- and it comes up again, to look at that
    let sees = (ball.0 - 2.5 * dir, (ball.1 + 0.9).min(s.page.1 - 0.4));
    plop(fx, sees, 0.9, s.since(2.3), s.seed + 91);
    plop(fx, sees, 0.8, s.since(3.75), s.seed + 92);
    let rise = pop(s.on(2.3, 2.55)) * (1.0 - ei(s.on(3.55, 3.8)));
    if rise > 0.02 {
        let us = eio(s.on(2.95, 3.12));
        let eye = Eye {
            faces: (1.0 - us) * dir,
            wide: 1.0 + 0.45 * bump(s.on(2.5, 2.95)),
            open: if (3.3..3.42).contains(&s.b) { 0.0 } else { 1.0 },
        };
        periscope(fx, sees, rise, eye, s.now);
    }
    at_work(fx, s, &[-4.0, -2.0, -1.0], (0.0, 0.0), 0.0);
}

/// One call of its sonar: a ring that runs out over the page.
fn ping(fx: &mut Fx, at: P, age: f64, beat: f64) {
    let u = seg(age, 0.0, 1.3 * beat);
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..2 {
        let v = (u - 0.16 * f64::from(i)).max(0.0);
        if v > 0.0 {
            pen.ring(at, 1.0 + 6.0 * eo(v), 0.2, hex(0x2a6d8f), 0.7 * (1.0 - v));
            pen.ring(at, 1.0 + 6.0 * eo(v), 0.1, hex(0xb4f4ff), 0.95 * (1.0 - v));
        }
    }
}

/// The submarine from above, a dark shape in the paper, which bulges over it; its bow along `way`.
fn hull(fx: &mut Fx, at: P, way: f64, a: f64) {
    let half = |x: f64| {
        let u = (x / 3.7).abs().min(1.0);
        0.95 * (1.0 - u * u * u).max(0.0).sqrt()
    };
    let mut pts: Vec<P> = (-12..=12)
        .map(|i| {
            let x = 3.7 * f64::from(i) / 12.0;
            off(at, way, x, half(x))
        })
        .collect();
    pts.extend((-12..=12).rev().map(|i| {
        let x = 3.7 * f64::from(i) / 12.0;
        off(at, way, x, -half(x))
    }));
    let dark = hex(0x2c4468);
    let mut pen = fx.stain();
    pen.poly(&pts, dark, 0.42 * a);
    // its planes, its rudder, its tower
    for y in [-1.0, 1.0] {
        pen.poly(
            &[
                off(at, way, 2.0, 0.6 * y),
                off(at, way, 1.6, 1.7 * y),
                off(at, way, 1.1, 1.7 * y),
                off(at, way, 1.0, 0.6 * y),
            ],
            dark,
            0.42 * a,
        );
        pen.poly(
            &[
                off(at, way, -2.9, 0.4 * y),
                off(at, way, -3.5, 1.5 * y),
                off(at, way, -4.0, 1.5 * y),
                off(at, way, -3.7, 0.2 * y),
            ],
            dark,
            0.42 * a,
        );
    }
    pen.oval(polar(at, way, 0.2), 1.0, 0.5, way, dark, 0.4 * a);
    fx.ridge(&[polar(at, way, -2.9), at, polar(at, way, 2.9)], 1.2, 0.55 * a);
}

/// How a periscope looks out: to the left (-1), at us (0), to the right (1); how wide its eye is, and whether open.
struct Eye {
    faces: f64,
    wide: f64,
    open: f64,
}

/// The periscope standing out of the paper at `at`, `rise` of it: a nickel pipe bent like the instrument's neck, a lens
/// at its end, and an eye in that.
fn periscope(fx: &mut Fx, at: P, rise: f64, eye: Eye, now: f64) {
    let k = SCOPE;
    let high = 2.3 * rise;
    let nickel = hex(0xc6cfe2);
    // the water it stands in
    let mut pen = fx.paper();
    pen.oval(at, 0.72 * k, 0.4 * k, 0.0, hex(0x27405f), 0.85);
    let way = eye.faces.clamp(-1.0, 1.0);
    let (side, front) = (sin(way * PI / 2.0), cos(way * PI / 2.0));
    let mut t = Tool::new(Place::facing(up(at, MID + 0.3), 0.0).scaled(k, k));
    t.taper(&[(0.0, -0.02), (0.0, high)], 0.25 * k, 0.25 * k, nickel)
        .metal();
    if high > 1.2 {
        t.bar(-0.36, 0.75, 0.36, 0.98, hex(0x4e5a78));
        t.bar(-0.33, 1.35, 0.33, 1.5, hex(0xe0b84e)).metal();
    }
    // the crook, and its lens
    let head = (0.72 * side, high + 0.12);
    t.taper(
        &[
            (0.0, high - 0.35),
            (0.05 * side, high),
            (0.35 * side, high + 0.16),
            head,
        ],
        0.25 * k,
        0.34 * k,
        nickel,
    )
    .metal();
    let c = (head.0 + 0.16 * side, head.1);
    let thin = 0.42 + 0.58 * front;
    let r = 0.52;
    t.oval((c.0 - 0.1 * side, c.1), r * thin + 0.1, r + 0.1, hex(0x6d7a9c))
        .metal();
    t.oval(c, r * thin, r, hex(0x2a3550)).flat();
    if eye.open > 0.2 {
        t.oval(c, 0.84 * r * thin, 0.84 * r, hex(0xeafbff)).flat();
        let look = (c.0 + 0.1 * side, c.1 - 0.02 + 0.02 * sin(9.0 * now));
        let iris = 0.27 * eye.wide.min(1.5);
        t.oval(look, iris * thin, iris, hex(0x2f7fd0)).flat();
        t.oval(look, 0.55 * iris * thin, 0.55 * iris, hex(0x0f1424)).flat();
        t.oval((look.0 - 0.09 * thin, look.1 + 0.12), 0.07 * thin, 0.07, WHITE)
            .flat();
    } else {
        t.oval(c, 0.84 * r * thin, 0.84 * r, hex(0x93a4c6)).flat();
        t.bar(
            c.0 - 0.8 * r * thin,
            c.1 - 0.06,
            c.0 + 0.8 * r * thin,
            c.1 + 0.02,
            hex(0x2a3550),
        )
        .flat();
    }
    fx.tool(t);
    // the foam before it
    let foam: Vec<(P, f64)> = (0..=10)
        .map(|i| {
            let a = PI * f64::from(i) / 10.0;
            let lap = 0.05 * sin(6.0 * now + 2.0 * f64::from(i));
            ((at.0 + 0.62 * k * cos(a), at.1 + (0.3 * sin(a) + lap) * k), 0.1)
        })
        .collect();
    fx.band(MID + 0.35, foam, FOAM, 0.3, true, 1.0);
}

/// A torpedo half out of the paper, its nose along `way`: steel, an orange nose, a shark's teeth painted on it.
fn torpedo(fx: &mut Fx, at: P3, way: f64, k: f64, now: f64) {
    let k = 1.12 * k;
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    let steel = hex(0x66789f);
    // its screw, turning
    let blade = 0.46 * cos(34.0 * now).abs().max(0.12);
    t.slab(
        &[(-1.2, blade), (-1.08, blade), (-1.08, -blade), (-1.2, -blade)],
        hex(0xe0b84e),
    )
    .metal();
    for y in [-1.0, 1.0] {
        t.slab(
            &[
                (-0.62, 0.2 * y),
                (-0.95, 0.62 * y),
                (-1.12, 0.62 * y),
                (-1.02, 0.15 * y),
            ],
            hex(0x44527a),
        );
    }
    let mut body = vec![(-1.05, 0.13), (-0.7, 0.33)];
    let nose = |a: f64| (0.62 + 0.42 * cos(a), 0.36 * sin(a));
    body.extend((0..=8).map(|i| nose(PI / 2.0 - PI * f64::from(i) / 8.0)));
    body.extend([(-0.7, -0.33), (-1.05, -0.13)]);
    t.slab(&body, steel).metal();
    let mut tip = vec![(0.5, 0.36)];
    tip.extend((0..=8).map(|i| nose(PI / 2.0 - PI * f64::from(i) / 8.0)));
    tip.push((0.5, -0.36));
    t.slab(&tip, NOSE);
    t.bar(-0.42, -0.335, -0.3, 0.335, hex(0xf3ead2)).flat();
    // its teeth and its two angry eyes
    t.slab(
        &[(0.14, 0.25), (0.46, 0.27), (0.46, -0.27), (0.14, -0.25)],
        hex(0x23293d),
    )
    .flat();
    for i in 0..4 {
        let y = -0.2 + 0.135 * f64::from(i);
        t.slab(&[(0.46, y - 0.06), (0.46, y + 0.06), (0.22, y)], WHITE).flat();
    }
    fx.tool(t);
}

/// The wake a torpedo draws behind it over the paper: two lips of foam and the bubbles between them.
fn wake(fx: &mut Fx, line: &[P], u: f64, age: f64, now: f64) {
    let gone = 1.0 - seg(age, 0.1, 0.8);
    if gone <= 0.0 {
        return;
    }
    let n = 14;
    let back = (u - 0.62).max(0.0);
    let at = |v: f64| along_path(line, lerp(back, u, v));
    if u > 0.06 {
        for side in [-1.0, 1.0] {
            let lip: Vec<P> = (0..=n)
                .map(|i| {
                    let v = f64::from(i) / f64::from(n);
                    let (p, way) = at(v);
                    off(
                        p,
                        way,
                        0.55 * v,
                        side * (0.42 + 0.75 * (1.0 - v) + 0.06 * sin(14.0 * v + 9.0 * now)),
                    )
                })
                .collect();
            let mut pen = fx.paper();
            pen.stroke(&lip, 0.08, 0.34, hex(0x5a7fae), 0.55 * gone);
            pen.stroke(&lip, 0.04, 0.22, FOAM, 0.95 * gone);
        }
    }
    let mut pen = fx.paper();
    for i in 0..18u64 {
        let v = (i as f64 + rnd(7, i)) / 18.0;
        if v > u {
            break;
        }
        let old = seg(u - v, 0.0, 0.9);
        let (p, way) = along_path(line, v);
        let q = off(p, way, 0.0, 0.32 * rnd2(3, i));
        let r = (0.09 + 0.1 * rnd(5, i)) * (1.0 - 0.6 * old);
        pen.disc(q, r + 0.045, hex(0x5a7fae), 0.6 * gone * (1.0 - old));
        pen.disc(q, r, FOAM, 0.95 * gone * (1.0 - old));
    }
    if age < 0.0 && u > 0.03 {
        let (p, way) = along_path(line, u);
        fx.ridge(
            &[off(p, way, 1.3, -0.7), off(p, way, 1.55, 0.0), off(p, way, 1.3, 0.7)],
            0.5,
            0.5,
        );
    }
}

/// What stays: both their courses, dashed in blue as on a chart, and where they hit.
fn course(fx: &mut Fx, s: &Strike) {
    let ink = hex(0x2d5b8c);
    for shot in &s.shots {
        if shot.age < 0.0 {
            continue;
        }
        let (_, line) = run(s, shot);
        let shown = seg(shot.age, 0.0, 0.5);
        let mut pen = fx.paper();
        for i in 0..14 {
            let v = 0.08 + 0.9 * f64::from(i) / 14.0;
            if v > shown {
                break;
            }
            let (p, _) = along_path(&line, v);
            let (q, _) = along_path(&line, v + 0.036);
            pen.line(p, q, 0.11, ink, 0.6);
        }
        let (touch, _) = shot.at(1.0);
        let c = off(touch, 0.0, 0.0, 0.0);
        let grown = eo(seg(shot.age, 0.0, 0.35));
        for i in 0..11u64 {
            let a = TAU * (i as f64 + 0.5 * rnd(s.seed, i + 30 * shot.i as u64)) / 11.0;
            let far = (1.35 + 0.8 * rnd(s.seed, i + 60 + 30 * shot.i as u64)) * grown;
            pen.stroke(&[polar(c, a, 0.75 * grown), polar(c, a, far)], 0.05, 0.16, ink, 0.45);
            pen.disc(polar(c, a, far + 0.16), 0.1 * grown, ink, 0.45);
        }
    }
}

// ---- LIGHTS OUT: a light in the dark, and whose it is

const WARM: Col = hex(0xffdc84);
const SKIN: Col = hex(0x0d1728);
const SHINE: Col = hex(0x4a78a8);
const TEETH: Col = hex(0xe4f4e2);

fn lights_out(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let ball = lands_by(s, shot);
    let dir = if ball.0 >= s.me.0 { 1.0 } else { -1.0 };
    let hit = blow(s, shot).filter(|b| b.landed());
    // whether there is something hard between its teeth
    let hard = shot.on != On::Page && shot.on != On::Note && hit.is_none_or(|b| !b.popped);
    // ---- the lamp: off at a click, and slowly on again
    let dark = seg(s.b, -3.72, -2.85) * (1.0 - seg(s.b, 2.3, 3.95));
    fx.dim(dark);
    cord(fx, s, dir);
    // ---- the little light: it wakes beside him, floats over, and waits before the other's nose
    let wakes = pop(s.on(-3.0, -2.8));
    let v = eio(s.on(-2.9, -1.35));
    let (p, _) = shot.at(v);
    let near = (ball.0 - 1.75 * dir, ball.1 - 0.75);
    let bob = (0.22 * sin(2.3 * s.now), 0.2 * sin(3.7 * s.now));
    let p = along(
        (p.0 + 1.0 * dir * (1.0 - v), p.1 - 0.9 + 0.6 * sin(v * TAU)),
        near,
        eio(seg(v, 0.55, 1.0)),
    );
    let lure = (p.0 + bob.0, p.1 + bob.1);
    // ---- the fish behind it
    let backs = ei(s.on(2.15, 3.7));
    let comes = ei(s.on(-0.42, 0.0));
    let far = 8.0 * (1.0 - eio(s.on(-2.7, -1.2)));
    let behind = (lure.0 - (3.3 + far) * dir, lure.1 + 1.6);
    let shakes = if hard { fade(s.since(0.0), 0.3) } else { 0.0 };
    let mouth = along(behind, ball, comes);
    let mouth = (
        mouth.0 - 11.0 * dir * backs + 0.12 * shakes * sin(60.0 * s.now),
        mouth.1 + 0.5 * bump(backs),
    );
    let chew = bump(s.on(0.78, 1.0)) + bump(s.on(1.28, 1.5));
    let bites = if hard { 1.12 } else { 0.42 };
    let gap = if s.b < 0.0 {
        lerp(0.35, 2.75, eio(s.on(-1.0, -0.45))) * (1.0 - comes) + bites * comes
    } else {
        bites
            + if hard {
                0.5 * chew + 1.3 * eio(s.on(2.0, 2.3)) * (1.0 - backs)
            } else {
                0.0
            }
    };
    let seen = eio(s.on(-2.4, -1.0)) * (1.0 - eio(s.on(2.9, 3.7)));
    let looks = {
        let us = eio(s.on(1.98, 2.06)) * (1.0 - eio(s.on(2.6, 2.7)));
        along((0.32, -0.12), (0.0, 0.0), us)
    };
    let open = if (-1.72..-1.6).contains(&s.b) || (0.0..0.14).contains(&s.b) {
        0.0
    } else if s.b < -1.6 {
        0.45 * eo(s.on(-2.05, -1.9))
    } else if s.b < 0.0 {
        1.0
    } else if hard {
        // it bites on a stone, and feels it
        0.55 + 0.75 * pop(s.on(1.95, 2.05)) * (1.0 - s.on(2.5, 2.6))
    } else {
        0.4
    };
    let lure = if s.b < -0.42 {
        lure
    } else {
        // it swings on its rod as the fish goes for him
        let hang = (
            mouth.0 + dir * (1.9 + 0.5 * ring(s.since(0.0), 2.0, 0.8)),
            mouth.1 - 3.0,
        );
        along(lure, hang, eo(s.on(-0.42, 0.1)))
    };
    let fish = Angler {
        dir,
        gap,
        look: looks,
        open,
        lost: hard && s.b >= 2.0,
        wag: sin(6.0 * s.now) * (0.4 + backs),
    };
    if s.b > -2.7 && s.b < 3.7 {
        angler(fx, mouth, &fish, seen, lure);
    }
    if s.b > -0.2 && s.b < 2.6 {
        fx.lit(
            up((ball.0 + 0.8 * dir, ball.1 - 1.2), 2.4),
            WARM,
            0.9 * s.on(-0.2, 0.0) * (1.0 - s.on(2.1, 2.6)),
            2.6,
        );
    }
    if wakes > 0.0 && s.b < 3.9 {
        let out = 1.0 - s.on(3.2, 3.8);
        bulb(fx, lure, wakes * out.max(0.0), s.now);
    }
    // ---- the ball: it comes to look; it sees; and then
    let sees = eio(s.on(-1.9, -1.4)) * (1.0 - eo(s.on(-0.95, -0.8)));
    let scared = eo(s.on(-0.9, -0.7)) * (1.0 - s.on(-0.05, 0.0));
    if let Some(b) = s.blows.first().filter(|b| b.age < 0.0 || (!b.popped && !b.shielded)) {
        let crunch = bump(s.on(0.96, 1.2)) + bump(s.on(1.46, 1.7));
        let toward = angle(ball, near);
        fx.pose(
            b.ball,
            Pose {
                off: {
                    let to = polar((0.0, 0.0), toward, 0.42 * sees);
                    (
                        to.0 + 0.07 * scared * sin(80.0 * s.now) + 0.25 * dir * scared,
                        to.1 + 0.1 * shakes * sin(66.0 * s.now),
                    )
                },
                roll: -12.0 * dir * sees + 360.0 * dir * eio(s.on(2.0, 2.7)) * f64::from(s.b >= 0.0),
                squash: -0.2 * crunch - 0.15 * shakes,
                way: PI / 2.0,
                size: 1.0 - 0.1 * scared,
                // (between its teeth it is lit by the light it came for)
                glow: 0.7 * s.on(-0.1, 0.1) * (1.0 - s.on(2.4, 3.2)),
                white: 0.12 * s.on(-0.1, 0.1) * (1.0 - s.on(2.4, 3.2)),
                ..Pose::REST
            },
        );
    }
    if s.b >= 0.0 {
        let age = s.since(0.0);
        fx.flash(up(ball, 3.0), hex(0xcfe8ff), 0.9, 7.0, age);
        if hard {
            for (i, b0) in [1.0, 1.5].into_iter().enumerate() {
                fx.chips(
                    up(ball, MID + 0.5),
                    None,
                    s.since(b0),
                    0.5,
                    6,
                    6.0,
                    TEETH,
                    s.seed + 70 + i as u64,
                );
            }
            tooth_goes(fx, ball, dir, s.since(2.0), s.beat);
        } else {
            // swallowed: and it comes up again a little
            let up_it_comes = s.since(1.2);
            if up_it_comes > 0.0 {
                let lips = (ball.0 + 1.9 * dir, ball.1);
                fx.puff(
                    up(lips, HIGH),
                    0.75,
                    hex(0x9fb6c8),
                    seg(up_it_comes, 0.0, 0.6),
                    s.seed + 80,
                );
                fx.chips(
                    up(lips, HIGH),
                    Some(if dir > 0.0 { -0.4 } else { PI + 0.4 }),
                    up_it_comes,
                    0.6,
                    5,
                    6.0,
                    FOAM,
                    s.seed + 81,
                );
            }
        }
    }
    at_work(fx, s, &[-3.75, 2.3], (0.0, 0.0), 0.0);
}

/// The lamp's cord: a chain of beads with a knob, which comes down beside the shooter and is pulled.
fn cord(fx: &mut Fx, s: &Strike, dir: f64) {
    let come = eo(s.on(-4.0, -3.85)) * (1.0 - ei(s.on(-3.45, -3.1)));
    let again = eo(s.on(2.0, 2.2)) * (1.0 - ei(s.on(2.7, 3.1)));
    let there = come.max(again);
    if there <= 0.0 {
        return;
    }
    let pull = bump(s.on(-3.85, -3.6)) + bump(s.on(2.2, 2.45));
    let knob = (s.me.0 + 1.55 * dir, s.me.1 - 0.4 - 5.5 * (1.0 - there) + 0.8 * pull);
    let mut t = Tool::new(Place::facing(up(knob, HIGH), 0.0));
    for i in 0..26 {
        let y = 0.42 + 0.24 * f64::from(i);
        t.dot((0.0, y), 0.085, hex(0xd9c27a));
    }
    t.slab(
        &[
            (-0.12, 0.38),
            (0.12, 0.38),
            (0.3, -0.1),
            (0.26, -0.36),
            (-0.26, -0.36),
            (-0.3, -0.1),
        ],
        hex(0xa8703c),
    )
    .bar(-0.22, -0.36, 0.22, -0.2, hex(0x6e4422));
    fx.tool(t);
    if pull > 0.6 && s.b < 0.0 {
        for i in [-1.0, 0.0, 1.0] {
            let an = 0.5 * PI + 0.55 * i;
            let p = polar(knob, an, 0.6);
            fx.band(
                HIGH,
                vec![(p, 0.02), (polar(p, an, 0.2), 0.06), (polar(p, an, 0.45), 0.01)],
                WHITE,
                0.0,
                true,
                1.0,
            );
        }
    }
}

/// The little light at the end of its rod: a lamp's bulb, and warm.
fn bulb(fx: &mut Fx, at: P, k: f64, now: f64) {
    if k <= 0.02 {
        return;
    }
    let glim = 1.0 + 0.05 * sin(17.0 * now) + 0.04 * sin(29.0 * now);
    fx.lit(up(at, 1.6), WARM, 1.15 * k * glim, 4.2);
    fx.glow(up(at, HIGH), 1.7 * k, WARM, 0.75 * glim);
    let mut t = Tool::new(Place::facing(up(at, HIGH + 0.5), 0.0).scaled(k, k));
    t.bar(-0.16, 0.3, 0.16, 0.62, hex(0x8d97ad)).metal();
    t.oval((0.0, 0.0), 0.44, 0.44, hex(0xffc65a)).flat();
    t.oval((0.0, 0.0), 0.36, 0.36, hex(0xffe9ac)).flat();
    t.oval((-0.02, 0.02), 0.2, 0.2, WHITE).flat();
    fx.tool(t);
}

/// The anglerfish from its side, as it is just now.
struct Angler {
    /// Which way it looks along the page, 1 or -1.
    dir: f64,
    /// Half as far as its gums stand apart where the ball is.
    gap: f64,
    /// Where its eye looks, and how open it is.
    look: P,
    open: f64,
    /// It has lost its front tooth.
    lost: bool,
    wag: f64,
}

/// How high over the page its body is: over the balls, which are between its teeth.
const BODY: f64 = MID + 0.4;

/// The fish, the middle of its mouth at `at`; `seen` of it is to be seen, its rod runs to `lure`.
fn angler(fx: &mut Fx, at: P, f: &Angler, seen: f64, lure: P) {
    let g = f.gap;
    let place = |h: f64| Place::facing(up(at, h), 0.0).scaled(f.dir, 1.0);
    let jaw = |up: f64| {
        // a gum from the corner of its mouth to its lip
        move |u: f64| -> P {
            let x = lerp(-2.7, 1.75, u);
            (x, up * g * (1.25 * u.powf(0.6) - 0.1 * u * u))
        }
    };
    let (over, under) = (jaw(1.0), jaw(-1.0));
    let gum = |edge: &dyn Fn(f64) -> P| -> Vec<P> { (0..=10).map(|i| edge(f64::from(i) / 10.0)).collect() };
    let skin = mix(hex(0x05080f), SKIN, seen);
    let shine = mix(SKIN, SHINE, seen);
    // ---- behind the ball: its throat
    let mut throat = gum(&over);
    let (lip, chin) = (over(1.0), under(1.0));
    throat.extend((1..6).map(|i| {
        let v = f64::from(i) / 6.0;
        (lip.0 - 1.9 * bump(v), lerp(lip.1, chin.1, v))
    }));
    throat.extend(gum(&under).into_iter().rev());
    let mut t = Tool::new(place(1.0));
    t.slab(&throat, mix(hex(0x05080f), hex(0x45162c), seen)).flat();
    fx.tool(t);
    // ---- its head and body, the upper half and the lower
    let tail = f.wag;
    let mut top = gum(&over);
    top.extend([
        (1.95, 1.2 * g + 0.35),
        (1.3, 1.2 * g + 1.0),
        (0.2, 1.1 * g + 1.75),
        (-1.2, 0.8 * g + 2.6),
        (-2.6, 3.4),
        (-3.1, 4.3),
        (-3.6, 3.35),
        (-4.2, 4.0),
        (-4.7, 2.95),
        (-5.4, 3.3),
        (-6.0, 2.1),
        (-7.4, 0.95 + 0.3 * tail),
        (-9.3, 2.3 + 0.9 * tail),
        (-8.8, 0.2 + 0.8 * tail),
        (-9.2, -1.7 + 0.9 * tail),
        (-7.4, -0.55 + 0.3 * tail),
        (-6.0, -1.2),
    ]);
    let mut low = gum(&under);
    low.extend([
        (1.75, -1.2 * g - 0.4),
        (0.9, -1.15 * g - 0.95),
        (-0.8, -0.9 * g - 1.6),
        (-2.6, -0.4 * g - 2.3),
        (-4.6, -2.5),
        (-6.0, -1.2),
        (-5.0, 0.4),
    ]);
    let mut t = Tool::new(place(BODY));
    t.slab(&low, skin).flat();
    t.slab(&top, skin).flat();
    // the fin on its side
    t.slab(
        &[
            (-3.4, -0.6),
            (-4.6, -0.1 + 0.3 * tail),
            (-5.3, -1.0 + 0.4 * tail),
            (-4.5, -1.7),
            (-3.5, -1.3),
        ],
        mix(skin, shine, 0.35),
    )
    .flat();
    for i in 0..7 {
        let x = -2.9 - 0.62 * f64::from(i);
        let y = 0.75 + 0.14 * f64::from(i) - 0.035 * f64::from(i * i);
        let blinks = 0.55 + 0.45 * sin(5.0 * f.wag + 1.3 * f64::from(i));
        t.oval((x, y), 0.1, 0.1, mix(skin, hex(0x7fe0ff), 0.75 * seen * blinks))
            .flat();
    }
    // teeth like needles, the longest in front
    for (edge, side) in [(&over as &dyn Fn(f64) -> P, -1.0), (&under, 1.0)] {
        for i in 0..8 {
            let u = 0.3 + 0.098 * f64::from(i) + if side > 0.0 { 0.03 } else { 0.0 };
            let long = [0.4, 0.62, 0.5, 0.86, 0.62, 1.02, 0.7, 1.12][i as usize] * (0.75 + 0.25 * seen);
            let (p, q) = (edge(u - 0.036), edge(u + 0.036));
            let broken = f.lost && side < 0.0 && i == 5;
            let long = if broken { 0.24 } else { long };
            let tip = ((p.0 + q.0) / 2.0 - 0.16 * long, (p.1 + q.1) / 2.0 + side * long);
            let deep = side * -0.12;
            let col = mix(hex(0x05080f), TEETH, seen);
            t.slab(&[(p.0, p.1 + deep), (q.0, q.1 + deep), tip], col).flat();
        }
    }
    // its eye
    let c = (-0.75, 0.95 * g + 1.45);
    let r = 0.72;
    t.oval(c, r + 0.14, r + 0.14, mix(skin, shine, 0.4)).flat();
    if f.open > 0.05 {
        let lid = f.open.min(1.0);
        t.oval(c, r, r * lid, hex(0xf2ffc4)).flat();
        let q = (c.0 + r * f.look.0, c.1 + r * f.look.1 * lid);
        let small = if f.open > 1.05 { 0.17 } else { 0.27 };
        t.oval(q, small, small.min(r * lid), hex(0x0b0f18)).flat();
        t.oval((q.0 - 0.1, q.1 + 0.12 * lid), 0.07, 0.07 * lid, WHITE).flat();
    }
    fx.tool(t);
    // the light on its edges
    let edge_of = |pts: &[P], from: usize, to: usize| -> Vec<(P, f64)> {
        pts[from..to].iter().map(|&p| (place(BODY).point(p), 0.05)).collect()
    };
    fx.band(BODY + 0.02, edge_of(&top, 10, top.len()), shine, 0.0, false, 0.9 * seen);
    fx.band(
        BODY + 0.02,
        edge_of(&low, 10, low.len() - 1),
        shine,
        0.0,
        false,
        0.7 * seen,
    );
    for (pts, k) in [(gum(&over), 0.9), (gum(&under), 0.9)] {
        let line: Vec<(P, f64)> = pts.iter().map(|&p| (place(BODY).point(p), 0.075)).collect();
        fx.band(BODY + 0.02, line, hex(0x9c3a5a), 0.0, false, k * seen);
    }
    // its rod
    let root = place(BODY).point((-0.1, 1.05 * g + 1.75));
    let high = (lerp(root.0, lure.0, 0.35), root.1.min(lure.1) - 1.7);
    let rod: Vec<(P, f64)> = curve(root, high, (lure.0, lure.1 - 0.5), 14)
        .into_iter()
        .enumerate()
        .map(|(i, p)| (p, 0.13 - 0.005 * i as f64))
        .collect();
    fx.band(HIGH, rod, mix(skin, SHINE, 0.75), 0.0, true, seen);
}

/// The tooth it breaks on him: clink, and it lies there.
fn tooth_goes(fx: &mut Fx, ball: P, dir: f64, age: f64, beat: f64) {
    let life = 1.9 * beat;
    if !(0.0..life).contains(&age) {
        return;
    }
    let u = seg(age, 0.0, 0.42);
    let hop = seg(age, 0.42, 0.62);
    let p = (ball.0 - dir * (0.2 + 2.1 * u + 0.4 * hop), ball.1 - 0.9 + 2.2 * u * u);
    let h = MID + 1.4 * bump(u) + 0.5 * bump(hop);
    let k = 1.0 - ei(seg(age, life - 0.15, life));
    let mut t = Tool::new(Place::facing(up(p, h), 9.0 * u + 2.0 * hop).scaled(k, k));
    t.slab(&[(-0.2, 0.42), (0.2, 0.42), (0.02, -0.55)], TEETH);
    fx.tool(t);
}

/// What it leaves in the page round the place: the prints of its teeth.
fn bitten(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = lands_by(s, shot);
    for side in [-1.0, 1.0] {
        for i in -3..=3 {
            let a = side * PI / 2.0 + 0.36 * f64::from(i);
            let long = 0.42 + 0.3 * rnd(s.seed, (i + 9) as u64 + if side > 0.0 { 20 } else { 0 });
            let p = (c.0 + 2.05 * cos(a), c.1 + 1.72 * sin(a));
            let inward = angle(p, c);
            let tip = polar(p, inward, long);
            let l = off(p, inward, 0.0, -0.19);
            let r = off(p, inward, 0.0, 0.19);
            let mut pen = fx.paper();
            let wide = |q: P, k: f64| off(q, angle(c, q), k, 0.0);
            pen.poly(
                &[wide(l, 0.08), wide(r, 0.08), polar(tip, inward, 0.14)],
                hex(0xfff2d8),
                0.85,
            );
            pen.poly(&[l, r, tip], hex(0x2b1a14), 0.95);
        }
    }
}
