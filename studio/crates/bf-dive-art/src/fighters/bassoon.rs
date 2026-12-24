//! Bassoon, the sorcerer's naughty apprentice: a square of the stage that is a carpet, brooms that become more and more, a
//! note with a boot on it, and the king of the mountain himself.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => under_the_rug(fx, s, p, b),
        Slot::Lv2 | Slot::Lv3 | Slot::Low => {}
    }
}

fn stay(_: &mut Fx, _: &Scene, _: &Stay, _: f64) {}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => swept_under(s, p, b, who),
        Slot::Lv2 | Slot::Lv3 | Slot::Low => Body::SAME,
    }
}

fn held(_: &Scene, _: &Stay, _: f64, _: usize) -> Body {
    Body::SAME
}

/// Its long pointed shoes and its stockings.
const SHOE: V3 = [92.0, 206.0, 70.0];
const SHOE_LIGHT: V3 = [176.0, 240.0, 120.0];
const SOCK: V3 = [34.0, 108.0, 62.0];
/// Straw, light and dark, and the stick of a broom.
const STRAW: V3 = [250.0, 206.0, 96.0];
const STRAW_DARK: V3 = [198.0, 140.0, 50.0];
const STICK: V3 = [176.0, 104.0, 58.0];
/// The dust of a hundred years.
const DUST: V3 = [182.0, 174.0, 168.0];

// ---- Under the rug

/// How high it stands on its toes.
const TIPTOE: f64 = 36.0;
/// The underside of the rug, light and dark, its upper side, and its fringe.
const LINING: [V3; 2] = [[255.0, 150.0, 40.0], [226.0, 84.0, 36.0]];
const BOARDS: V3 = [128.0, 104.0, 186.0];
const FRINGE: V3 = [255.0, 240.0, 204.0];

/// When the rug goes up, when it is up, when it breaks over the enemy, and when that one is a lump.
const RISES: f64 = -1.35;
const STANDS: f64 = -0.95;
const BREAKS: f64 = -0.6;
const LIES: f64 = -0.3;
/// When the lump has got to where it comes out.
const POPS: f64 = 0.74;

/// What the Bassoon does to whom, and from where.
struct Prank {
    foe: usize,
    /// The square that is a rug, and the one the lump runs to.
    rug: (f64, f64),
    out: (f64, f64),
    /// Where the Bassoon stands beside it when it sweeps, and the way from there over the floor.
    beside: (f64, f64),
    way: f64,
}

fn prank(s: &Scene, p: &Played) -> Option<Prank> {
    let (t, home) = (p.told("rug")?, s.at(p.at));
    let (rug, out) = (s.at(t.sq[0]), s.at(t.sq[1]));
    let far = dist(rug, home);
    let beside = if far > 150.0 {
        along(rug, home, 104.0 / far)
    } else {
        home
    };
    Some(Prank {
        foe: *t.who.first()?,
        rug,
        out,
        beside,
        way: angle(beside, rug),
    })
}

/// How high the lump is: stamped flat on the big beat, and up again.
fn lump_high(b: f64) -> f64 {
    let up = 54.0 * seg(b, LIES - 0.08, LIES);
    let stamped = if b < 0.0 {
        1.0
    } else {
        lerp(0.16, 1.0, spring(seg(b, 0.08, 0.4)))
    };
    let restless = 1.0 + 0.1 * wave(4.0 * b);
    up * stamped * restless * (1.0 - seg(b, POPS - 0.06, POPS + 0.04))
}

fn under_the_rug(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(k) = prank(s, p) else { return };
    let (me, m) = (s.mid(p.who), s.mid(k.foe));
    if (-3.4..1.3).contains(&b) {
        shoes(fx, me, k.way, b);
        shoulders_a_broom(fx, me, k.way, b);
    }
    if (RISES..LIES).contains(&b) {
        // what lies under it: the dark, and dust
        let q = p.told("rug").map(|t| t.sq[0]).into_iter().collect::<Vec<Sq>>();
        Hole::of(s, &q).deep(7.0).rim(FRINGE).draw(fx);
        for i in 0..3 {
            let u = (b + dice(5, i)).rem_euclid(1.0);
            let q = (k.rug.0 - 40.0 + 80.0 * dice(6, i), k.rug.1 + 26.0 + 14.0 * dice(7, i));
            fx.puff(up(q, 6.0 + 16.0 * u), 13.0, DUST, 0.2 + 0.8 * u, 60 + i);
        }
        rug(fx, k.rug, seg(b, RISES, STANDS), seg(b, BREAKS, LIES), b);
    }
    if (LIES - 0.08..0.8).contains(&b) {
        lump(fx, s, (m.0, m.1), 54.0, lump_high(b));
    }
    if let Some(u) = after(b, LIES, 0.5) {
        for i in 0..4 {
            let way = dmath::PI * (0.25 + 0.5 * f64::from(i));
            let at = polar(k.rug, way, 58.0 + 30.0 * eo(u));
            fx.puff(up(at, 14.0), 20.0, DUST, u, 40 + i as u64);
        }
    }
    // the stamp
    if let Some(u) = after(b, 0.0, 0.8) {
        fx.blow(up(k.rug, 26.0), None, SHOE_LIGHT, 1.25, u * 0.8 * s.beat, 11);
        fx.shock(k.rug, 84.0, u, FRINGE);
    }
    // out it comes in a cloud of dust
    if let Some(u) = after(b, POPS - 0.02, 1.0) {
        cloud(fx, up(k.out, 26.0), 62.0, 8, DUST, u, 31);
    }
}

/// The rug: it `stands` (0 to 1) like a wall behind whoever stood on it, its fringe up there, and comes down `over` (0 to 1)
/// that one, until there is only a hill.
fn rug(fx: &mut Fx, at: (f64, f64), stands: f64, over: f64, b: f64) {
    const N: usize = 8;
    const WAVE: [f64; N] = [1.0, 1.4, 1.62, 1.72, 1.7, 1.55, 1.3, 1.0];
    const HILL: [f64; N] = [1.2, 0.95, 0.5, 0.05, -0.3, -0.8, -1.15, -1.1];
    let (rise, falls) = (eo(stands), ei(over));
    let long = lerp(96.0, 164.0, rise) / N as f64;
    // its corners from the back edge on: how far to the front and how high
    let mut line = vec![(-46.0, 1.5)];
    for i in 0..N {
        // (its far end is the first to rise, and the first to come down)
        let i_at = i as f64 / N as f64;
        let own = seg(rise, 0.0, 0.85 + 0.15 * i_at);
        let down = seg(falls, 0.0, 1.0 - 0.3 * i_at);
        let ripple = 0.16 * wave(1.4 * b - 1.3 * i_at) * rise * (1.0 - falls);
        let a = lerp(WAVE[i] * own + ripple, HILL[i], down);
        let (y, h) = line[i];
        line.push((y + long * dmath::cos(a), (h + long * dmath::sin(a)).max(1.5)));
    }
    let point = |i: usize, u: f64| {
        let (y, h) = line[i];
        let i_at = i as f64 / N as f64;
        // (it is wider up there, and flaps)
        let loose = rise * (1.0 - falls) * i_at;
        let flaps = 13.0 * wave(0.62 * u + 1.2 * b) * loose;
        (at.0 + u * (48.0 + 14.0 * loose), at.1 + y + 0.4 * flaps, h + flaps)
    };
    // what is behind the ball and what comes down before it
    let cut = if falls > 0.3 { 3 } else { N };
    for (from, to, by) in [(0, cut, 60.0), (cut, N, -46.0)] {
        if from == to {
            continue;
        }
        let mut t = Tool::new(Place::facing(behind(up(at, 60.0), by), 0.0));
        for i in from..to {
            let (p, q) = (line[i], line[i + 1]);
            let a = dmath::atan2(q.1 - p.1, q.0 - p.0);
            let below = a > dmath::PI / 4.0;
            const STRIPES: usize = 5;
            for j in 0..STRIPES {
                let u = |j: usize| 2.0 * j as f64 / STRIPES as f64 - 1.0;
                let quad = [
                    point(i, u(j)),
                    point(i, u(j + 1)),
                    point(i + 1, u(j + 1)),
                    point(i + 1, u(j)),
                ];
                let col = if below {
                    LINING[j % 2].map(|v| v * (0.68 + 0.05 * i as f64))
                } else {
                    BOARDS.map(|v| v * (0.86 + 0.25 * dmath::cos(a - 0.4)))
                };
                t.side(&quad, col).flat();
            }
        }
        if to == N {
            let (p, q) = (line[N - 1], line[N]);
            let (dy, dh) = (0.6 * (q.0 - p.0) / long + 0.4, 0.8 * (q.1 - p.1) / long);
            for j in 0..7 {
                let u = (f64::from(j) + 0.5) / 3.5 - 1.0;
                let c = point(N, u);
                let end = (c.0, c.1 + 17.0 * dy, (c.2 + 17.0 * dh).max(1.0));
                t.side(
                    &[
                        (c.0 - 5.0, c.1, c.2),
                        (c.0 + 5.0, c.1, c.2),
                        (end.0 + 6.5, end.1, end.2),
                        (end.0 - 6.5, end.1, end.2),
                    ],
                    FRINGE,
                )
                .flat();
            }
        }
        fx.tool(t);
    }
}

/// Its two shoes under its ball `me`, on tiptoe, toward `way`.
fn shoes(fx: &mut Fx, me: P3, way: f64, b: f64) {
    let foot = (me.2 - MID - TIPTOE).max(0.0);
    let mut c = Critter::new(up((me.0, me.1), foot), way, 1.0);
    let creeps = if b < -0.4 { 1.0 } else { 0.0 };
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let u = b + 0.5 * i as f64;
        let (ahead, lift) = (14.0 * wave(u + 0.25), 18.0 * wave(u).max(0.0));
        // (the one farther from the viewer is darker, so that there are two)
        let far = side * dmath::cos(way) < 0.0;
        let tone = if far { 0.66 } else { 1.0 };
        shoe(
            &mut c,
            (ahead * creeps, 20.0 * side, lift * creeps),
            TIPTOE + 12.0,
            0.8,
            tone,
        );
    }
    c.draw(fx);
}

/// A leg from its hip, `hip` high, down to a long pointed shoe with a bell on its curled tip: its toes at `p`, its heel up
/// by `tiptoe` (0 to 1), all of it as bright as `tone` says.
fn shoe(c: &mut Critter, p: P3, hip: f64, tiptoe: f64, tone: f64) {
    let ((a, r, h), green) = (p, SHOE.map(|v| v * tone));
    let heel = (a - 12.0 + 4.0 * tiptoe, r, h + 7.0 + 18.0 * tiptoe);
    c.limb((0.3 * a - 4.0, 0.7 * r, hip), heel, 6.0, 6.0, SOCK)
        .bend(&[heel, (a + 8.0, r, h + 9.0), (a + 34.0, r, h + 7.5)], 9.5, 9.0, green)
        .bend(
            &[
                (a + 32.0, r, h + 7.5),
                (a + 54.0, r, h + 8.0),
                (a + 66.0, r, h + 17.0),
                (a + 66.0, r, h + 28.0),
            ],
            8.4,
            3.4,
            green,
        )
        .nearer(0.5)
        .ball((a + 65.0, r, h + 31.0), 6.0, GOLD)
        .nearer(1.0);
}

/// Its broom: over its shoulder, down and swish, up in the air as it jumps, and away.
fn shoulders_a_broom(fx: &mut Fx, me: P3, way: f64, b: f64) {
    let k = eo(seg(b, -3.4, -3.0)) * (1.0 - seg(b, 0.9, 1.2));
    let hand = moved(me, (26.0 * dmath::cos(way), 14.0 * dmath::sin(way), 6.0));
    // (how steep it is: on its shoulder it points back and up)
    let down = eo(seg(b, -1.15, -0.85));
    let sweeps = 0.32 * wave(2.2 * (b + 0.85)) * there(b, -0.95, BREAKS + 0.1, 0.12);
    let lifts = eo(seg(b, BREAKS + 0.06, -0.25));
    let steep = lerp(lerp(2.45, -0.36, down), 1.75, lifts) + 0.06 * wave(b);
    let over = way + sweeps;
    let (co, si) = (dmath::cos(steep), dmath::sin(steep));
    let dir = (co * dmath::cos(over), co * dmath::sin(over), si);
    // (behind its ball, but for the sweep)
    let hand = behind(hand, if steep > 1.3 { 40.0 } else { -44.0 });
    broom(fx, hand, dir, k);
}

/// A broom: its stick begins at `hand` and its straw is where `dir` leads, 150 long.
fn broom(fx: &mut Fx, hand: P3, dir: P3, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::axis(hand, dir), k);
    t.rod((-24.0, 0.0), (98.0, 0.0), 5.4, STICK).slab(
        &[
            (94.0, 9.0),
            (110.0, 14.0),
            (150.0, 27.0),
            (154.0, 0.0),
            (150.0, -27.0),
            (110.0, -14.0),
            (94.0, -9.0),
        ],
        STRAW,
    );
    for (y0, y1) in [(5.0, 15.0), (0.0, 0.0), (-5.0, -15.0)] {
        t.rod((112.0, y0), (149.0, y1), 2.0, STRAW_DARK).flat();
    }
    t.rod((104.0, -13.0), (104.0, 13.0), 5.0, RED);
    fx.tool(t);
}

fn swept_under(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(k) = prank(s, p) else {
        return Body::SAME;
    };
    let home = s.mid(p.who);
    if who == p.who {
        let toes = TIPTOE * there(b, -3.4, 1.3, 0.3);
        let to = |q: (f64, f64)| (q.0 - home.0, q.1 - home.1);
        let (beside, on) = (to(k.beside), to(k.rug));
        // to the rug, onto the lump, and home again
        let (by, h) = if b < -0.4 {
            (along((0.0, 0.0), beside, eo(seg(b, -1.5, -1.05))), 0.0)
        } else if b < 0.0 {
            let u = seg(b, -0.4, 0.0);
            (
                along(beside, on, u),
                96.0 * bump(u) + lump_high(b.min(-0.01)) * u * (1.0 - 0.8 * seg(u, 0.85, 1.0)),
            )
        } else {
            let u = seg(b, 0.16, 0.75);
            (along(on, (0.0, 0.0), u), 60.0 * bump(u) + lump_high(b) * (1.0 - u))
        };
        let looks = 46.0 * wave(0.5 * b) * there(b, -3.2, -1.4, 0.3);
        let press = there(b, -0.04, 0.24, 0.08);
        return Body {
            turn: looks,
            squash: (1.0 + 0.22 * press, 1.0 - 0.26 * press),
            by: (by.0, by.1, toes + h),
            ..Body::SAME
        };
    }
    if who != k.foe {
        return Body::SAME;
    }
    // the rug is pulled away from under it; it ducks, is gone, and comes out grey
    if b < LIES - 0.06 {
        let ducks = seg(b, STANDS, BREAKS - 0.1);
        let pressed = seg(b, BREAKS, LIES - 0.06);
        return Body {
            squash: (1.0 + 0.12 * ducks, 1.0 - 0.2 * ducks - 0.28 * pressed),
            by: (2.6 * wave(8.0 * b) * ducks, 0.0, 56.0 * hop(b, RISES, STANDS + 0.05)),
            ..Body::SAME
        };
    }
    if b < POPS {
        return Body {
            ring: 0.0,
            ..Body::HIDDEN
        };
    }
    let u = seg(b, POPS, 1.35);
    let grey = 1.0 - seg(b, 1.75, 2.2);
    Body {
        tint: dyed(s.color(who), DUST, 0.85 * grey),
        roll: 360.0 * eo(u),
        by: (3.4 * wave(7.0 * b) * there(b, 1.5, 2.1, 0.15), 0.0, 80.0 * bump(u)),
        ..Body::SAME
    }
}
