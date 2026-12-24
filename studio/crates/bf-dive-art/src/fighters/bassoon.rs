//! Bassoon, the sorcerer's naughty apprentice: a square of the stage that is a carpet, brooms that become more and more, a
//! note with a boot on it, and the king of the mountain himself.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => under_the_rug(fx, s, p, b),
        Slot::Lv2 => hops_off(fx, s, p, b),
        Slot::Lv3 => kick_me(fx, s, p, b),
        Slot::Low => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "brooms" => brooms(fx, s, it, b),
        "note" => note(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => swept_under(s, p, b, who),
        Slot::Lv2 => gets_wet(s, p, b, who),
        Slot::Lv3 => kicks(s, p, b, who),
        Slot::Low => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "brooms" => whacks(s, it, b, who),
        "note" => is_kicked(s, it, b, who),
        _ => Body::SAME,
    }
}

/// Its long pointed shoes, its stockings, and the soles.
const SHOE: V3 = [92.0, 206.0, 70.0];
const SHOE_LIGHT: V3 = [176.0, 240.0, 120.0];
const SOCK: V3 = [34.0, 108.0, 62.0];
const SOLE_GREEN: V3 = [28.0, 84.0, 48.0];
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
        .limb(
            (heel.0 - 3.0, r, heel.2 + 11.0),
            (heel.0 + 9.0, r, heel.2 + 9.0),
            5.0,
            5.0,
            SHOE_LIGHT.map(|v| v * tone),
        )
        .nearer(4.0)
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

// ---- BROOM SERVICE

/// The water, light and dark, and the bucket.
const WATER: V3 = [58.0, 176.0, 255.0];
const DEEP: V3 = [26.0, 110.0, 226.0];
const FOAM: V3 = [240.0, 252.0, 255.0];
const SILVER: V3 = [206.0, 214.0, 232.0];
const CAP: V3 = [232.0, 40.0, 48.0];

/// A broom in service: a skirt of straw to walk on, a stick, two eyes under a red page boy's cap, and a bucket in its thin arms.
struct Boy {
    at: P3,
    way: f64,
    size: f64,
    /// How much of it there is below and above the middle of its stick, 0 to 1: it grows again from either half.
    low: f64,
    high: f64,
    /// How far it bows (0 to 1), and how it leans on the screen.
    bows: f64,
    roll: f64,
    /// Its bucket: held (0), swung back (-1) or emptied over somebody (1); and whether there is water in it.
    swing: f64,
    full: bool,
    look: P3,
}

impl Boy {
    /// One that stands at `at` and looks at the point `look`.
    fn new(at: P3, size: f64, look: P3) -> Boy {
        Boy {
            at,
            way: angle((at.0, at.1), (look.0, look.1)),
            size,
            low: 1.0,
            high: 1.0,
            bows: 0.0,
            roll: 0.0,
            swing: 0.0,
            full: true,
            look,
        }
    }

    fn draw(&self, fx: &mut Fx, b: f64) {
        let mut c = Critter::new(self.at, self.way, self.size);
        c.leaning(self.roll, 0.55 * self.bows);
        let (low, high) = (self.low, self.high);
        // its straw, in seven bunches that take turns to step
        if low > 0.05 {
            for i in 0..7 {
                let a = f64::from(i) * dmath::TAU / 7.0;
                let step = 5.0 * wave(b + 0.5 * f64::from(i % 2)).max(0.0);
                let (co, si) = (dmath::cos(a), dmath::sin(a));
                let end = (16.0 * low * co, 16.0 * low * si, 44.0 - (40.0 - step) * low);
                let col = if i % 2 == 0 { STRAW } else { STRAW_DARK };
                c.limb((4.0 * co, 4.0 * si, 44.0), end, 3.4, 6.4 * low, col);
            }
            c.limb((0.0, 0.0, 41.0), (0.0, 0.0, 47.0), 9.0 * low, 8.0 * low, CAP)
                .nearer(3.0);
        }
        let top = lerp(62.0, 94.0, high);
        c.limb((0.0, 0.0, lerp(60.0, 44.0, low)), (0.0, 0.0, top), 5.2, 5.2, STICK);
        if high > 0.05 {
            self.head(&mut c, top, b);
            self.bucket(&mut c);
        }
        c.draw(fx);
    }

    /// A knob of wood with a nose, two eyes, and the cap: turned a little to the viewer, so that its face is seen.
    fn head(&self, c: &mut Critter, top: f64, b: f64) {
        let k = self.high;
        let on = |a: f64, r: f64, u: f64| (k * a, k * r, k * u);
        c.from((0.0, 0.0, top), 1.05 * dmath::cos(self.way), 0.05 * wave(b))
            .ball((0.0, 0.0, 0.0), 16.0 * k, [226.0, 166.0, 110.0])
            .eyes(on(12.0, 7.4, 0.5), 7.2 * k, self.look, b)
            .ball(on(17.0, 0.0, -6.0), 4.0 * k, STICK);
        // (flat on top, whichever side is seen)
        for (r, u, col, nearer) in [(4.6, 12.5, GOLD, 5.0), (7.0, 21.0, CAP, 6.0)] {
            let half = 18.5 - r;
            c.limb(on(-half - 2.0, 0.0, u), on(half - 2.0, 0.0, u), r * k, r * k, col)
                .nearer(nearer)
                .limb(on(-2.0, -half, u), on(-2.0, half, u), r * k, r * k, col)
                .nearer(nearer);
        }
        c.ball(on(-2.0, 0.0, 30.0), 4.6 * k, GOLD)
            .nearer(8.0)
            .from((0.0, 0.0, 0.0), 0.0, 0.0);
    }

    fn bucket(&self, c: &mut Critter) {
        let (w, k) = (self.swing, self.high);
        // where it is, and how it is tipped: on its way back, held, or over somebody's head
        let (at, tip) = if w < 0.0 {
            ((lerp(27.0, 2.0, -w), 46.0 - 6.0 * w), 0.7 * w)
        } else {
            ((lerp(27.0, 38.0, w), lerp(46.0, 84.0, w)), 2.1 * w)
        };
        let side = 17.0 * (-w).max(0.0);
        let (co, si) = (dmath::cos(tip), dmath::sin(tip));
        let on = |u: f64| (k * (at.0 + u * si), side, at.1 + k * u * co);
        for r in [-1.0, 1.0] {
            let hand = on(6.0);
            let hand = (hand.0, hand.1 + 12.0 * r, hand.2);
            c.bend(
                &[
                    (0.0, 5.0 * r, 72.0),
                    (10.0 * k, 17.0 * r + 0.5 * side, 0.5 * (72.0 + hand.2) - 5.0),
                    hand,
                ],
                3.4 * k,
                3.4 * k,
                STICK,
            );
        }
        c.limb(on(-10.0), on(10.0), 10.0 * k, 14.0 * k, SILVER)
            .limb(on(-1.0), on(1.0), 13.0 * k, 13.4 * k, mix(SILVER, DEEP, 0.35))
            .nearer(0.5)
            .disc(
                on(12.5),
                (si, 0.0, co),
                13.0 * k,
                if self.full { WATER } else { [64.0, 70.0, 96.0] },
            )
            .nearer(5.0);
    }
}

/// When the first broom hops off, when it bows, and when it is whacked in two.
const HOPS_OFF: f64 = -3.3;
const BOWS: f64 = -1.0;
const WHACK: f64 = 0.55;
/// How long the halves of a broom need to be whole brooms again.
const GROWS: f64 = 0.75;

/// Where a broom stands that comes from `from` to the fighter whose foot is at `foe`: before its ball, on that side.
fn before(from: (f64, f64), foe: (f64, f64)) -> (f64, f64) {
    let far = dist(from, foe).max(1.0);
    let side = if from.0 < foe.0 { -1.0 } else { 1.0 };
    let k = (from.0 - foe.0).abs() / far;
    (foe.0 + side * (50.0 + 32.0 * k), foe.1 + 34.0)
}

/// The first broom on its way, and its bucket on the big beat.
fn hops_off(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("broom") else { return };
    let (Some(&foe), start) = (t.who.first(), s.at(t.sq[0])) else {
        return;
    };
    let (on, m) = (s.at(t.sq[1]), s.mid(foe));
    let stays = p.told("brooms").is_some();
    let gone = if stays { WHACK } else { 1.2 };
    if !(HOPS_OFF..gone).contains(&b) {
        return;
    }
    let goal = before(start, on);
    let first = polar(start, angle(start, goal), 46.0);
    // four hops, one every half beat
    let u = seg(b, -3.0, BOWS) * 4.0;
    let (i, part) = (u.floor(), u - u.floor());
    let q = along(first, goal, (i + eo(part)) / 4.0);
    let mut boy = Boy::new(up(q, 40.0 * bump(part)), 1.0, m);
    if b < BOWS - 0.2 {
        boy.way = angle(first, goal);
    }
    boy.size = spring(seg(b, HOPS_OFF, -2.8)) * (1.0 - seg(b, 0.9, 1.2));
    boy.bows = hop(b, BOWS, -0.4);
    boy.swing = swings(b, 0.0);
    boy.full = b < 0.0;
    boy.roll = 0.05 * wave(b);
    boy.draw(fx, 2.0 * b);
    pours(fx, s, boy.at, 1.0, m, b, 1.3, p.sn);
}

/// How a bucket swings that is emptied at beat `at`.
fn swings(b: f64, at: f64) -> f64 {
    let back = eo(seg(b, at - 0.5, at - 0.2));
    let over = ei(seg(b, at - 0.16, at));
    lerp(-back, 1.0, over) * (1.0 - eo(seg(b, at + 0.3, at + 0.6)))
}

/// The water of a bucket that is emptied over the ball at `to` at beat 0 by somebody at `from`, `size` big.
#[allow(clippy::too_many_arguments)]
fn pours(fx: &mut Fx, s: &Scene, from: P3, size: f64, to: P3, b: f64, much: f64, seed: u32) {
    let age = b * s.beat;
    let mouth = moved(from, (0.0, 0.0, 88.0 * size));
    let mouth = between(mouth, to, 0.25);
    if (-0.14..0.34).contains(&b) {
        // in a high arc out of the bucket, over the ball and down on its other side
        let way = if to.0 > mouth.0 { 1.0 } else { -1.0 };
        let mut t = Tool::sized(Place::facing(behind(to, -48.0), 0.0), much);
        let from = (
            (mouth.0 - to.0) / much,
            (mouth.2 - to.2 + 0.5 * (to.1 - mouth.1)) / much,
        );
        let line = |u: f64| {
            let (p, q) = (along(from, (0.0, 74.0), u), along((0.0, 74.0), (46.0 * way, -8.0), u));
            along(p, q, u)
        };
        let (tail, head) = (ei(seg(b, 0.04, 0.34)), seg(b, -0.14, 0.05));
        let pts: Vec<(f64, f64)> = (0..=6).map(|i| line(lerp(tail, head, f64::from(i) / 6.0))).collect();
        let lit: Vec<(f64, f64)> = pts.iter().map(|p| (p.0 - 2.0 * way, p.1 + 4.0)).collect();
        t.taper(&pts, 6.0, 18.0, DEEP).taper(&lit, 3.6, 12.0, WATER).flat();
        let tip = pts[6];
        for (x, y, r) in [(10.0, 6.0, 10.0), (2.0, -12.0, 8.0), (-10.0, 13.0, 8.0)] {
            t.dot((tip.0 + x * way, tip.1 + y), r, FOAM).flat();
        }
        fx.tool(t);
    }
    if let Some(u) = after(b, 0.0, 0.55) {
        // a crown of it round the ball
        let mut t = Tool::sized(Place::facing(behind(to, -44.0), 0.0), much);
        for i in 0..8 {
            let a = (f64::from(i) + 0.5 * dice(seed, i as u64)) * dmath::TAU / 8.0;
            let far = 74.0 + 16.0 * dice(seed, 9 + i as u64);
            let (p, q) = (lerp(24.0, far - 6.0, eo(u)), lerp(40.0, far, eo(u)));
            let r = 10.0 * (1.0 - u);
            t.taper(
                &[polar((0.0, 0.0), a, p), polar((0.0, -10.0 * u), a, q)],
                0.5 * r,
                r,
                WATER,
            )
            .dot(polar((0.0, -10.0 * u), a, q), 0.55 * r, FOAM)
            .flat();
        }
        fx.tool(t);
    }
    if b >= 0.0 {
        fx.blow(to, None, WATER, 0.8 * much, age, seed.into());
        fx.splash(to, age, 0.9, (14.0 * much) as u64, 330.0, WATER, seed.into());
        let k = there(b, 0.05, 1.6, 0.4);
        let foot = (to.0, to.1 + 4.0);
        fx.floor()
            .ellipse(foot, 66.0 * much * k, 44.0 * much * k, WATER, 0.6 * k);
        fx.floor().ellipse(
            (foot.0 - 12.0, foot.1 - 8.0),
            30.0 * much * k,
            14.0 * much * k,
            FOAM,
            0.4 * k,
        );
    }
}

/// A stroke that breaks wood at `at`, `b` beats ago: crack.
fn crack(fx: &mut Fx, s: &Scene, at: P3, size: f64, b: f64, seed: u32) {
    let age = b * s.beat;
    if let Some(u) = after(b, 0.0, 0.35) {
        let mut t = Tool::sized(Place::facing(behind(at, -70.0), 0.3), size * lerp(0.6, 1.2, eo(u)));
        let pts: Vec<(f64, f64)> = (0..12)
            .map(|i| {
                let out = if i % 2 == 0 { 44.0 + 16.0 * dice(seed, i) } else { 17.0 };
                polar((0.0, 0.0), i as f64 * dmath::TAU / 12.0, out * (1.0 - 0.5 * u))
            })
            .collect();
        t.slab(&pts, WHITE).flat();
        t.slab(&pts.iter().map(|p| (0.6 * p.0, 0.6 * p.1)).collect::<Vec<_>>(), GOLD)
            .flat();
        fx.tool(t);
    }
    fx.chips(at, None, age, 0.7, 7, 300.0, STICK, seed.into());
    fx.chips(at, None, age, 0.7, 6, 260.0, STRAW, u64::from(seed) + 1);
}

/// Where number `i` of the small brooms stands beside the fighter whose foot is at `foe`: two before it, two behind them.
fn beside(fx: &Fx, foe: (f64, f64), i: usize) -> (f64, f64) {
    let side = if i % 2 == 0 { -1.0 } else { 1.0 };
    let (x, y) = if i < 2 { (62.0, 34.0) } else { (76.0, -22.0) };
    let q = (foe.0 + side * x, foe.1 + y);
    // (nobody stands on nothing)
    if fx.over_boards(q) {
        q
    } else {
        (foe.0 + 0.62 * side * x, foe.1 + y.max(20.0))
    }
}

/// The small brooms from the first whack on: two, then four, until they all fall over.
fn brooms(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let (m, foot) = (s.mid(foe), s.foot(foe));
    let visits: Vec<&Told> = it.all("service").collect();
    let start = s.at(it.came.sq.first().copied().unwrap_or(Sq::new(0, 0)));
    let cracked = moved(up(before(start, foot), 0.0), (0.0, 0.0, 60.0));
    if (WHACK..WHACK + 1.0).contains(&b) {
        crack(fx, s, cracked, 1.2, b - WHACK, it.id);
    }
    // when the second two come out of the first two
    let again = visits.first().map(|t| t.b + 0.75);
    let hops = (m.2 - MID).max(0.0);
    for i in 0..4 {
        let born = if i < 2 {
            Some(WHACK)
        } else {
            again.map(|t| t + 0.25 * (i - 2) as f64)
        };
        let Some(born) = born.filter(|&t| b >= t) else { continue };
        let goal = beside(fx, foot, i);
        // out of the broom that was whacked: over there, and whole again
        let from = if i < 2 {
            (cracked.0, cracked.1)
        } else {
            beside(fx, foot, i - 2)
        };
        let u = seg(b, born, born + GROWS);
        let q = along(from, goal, eo(u));
        let small = again.map_or(0.0, |t| seg(b, t, t + 0.6));
        let mut boy = Boy::new(up(q, 60.0 * bump(u) + hops), lerp(0.8, 0.68, small), m);
        // (the lower half grows a head, the upper one straw)
        let whole = spring(seg(u, 0.25, 1.0));
        if i % 2 == 0 || i >= 2 {
            boy.low = whole;
        } else {
            boy.high = whole;
        }
        // (the first two are broken once more)
        if let Some(t) = again.map(|t| t + 0.25 * i as f64).filter(|&t| i < 2 && b >= t) {
            boy.high = spring(seg(b, t + 0.15, t + GROWS));
        }
        boy.roll =
            0.09 * wave(0.5 * b + 0.5 * i as f64) + 6.0 * (1.0 - u) * (1.0 - u) * if i % 2 == 0 { -1.0 } else { 1.0 };
        boy.at.2 += 5.0 * wave(b + 0.25 * i as f64).max(0.0);
        for (k, visit) in visits.iter().enumerate() {
            if k == 0 && i > 1 {
                continue;
            }
            let at = visit.b + 0.25 * i as f64;
            boy.swing += swings(b, at);
            boy.full &= !(at..at + 1.0).contains(&b);
            if (at - 0.1..at + 1.6).contains(&b) {
                pours(
                    fx,
                    s,
                    boy.at,
                    0.7,
                    m,
                    b - at,
                    if k == 0 { 0.85 } else { 0.62 },
                    it.id * 8 + i as u32 + 40,
                );
            }
        }
        // the last time: all of them fall over, at once
        let falls = b - it.goes;
        if falls > 0.0 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let down = seg(falls, 0.0, 0.35);
            boy.roll = side * (1.5 * ei(down) - 0.16 * hop(falls, 0.35, 0.65));
            boy.size *= 1.0 - seg(falls, 1.2, 1.6);
            boy.full = false;
            boy.swing = 0.0;
            if let Some(u) = after(falls, 0.33, 0.6) {
                fx.puff(up((q.0 + side * 40.0, q.1), 10.0), 20.0, DUST, u, i as u64);
            }
        }
        boy.draw(fx, b);
    }
    // the enemy whacks one after the other
    if let Some(t) = again {
        for i in 0..2 {
            let at = beside(fx, foot, i);
            crack(fx, s, up(at, 50.0), 0.85, b - t - 0.25 * i as f64, it.id + 7 + i as u32);
        }
    }
}

/// How a ball looks that has just got a bucket of water, `b` beats ago.
fn wet(s: &Scene, who: usize, b: f64, much: f64) -> Body {
    if !(0.0..1.6).contains(&b) {
        return Body::SAME;
    }
    let pressed = hop(b, 0.0, 0.34) * much;
    let dry = 1.0 - seg(b, 1.0, 1.6);
    Body {
        squash: (1.0 + 0.2 * pressed, 1.0 - 0.28 * pressed),
        tint: dyed(s.color(who), WATER, 0.45 * dry * much),
        by: (2.6 * wave(6.0 * b) * there(b, 0.7, 1.4, 0.2), 0.0, 0.0),
        ..Body::SAME
    }
}

/// It goes for something at `at` on the big beat of the whack, and comes back.
fn lunges(s: &Scene, who: usize, at: (f64, f64), b: f64) -> Body {
    let foot = s.foot(who);
    let k = hop(b, -0.2, 0.3);
    let way = angle(foot, at);
    Body {
        by: (40.0 * k * dmath::cos(way), 24.0 * k * dmath::sin(way), 16.0 * k),
        roll: 26.0 * k * if at.0 > foot.0 { 1.0 } else { -1.0 },
        ..Body::SAME
    }
}

fn gets_wet(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.told("broom") {
        Some(t) if t.who.first() == Some(&who) => wet(s, who, b, 1.0),
        _ => Body::SAME,
    }
}

fn whacks(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let foot = s.foot(who);
    let start = it.came.sq.first().map_or(foot, |&q| s.at(q));
    let mut body = lunges(s, who, before(start, foot), b - WHACK);
    for (k, visit) in it.all("service").enumerate() {
        for i in 0..visit.n as usize {
            body = body.and(wet(
                s,
                who,
                b - visit.b - 0.25 * i as f64,
                if k == 0 { 0.7 } else { 0.5 },
            ));
            if k == 0 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                body = body.and(lunges(
                    s,
                    who,
                    (foot.0 + side * 60.0, foot.1 + 34.0),
                    b - visit.b - 0.75 - 0.25 * i as f64,
                ));
            }
        }
    }
    body
}

// ---- KICK ME

const PAPER: V3 = [252.0, 250.0, 244.0];
const TAPE: V3 = [255.0, 214.0, 58.0];
const BOOT: V3 = [226.0, 34.0, 44.0];
const SOLE: V3 = [70.0, 40.0, 48.0];

/// When the note is stuck on, in the beats of the move: that is when it comes to stay.
const SLAP: f64 = -0.75;
/// When the leg goes back, and how long the enemy is in the air.
const WINDS_UP: f64 = -0.55;
const FLIES: f64 = 1.0;

/// A boot in profile on the page of `t`, its toe toward `side` (1: right), its heel at `at`, `k` big.
fn boot(t: &mut Tool, at: (f64, f64), side: f64, k: f64) {
    let p = |x: f64, y: f64| (at.0 + side * k * x, at.1 + k * y);
    t.slab(
        &[
            p(-13.0, 24.0),
            p(5.0, 24.0),
            p(5.0, 3.0),
            p(19.0, -2.0),
            p(24.0, -10.0),
            p(22.0, -15.0),
            p(-13.0, -15.0),
        ],
        BOOT,
    )
    .slab(
        &[
            p(-14.0, -14.0),
            p(24.0, -14.0),
            p(24.0, -20.0),
            p(5.0, -20.0),
            p(3.0, -17.0),
            p(-3.0, -17.0),
            p(-4.0, -23.0),
            p(-14.0, -23.0),
        ],
        SOLE,
    )
    .slab(
        &[p(-15.0, 26.0), p(7.0, 26.0), p(7.0, 18.0), p(-15.0, 18.0)],
        [255.0, 116.0, 104.0],
    );
}

/// The note at `at`, leaning by `roll`, `k` big: white paper with a red boot on it, and a strip of yellow tape. Its lower end
/// lifts by `flaps`.
fn paper(fx: &mut Fx, at: P3, roll: f64, k: f64, flaps: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), k);
    let low = -34.0 + 9.0 * flaps;
    t.slab(
        &[
            (-27.0, 34.0),
            (27.0, 34.0),
            (27.0, low + 12.0),
            (16.0, low),
            (-27.0, low),
        ],
        PAPER,
    )
    .slab(
        &[(27.0, low + 12.0), (16.0, low), (15.0, low + 12.0)],
        [206.0, 204.0, 214.0],
    );
    boot(&mut t, (-4.0, -1.0 + 4.0 * flaps), 1.0, 0.98);
    t.slab(&[(-17.0, 45.0), (16.0, 42.0), (17.0, 27.0), (-16.0, 30.0)], TAPE);
    fx.tool(t);
}

/// Where the note is on the ball of `who`, `roll` being how far that is turned.
fn on_its_back(s: &Scene, who: usize, roll: f64) -> P3 {
    let (co, si) = (dmath::cos(roll), dmath::sin(roll));
    let (x, y) = (27.0, -15.0);
    Place::facing(behind(s.mid(who), -48.0), 0.0).point((x * co + y * si, y * co - x * si))
}

/// The side of `p` with more of the stage: 1 to the right, -1 to the left.
fn inward(s: &Scene, p: P3) -> f64 {
    if p.0 > s.geo.whole().0 + 1.0 { -1.0 } else { 1.0 }
}

/// How big the note is on somebody's ball.
const NOTE: f64 = 0.76;

/// The Bassoon holds the note up, slaps it on the enemy's ball, and kicks.
fn kick_me(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("note").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let (me, m) = (s.mid(p.who), s.mid(foe));
    let way = angle((me.0, me.1), (m.0, m.1));
    let side = if m.0 >= me.0 - 1.0 { 1.0 } else { -1.0 };
    // a long thin arm with the note, up in the air and then smack
    if (-3.4..-0.25).contains(&b) {
        let out = eo(seg(b, -3.4, -2.9)) * (1.0 - seg(b, -0.55, -0.25));
        // (in the back row, where there is little room, beside its ball)
        let high = (headroom(s, me) - me.2 - 78.0).clamp(6.0, 78.0);
        let aside = (1.1 * (78.0 - high)).min(66.0) * inward(s, me);
        let shows = moved(me, (side * 14.0 + aside, 0.0, high + 5.0 * wave(b)));
        let back = moved(shows, (-34.0 * side, 0.0, 0.0));
        let on = on_its_back(s, foe, 0.0);
        let hand = between(
            between(shows, back, eo(seg(b, -1.35, -1.05))),
            on,
            ei(seg(b, -1.02, SLAP)),
        );
        let hand = behind(between(me, hand, out), -24.0);
        if b < SLAP {
            // (held by its corner, so that everybody sees the boot, and then flat under its hand)
            let (k, flat) = (lerp(1.3, NOTE, seg(b, -1.0, SLAP)) * out, seg(b, -0.95, SLAP));
            let held = lerp(1.0, 0.0, flat) * k;
            let at = moved(hand, (side * 18.0 * held, 0.0, 44.0 * held));
            paper(fx, at, 0.12 * wave(b), k, 0.0);
        }
        arm(
            fx,
            moved(me, (side * 20.0, 0.0, 12.0)),
            hand,
            side,
            b >= SLAP - 0.02,
            out,
        );
    }
    slap(fx, s, on_its_back(s, foe, 0.0), b - SLAP);
    // the leg it stands on, and the one that kicks
    if (WINDS_UP - 0.25..1.1).contains(&b) {
        let k = lerp(0.4, 1.0, seg(b, WINDS_UP - 0.25, WINDS_UP) * (1.0 - seg(b, 0.8, 1.1)));
        let far = dist((me.0, me.1), (m.0, m.1)).max(60.0);
        let mut c = Critter::new(up((me.0, me.1), 0.0), way, 1.0);
        shoe(&mut c, (-6.0, 13.0, 0.0), 40.0 * k, 0.0, 0.66);
        c.draw(fx);
        // (the kicking one before both balls)
        let mut c = Critter::new(behind(up((me.0, me.1), 0.0), -70.0), way, 1.0);
        let hip = me.2 - MID + 14.0;
        let nod = 1.25 * eo(seg(b, WINDS_UP, -0.16)) - 2.25 * ei(seg(b, -0.16, 0.0)) - 0.5 * eo(seg(b, 0.0, 0.25))
            + 1.4 * seg(b, 0.35, 0.8);
        let long = (far - 44.0) * k;
        c.from((0.0, -8.0, hip), 0.0, nod);
        kicking_leg(&mut c, long, k);
        c.draw(fx);
    }
    if b >= 0.0 {
        let at = between(me, m, 0.62);
        let at = up((at.0, at.1), 34.0);
        fx.blow(at, Some(way), SHOE_LIGHT, 1.25, b * s.beat, p.sn.into());
        bop(fx, at, 1.3, b, p.sn);
    }
}

/// A leg `long` from its hip down, with its long pointed shoe.
fn kicking_leg(c: &mut Critter, long: f64, k: f64) {
    let p = |a: f64, h: f64| (k * a, 0.0, -long + k * h);
    c.bend(
        &[(0.0, 0.0, 0.0), (6.0, 0.0, -0.5 * long), p(-2.0, 0.0)],
        7.5 * k,
        7.0 * k,
        SOCK,
    )
    .bend(
        &[p(-14.0, -13.0), p(14.0, -14.0), p(40.0, -13.0)],
        5.0 * k,
        5.0 * k,
        SOLE_GREEN,
    )
    .nearer(5.0)
    .limb(p(-17.0, -14.0), p(-15.0, -20.0), 6.0 * k, 5.5 * k, SOLE_GREEN)
    .nearer(5.0)
    .bend(
        &[p(-12.0, -5.0), p(12.0, -7.0), p(34.0, -7.0)],
        10.5 * k,
        10.0 * k,
        SHOE,
    )
    .nearer(6.0)
    .bend(
        &[p(32.0, -7.0), p(52.0, -6.0), p(65.0, 3.0), p(66.0, 16.0)],
        9.4 * k,
        3.6 * k,
        SHOE,
    )
    .nearer(7.0)
    .limb(p(-9.0, 7.0), p(5.0, 7.0), 5.6 * k, 5.6 * k, SHOE_LIGHT)
    .nearer(8.0)
    .ball(p(65.0, 20.0), 6.5 * k, GOLD)
    .nearer(8.0);
}

/// A thin green arm from `from` to a hand at `to`, which holds something or lies flat on it.
fn arm(fx: &mut Fx, from: P3, to: P3, side: f64, flat: bool, k: f64) {
    let place = Place::facing(behind(to, -6.0), 0.0);
    let mut t = Tool::new(place);
    let root = (from.0 - to.0, 0.71 * ((from.2 - to.2) - (from.1 - to.1)));
    let elbow = (0.5 * root.0 - 16.0 * side, 0.5 * root.1 + 10.0);
    let wrist = (-10.0 * side, -20.0);
    t.taper(&[root, elbow, wrist], 6.0 * k, 5.4 * k, SOCK);
    t.rod((wrist.0 - 7.0, wrist.1), (wrist.0 + 7.0, wrist.1 + 3.0), 6.0 * k, GOLD);
    // four fingers: round the edge of the paper, or spread on it
    let palm = (-6.0 * side, -9.0);
    t.dot(palm, 11.5 * k, SHOE);
    let fingers: [(f64, f64); 4] = if flat {
        [(-20.0, 8.0), (-6.0, 17.0), (8.0, 13.0), (15.0, 1.0)]
    } else {
        [(8.0, -3.0), (9.0, -10.0), (6.0, -17.0), (-10.0, 6.0)]
    };
    for f in fingers {
        t.rod(palm, (palm.0 + 0.9 * side * f.0, palm.1 + 0.9 * f.1), 4.8 * k, SHOE);
    }
    fx.tool(t);
}

/// Short strokes round a hand that has just smacked down at `at`.
fn slap(fx: &mut Fx, s: &Scene, at: P3, b: f64) {
    if let Some(u) = after(b, 0.0, 0.4) {
        let mut t = Tool::new(Place::facing(behind(at, -40.0), 0.2));
        for i in 0..7 {
            let a = f64::from(i) * dmath::TAU / 7.0;
            let (p, q) = (lerp(30.0, 56.0, eo(u)), lerp(44.0, 66.0, eo(u)));
            t.rod(polar((0.0, 0.0), a, p), polar((0.0, 0.0), a, q), 4.6 * (1.0 - u), TAPE)
                .flat();
        }
        fx.tool(t);
        fx.flash(at, WHITE, 0.8, 70.0, b * s.beat);
    }
}

/// A soft bump: two rings of dust and little stars that fly off.
fn bop(fx: &mut Fx, at: P3, size: f64, b: f64, seed: u32) {
    if let Some(u) = after(b, 0.0, 0.7) {
        for i in 0..5 {
            let a = (f64::from(i) + dice(seed, i as u64)) * dmath::TAU / 5.0;
            let far = size * 62.0 * eo(u);
            let q =
                Place::facing(behind(at, -40.0), 0.0).point((far * dmath::cos(a), far * dmath::sin(a) - 30.0 * u * u));
            little_star(
                fx,
                q,
                size * 11.0 * (1.0 - u),
                3.0 * u,
                if i % 2 == 0 { TAPE } else { BOOT },
            );
        }
    }
}

/// The note on somebody's back: it flaps, and everybody who comes past swings a boot. In the end it comes off.
fn note(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let first = it.came.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    let roll = tossed(s, it, b, first).1;
    let left = b - it.goes;
    if left < 0.0 {
        let hop = 0.35 * bump(seg(b, 0.0, 0.3));
        let flaps = 0.5 + 0.5 * wave(0.5 * b);
        paper(
            fx,
            on_its_back(s, foe, roll),
            0.16 + roll + 0.05 * wave(b),
            NOTE * (1.0 + hop),
            flaps,
        );
    } else {
        // off it comes, and down, from side to side
        let u = seg(left, 0.0, 1.5);
        let from = on_its_back(s, foe, 0.0);
        let rocks = wave(1.3 * u) * (1.0 - u);
        let at = (
            from.0 + 34.0 * rocks + 20.0 * u,
            from.1 + 12.0 * u,
            lerp(from.2, 14.0, u * u),
        );
        paper(fx, at, 0.16 + 0.7 * rocks, NOTE * (1.0 - seg(left, 1.6, 2.0)), 0.5);
    }
    for (i, kick) in it.all("kick").enumerate() {
        let (at, m) = (b - kick.b, s.mid(foe));
        let q = kick.sq.first().map_or((m.0, m.1), |&q| s.at(q));
        let from = kick.who.get(1).map_or(up(q, MID), |&by| s.mid(by));
        let side = if m.0 >= from.0 - 1.0 { 1.0 } else { -1.0 };
        let hit = between(up((from.0, from.1), 34.0), up((m.0, m.1), 34.0), 0.56);
        // (a troll has feet enough of his own)
        if (-0.35..0.45).contains(&at) && kick.n < 1.5 {
            let k = seg(at, -0.35, -0.2) * (1.0 - seg(at, 0.25, 0.45));
            let swing = ei(seg(at, -0.2, 0.0));
            let hip = moved(from, (0.0, 0.0, -14.0));
            let foot = between(moved(hip, (-30.0 * side, 0.0, -10.0)), hit, swing);
            let foot = behind(foot, -50.0);
            let mut t = Tool::sized(Place::facing(foot, side * lerp(0.7, -0.75, swing)), 1.25 * k);
            let leg = (
                0.71 * (hip.0 - foot.0) / 1.25,
                0.6 * (hip.2 - foot.2 - hip.1 + foot.1) / 1.25,
            );
            t.rod(
                (-4.0 * side, 22.0),
                (leg.0.clamp(-46.0, 46.0), leg.1.clamp(26.0, 52.0)),
                6.5,
                SOLE,
            );
            boot(&mut t, (0.0, 0.0), side, 1.0);
            fx.tool(t);
        }
        if at >= 0.0 {
            let way = angle((from.0, from.1), (m.0, m.1));
            fx.blow(hit, Some(way), BOOT, 0.7, at * s.beat, u64::from(it.id) * 16 + i as u64);
            bop(fx, hit, 0.9, at, it.id * 16 + i as u32);
        }
    }
}

/// How high the one with the note is thrown up by all that kick it, and how far it is turned (radians): after the slap, by the
/// first kick from `first`, and by those who come past.
fn tossed(s: &Scene, it: &Stay, b: f64, first: (f64, f64)) -> (f64, f64) {
    let foe = it.came.who.first().map_or(first, |&v| s.foot(v));
    let side = |from: (f64, f64)| if foe.0 >= from.0 - 1.0 { 1.0 } else { -1.0 };
    let u = seg(b, -SLAP, -SLAP + FLIES);
    let (mut high, mut roll) = (132.0 * bump(u), dmath::TAU * eo(u) * side(first));
    for kick in it.all("kick") {
        let u = seg(b - kick.b, 0.0, 0.7);
        let from = kick.sq.first().map_or(first, |&q| s.at(q));
        high += 62.0 * bump(u);
        roll += 0.6 * bump(u) * (1.0 - u) * side(from);
    }
    (
        high,
        if u >= 1.0 {
            roll - dmath::TAU * side(first)
        } else {
            roll
        },
    )
}

/// The Bassoon stands on one leg and leans back to kick; the enemy jumps when it is slapped.
fn kicks(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(foe) = p.told("note").and_then(|t| t.who.first().copied()) else {
        return Body::SAME;
    };
    if who != p.who {
        return Body::SAME;
    }
    let side = if s.mid(foe).0 >= s.mid(who).0 - 1.0 { 1.0 } else { -1.0 };
    let stands = seg(b, WINDS_UP - 0.25, WINDS_UP) * (1.0 - seg(b, 0.8, 1.1));
    let back = eo(seg(b, WINDS_UP, -0.16)) * (1.0 - ei(seg(b, -0.16, 0.0)));
    let forth = hop(b, -0.1, 0.5);
    Body {
        roll: side * (16.0 * back - 26.0 * forth),
        by: (side * (-10.0 * back + 12.0 * forth), 0.0, 30.0 * stands),
        ..Body::SAME
    }
}

/// The one with the note: slapped, kicked up into the air, and bumped by everybody who comes past. Those lean into it.
fn is_kicked(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let first = it.came.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    if it.came.who.first() == Some(&who) {
        let (high, roll) = tossed(s, it, b, first);
        let slapped = hop(b, 0.0, 0.3);
        let lands = hop(b, FLIES - SLAP - 0.02, FLIES - SLAP + 0.3);
        let sore = there(b, FLIES - SLAP + 0.2, FLIES - SLAP + 0.9, 0.2);
        return Body {
            by: (4.0 * wave(5.0 * b) * sore, 7.0 * slapped, high),
            roll: roll.to_degrees(),
            squash: (1.0 + 0.16 * lands + 0.12 * slapped, 1.0 - 0.22 * lands - 0.1 * slapped),
            ..Body::SAME
        };
    }
    let mut body = Body::SAME;
    for kick in it.all("kick").filter(|k| k.who.get(1) == Some(&who)) {
        let k = hop(b - kick.b, -0.3, 0.45);
        let foe = kick.who.first().map_or(first, |&v| s.foot(v));
        let side = if foe.0 >= s.foot(who).0 - 1.0 { 1.0 } else { -1.0 };
        body.roll -= 18.0 * side * k;
    }
    body
}
