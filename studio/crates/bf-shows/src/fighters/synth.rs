//! SYNTH's show ([`Show`]): the four attacks of its kit as Bar Fight's page draws them. All the others here are of wood
//! and brass; this one is a computer, and it does everything with the mouse. So its character is the pointer, the white
//! arrow everybody knows, which never turns, whichever way it goes. Each attack is a thing everybody has done with it.
//!
//! - Ordinary, Drag and drop (straight, chain): the pointer comes over, clicks on the ball, picks it up, hits its
//!   friends with it, and puts it back on its mat.
//! - LV2, RESIZE (2 shots): the ball gets the eight little handles of a picture; one pull and it is WIDE, one more and it
//!   is TALL; then it wobbles like jelly, and the pointer tries how it looks small.
//! - LV3, SCREENSAVER (3 shots): the pointer draws a frame round the ball, which becomes a television. The ball bounces
//!   about in it, in another colour after every wall, and everybody waits for one thing: it hits the corner exactly.
//! - LOW, LOST CURSOR (wave): where is the pointer? It shakes the mouse, and with every shake the pointer grows, till it
//!   is as big as the page. Click: the balls bounce off the page and leave copies of themselves all over it, as when
//!   the old card game is won.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, On, Pen, Place, Pose, Show, Strike, Tool, WHITE, hex, mix, thud,
    up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(drag).hit(CLICKED),
    lv2: Act::new(resize).marks(crop).hit(Hit { star: 0.0, ..CLICKED }),
    lv3: Act::new(screensaver).marks(burnt_in).hit(Hit::NONE),
    low: Act::new(lost).marks(pressed).hit(Hit { star: 0.0, ..CLICKED }),
    wears: None,
};

/// Its cyan, the pink of its other lamp, and the two more a screensaver has.
const CYAN: Col = hex(0x2fd4ff);
const PINK: Col = hex(0xff3aa8);
const LEMON: Col = hex(0xffe23a);
const LIME: Col = hex(0x5cf25a);
/// The deep ends of the first two: an edge on paper.
const DEEP: Col = hex(0x0b5f86);
const WINE: Col = hex(0x8a1458);
/// The rods of an aerial.
const STEEL: Col = hex(0xc9d2e2);
/// The dark that it brings along to glow in.
const NIGHT: Col = hex(0x140f24);
/// The pointer's white, and its side away from the lamp.
const ARROW: Col = hex(0xfbfdff);
const ARROW_LO: Col = hex(0xb4d3ec);
const CLICKED: Hit = Hit::FULL.in_col(CYAN);

// ---- the pointer

/// The pointer's outline: its tip at (0, 0), up is up, its left edge 1 long.
const POINTER: [P; 7] = [
    (0.0, 0.0),
    (0.0, -1.0),
    (0.235, -0.785),
    (0.41, -1.18),
    (0.585, -1.10),
    (0.41, -0.72),
    (0.73, -0.72),
];
/// Its side away from the lamp.
const POINTER_LO: [P; 6] = [
    (0.0, 0.0),
    (0.73, -0.72),
    (0.41, -0.72),
    (0.585, -1.10),
    (0.50, -1.14),
    (0.30, -0.63),
];
/// How long the left edge of the small one is.
const SMALL: f64 = 1.95;

/// How the pointer is: where its tip is, how high it is, how long its left edge is, and how far its button is down.
#[derive(Clone, Copy)]
struct Pointer {
    tip: P,
    h: f64,
    k: f64,
    down: f64,
}

/// The pointer. Pressed it dips toward its tip, for it has no other way to show it.
fn pointer(fx: &mut Fx, p: Pointer) {
    let k = p.k * (1.0 - 0.17 * p.down);
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(p.tip, p.h), 0.0).scaled(k, k));
    let mut round: Vec<P> = POINTER.to_vec();
    round.push(POINTER[0]);
    t.taper(&round, 0.052 * k, 0.052 * k, INK)
        .flat()
        .slab(&POINTER, ARROW)
        .slab(&POINTER_LO, ARROW_LO)
        .flat();
    fx.tool(t);
}

/// What it leaves behind it when it is quick: itself, twice, thinner every time, as old screens did.
fn trails(fx: &mut Fx, p: Pointer, before: &[P]) {
    for (i, &tip) in before.iter().enumerate().rev() {
        if dist(tip, p.tip) < 0.35 * (i as f64 + 1.0) {
            continue;
        }
        let k = p.k * (1.0 - 0.06 * (i as f64 + 1.0));
        let mut t = Tool::new(Place::facing(up(tip, p.h - 0.1), 0.0).scaled(k, k));
        t.slab(&POINTER, ARROW).flat().glass(0.5 - 0.16 * i as f64);
        fx.tool(t);
    }
}

/// A click: five short strokes run out round the tip of a pointer `k` big, `age` seconds ago.
fn click(fx: &mut Fx, tip: P, h: f64, k: f64, age: f64, col: Col) {
    let u = seg(age, 0.0, 0.26);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    // (away from the arrow, which lies down and to the right of its tip)
    for i in -2..=2 {
        let an = -0.7 * PI + 0.62 * f64::from(i);
        let from = k * (0.16 + 0.34 * eo(u));
        let to = from + k * 0.30 * (1.0 - u * u);
        let w = 0.045 * k * (1.0 - 0.6 * u);
        fx.band(
            h,
            vec![(polar(tip, an, from), w), (polar(tip, an, to), 0.7 * w)],
            col,
            0.55,
            true,
            1.0,
        );
    }
}

/// A dashed line round the box from `a` to `b`, its dashes marching: black on white, so it shows on everything.
fn ants(pen: &mut Pen, a: P, b: P, w: f64, run: f64, cover: f64) {
    const STEP: f64 = 0.56;
    let corners = [a, (b.0, a.1), b, (a.0, b.1)];
    let mut done = -run.rem_euclid(STEP);
    for i in 0..4 {
        let (p, q) = (corners[i], corners[(i + 1) % 4]);
        let long = dist(p, q);
        pen.line(p, q, 1.9 * w, WHITE, cover);
        let mut s = done;
        while s < long {
            let (from, to) = (s.max(0.0), (s + 0.55 * STEP).min(long));
            if to > from {
                pen.line(along(p, q, from / long), along(p, q, to / long), w, INK, cover);
            }
            s += STEP;
        }
        done = s - long;
    }
}

/// The corners of a box round `c`, `r` to each side.
fn around(c: P, r: f64) -> (P, P) {
    ((c.0 - r, c.1 - r), (c.0 + r, c.1 + r))
}

/// The page's sign for: not here. A ring with a bar across it, where the pointer was.
fn not_here(fx: &mut Fx, at: P, k: f64) {
    if k < 0.05 {
        return;
    }
    let at = up(at, MID + 1.6);
    let r = 0.62 * k;
    let (p, q) = (polar((at.0, at.1), PI / 4.0, r), polar((at.0, at.1), PI / 4.0, -r));
    fx.band(at.2, vec![(p, 0.13 * k), (q, 0.13 * k)], WHITE, 0.0, true, 1.0);
    fx.ring3(at, r, 0.14 * k, WHITE, 1.0);
}

/// Whether the blow is one of the attack's own.
fn own(b: &&Blow) -> bool {
    matches!(b.kind, HitKind::Own | HitKind::Jump)
}

// ---- Drag and drop: it picks you up and hits your friends with you

/// How high the pointer goes over the balls.
const OVER: f64 = MID + 1.4;

fn drag(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let hit = s.blows.iter().find(|b| b.slot == 0 && own(b) && !b.shielded);
    let c = hit.map_or(polar(touch, way, if shot.on == On::Page { 0.0 } else { 1.0 }), |b| b.at);
    // where it takes the ball: from friend to friend (its rim is at theirs on their hits), and home
    let mut stops: Vec<(f64, P)> = vec![(0.0, c)];
    for jump in s.shots.iter().filter(|j| j.from_hit) {
        let (end, way) = jump.at(1.0);
        stops.push((s.b - jump.age / s.beat, polar(end, way, -1.0)));
    }
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    let last = stops[stops.len() - 1].0;
    let alone = stops.len() == 1;
    let (lift_off, back) = if alone { (0.1, 1.5) } else { (last + 0.12, last + 1.25) };
    // where on the ball it holds it at each stop: on the side where its own body, which hangs down and to the right,
    // does not lie over the friend that is hit
    let holds: Vec<P> = (0..stops.len())
        .map(|i| match i {
            0 => (0.30, 0.34),
            _ => {
                let to = s
                    .blows
                    .iter()
                    .find(|b| (b.slot as f64 / 2.0 - stops[i].0).abs() < 0.1 && own(b));
                let to = to.map_or(0.0, |b| angle(stops[i].1, b.at));
                if cos(to) > -0.15 && sin(to) > -0.3 {
                    (-0.72, 0.30)
                } else {
                    (0.52, 0.12)
                }
            }
        })
        .collect();
    let grip = |b: f64| -> P {
        let mut p = holds[0];
        for (i, w) in stops.windows(2).enumerate() {
            p = along(p, holds[i + 1], eio(seg(b, w[0].0, lerp(w[0].0, w[1].0, 0.8))));
        }
        along(p, holds[0], eio(seg(b, last + 0.3, last + 1.0)))
    };
    // where the ball is carried at the beat `b`, from its place
    let carried = |b: f64| -> P {
        if b <= 0.0 {
            return c;
        }
        for (i, w) in stops.windows(2).enumerate() {
            if b < w[1].0 {
                let u = ei(seg(b, w[0].0 + if i == 0 { 0.0 } else { 0.06 }, w[1].0)).max(0.0);
                if i == 0 {
                    return along(w[0].1, w[1].1, u);
                }
                // (round the friend it has just hit)
                let friend = polar(w[0].1, angle(stops[i - 1].1, w[0].1), 2.0);
                let mid = along(w[0].1, w[1].1, 0.5);
                let out = if dist(friend, mid) > 0.05 {
                    angle(friend, mid)
                } else {
                    angle(w[0].1, w[1].1) + PI / 2.0
                };
                let by = polar(friend, out, (dist(friend, mid) + 1.6).max(3.4));
                let line = curve(w[0].1, by, w[1].1, 12);
                let at = u * 12.0;
                let j = (at.floor() as usize).min(11);
                return along(line[j], line[j + 1], at - j as f64);
            }
        }
        let from = stops[stops.len() - 1].1;
        let u = eio(seg(b, lift_off, back));
        let hop = 1.5 * bump(u);
        if alone {
            // (nobody else there: it is swung round once and let drop)
            let an = TAU * u - PI / 2.0;
            return (
                c.0 + 1.5 * cos(an) * bump(u),
                c.1 + 1.5 * (sin(an) + 1.0) * 0.5 * bump(u) - 1.2 * bump(u),
            );
        }
        let p = along(from, c, u);
        (p.0, p.1 - 0.5 * hop)
    };
    let kind = s.seed % 3;
    // what is put down askew is put right: a finicky machine
    let (nudges, askew) = ([back + 0.75, back + 1.25], kind == 0);
    let crooked = |b: f64| -> (P, f64) {
        if !askew || b < back {
            return ((0.0, 0.0), 0.0);
        }
        let (one, two) = (
            eo(seg(b, nudges[0], nudges[0] + 0.12)),
            eo(seg(b, nudges[1], nudges[1] + 0.12)),
        );
        ((0.42 * (1.0 - one), 0.12 * (1.0 - one)), 24.0 * (1.0 - two))
    };
    let popped = hit.is_some_and(|b| b.popped);
    let held = hit.is_some() && !popped;
    // the pointer's tip at the beat `b`
    let rest = (s.me.0 + 1.0, s.me.1 + 0.95);
    let tip = |b: f64| -> P {
        if b < -2.0 {
            // out of its ball, and shaken: there it is
            let out = eo(seg(b, -4.0, -3.7));
            let shake = 0.62 * sin(TAU * 2.0 * (b + 3.75)) * bump(seg(b, -3.75, -2.75));
            let p = along(s.me, rest, out);
            return (p.0 + shake, p.1 - 0.12 * shake.abs());
        }
        let grab = (c.0 + holds[0].0, c.1 + holds[0].1);
        if b < 0.0 {
            // over the page as a hand moves a mouse: off at once, a little too far, and back
            let u = seg(b, -2.0, -0.7);
            let far = eo(u) + 0.045 * bump(seg(b, -1.1, -0.45));
            let bow = 0.7 * bump(u);
            let line = angle(rest, grab);
            let p = along(rest, grab, far);
            return off(p, line, 0.0, -bow);
        }
        if popped {
            // (nothing left to carry: it clicks on the others itself)
            let at = |i: usize| (stops[i].1.0 + holds[i].0, stops[i].1.1 + holds[i].1);
            for i in 1..stops.len() {
                if b < stops[i].0 {
                    return along(at(i - 1), at(i), eio(seg(b, stops[i - 1].0, stops[i].0 - 0.08)));
                }
            }
            return at(stops.len() - 1);
        }
        if !held {
            return grab;
        }
        let p = carried(b);
        let (d, _) = crooked(b);
        let away = eio(seg(b, back + 0.2, back + 0.6));
        // (it lets go, steps back and looks)
        let look = 1.15
            * (away
                - if askew {
                    eio(seg(b, back + 0.45, back + 0.75))
                } else {
                    0.0
                });
        let grip = grip(b);
        (p.0 + d.0 + grip.0 + look, p.1 + d.1 + grip.1 + 0.8 * look)
    };
    let gone = seg(s.b, 3.35, 3.8);
    if gone >= 1.0 {
        return;
    }

    // the wind-up: it pops out of its ball, and is shaken awake
    if s.b < -1.6 {
        let out = fade(s.since(-4.0), 0.3) + fade(s.since(-2.0), 0.25);
        let sway = 0.13 * sin(TAU * 2.0 * (s.b + 3.75)) * bump(s.on(-3.75, -2.75));
        fx.pose(
            s.who,
            Pose {
                off: (sway, 0.0),
                squash: -0.16 * out,
                roll: 60.0 * sway,
                ..Pose::REST
            },
        );
    }
    // the place it was taken from stays marked
    let boxed = seg(s.now, 0.0, 0.05) * (1.0 - seg(s.b, back, back + 0.15));
    if boxed > 0.0 && held {
        let (a, b) = around(c, 1.72 + 0.5 * (1.0 - boxed));
        ants(&mut fx.paper(), a, b, 0.055, 1.6 * s.t, boxed);
    }
    if held && s.b >= 0.0 {
        let at = carried(s.b);
        let up_ = seg(s.b, 0.02, 0.2) * (1.0 - seg(s.b, back - 0.15, back));
        let before = carried(s.b - 0.05);
        let swing = (at.0 - before.0) * 16.0;
        let down = s.since(back);
        let (d, turned) = crooked(s.b);
        let spun = if kind == 2 {
            720.0 * eo(seg(s.b, back, back + 1.4))
        } else {
            0.0
        };
        let hops = if kind == 1 { 1.0 } else { 0.45 };
        fx.pose(
            hit.map_or(s.who, |b| b.ball),
            Pose {
                off: (at.0 - c.0 + d.0, at.1 - c.1 + d.1),
                lift: 0.55 * up_
                    + if down > 0.0 {
                        hops * (bump(seg(s.b, back, back + 0.4)) + 0.4 * bump(seg(s.b, back + 0.4, back + 0.7)))
                    } else {
                        0.0
                    },
                squash: -0.2 * fade(down, 0.16),
                way: PI / 2.0,
                roll: swing.clamp(-40.0, 40.0) * up_ + turned + spun,
                ..Pose::REST
            },
        );
        if down >= 0.0 {
            fx.dust(c, 1.5, seg(down, 0.0, 0.5), s.seed);
        }
    }
    // the clicks: on the hit, on what a popped one leaves to it, as it lets go, and as it puts right
    let at = tip(s.b);
    let k = SMALL * pop(s.on(-4.0, -3.72)) * (1.0 - eio(gone));
    let mut down = 0.0f64;
    let mut clicks = vec![(-2.5, tip(-2.5)), (-2.25, tip(-2.25)), (0.0, tip(0.0))];
    if held {
        clicks.push((back, tip(back)));
        if askew {
            clicks.extend(nudges.map(|n| (n, tip(n))));
        }
    }
    if popped {
        clicks.extend(stops.iter().skip(1).map(|&(b, _)| (b, tip(b))));
    }
    for &(b, p) in &clicks {
        let age = s.since(b);
        click(fx, p, OVER, SMALL, age, CYAN);
        down = down.max(fade(age, 0.17));
    }
    if held {
        down = down.max(seg(s.b, 0.0, 0.05) * (1.0 - seg(s.b, back, back + 0.1)));
    }
    if shot.on == On::Dome && s.b >= 0.12 {
        // the glass over the ball says no
        let u = pop(seg(s.age, 0.05, 0.2)) * (1.0 - gone);
        let shake = 0.2 * ring(s.age, 5.0, 0.6);
        not_here(fx, (at.0 + 0.7 + shake, at.1 + 0.75), 1.5 * u);
        return;
    }
    let me = Pointer {
        tip: at,
        h: OVER,
        k,
        down,
    };
    let step = 0.045 / s.beat;
    trails(fx, me, &[tip(s.b - step), tip(s.b - 2.0 * step)]);
    pointer(fx, me);
}

// ---- RESIZE: wide, tall, and how does it look small?

/// The ball and its box as they are pulled at the beat `b`: how far out of round (above 0 wide, below 0 tall), its size,
/// and how far its middle has gone.
#[derive(Clone, Copy)]
struct Pulled {
    wide: f64,
    size: f64,
    off: P,
}

impl Pulled {
    /// Its half width and half height, as a ball so pressed is drawn.
    fn half(&self) -> P {
        let (on, across) = (1.0 + self.wide.abs(), 1.0 - 0.55 * self.wide.abs());
        let (on, across) = (on.clamp(0.5, 1.6) * self.size, across.clamp(0.6, 1.4) * self.size);
        if self.wide >= 0.0 { (on, across) } else { (across, on) }
    }
}

/// How far a pull takes it out of round, and how much it makes of it.
const PULL: f64 = 0.6;
const MORE: f64 = 1.42;

fn resize(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    if s.b > -2.5 {
        // (from here on its box says who is meant)
        fx.no_ring();
    }
    let prey = |i: usize| -> Option<&Blow> {
        let shot = s.shots.get(i)?;
        s.blows
            .iter()
            .find(|b| own(b) && b.slot == 2 * i && dist(b.at, shot.at(1.0).0) < 2.0)
    };
    let first = prey(0);
    let c = first.map_or_else(|| polar(shot.at(1.0).0, shot.at(1.0).1, 1.0), |b| b.at);
    let second = prey(1).filter(|b| first.is_none_or(|f| f.ball == b.ball));
    // (a ball that bursts stands through the still moment first)
    let burst = |b: Option<&Blow>| b.is_some_and(|b| b.popped && b.landed() && b.now >= b.held);
    // how it stands at the beat `b`
    let pulled = |b: f64| -> Pulled {
        let mut p = Pulled {
            wide: 0.0,
            size: 1.0,
            off: (0.0, 0.0),
        };
        if b * s.beat < -0.07 {
            // the handle is pushed in a little first, twice
            let push = 0.5 * bump(seg(b, -1.5, -1.0)) + seg(b, -0.75, -0.2);
            p.wide = -0.24 * push;
            return p;
        }
        // (it is out as the picture stands still on the hit)
        let snap = |t: f64| eo(seg(t, -0.07, 0.02)) + 0.14 * ring(t, 7.0, 0.35);
        let (one, two) = (b * s.beat, (b - 1.0) * s.beat);
        if two < -0.07 {
            let u = snap(one);
            p.wide = lerp(-0.24, PULL, u);
            p.size = lerp(1.0, MORE, u);
        } else if b < 1.5 {
            let u = snap(two);
            p.wide = lerp(PULL, -PULL, u);
            p.size = MORE;
        } else {
            // let go: a jelly
            let t = b - 1.5;
            p.wide = -PULL * cos(TAU * t * 1.0) * (1.0 - eo(seg(t, 0.0, 1.35)));
            p.size = lerp(MORE, 1.0, eio(seg(t, 0.0, 0.5)));
            // and the small one
            let small = eio(seg(b, 2.75, 3.0)) - pop(seg(b, 3.5, 3.72));
            p.size *= 1.0 - 0.6 * small;
        }
        // (the side it is not pulled at stays where it is)
        let half = p.half();
        let hold = 1.0 - eio(seg(b, 1.5, 1.9));
        p.off = if two < -0.07 {
            (half.0 - 1.0, 0.0)
        } else {
            let was = eo(seg(two, -0.07, 0.03));
            ((half.0 - 1.0).max(0.0) * (1.0 - was), (half.1 - 1.0) * hold)
        };
        p
    };
    let now = pulled(s.b);
    let half = now.half();
    let mid = (c.0 + now.off.0, c.1 + now.off.1);
    // the pointer always lies down and to the right of its tip: whether it is over another ball there
    let others: Vec<P> = (s.foes.iter().chain(&s.mates))
        .filter(|m| first.is_none_or(|f| f.ball != m.ball))
        .map(|m| m.at)
        .collect();
    let in_way = |tip: P| {
        let on = |x: f64, y: f64| (tip.0 + SMALL * x, tip.1 + SMALL * y);
        let body = [on(0.15, 0.3), on(0.3, 0.65), on(0.45, 0.95)];
        others.iter().any(|&o| body.iter().any(|&p| dist(p, o) < 1.9))
    };
    // so it takes the handle to the left of that one, to pull it tall and to make it small, where a neighbour stands
    let tall = pulled(1.2).half().1;
    let low = |x: f64| (c.0 + x, c.1 + 2.0 * tall - 0.84);
    let left = in_way(low(0.0)) && !in_way(low(-0.9));
    let aside = in_way((c.0 + 2.6, c.1 + 1.9)) || in_way((c.0 + 0.6, c.1 + 0.6));
    let (pulls, takes) = (if left { -1.0 } else { 0.0 }, if aside { -1.0 } else { 1.0 });
    let there = !burst(first) && !burst(second) && first.is_some();
    // the box round it, its handles; round what has popped it closes and is gone
    let shut = first.filter(|f| f.popped).map_or(0.0, |f| seg(f.age, 0.0, 0.2))
        + second.filter(|f| f.popped).map_or(0.0, |f| seg(f.age, 0.0, 0.2));
    let shown = pop(s.on(-2.5, -2.3)) * (1.0 - seg(s.b, 3.72, 3.85)) * (1.0 - shut.min(1.0));
    if let Some(b) = first.filter(|_| there && shown > 0.0) {
        fx.pose(
            b.ball,
            Pose {
                off: now.off,
                size: now.size,
                squash: now.wide.abs(),
                way: if now.wide >= 0.0 { 0.0 } else { PI / 2.0 },
                ..Pose::REST
            },
        );
    }
    let r = (half.0 + 0.16, half.1 + 0.16);
    if shown > 0.0 {
        let k = shown.min(1.1);
        let (a, b) = ((mid.0 - r.0 * k, mid.1 - r.1 * k), (mid.0 + r.0 * k, mid.1 + r.1 * k));
        let line = |p: P, q: P| vec![(p, 0.055), (q, 0.055)];
        for (p, q) in [(a, (b.0, a.1)), ((b.0, a.1), b), (b, (a.0, b.1)), ((a.0, b.1), a)] {
            fx.band(MID + 0.6, line(p, q), CYAN, 0.0, true, 1.0);
        }
        for (x, y) in [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)] {
            let at = (mid.0 + f64::from(x) * r.0 * k, mid.1 + f64::from(y) * r.1 * k);
            // (the one that is held is lit)
            let held = (x, y) == (1, 0) && (-1.0..0.9).contains(&s.b)
                || (f64::from(x), y) == (pulls, 1) && (0.8..1.5).contains(&s.b)
                || (f64::from(x), y) == (takes, 1) && (2.72..3.5).contains(&s.b);
            let q = if held { 0.25 } else { 0.18 } * now.size.clamp(0.55, 1.0);
            let mut t = Tool::new(Place::facing(up(at, MID + 0.7), 0.0));
            t.bar(-q, -q, q, q, if held { PINK } else { WHITE }).flat();
            fx.tool(t);
        }
    }
    // how hard it was pulled: lines run off both its ends
    for (b, way) in [(0.0, 0.0), (1.0, PI / 2.0)] {
        let age = s.since(b);
        if (0.0..0.3).contains(&age) && first.is_some() {
            let u = age / 0.3;
            let at = |side: f64| {
                let end = if way == 0.0 { r.0 } else { r.1 };
                polar(mid, way + if side < 0.0 { PI } else { 0.0 }, end + 0.25 + 1.2 * eo(u))
            };
            for side in [-1.0, 1.0] {
                for lane in [-0.5, 0.0, 0.5] {
                    let p = off(at(side), way, 0.0, lane);
                    let q = off(p, way, side * (0.9 - 0.4 * lane.abs()) * (1.0 - u), 0.0);
                    fx.band(MID + 0.4, vec![(p, 0.09 * (1.0 - u)), (q, 0.02)], CYAN, 0.4, true, 1.0);
                }
            }
        }
    }
    // the pointer: over, a click, and then from handle to handle
    let handle = |b: f64, x: f64, y: f64| -> P {
        let p = pulled(b);
        let h = p.half();
        (c.0 + p.off.0 + x * (h.0 + 0.16), c.1 + p.off.1 + y * (h.1 + 0.16))
    };
    let rest = (s.me.0 + 1.0, s.me.1 + 0.95);
    let far = prey(1).filter(|b| first.is_some_and(|f| f.ball != b.ball));
    let tip = |b: f64| -> P {
        let grab = (c.0 + 0.3, c.1 + 0.34);
        if b < -2.5 {
            let out = along(s.me, rest, eo(seg(b, -4.0, -3.8)));
            return along(out, grab, eio(seg(b, -3.75, -2.6)));
        }
        if b < -1.0 {
            return along(grab, handle(b, 1.0, 0.0), eio(seg(b, -2.2, -1.6)));
        }
        if let Some(f) = far {
            // (the first one is gone: the second pull is another's)
            let at = (f.at.0 + 0.3, f.at.1 + 0.34);
            return along(handle(0.2, 1.0, 0.0), at, eio(seg(b, 0.25, 0.95)));
        }
        if b < 1.5 {
            let (one, two) = (handle(b.min(0.6), 1.0, 0.0), handle(b, pulls, 1.0));
            return along(one, two, eio(seg(b, 0.42, 0.85)));
        }
        // it lets go, steps back, looks; and takes a corner
        let step = (c.0 + if aside { -3.4 } else { 2.6 }, c.1 + 1.9);
        let p = along(handle(1.5, pulls, 1.0), step, eio(seg(b, 1.55, 2.0)));
        let corner = handle(b, takes, 1.0);
        let on = eio(seg(b, 2.35, 2.7)) - eio(seg(b, 3.6, 3.9));
        along(p, corner, on)
    };
    let mut down = 0.0f64;
    for b in [-2.5, -1.0, 0.8, 2.72] {
        click(fx, tip(b), OVER, SMALL, s.since(b), CYAN);
        down = down.max(fade(s.since(b), 0.17));
    }
    for (from, to) in [(-1.0, 0.45), (0.8, 1.5), (2.72, 3.5)] {
        if (from..to).contains(&s.b) && there {
            down = 1.0;
        }
    }
    if s.b < -3.4 {
        fx.pose(
            s.who,
            Pose {
                squash: -0.16 * fade(s.since(-4.0), 0.3),
                ..Pose::REST
            },
        );
    }
    let k = SMALL * pop(s.on(-4.0, -3.75)) * (1.0 - eio(s.on(3.9, 4.3)));
    let me = Pointer {
        tip: tip(s.b),
        h: OVER,
        k,
        down,
    };
    let step = 0.045 / s.beat;
    trails(fx, me, &[tip(s.b - step), tip(s.b - 2.0 * step)]);
    pointer(fx, me);
}

/// What RESIZE leaves: the two boxes it was pulled into, drawn on the paper.
fn crop(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.iter().find(|b| b.slot == 0 && own(b)) else {
        return;
    };
    let a = 0.5 * seg(s.b, 1.5, 2.5);
    let mut pen = fx.stain();
    for (x, y) in [(2.15, 0.98), (0.98, 2.15)] {
        let c = if x > y {
            (b.at.0 + 1.0, b.at.1)
        } else {
            (b.at.0, b.at.1 + 1.0)
        };
        let corners = [
            (c.0 - x, c.1 - y),
            (c.0 + x, c.1 - y),
            (c.0 + x, c.1 + y),
            (c.0 - x, c.1 + y),
        ];
        for i in 0..4 {
            pen.line(corners[i], corners[(i + 1) % 4], 0.07, DEEP, a);
            pen.disc(corners[i], 0.15, DEEP, a);
        }
    }
}

// ---- SCREENSAVER: will it hit the corner?

/// How far the ball's middle goes to each side of the screen's.
const ROOM: P = (1.80, 1.27);
/// The screen's half width and height, and its case round it.
const GLASS: P = (ROOM.0 + 1.06, ROOM.1 + 1.06);
const CASE: f64 = 0.42;
/// When it touches a wall, beats after the first one; the last one is the corner.
const WALLS: [f64; 4] = [0.0, 0.5, 1.0, 2.0];

/// A box with round corners, `r` round.
fn round(x: f64, y0: f64, y1: f64, r: f64) -> Vec<P> {
    let corners = [
        (x - r, y1 - r, 0.0),
        (r - x, y1 - r, 1.0),
        (r - x, y0 + r, 2.0),
        (x - r, y0 + r, 3.0),
    ];
    corners
        .into_iter()
        .flat_map(|(cx, cy, q)| {
            (0..=3).map(move |i| {
                let an = PI / 2.0 * (q + f64::from(i) / 3.0);
                (cx + r * cos(an), cy + r * sin(an))
            })
        })
        .collect()
}

/// Where the ball is in the screen `b` beats after the first wall, from the screen's middle: it starts at the wall `side`
/// (-1 the left one), touches the top on the eighth, the other wall on the two, and on the three it is in the corner.
fn bounced(b: f64, side: f64, down: f64) -> P {
    let x = if b < 1.0 { -1.0 + 2.0 * b } else { 3.0 - 2.0 * b };
    let y = if b < 0.5 {
        -1.0 / 3.0 - 4.0 / 3.0 * b
    } else {
        -1.0 + 4.0 / 3.0 * (b - 0.5)
    };
    (-side * x * ROOM.0, down * y * ROOM.1)
}

/// The colour it has after so many walls.
fn wall_colour(b: f64) -> Col {
    [CYAN, LEMON, PINK, LIME][usize::from(b >= 0.5) + usize::from(b >= 1.0) + usize::from(b >= 2.0)]
}

fn screensaver(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    fx.no_ring();
    let hit = s.blows.iter().find(|b| b.slot == 0 && own(b));
    let c = hit.map_or_else(|| polar(shot.at(1.0).0, shot.at(1.0).1, 1.0), |b| b.at);
    // the blow drives it against the far wall: so the television opens toward the middle of the page, where the picture is
    let (side, down) = (s.dir(), 1.0);
    let start = bounced(0.0, side, down);
    let mid = (c.0 - start.0, c.1 - start.1);
    let foe = 1 - s.side;
    // (a ball that bursts stands through the still moment first)
    let burst = |h: &Blow| hit.is_some_and(|f| f.ball == h.ball) && h.popped && h.landed() && h.now >= h.held;
    let lives = !s.blows.iter().any(burst);

    // the frame is drawn from corner to corner, a pull a beat, and lets the night in; then it is a television
    let pull = [(-3.0, 0.34), (-2.0, 0.68), (-1.0, 1.0)]
        .iter()
        .fold(0.0, |k, &(b, to)| lerp(k, to, eo(seg(s.b, b, b + 0.45))));
    let made = pop(s.on(-0.5, -0.28));
    let off_ = seg(s.b, 3.0, 3.3);
    let a = (mid.0 - GLASS.0, mid.1 - GLASS.1);
    let b = (a.0 + 2.0 * GLASS.0 * pull, a.1 + 2.0 * GLASS.1 * pull);
    if (-3.0..-0.28).contains(&s.b) {
        let dark = 0.9 * pull;
        fx.paper().poly(&[a, (b.0, a.1), b, (a.0, b.1)], NIGHT, dark);
        ants(&mut fx.paper(), a, b, 0.07, 2.0 * s.t, 1.0);
    }
    let live = s.b >= 0.0 && s.b < 3.0;
    let col = wall_colour(s.b);
    // every wall lights the whole screen up in its colour (the corner less: it has a light of its own), and gives the case
    // a knock
    let lit = WALLS.iter().map(|&w| fade(s.since(w), 0.24)).fold(0.0, f64::max);
    let glass = if live && hit.is_some() {
        mix(NIGHT, col, if s.b < 2.0 { 0.3 } else { 0.1 } * lit)
    } else {
        NIGHT
    };
    let shake = 0.1 * ring(s.age, 9.0, 0.3) + 0.1 * ring(s.since(1.0), 9.0, 0.3) + 0.12 * ring(s.since(2.0), 8.0, 0.5);
    if made > 0.0 {
        let k = made * (1.0 - eio(s.on(3.45, 3.8)));
        telly(fx, (mid.0 + shake, mid.1), k, glass, off_, s);
    }
    let b_in = s.b.clamp(0.0, 2.0);
    let at = bounced(b_in, side, down);
    let at = (mid.0 + at.0, mid.1 + at.1);
    if live {
        // its whole way as a line of light, a colour a wall
        for w in WALLS.windows(2) {
            if s.b <= w[0] {
                break;
            }
            let p = bounced(w[0], side, down);
            let q = bounced(w[1].min(b_in), side, down);
            let (p, q) = ((mid.0 + p.0, mid.1 + p.1), (mid.0 + q.0, mid.1 + q.1));
            let left = 1.0 - seg(s.b, 2.4, 3.0);
            fx.band(
                LOW + 0.2,
                vec![(p, 0.15), (q, 0.15)],
                wall_colour(w[0]),
                0.45,
                false,
                left,
            );
        }
    }
    // the ball itself, or, once it is broken, its ghost
    let home = eio(s.on(3.0, 3.35));
    let place = along(at, c, home);
    let there = hit.is_some() && lives;
    if s.b >= 0.0 && s.b < 3.6 && hit.is_some() {
        let wall = |w: f64| fade(s.since(w), 0.14);
        let press = WALLS.iter().map(|&w| wall(w)).fold(0.0, f64::max);
        let flat = if wall(0.5) > 0.01 { PI / 2.0 } else { 0.0 };
        let cheer = 0.5 * bump(s.on(2.25, 2.6)) + 0.35 * bump(s.on(2.6, 2.9)) + 2.0 * bump(home);
        if there {
            fx.pose(
                hit.map_or(s.who, |b| b.ball),
                Pose {
                    off: (place.0 - c.0, place.1 - c.1),
                    lift: cheer,
                    squash: -0.26 * press,
                    way: flat,
                    white: if s.now < 0.1 { 0.9 } else { 0.0 },
                    ..Pose::REST
                },
            );
        } else if live {
            fx.ghost(foe, up(place, MID), 1.0, 0.75);
        }
        if live {
            let k = 1.0 - seg(s.b, 2.7, 3.0);
            let mut t = Tool::new(Place::facing(up(place, MID + 0.1 + cheer), 0.0));
            t.dot((0.0, 0.0), 1.0, col).flat().glass(0.42 * k);
            fx.tool(t);
            fx.ring3(up(place, MID + 0.2 + cheer), 1.06, 0.1, col, k);
            fx.lit(up(place, 2.4), col, 0.9 * k, 3.0);
        }
    }
    // the walls ring where it touches them
    for (i, &w) in WALLS.iter().enumerate() {
        let age = if i == 0 { s.now } else { s.since(w) };
        if hit.is_none() || !(0.0..0.45).contains(&age) {
            continue;
        }
        let p = bounced(w, side, down);
        let n = match i {
            0 => (side, 0.0),
            1 => (0.0, -down),
            2 => (-side, 0.0),
            _ => (side, down),
        };
        let rim = (mid.0 + p.0 + n.0, mid.1 + p.1 + n.1);
        let col = wall_colour(w);
        fx.star(up(rim, LOW + 0.3), [1.9, 1.2, 1.9, 3.1][i], col, age, s.seed + i as u64);
        fx.embers(
            up(rim, MID),
            Some(angle(rim, mid)),
            age,
            0.45,
            5 + 3 * i as u64,
            6.0,
            col,
            s.seed + 9 + i as u64,
        );
    }
    // the corner. EXACTLY.
    let party = s.since(2.0);
    if hit.is_some() && (0.0..1.3).contains(&party) {
        let corner = (mid.0 + side * GLASS.0, mid.1 + down * GLASS.1);
        for (i, col) in [CYAN, LEMON, PINK, LIME].into_iter().enumerate() {
            let i = i as u64;
            fx.scraps(
                up(corner, MID + 1.0),
                party - 0.02 * i as f64,
                1.1,
                9,
                8.5,
                col,
                s.seed + 31 * i,
            );
            fx.embers(up(corner, MID + 1.0), None, party, 0.7, 5, 8.0, col, s.seed + 77 * i);
        }
        // and fireworks in the television
        for (i, (x, y, b)) in [(-0.62, -0.35, 2.22), (0.1, -0.62, 2.45), (-0.45, 0.55, 2.68)]
            .into_iter()
            .enumerate()
        {
            let at = (mid.0 + side * x * GLASS.0, mid.1 + y * GLASS.1);
            let (col, age) = ([PINK, LEMON, CYAN][i], s.since(b));
            fx.star(up(at, LOW + 0.1), 1.15, col, age, s.seed + 5 + i as u64);
            fx.embers(up(at, LOW + 0.1), None, age, 0.5, 6, 5.0, col, s.seed + 50 + i as u64);
        }
        let u = seg(party, 0.0, 0.4);
        fx.ring3(
            up(corner, MID + 0.5),
            0.6 + 3.2 * eo(u),
            0.22 * (1.0 - u),
            LEMON,
            1.0 - u * u,
        );
        fx.flash(up(corner, 2.0), LEMON, 0.6, 4.0, party);
    }
    // what hits somebody else (the ball is gone): a spark out of the screen
    for shot in s.shots.iter().filter(|x| x.i > 0 && x.on == On::Ball && x.flies()) {
        if dist(shot.at(1.0).0, c) > 2.0 {
            let (at, _) = shot.at(ei(shot.u));
            fx.star(up(at, MID + 1.0), 0.8, PINK, 0.05, s.seed);
        }
    }

    // the pointer: it pulls the frame open, gets out of the way, jumps for joy, and switches off
    let button = (mid.0 + GLASS.0 - 0.3, mid.1 + GLASS.1 + 0.36);
    let rest = (s.me.0 + 1.0, s.me.1 + 0.95);
    let aside = (mid.0 + GLASS.0 + 0.85, mid.1 - 1.3);
    let tip = |b_: f64| -> P {
        if b_ < -3.0 {
            let out = along(s.me, rest, eo(seg(b_, -4.0, -3.85)));
            return along(out, a, eio(seg(b_, -3.85, -3.08)));
        }
        if b_ < -0.5 {
            let k = [(-3.0, 0.34), (-2.0, 0.68), (-1.0, 1.0)]
                .iter()
                .fold(0.0, |k, &(b, to)| lerp(k, to, eo(seg(b_, b, b + 0.45))));
            return (a.0 + 2.0 * GLASS.0 * k, a.1 + 2.0 * GLASS.1 * k);
        }
        let full = (a.0 + 2.0 * GLASS.0, a.1 + 2.0 * GLASS.1);
        let p = along(full, aside, eio(seg(b_, -0.45, -0.1)));
        let p = along(p, button, eio(seg(b_, 2.62, 2.92)));
        let joy = 1.1 * bump(seg(b_, 2.05, 2.3)) + 0.7 * bump(seg(b_, 2.32, 2.55));
        (p.0, p.1 - joy)
    };
    if s.b < -3.4 {
        fx.pose(
            s.who,
            Pose {
                squash: -0.16 * fade(s.since(-4.0), 0.3),
                ..Pose::REST
            },
        );
    }
    let mut pressed = if (-3.0..-0.5).contains(&s.b) { 1.0 } else { 0.0 };
    for b in [-3.0, -0.5, 3.0] {
        click(fx, tip(b), OVER, SMALL, s.since(b), CYAN);
        pressed = f64::max(pressed, fade(s.since(b), 0.17));
    }
    let k = SMALL * pop(s.on(-4.0, -3.75)) * (1.0 - eio(s.on(3.5, 3.9)));
    let me = Pointer {
        tip: tip(s.b),
        h: OVER,
        k,
        down: pressed,
    };
    let step = 0.045 / s.beat;
    trails(fx, me, &[tip(s.b - step), tip(s.b - 2.0 * step)]);
    pointer(fx, me);
}

/// The television, its screen's middle at `c`, `k` of its size, its `glass` so bright, switched `off` (0 to 1: its picture
/// falls into a line, the line into a dot).
fn telly(fx: &mut Fx, c: P, k: f64, glass: Col, off_: f64, s: &Strike) {
    if k < 0.03 {
        return;
    }
    let (w, h) = GLASS;
    let mut t = Tool::new(Place::facing(up(c, LOW), 0.0).scaled(k, k));
    let sway = 0.12 * ring(s.age, 4.0, 0.7) + 0.2 * ring(s.since(2.0), 5.0, 0.9);
    // its aerial (low, and on the side where the slip with the attack's name is not), its feet
    let top = h + CASE;
    let foot = 0.95 * s.dir();
    t.taper(
        &[(foot - 0.12, top - 0.1), (foot - 1.35 + sway, top + 1.1)],
        0.1 * k,
        0.065 * k,
        STEEL,
    )
    .taper(
        &[(foot + 0.12, top - 0.1), (foot + 1.35 + sway, top + 1.1)],
        0.1 * k,
        0.065 * k,
        STEEL,
    )
    .dot((foot - 1.35 + sway, top + 1.1), 0.2 * k, LEMON)
    .dot((foot + 1.35 + sway, top + 1.1), 0.2 * k, LEMON)
    .slab(
        &[
            (foot - 0.7, top - 0.05),
            (foot + 0.7, top - 0.05),
            (foot + 0.42, top + 0.32),
            (foot - 0.42, top + 0.32),
        ],
        WINE,
    )
    .bar(-w + 0.3, -h - 1.35, -w + 1.0, -h - 0.7, WINE)
    .bar(w - 1.0, -h - 1.35, w - 0.3, -h - 0.7, WINE);
    // the case, with two knobs and a slit under the glass
    t.slab(&round(w + CASE, -h - 0.92, h + CASE, 0.55), PINK)
        .slab(&round(w + 0.14, -h - 0.14, h + 0.14, 0.4), WINE)
        .flat()
        .slab(&round(w, -h, h, 0.3), glass)
        .flat();
    for i in 0..5 {
        let x = -w + 0.7 + 0.42 * f64::from(i);
        t.bar(x, -h - 0.68, x + 0.18, -h - 0.36, WINE).flat();
    }
    t.dot((w - 0.3, -h - 0.5), 0.23 * k, LEMON)
        .dot((w - 1.0, -h - 0.5), 0.23 * k, CYAN);
    // the picture falls in: a line, a dot, nothing
    if off_ > 0.0 && off_ < 1.0 {
        let (one, two) = (eo(seg(off_, 0.0, 0.4)), eo(seg(off_, 0.35, 0.9)));
        let (x, y) = (lerp(w, 0.1, two), lerp(h, 0.07, one));
        t.bar(-x, -y, x, y, mix(NIGHT, WHITE, 0.25 + 0.75 * one)).flat();
    }
    fx.tool(t);
}

/// What SCREENSAVER leaves: the picture is burnt into the page, its four corners and the way the ball went to the one.
fn burnt_in(fx: &mut Fx, s: &Strike) {
    let Some(hit) = s.blows.iter().find(|b| b.slot == 0 && own(b)) else {
        return;
    };
    let a = 0.8 * seg(s.b, 3.4, 4.0);
    let start = bounced(0.0, s.dir(), 1.0);
    let mid = (hit.at.0 - start.0, hit.at.1 - start.1);
    let mut pen = fx.stain();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = (mid.0 + x * GLASS.0, mid.1 + y * GLASS.1);
        pen.line(p, (p.0 - 1.1 * x, p.1), 0.09, WINE, a)
            .line(p, (p.0, p.1 - 1.1 * y), 0.09, WINE, a);
    }
    for w in WALLS.windows(2) {
        let (p, q) = (bounced(w[0], s.dir(), 1.0), bounced(w[1], s.dir(), 1.0));
        let (p, q) = ((mid.0 + p.0, mid.1 + p.1), (mid.0 + q.0, mid.1 + q.1));
        pen.line(p, q, 0.07, WINE, 0.7 * a);
    }
}

// ---- LOST CURSOR: where is it? THERE it is

/// How long the big one's left edge is.
const HUGE: f64 = 10.5;
/// How often a ball that bounces away leaves a copy of itself on the page, seconds; from which beat on they are wiped off
/// again, and how quick, seconds a copy.
const EVERY: f64 = 0.055;
const WIPE: f64 = 2.85;
const QUICK: f64 = 0.014;

fn lost(fx: &mut Fx, s: &Strike) {
    let hits: Vec<&Blow> = s.blows.iter().filter(own).collect();
    let first = hits.first();
    let c = first.map_or(s.to, |b| b.at);
    // the big one's tip comes down beside the first ball it hits
    let tip = (c.0 - 0.75, c.1 - 0.8);
    // it is shaken on every beat of the aim, and grows with each
    let sizes = [(-4.0, 0.8), (-3.0, 1.7), (-2.0, 3.6), (-1.0, 6.8)];
    let mut k = 0.0;
    for (b, to) in sizes {
        k = lerp(k, to, pop(seg(s.b, b, b + 0.4)));
    }
    // then up, and down
    let rise = eio(s.on(-0.55, -0.2));
    let fall = ei(s.on(-0.2, 0.0));
    let k = lerp(lerp(k, 1.28 * HUGE, rise), HUGE, fall);
    let whole = s.b.floor();
    let shaking = if s.b < -0.6 {
        bump(seg(s.b, whole, whole + 0.75))
    } else {
        0.0
    };
    let swing = sin(TAU * 3.0 * (s.b - whole)) * shaking;
    // the shooter shakes its mouse
    if s.b < -0.6 {
        fx.pose(
            s.who,
            Pose {
                off: (0.42 * swing, 0.0),
                roll: 14.0 * swing,
                ..Pose::REST
            },
        );
    }
    let small = eio(seg(s.b, 0.45, 1.0));
    let k = lerp(k, SMALL, small);
    // (small it is seen beside the ball, not under it)
    let beside = 1.0 - eio(s.on(-2.0, -0.7));
    let press = fade(s.now - 0.02, 0.35) * f64::from(s.b >= 0.0);
    let end = 1.0 - eio(s.on(3.6, 4.0));
    let at = (
        tip.0 - 2.1 * beside + 0.32 * k.clamp(1.6, 6.0) * swing,
        tip.1 + 1.1 * beside - 0.05 * k * swing.abs(),
    );
    // at the end it runs along the first one's track and wipes the copies off
    let prey = hits.iter().enumerate().find(|(_, b)| !b.shielded);
    let track = |b_: f64| -> P {
        let (Some((i, b)), true) = (prey, b_ > WIPE) else {
            return at;
        };
        let gone = (b_ - WIPE) * s.beat / QUICK * EVERY;
        along(
            at,
            bounces(s, b, i, gone.min(ran(s, b))),
            eio(seg(b_, WIPE, WIPE + 0.12)),
        )
    };
    let me = Pointer {
        tip: track(s.b),
        h: LOW,
        k: k * end,
        down: 0.55 * press,
    };
    // the click: strokes as thick as a ball round its tip, a wave through the paper
    if s.b >= 0.0 {
        fx.ripple(tip, 1.0 + 13.0 * s.now, 1.8, 2.0, 0.34 * (1.0 - seg(s.now, 0.0, 1.0)));
        thud(fx, tip, 4.2, s.now, s.seed);
    }
    copies(fx, s, &hits);
    let step = 0.045 / s.beat;
    trails(fx, me, &[track(s.b - step), track(s.b - 2.0 * step)]);
    pointer(fx, me);
    if !hits.is_empty() {
        click(fx, tip, LOW + 0.2, 0.62 * HUGE, 0.45 * s.now, CYAN);
    }
    for b in hits.iter().skip(1) {
        fx.star(up(b.at, LOW), 2.1, CYAN, b.now, s.seed + b.i as u64);
    }
}

/// Where the `i`th ball of the wave is `t` seconds after it left: it jumps off its place and bounces away along the
/// page's lower edge, one to this side, the next to that.
fn bounces(s: &Strike, b: &Blow, i: usize, t: f64) -> P {
    /// How it falls, balls a second a second, and what a bounce leaves of its speed.
    const G: f64 = 46.0;
    const LEFT: f64 = 0.80;
    let floor = s.page.1 - 1.1;
    let vx = s.dir() * if i.is_multiple_of(2) { 5.2 } else { -6.4 } * (1.0 + 0.2 * rnd2(s.seed, i as u64));
    let (mut y, mut v, mut left) = (b.at.1, -9.0 - 3.0 * rnd(s.seed, 8 + i as u64), t);
    for _ in 0..12 {
        // when it is at the floor next
        let lands = (-v + (v * v + 2.0 * G * (floor - y).max(0.0)).sqrt()) / G;
        if lands >= left {
            break;
        }
        left -= lands;
        v = -(v + G * lands) * LEFT;
        y = floor;
    }
    (b.at.0 + vx * t, y + v * left + 0.5 * G * left * left)
}

/// How long it has bounced by now, seconds.
fn ran(s: &Strike, b: &Blow) -> f64 {
    (b.now - b.held).min(s.beat * (WIPE - 0.5 * b.slot as f64))
}

/// How the balls leave, as the old card game's cards did when it was won: what each leaves on the page is itself, again
/// and again.
fn copies(fx: &mut Fx, s: &Strike, hits: &[&Blow]) {
    let wiped = s.since(WIPE);
    for (i, b) in hits.iter().enumerate() {
        let until = ran(s, b);
        if until < 0.0 || b.shielded {
            continue;
        }
        for j in 0..=(until / EVERY) as u64 {
            // the oldest goes first
            if wiped > QUICK * j as f64 {
                continue;
            }
            let p = bounces(s, b, i, j as f64 * EVERY);
            if fx.seen(p, 1.2) {
                fx.ghost(1 - s.side, up(p, LOW), 1.0, 1.0);
            }
        }
        if !b.popped {
            // the ball itself runs ahead of them, and comes home from above
            let home = s.on(3.0, 3.3);
            let p = bounces(s, b, i, until);
            let pose = if home <= 0.0 {
                Pose {
                    off: (p.0 - b.at.0, p.1 - b.at.1),
                    ..Pose::REST
                }
            } else {
                Pose {
                    lift: 5.0 * (1.0 - ei(home)) + 0.5 * bump(s.on(3.3, 3.6)),
                    ..Pose::REST
                }
            };
            fx.pose(b.ball, pose);
        }
    }
}

/// What LOST CURSOR leaves: its shape, pressed into the paper.
fn pressed(fx: &mut Fx, s: &Strike) {
    let c = s.blows.iter().find(own).map_or(s.to, |b| b.at);
    let tip = (c.0 - 0.75, c.1 - 0.8);
    let pts: Vec<P> = POINTER
        .iter()
        .map(|p| (tip.0 + HUGE * p.0, tip.1 - HUGE * p.1))
        .collect();
    fx.press(&pts, 0.85 * seg(s.b, 0.0, 0.3));
}
