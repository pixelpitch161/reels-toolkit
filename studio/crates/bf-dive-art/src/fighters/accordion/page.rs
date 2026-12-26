//! PAGE TURNER: a glowing line across the middle of the stage, one half rises along it like the page of a book, with everybody on
//! it, and claps down on the other half. It swings back empty.

use super::*;
use bf_picture::dive::tricks::*;

/// When the line runs, when the page begins to rise, and how long it lies on the other half before it swings back.
const LINE: f64 = -2.2;
const RISES: f64 = -1.25;
const LIES: f64 = 0.28;
const EMPTY: f64 = 1.15;
/// How long whoever was slammed lies flat.
const FLAT: f64 = 1.5;

/// How far it is turned at beat `b`: 0 it lies where it belongs, 1 upside down on the other half.
fn turned_over(b: f64) -> f64 {
    if b < 0.0 {
        0.5 * eo(seg(b, RISES, -0.4)) + 0.5 * ei(seg(b, -0.42, 0.0))
    } else {
        1.0 - ei(seg(b, LIES, EMPTY))
    }
}

/// The half that turns: its back left square, its front right one, the line it turns about and whether it goes to the right.
fn half(s: &Scene, p: &Played) -> Option<(Sq, Sq, f64, bool)> {
    let t = p.told("turns")?;
    let (c, r) = (|| t.sq.iter().map(|q| q.c), || t.sq.iter().map(|q| q.r));
    let from = Sq {
        c: c().min()?,
        r: r().min()?,
    };
    let to = Sq {
        c: c().max()?,
        r: r().max()?,
    };
    let right = t.n > 0.5;
    let line = if right {
        s.at(to).0 + 0.5 * Geo::SQ
    } else {
        s.at(from).0 - 0.5 * Geo::SQ
    };
    Some((from, to, line, right))
}

pub fn turns(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((from, to, x, right)) = half(s, p) else { return };
    let (back, front) = (s.at(from).1 - 0.5 * Geo::SQ, s.at(to).1 + 0.5 * Geo::SQ);
    let side = if right { 1.0 } else { -1.0 };
    let u = turned_over(b);
    if b > RISES && b < EMPTY {
        let moved = Moved {
            tip: 180.0 * side * u,
            about: Some((x, 0.5 * (back + front))),
            ..Moved::STILL
        };
        fx.piece(from, to, moved);
    }
    // the back of the page: the lid of an accordion, with its chrome corners
    if (0.5..=1.0).contains(&u) && b > RISES {
        lid(
            fx,
            (0.5 * (s.at(from).0 + s.at(to).0), 0.5 * (back + front)),
            (s.at(to).0 - s.at(from).0 + 100.0, front - back),
        );
    }
    // the line in the middle
    let glows = there(b, LINE, EMPTY + 0.3, 0.3);
    if glows > 0.0 {
        let run = eo(seg(b, LINE, LINE + 0.7));
        trace(fx, &[(x, back), (x, front)], run, 13.0 * glows, MAGENTA, 0.0);
        trace(fx, &[(x, back), (x, front)], run, 5.0 * glows, WHITE, 0.0);
    }
    // clap!
    let wide = Geo::SQ * f64::from(to.c - from.c + 1);
    let far = x + side * wide;
    let mid = (x + 0.5 * side * wide, 0.5 * (back + front));
    if let Some(u) = after(b, 0.0, 1.1) {
        let n = ((front - back) / 46.0) as u64;
        let m = (wide / 46.0) as u64;
        let mut puffs: Vec<((f64, f64), f64)> = Vec::new();
        for i in 0..=n {
            let y = lerp(back, front, i as f64 / n as f64);
            puffs.push(((far, y), if right { 0.0 } else { dmath::PI }));
        }
        for i in 0..=m {
            let x = lerp(x, far, i as f64 / m as f64);
            puffs.push(((x, front), dmath::PI / 2.0));
            puffs.push(((x, back), -dmath::PI / 2.0));
        }
        for (i, (at, way)) in (0_u64..).zip(puffs) {
            let out = polar(at, way, 8.0 + 58.0 * eo(u));
            fx.puff(
                up(out, 12.0 + 18.0 * u),
                27.0,
                [244.0, 226.0, 246.0],
                0.08 + 0.92 * u,
                40 + i,
            );
        }
    }
    if let Some(u) = after(b, 0.0, 0.45) {
        // light shoots out all round
        let w = 26.0 * (1.0 - u);
        let out = 44.0 * eo(u);
        let (l, r) = (x.min(far) - out, x.max(far) + out);
        for (p, q) in [
            ((l, front + out), (r, front + out)),
            ((l, back - out), (r, back - out)),
            ((far + side * out, back - out), (far + side * out, front + out)),
        ] {
            fx.trail(&[up(p, 6.0), up(q, 6.0)], w, PALE, 0.9 * (1.0 - u));
        }
    }
    let age = b * s.beat;
    fx.blow(up(mid, 20.0), None, PALE, 1.6, age, 5);
    for t in p.all("claps") {
        for &v in &t.who {
            dizzy(fx, s.top(v), 0.5 * b, there(b, FLAT, FLAT + 1.6, 0.25), GOLD);
        }
    }
}

/// The back of the page round `mid`, so wide and so deep. (What is drawn on the floor of the page goes along with it.)
fn lid(fx: &mut Fx, mid: (f64, f64), (wide, deep): (f64, f64)) {
    let mut t = Tool::new(Place::level(up(mid, -36.0), 0.0));
    let (w, h) = (0.5 * wide, 0.5 * deep);
    let quad = |w: f64, h: f64| [(-w, -h), (w, -h), (w, h), (-w, h)];
    t.slab(&quad(w - 8.0, h - 8.0), MAGENTA);
    t.slab(&quad(w - 20.0, h - 20.0), DEEP).flat();
    t.slab(&quad(w - 34.0, h - 34.0), PALE).flat();
    t.slab(&quad(w - 38.0, h - 38.0), PLEAT).flat();
    // (its holes for the sound)
    let n = ((2.0 * h - 110.0) / 34.0) as i32;
    for i in 0..n {
        let y = 34.0 * (f64::from(i) - 0.5 * f64::from(n - 1));
        let l = w - 58.0 - 12.0 * f64::from(i % 2);
        t.slab(&[(-l, y - 7.0), (l, y - 7.0), (l, y + 7.0), (-l, y + 7.0)], MAGENTA)
            .flat();
    }
    for (x, y) in quad(1.0, 1.0) {
        t.slab(
            &[(x * w, y * h), (x * (w - 52.0), y * h), (x * w, y * (h - 52.0))],
            CHROME,
        )
        .metal();
    }
    fx.tool(t);
}

/// Everybody who was on the page or under it lies there flat, and pops up again.
pub fn slammed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((from, to, x, right)) = half(s, p) else {
        return Body::SAME;
    };
    let foot = s.foot(who);
    let wide = Geo::SQ * f64::from(to.c - from.c + 1);
    let deep = (s.at(from).1 - 50.0..s.at(to).1 + 50.0).contains(&foot.1);
    let off = if right { foot.0 - x } else { x - foot.0 };
    let under = deep && (0.0..wide).contains(&off);
    let mine = s.ring(who) == s.ring(p.who);
    if mine {
        // (its own side hops onto the back of the page, and off again)
        let high = 36.0 * eo(seg(b, -0.3, -0.06)) * (1.0 - ei(seg(b, LIES + 0.1, LIES + 0.5)));
        // (or it rides on the page, there and back)
        let below = deep && (-wide..0.0).contains(&off) && turned_over(b) > 0.6;
        return if under {
            Body::up(high + 60.0 * hop(b, -0.42, 0.0))
        } else if below {
            Body::NO_BAR
        } else {
            Body::SAME
        };
    }
    if b < 0.0 {
        let dark = turned_over(b) > 0.5 && under;
        return if dark { Body::NO_BAR } else { Body::SAME };
    }
    let hit = p.all("claps").any(|t| t.who.contains(&who));
    if !hit && !under {
        return Body::SAME;
    }
    if b < 0.5 * (LIES + EMPTY) {
        // (nothing of it is to be seen under there but the number of what it loses)
        return Body {
            scale: 0.02,
            ring: 0.0,
            bar: 0.0,
            ..Body::up(60.0)
        };
    }
    let flat = 1.0 - seg(b, FLAT, FLAT + 0.12);
    let pops = spring(1.1 * seg(b, FLAT, FLAT + 0.9)) * f64::from(u8::from(b > FLAT));
    Body {
        squash: (
            1.0 + 0.5 * flat - 0.2 * pops * (1.0 - flat),
            1.0 - 0.72 * flat + 0.25 * pops * (1.0 - flat),
        ),
        bar: seg(b, 0.35, 0.6),
        ..Body::up(34.0 * hop(b, FLAT + 0.05, FLAT + 0.6))
    }
}
