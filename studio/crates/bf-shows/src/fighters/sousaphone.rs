//! SOUSAPHONE's show ([`Show`]): a marching band's half-time show, and nothing in it goes round anybody. Its boots and its
//! row across the page come from its Boxing moves; the drill, the bell's catch and the trousers are new.
//!
//! - Ordinary, Drill set (straight, dig): a barber-striped drill in a shako marks time, dives into the paper and tunnels
//!   along under the page. One only sees the shako ride over on the ridge. It rides once round the enemy, ducks, the drill
//!   bites: and the floor is sawn out. The enemy hangs in the air for a moment, and falls; the shako looks after it, jumps
//!   in; and up comes the lift, the enemy on it with the shako on its head. The second time it comes up too early, looks
//!   about, and dives so fast that its hat hangs in the air; then it has the enemy spinning on its tip. The third time it
//!   strikes oil: the enemy dances on the black jet with the shako on, and somebody has a pump standing there at once.
//! - LV2, HORN FLASH (fan): what a crowd throws into a bell that big (a rubber duck, a sneaker, a paper cup, a tennis
//!   ball, a banana skin) goes in on the eighths, glup, glup; then the bell swings round and coughs it all up, each thing
//!   landing as what it is. What flew at nobody is stuck, and drops out last, with a hiccup each.
//! - LV3, DOUBLE TIME (2 shots): its marching trousers mark time under it, run off without it, kick the enemy with the
//!   left boot, then with the right, find that nobody is in them, and run home.
//! - LOW, COMPANY FRONT (wave): a whole row of marching notes with sousaphones round them falls in, steps off with the left
//!   foot and does not go round anybody. A small one runs after them with its shako over its eyes, trips over the first
//!   ball they have trodden on and falls flat on it; the ball springs up again and throws it after the others.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, BRASS, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, blob, colour,
    hex, jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(drill_set).marks(tunnel),
    lv2: Act::new(horn_flash).marks(litter),
    lv3: Act::new(double_time).marks(steps),
    low: Act::new(company_front)
        .marks(trodden)
        .hit(Hit { star: 0.0, ..Hit::FULL }),
    wears: None,
};

const RED: Col = hex(0xdf2740);
const RED_LO: Col = hex(0x8d1030);
const CLOTH: Col = hex(0xfdf8ec);
const GOLD: Col = hex(0xf6bf3c);
const BOOT: Col = hex(0x2c2433);
const BOOT_HI: Col = hex(0x7d7191);
const STEEL: Col = hex(0xb4c0d2);
const LINING: Col = hex(0x3a101c);
/// What is printed in the paper by a boot.
const SOLE: Col = hex(0xb79c86);

// ---- The hits

/// The star of every blow, `r` in radius, for the company front: the shared one of a blow from above lies over the ball, where
/// the marcher stands.
fn stars(fx: &mut Fx, s: &Strike, r: f64) {
    for b in &s.blows {
        // (on a dome it stands on the dome, in ice)
        let (at, col) = if b.shielded {
            (polar(b.at, b.way + PI, 1.8), hex(0xa8e2ff))
        } else {
            (b.rim, colour(s, b, None))
        };
        fx.star(up(at, LOW), r, col, b.now, s.seed + 70 + b.i as u64);
    }
}

/// The blows of the wave itself, each ball's first: no dome's answer, no note that joins in, nothing that flew on.
fn rolls(s: &Strike) -> Vec<&Blow> {
    let mut out: Vec<&Blow> = Vec::new();
    for b in s.blows.iter().filter(|b| !b.friendly) {
        if out.iter().all(|o| o.ball != b.ball) {
            out.push(b);
        }
    }
    out
}

// ---- The band's clothes

/// A shako: the middle of its rim at `at`, turned by `roll`, `k` its size, its plume bent `sway` to one side.
fn shako(fx: &mut Fx, at: P3, roll: f64, k: f64, sway: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    dress(&mut t, (0.0, 0.0), k, 1.0, sway);
    fx.tool(t);
}

/// The shako drawn on a tool's own page, its rim's middle at `c`; `dir` which way its peak looks a little.
fn dress(t: &mut Tool, c: P, k: f64, dir: f64, sway: f64) {
    let p = |x: f64, y: f64| (c.0 + x * dir, c.1 + y);
    // the plume first, behind it: a fat feather
    for (i, r) in [0.2, 0.3, 0.36, 0.33, 0.22].into_iter().enumerate() {
        let u = i as f64 / 4.0;
        t.dot(
            p(0.62 * sway * u * u, 1.36 + 1.02 * u),
            r * k,
            if i < 3 { CLOTH } else { RED },
        );
    }
    t.slab(
        &[
            p(-0.74, 0.0),
            p(-0.86, 1.22),
            p(0.0, 1.32),
            p(0.86, 1.22),
            p(0.74, 0.0),
            p(0.0, -0.1),
        ],
        RED,
    );
    t.slab(
        &[
            p(-0.85, 1.04),
            p(-0.87, 1.26),
            p(0.0, 1.38),
            p(0.87, 1.26),
            p(0.85, 1.04),
            p(0.0, 1.12),
        ],
        CLOTH,
    );
    // cords and the plate
    t.taper(
        &smooth(&[p(-0.78, 0.96), p(-0.3, 0.56), p(0.1, 0.5)], 3),
        0.07 * k,
        0.07 * k,
        GOLD,
    );
    t.taper(
        &smooth(&[p(0.78, 0.96), p(0.4, 0.6), p(0.1, 0.5)], 3),
        0.07 * k,
        0.07 * k,
        GOLD,
    );
    t.dot(p(0.1, 0.56), 0.24 * k, GOLD);
    // the peak
    t.slab(
        &smooth(
            &[
                p(-0.8, 0.12),
                p(-0.5, -0.12),
                p(0.14, -0.3),
                p(0.78, -0.16),
                p(0.9, 0.08),
                p(0.2, 0.0),
                p(-0.8, 0.12),
            ],
            3,
        ),
        BOOT,
    );
}

/// Half a leg's length, and how high its ankle stands over its sole.
const BONE: f64 = 0.74;
const ANKLE: f64 = 0.44;

/// One leg of the band's trousers on a tool's page, from its hip to its ankle at `foot`, its boot's toe turned up by
/// `tilt`; `dir` which way it faces, `far` the one behind.
fn leg(t: &mut Tool, hip: P, foot: P, tilt: f64, dir: f64, k: f64, far: bool) {
    let red = if far { mix(RED, RED_LO, 0.55) } else { RED };
    let white = if far { mix(CLOTH, hex(0x8c84a0), 0.35) } else { CLOTH };
    let d = dist(hip, foot).clamp(0.1, 1.98 * BONE);
    let a = angle(hip, foot);
    let foot = polar(hip, a, d);
    let bend = (BONE * BONE - 0.25 * d * d).max(0.0).sqrt();
    let knee = off(hip, a, 0.5 * d, dir * bend);
    let calf = along(foot, knee, 0.42);
    t.taper(&[hip, knee, calf], 0.36 * k, 0.3 * k, red);
    t.taper(&[hip, knee, calf], 0.07 * k, 0.07 * k, white).flat();
    t.taper(&[calf, foot], 0.28 * k, 0.32 * k, white);
    let (c, s) = (cos(tilt), sin(tilt));
    let toe = |x: f64, y: f64| (foot.0 + dir * (x * c - y * s), foot.1 + x * s + y * c);
    t.slab(
        &[
            toe(-0.34, 0.02),
            toe(-0.38, -ANKLE),
            toe(0.74, -ANKLE),
            toe(0.84, -0.26),
            toe(0.62, -0.02),
            toe(0.26, 0.1),
        ],
        BOOT,
    );
    t.taper(&[toe(0.4, -0.12), toe(0.68, -0.2)], 0.05 * k, 0.04 * k, BOOT_HI)
        .flat();
    for y in [0.14, 0.36] {
        t.dot(toe(0.12, y), 0.05 * k, BOOT).flat();
    }
}

/// How a pair of feet stands: each ankle's place from the ground under the hips, and how far its toe points up.
type Feet = [(P, f64); 2];

/// One that walks: which way it faces (1 right, -1 left), its size, and its feet.
#[derive(Clone, Copy)]
struct Walk {
    dir: f64,
    k: f64,
    feet: Feet,
}

/// Both feet on the ground.
const AT_EASE: Feet = [((0.16, 0.0), 0.0), ((-0.2, 0.0), 0.0)];

/// The feet of one that marches, `steps` steps on: each step swings one of them forward, knee high, `long` far.
fn gait(steps: f64, long: f64, high: f64) -> Feet {
    let (n, f) = (steps.floor(), steps - steps.floor());
    let swings = usize::from(n.rem_euclid(2.0) > 0.5);
    let mut feet = AT_EASE;
    for (i, foot) in feet.iter_mut().enumerate() {
        *foot = if i == swings {
            let x = lerp(-0.5, 0.5, eio(f)) * long + 0.34 * bump(f) * (1.0 - long.min(1.0));
            ((x, high * bump(f)), lerp(-0.75, 0.3, f) * bump(f).max(0.0))
        } else {
            (
                (lerp(0.5, -0.5, f) * long, 0.0),
                -0.5 * seg(f, 0.7, 1.0) * long.min(1.0),
            )
        };
    }
    feet
}

/// How high the hips are over the ground when it stands straight.
const HIPS: f64 = ANKLE + 1.94 * BONE;

/// The band's trousers with nobody in them: the ground under them at `at`, `low` how far
/// their hips have sunk, leaning by `lean`, their braces swung `flap` to one side.
fn trousers(fx: &mut Fx, at: P3, walk: Walk, low: f64, lean: f64, flap: f64) {
    let Walk { dir, k, feet } = walk;
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k, k));
    let hip = (dir * 0.32 * sin(lean), HIPS - low);
    let put = |i: usize| (dir * feet[i].0.0, ANKLE + feet[i].0.1);
    leg(&mut t, (hip.0 - 0.1 * dir, hip.1), put(1), feet[1].1, dir, k, true);
    // the waist, open at its top: one looks into it
    let (c, s) = (cos(lean), sin(lean));
    let w = |x: f64, y: f64| (hip.0 + dir * (x * c + y * s), hip.1 - x * s + y * c);
    for (x, sway) in [(-0.34, 0.8), (0.3, 1.0)] {
        // (the braces, flying loose)
        let loose = smooth(
            &[
                w(x, 0.52),
                w(x - 0.35 * flap * sway, 1.0),
                w(x - 0.9 * flap * sway, 1.12),
                w(x - 1.1 * flap * sway - 0.08, 0.7),
            ],
            4,
        );
        t.taper(&loose, 0.09 * k, 0.08 * k, CLOTH);
        t.dot(w(x, 0.5), 0.11 * k, GOLD);
    }
    t.slab(
        &[
            w(-0.54, 0.58),
            w(-0.56, 0.0),
            w(-0.46, -0.34),
            w(0.0, -0.5),
            w(0.5, -0.32),
            w(0.56, 0.0),
            w(0.54, 0.58),
        ],
        RED,
    );
    t.slab(&[w(-0.55, 0.36), w(-0.55, 0.62), w(0.55, 0.62), w(0.55, 0.36)], CLOTH);
    t.dot(w(0.36, 0.49), 0.1 * k, GOLD);
    let mouth: Vec<P> = (0..16)
        .map(|i| {
            let a = f64::from(i) * TAU / 16.0;
            w(0.55 * cos(a), 0.62 + 0.17 * sin(a))
        })
        .collect();
    t.slab(&mouth, LINING);
    leg(
        &mut t,
        (hip.0 + 0.12 * dir, hip.1 - 0.04),
        put(0),
        feet[0].1,
        dir,
        k,
        false,
    );
    fx.tool(t);
}

/// Where a boot's sole trod: pressed into the paper at `at`, its toe to `way`, as deep as `a`.
fn sole(fx: &mut Fx, at: P, way: f64, k: f64, a: f64) {
    if a <= 0.0 || !fx.seen(at, 1.0) {
        return;
    }
    let mut pen = fx.stain();
    pen.oval(off(at, way, 0.22 * k, 0.0), 0.42 * k, 0.25 * k, way, SOLE, a)
        .oval(off(at, way, -0.44 * k, 0.0), 0.2 * k, 0.2 * k, way, SOLE, a);
}

// ---- Drill set: a drill in a shako goes under the page

/// How long the drill is, how thick at its back, and how big it stands.
const LONG: f64 = 2.35;
const THICK: f64 = 0.74;
const BIG: f64 = 1.0;
/// When it dives, and when its hat has come to the enemy, in beats.
const DIVES: f64 = -2.4;
const THERE: f64 = -0.55;
/// How many seconds before the one it breaks through the paper.
const BURST: f64 = 0.07;

/// The drill, its tip at `at` and pointing at `way`, turned by `spin`; only what lies from `from` to `to` behind its tip is
/// seen, the rest is in the paper.
fn drill(fx: &mut Fx, at: P3, way: f64, k: f64, spin: f64, from: f64, to: f64) {
    if to - from < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    let thick = |x: f64| THICK * (x / (0.8 * LONG)).min(1.0).powf(0.8);
    let part = |a: f64, b: f64| {
        let (a, b) = (a.max(from), b.min(to));
        let mid = 0.5 * (a + b);
        [
            (-a, thick(a)),
            (-mid, thick(mid)),
            (-b, thick(b)),
            (-b, -thick(b)),
            (-mid, -thick(mid)),
            (-a, -thick(a)),
        ]
    };
    t.slab(&part(from, to), CLOTH);
    // the barber's stripes: they wander backward as it turns
    const PITCH: f64 = 0.62;
    for i in -2..6 {
        let x0 = PITCH * (f64::from(i) + spin.rem_euclid(1.0));
        let (a, b, slant) = (x0, x0 + 0.3, 0.42);
        let at = |x: f64, side: f64| {
            let x = x.clamp(from, to);
            (-x, side * thick(x))
        };
        let stripe = [at(a, 1.0), at(b, 1.0), at(b + slant, -1.0), at(a + slant, -1.0)];
        let wide = (stripe[0].0 - stripe[1].0).abs() + (stripe[3].0 - stripe[2].0).abs();
        if wide > 0.12 {
            t.slab(&stripe, RED).flat();
        }
    }
    if from < 0.5 {
        t.slab(&part(from, 0.5), STEEL).metal();
    }
    if to > 0.8 * LONG {
        t.slab(&part((0.8 * LONG).max(from), to), GOLD).metal();
    }
    fx.tool(t);
}

/// Which way the tunnel wriggles this turn, and how far.
fn wriggle(s: &Strike) -> f64 {
    [0.0, 0.85, -0.85][(rnd(s.seed, 4) * 2.99) as usize]
}

/// Where the tunnel begins, and the tunnel at `u` (0 to 1) of its way to a ball's breadth before what it goes for.
fn dive(s: &Strike, shot: &Shot) -> P {
    polar(s.me, shot.at(0.0).1, 2.0)
}

fn tunnel_at(s: &Strike, shot: &Shot, u: f64) -> P {
    let from = (2.0 / shot.len.max(2.0)).min(0.45);
    let to = (1.0 - 1.05 / shot.len.max(2.0)).max(from);
    let (p, a) = shot.at(lerp(from, to, u));
    let lone = off(p, a, 0.0, wriggle(s) * sin(TAU * u) * bump(u));
    along(dive(s, shot), lone, seg(u, 0.0, 0.08))
}

/// The tunnel's line as far as `u`.
fn tunnel_line(s: &Strike, shot: &Shot, u: f64) -> Vec<P> {
    let n = 26;
    (0..=n)
        .map(|i| tunnel_at(s, shot, u * f64::from(i) / f64::from(n)))
        .collect()
}

/// Whether the enemy goes down with the floor: only one that is hit itself does, and none under a dome.
fn falls_in(s: &Strike) -> bool {
    s.nth.is_multiple_of(3) && s.blows.first().is_some_and(|b| b.landed() && !b.shielded)
}

/// The ordinary attack, another one every time: it saws the floor out from under the enemy; it comes up too early, looks about
/// and has it on its tip; it strikes oil.
fn drill_set(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    match s.nth % 3 {
        1 => too_early(fx, s, shot),
        0 if falls_in(s) => saws_round(fx, s, shot),
        n => bores(fx, s, shot, n == 2),
    }
}

/// When the hat is at the enemy and begins its way round it, and when the ring is closed, in beats.
const ROUND: f64 = -1.55;
const CLOSED: f64 = -0.3;
/// How far from the enemy's middle it saws: outside its mat, and what hangs on the mat's foot.
const FLOOR: f64 = 2.1;
/// When the floor gives way, when the one on it does, when the hat jumps after them, when all come up again and when they are up.
const GIVES: f64 = 0.4;
const HANGS: f64 = 0.72;
const JUMPS: f64 = 1.2;
const LIFTS: f64 = 1.7;
/// When one hears it land.
const FAR_DOWN: f64 = 1.15;
const IS_UP: f64 = 2.0;

/// The ring it saws round the one at `c`, `u` of it (0 to 1), begun on the side `a0`.
fn sawn(c: P, a0: f64, dir: f64, u: f64) -> Vec<P> {
    let n = (40.0 * u).ceil().max(1.0) as usize;
    (0..=n)
        .map(|i| polar(c, a0 + dir * TAU * u * i as f64 / n as f64, FLOOR))
        .collect()
}

/// The floor that is sawn out from under the one at `c`, `k` big: in its place at 1, small and far down below it. `mat` is the
/// colour of the mat on it. Under it is the dark.
fn floor(fx: &mut Fx, c: P, k: f64, roll: f64, mat: Col) {
    let round = |r: f64, y: f64| -> Vec<P> {
        (0..36)
            .map(|i| {
                let p = polar(c, f64::from(i) * TAU / 36.0, r);
                (p.0, p.1 + y)
            })
            .collect()
    };
    let mut t = Tool::new(Place::page(LOW));
    // (one looks at the far wall of the shaft: the table is thick)
    t.slab(&round(FLOOR, 0.0), hex(0x8a5638))
        .slab(&round(FLOOR - 0.16, 0.14), hex(0x170b10))
        .flat();
    if k > 0.04 {
        t.slab(&round((FLOOR - 0.06) * k, 0.0), hex(0xcfa06a));
        for y in [-1.45, 1.45] {
            let half = 1.25 * k;
            t.rod(
                (c.0 - half, c.1 + y * k),
                (c.0 + half, c.1 + y * k),
                0.035 * k,
                hex(0x8a6540),
            )
            .flat();
        }
        let square = |half: f64| -> Vec<P> {
            (0..4)
                .map(|i| polar(c, roll - 0.08 + PI / 4.0 + f64::from(i) * PI / 2.0, half * 1.414 * k))
                .collect()
        };
        t.slab(&square(1.34), mat).slab(&square(1.15), hex(0xf4ead4)).flat();
    }
    fx.tool(t);
}

/// The hat rides once round the enemy on its ridge, and what it leaves is a seam. The drill bites; and down goes the floor. The
/// enemy hangs over the hole a moment longer, and follows. The hat looks after it and jumps in too: and up comes the lift, with
/// the enemy on it and the hat on the enemy.
fn saws_round(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let hole = dive(s, shot);
    let dir = s.dir();
    let (touch, end) = shot.at(1.0);
    let c = off(touch, end, 1.0, 0.0);
    let Some(blow) = s.blows.first() else { return };
    // (a later blow of the bar may take it too)
    let gone = s.blows.iter().any(|b| b.ball == blow.ball && b.popped && b.age >= 0.0);
    if s.b < DIVES + 0.2 {
        stands_to(fx, s, hole);
    }
    // the ridge over it, there and then round; and the hat that rides on it
    let there = eio(s.on(DIVES + 0.12, ROUND));
    let turn_ = s.on(ROUND, CLOSED);
    let turn_ = lerp(turn_, eio(turn_), 0.4);
    let sinks = 1.0 - eio(s.on(1.6, 2.6));
    let ring_ = sawn(c, end + PI, dir, turn_.max(0.01));
    if s.b > DIVES && sinks > 0.0 {
        fx.ridge(&tunnel_line(s, shot, there.max(0.02)), 0.75, 1.15 * sinks);
        if s.b < GIVES && turn_ > 0.0 {
            // the last stretch of it stands up, behind it the paper is cut
            let tail = ring_.len().saturating_sub(12);
            if s.age < -BURST {
                fx.ridge(&ring_[tail..], 0.6, 1.1);
            }
            fx.paper().stroke(&ring_, 0.17, 0.17, hex(0x2a1814), 1.0);
        }
        let moves = there > 0.0 && turn_ < 1.0;
        let head = if turn_ > 0.0 {
            ring_[ring_.len() - 1]
        } else {
            tunnel_at(s, shot, there)
        };
        if moves {
            let n = (s.t * 9.0) as u64;
            let age = (s.t * 9.0).fract() * 0.43;
            fx.scraps(up(head, 0.4), age, 0.43, 6, 6.5, hex(0xf3e6cc), s.seed + n);
            fx.dust(head, 1.0, (s.t * 5.0).fract(), s.seed + (s.t * 5.0) as u64);
        }
        if s.age < -BURST {
            let on = f64::from(u8::from(moves));
            let ride = 0.16 * (s.b * TAU).sin().abs() * on;
            // it leans into the turn
            let lean = 0.16 * sin(s.b * TAU) * dir + 0.26 * dir * on;
            let duck = eio(s.on(-0.27, -0.1)) - 0.35 * bump(s.on(CLOSED - 0.05, -0.16));
            hat_in_hole(fx, head, ride, lean, duck, -0.8 * dir * on);
        }
    }
    if s.age < -BURST {
        return;
    }
    // it bursts out and bites, and draws in its head
    let out = 2.0;
    let mouth = polar(touch, end, 0.22 - out);
    let show = out * seg(s.now, -BURST, 0.0) * (1.0 - ei(s.on(0.3, 0.62)));
    if s.b < LIFTS + 0.6 {
        fx.paper().poly(
            &blob(mouth, 0.95, 1.6, s.seed + 3),
            hex(0x2a1814),
            1.0 - s.on(LIFTS, LIFTS + 0.6),
        );
    }
    // the floor: a jerk, and it is gone; and up again, a little too high
    let falls = s.on(GIVES, GIVES + 0.5);
    let k = if s.b < LIFTS {
        (1.0 - eio(falls)) * (1.0 + 0.04 * bump(s.on(GIVES - 0.12, GIVES)))
    } else {
        pop(s.on(LIFTS, IS_UP + 0.1))
    };
    let lies = s.b >= IS_UP + 0.1;
    if s.b >= GIVES - 0.05 && !lies {
        floor(
            fx,
            c,
            k,
            0.5 * dir * falls * (1.0 - s.on(LIFTS, LIFTS + 0.01)),
            blow.glass,
        );
        // far, far down: poof
        if s.b >= FAR_DOWN {
            let u = s.on(FAR_DOWN, FAR_DOWN + 0.6);
            fx.puff(up((c.0, c.1 + 0.1), LOW + 0.1), 0.85, hex(0xf3e6cc), u, s.seed + 14);
        }
    }
    if s.b >= IS_UP {
        fx.dust(c, 2.5, s.on(IS_UP, IS_UP + 0.45), s.seed + 15);
    }
    if show > 0.06 {
        let shake = 0.05 * sin(s.t * 90.0);
        let tip = off(mouth, end, show, shake);
        let spin = -(7.0 * s.now - 2.2 * s.now * s.now);
        drill(fx, up(tip, MID + 0.5), end, 1.3, spin, 0.0, show / 1.3);
        fx.scraps(up(mouth, 0.5), s.age, 1.0, 9, 9.0, hex(0xf3e6cc), s.seed + 8);
        fx.dust(mouth, 1.7, seg(s.age, 0.0, 0.5), s.seed + 5);
        if blow.landed() && s.b < 0.35 {
            let n = (s.now * 9.0).floor();
            let age = (s.now * 9.0).fract() / 3.0;
            fx.chips(
                up(touch, MID + 0.8),
                Some(end + PI),
                age,
                0.34,
                4,
                9.0,
                blow.glass,
                s.seed + n as u64,
            );
        }
    }
    // the enemy: round and round; it hangs in the air; it falls; it is brought up again
    let bitten = 1.0 - s.on(0.3, 0.5);
    let size = if s.b < LIFTS {
        1.0 - eio(s.on(HANGS, HANGS + 0.42))
    } else {
        k
    };
    let wakes = ring(s.since(IS_UP + 0.05), 1.7, 1.1);
    if !gone {
        let feels = bump(s.on(GIVES + 0.1, HANGS));
        fx.pose(
            blow.ball,
            Pose {
                off: (0.1 * bitten * sin(s.age * 47.0) + 0.3 * wakes, -0.35 * feels),
                size: size.max(0.0) * (1.0 + 0.1 * feels),
                roll: 360.0 * 3.0 * eo(seg(s.age, 0.0, GIVES * s.beat)) * dir
                    + 720.0 * s.on(HANGS, LIFTS) * dir
                    + 26.0 * wakes,
                squash: 0.12 * bitten + 0.16 * feels - 0.22 * fade(s.since(IS_UP + 0.05), 0.22),
                way: if bitten > 0.0 { end + PI / 2.0 } else { PI / 2.0 },
                ..Pose::REST
            },
        );
    }
    // the hat: blown up, down on the hole's edge; it leans over, and jumps
    let brow = if gone { (c.0, c.1 + 0.35) } else { (c.0, c.1 - 0.5) };
    let edge = polar(c, end + PI - 0.55 * dir, FLOOR + 0.55);
    let hat = 0.95;
    if s.b >= LIFTS {
        if s.b < IS_UP {
            shako(
                fx,
                up((c.0 + (brow.0 - c.0) * k, c.1 + (brow.1 - c.1) * k), MID + 0.9),
                0.16 * dir,
                hat * k,
                0.0,
            );
        } else {
            hat_rests(fx, s, shot, mouth, brow, IS_UP, 2.72, hat, !gone);
        }
        return;
    }
    let fly = seg(s.now, -BURST, 0.72 * s.beat);
    let (p, roll, size, sway) = if fly < 1.0 {
        let p = along((mouth.0, mouth.1 - 1.2), edge, eio(fly));
        let p = (p.0, p.1 - 2.4 * bump(fly));
        (
            p,
            -dir * TAU * eio(fly),
            hat * (1.0 + 0.2 * bump(fly)),
            1.2 * cos(fly * 9.0),
        )
    } else {
        let u = s.on(JUMPS, JUMPS + 0.42);
        let looks = eio(s.on(0.8, 1.0));
        let p = along(edge, c, eio(u));
        let press = fade(s.since(0.72), 0.18) + 0.8 * bump(s.on(JUMPS - 0.16, JUMPS + 0.04));
        (
            (p.0 + 0.3 * dir * looks * (1.0 - u), p.1 - 1.9 * bump(u) + 0.2 * press),
            dir * (0.55 * looks + (TAU + 1.0) * u),
            hat * (1.0 - 0.14 * press) * (1.0 - ei(u)),
            1.3 * looks,
        )
    };
    if size > 0.05 {
        shako(fx, up(p, MID + 1.0 + 2.0 * bump(fly)), roll, size, sway);
    }
    if fly >= 1.0 {
        fx.dust(edge, 1.0, s.on(0.72, 1.0), s.seed + 6);
    }
}

/// It tunnels to the enemy, bursts out and bores; if there is `oil` under there, it strikes that.
fn bores(fx: &mut Fx, s: &Strike, shot: &Shot, oil: bool) {
    let hole = dive(s, shot);
    let dir = s.dir();
    let blow = s.blows.first();
    let on_ball = blow.is_some_and(|b| b.landed() && !b.shielded);
    // (no oil comes through a dome)
    let oil = oil && !blow.is_some_and(|b| b.shielded);
    if s.b < DIVES + 0.2 {
        stands_to(fx, s, hole);
    }
    // the ridge over it, and the hat that rides on it
    let u = eio(s.on(DIVES + 0.15, THERE));
    let sinks = 1.0 - eio(s.on(1.6, 2.6));
    if s.b > DIVES && sinks > 0.0 {
        let line = tunnel_line(s, shot, u.max(0.02));
        fx.ridge(&line, 0.75, 1.15 * sinks);
        let head = tunnel_at(s, shot, u);
        let moves = u > 0.0 && u < 1.0;
        if moves {
            fx.scraps(
                up(head, 0.4),
                (s.t * 7.0).fract() / 7.0 * 3.0,
                0.43,
                5,
                6.0,
                hex(0xf3e6cc),
                s.seed + (s.t * 7.0) as u64,
            );
            fx.dust(head, 1.0, (s.t * 5.0).fract(), s.seed + (s.t * 5.0) as u64);
        }
        if s.age < -BURST {
            let ride = 0.16 * (s.b * TAU).sin().abs() * f64::from(u8::from(moves));
            let lean = 0.16 * sin(s.b * TAU) * dir + 0.22 * dir * f64::from(u8::from(moves));
            // it looks out once more, and ducks
            let duck = eio(s.on(-0.32, -0.12)) - 0.35 * bump(s.on(THERE, -0.3));
            hat_in_hole(fx, head, ride, lean, duck, -0.8 * dir * f64::from(u8::from(moves)));
        }
    }
    if s.age < -BURST {
        return;
    }
    // it bursts out, and bores
    let (touch, end) = shot.at(1.0);
    let out = 2.0;
    let mouth = polar(touch, end, 0.22 - out);
    let show = out * seg(s.now, -BURST, 0.0) * (1.0 - ei(s.on(1.5, 2.1)));
    let bores = if oil {
        1.0 - s.on(STRIKES, STRIKES + 0.05)
    } else {
        1.0 - s.on(1.2, 1.6)
    };
    let c = off(touch, end, 1.0, 0.0);
    let up_ = if oil { jet(s.b) } else { 0.0 };
    // (where the ball dances on the oil: to the left, for over its place stands what it has lost; not higher than the page is)
    let high = (c.1 - 2.2).clamp(1.3, 2.5);
    let aside = (-2.1_f64).max(1.6 - c.0);
    let by = (
        (aside + 0.34 * sin(5.3 * s.b)) * up_,
        -(high + 0.18 * sin(9.0 * s.b)) * up_,
    );
    if oil && s.b >= STRIKES {
        gusher(fx, s, c, by, up_);
        fx.paper()
            .poly(&blob(mouth, 0.95, 1.6, s.seed + 3), hex(0x2a1814), 1.0 - s.on(1.6, 2.6));
        // the drill is blown out of its hole, head over heels, back into the one it dived into
        let u = s.on(STRIKES, STRIKES + 1.4);
        let cut = LONG * eo(s.on(STRIKES + 1.4, STRIKES + 1.6));
        let way = lerp(end, PI / 2.0 - 2.0 * TAU * dir, u);
        let mid = along(polar(mouth, end, 0.5 * out), (hole.0, hole.1 - 0.5 * LONG), u);
        let tip = polar((mid.0, mid.1 - 5.0 * bump(u)), way, 0.5 * LONG + cut);
        // (behind the one on the jet)
        drill(fx, up(tip, LOW + 0.6), way, 1.0, 0.0, cut, LONG);
        if s.b >= STRIKES + 1.4 {
            fx.dust(hole, 1.4, s.on(STRIKES + 1.4, STRIKES + 1.9), s.seed + 12);
        }
    } else if show > 0.06 {
        let shake = 0.05 * bores * sin(s.t * 90.0);
        let tip = off(mouth, end, show, shake);
        fx.paper().poly(&blob(mouth, 0.95, 1.6, s.seed + 3), hex(0x2a1814), 1.0);
        drill(
            fx,
            up(tip, MID + 0.5),
            end,
            1.12,
            -(7.0 * s.now - 2.2 * s.now * s.now),
            0.0,
            show / 1.12,
        );
        fx.scraps(up(mouth, 0.5), s.age, 1.0, 9, 9.0, hex(0xf3e6cc), s.seed + 8);
        fx.dust(mouth, 1.7, seg(s.age, 0.0, 0.5), s.seed + 5);
        if let Some(b) = blow.filter(|b| b.landed() && bores > 0.0) {
            // what it bores out of the glass
            let n = (s.now * 9.0).floor();
            fx.chips(
                up(touch, MID + 0.8),
                Some(end + PI),
                (s.now * 9.0).fract() / 9.0 * 3.0,
                0.34,
                4,
                9.0,
                b.glass,
                s.seed + n as u64,
            );
        }
    }
    if let Some(b) = blow.filter(|_| on_ball) {
        // round and round like a top; it staggers when it is let go
        let spins = 5.0 * eo(seg(s.age, 0.0, 1.15));
        let dizzy = ring(s.age - 1.0, 1.7, 1.1);
        fx.pose(
            b.ball,
            Pose {
                off: (
                    0.1 * bores * sin(s.age * 47.0) + 0.3 * dizzy + by.0,
                    0.08 * bores * cos(s.age * 61.0) + by.1,
                ),
                roll: 360.0 * spins * dir + 26.0 * dizzy + 40.0 * by.0,
                squash: 0.12 * bores - 0.2 * fade(s.since(DRY + 0.12), 0.25) * f64::from(u8::from(oil)),
                way: if oil && bores < 1.0 { PI / 2.0 } else { end + PI / 2.0 },
                lift: 2.2 * up_,
                ..Pose::REST
            },
        );
    }
    let sits = on_ball && !blow.is_some_and(|b| b.popped);
    // (with the ball gone it dances on the oil itself)
    flung_hat(fx, s, shot, mouth, sits || oil, by);
}

/// The beat on which the drill strikes oil, and the one on which the well has run dry.
const STRIKES: f64 = 0.5;
const DRY: f64 = 2.4;
/// The beat on which a pump stands there.
const PUMPS: f64 = 1.0;
/// Oil, and the light in it.
const OIL: Col = hex(0x2b2140);
const SHEEN: Col = hex(0x9c8be0);

/// How high the oil stands at the beat `b`, 0 to 1.
fn jet(b: f64) -> f64 {
    pop(seg(b, STRIKES, STRIKES + 0.35)) * (1.0 - ei(seg(b, DRY - 0.3, DRY)))
}

/// The oil that shoots up out of the hole under the enemy at `c` and carries it, `by` off its place; `k` how high.
fn gusher(fx: &mut Fx, s: &Strike, c: P, by: P, k: f64) {
    let base = (c.0, c.1 + 0.75);
    let wet = s.on(STRIKES, STRIKES + 0.5) * (1.0 - s.on(2.9, 3.9));
    let r = wet.sqrt();
    fx.paper()
        .poly(&blob(base, 2.3 * r, 0.8, s.seed + 34), OIL, 0.85 * wet)
        .oval(
            (base.0 - 0.9 * r, base.1 + 0.5 * r),
            0.75 * r,
            0.22 * r,
            0.3,
            SHEEN,
            0.5 * wet,
        )
        .oval(
            (base.0 + 0.8 * r, base.1 - 0.75 * r),
            0.5 * r,
            0.16 * r,
            -0.4,
            SHEEN,
            0.4 * wet,
        );
    // (to the side where the page goes on)
    let d = if c.0 + 3.6 > s.page.0 { -1.0 } else { 1.0 };
    pump(fx, s, (c.0 + 2.2 * d, c.1 + 2.0), d);
    if k <= 0.05 {
        return;
    }
    let top = (c.0 + by.0, c.1 + by.1 + 0.55);
    // the column: it sways, its sides run upward
    let side = |x: f64| {
        (0..=8).map(move |i| {
            let u = f64::from(i) / 8.0;
            let p = (lerp(base.0, top.0, u * u), lerp(base.1, top.1, u));
            let wide = lerp(0.42, 0.78, u) + 0.09 * sin(7.0 * u - 30.0 * s.t);
            (p.0 + x * wide, p.1)
        })
    };
    let shape = |x: f64, y: f64| -> Vec<P> { side(x).chain(side(y).collect::<Vec<_>>().into_iter().rev()).collect() };
    let mut t = Tool::new(Place::page(LOW));
    t.slab(&shape(1.0, -1.0), OIL)
        .slab(&shape(-0.62, -0.28), SHEEN)
        .flat()
        .slab(&shape(0.5, 0.62), mix(OIL, SHEEN, 0.5))
        .flat();
    // it falls away on both sides, in fat drops
    for i in 0..16u64 {
        let v = (1.7 * s.t + i as f64 / 16.0 + 0.03 * rnd(s.seed, i)).fract();
        let out = if i % 2 == 0 { 1.0 } else { -1.0 };
        let wide = 0.9 + 1.5 * rnd(s.seed, 40 + i);
        let p = (
            top.0 + out * (0.35 + wide * v),
            top.1 + k * (-1.9 * v + 4.6 * v * v) * (0.8 + 0.3 * rnd(s.seed, 60 + i)),
        );
        let r = (0.32 - 0.12 * v) * k.min(1.0);
        t.dot(p, r, OIL)
            .dot((p.0 - 0.3 * r, p.1 - 0.35 * r), 0.32 * r, SHEEN)
            .flat();
    }
    fx.tool(t);
    fx.dust(base, 1.8, s.on(STRIKES, STRIKES + 0.8), s.seed + 33);
}

/// Somebody has got wind of it: a pump jack in the band's red stands at `foot`, its horse's head to the well on the side
/// `-d`, and nods, a nod a beat.
fn pump(fx: &mut Fx, s: &Strike, foot: P, d: f64) {
    let k = 0.92 * pop(s.on(PUMPS, PUMPS + 0.25)) * (1.0 - ei(s.on(3.35, 3.65)));
    if k < 0.05 {
        return;
    }
    let turns = TAU * (s.b - PUMPS);
    let nod = 0.34 * sin(turns) * d;
    let shakes = 0.04 * ring(s.since(PUMPS + 0.2), 5.0, 0.4);
    let mut t = Tool::new(Place::facing(up(foot, LOW + 0.3), shakes).scaled(k, k));
    let axle = (0.0, 1.75);
    let on = |x: f64, y: f64| off(axle, -nod, d * x, d * y);
    // the well it stands at, and the rope into it
    t.bar(-1.9 * d - 0.24, -0.25, -1.9 * d + 0.24, 0.42, BRASS).metal();
    let nose = on(-1.86, 0.0);
    t.rod((-1.9 * d, 0.4), (-1.9 * d, nose.1), 0.05, WHITE);
    // its foot, its crank, its two legs
    t.bar(-1.05, -0.3, 1.5, 0.0, RED_LO);
    let hub = (1.05 * d, 0.5);
    let pin = polar(hub, turns, 0.42);
    t.dot(hub, 0.6, INK);
    t.dot(hub, 0.5, WHITE).flat();
    t.rod(hub, polar(hub, turns + PI, 0.5), 0.2, RED_LO).flat();
    let tail = on(1.2, 0.0);
    t.rod(pin, tail, 0.08, BRASS);
    t.rod((-0.62, 0.0), axle, 0.12, RED).rod((0.62, 0.0), axle, 0.12, RED);
    t.rod((-0.34, 0.85), (0.34, 0.85), 0.08, RED);
    // the beam, and the horse's head on it
    t.rod(on(-1.45, 0.0), tail, 0.17, WHITE);
    for x in [-1.0, -0.4, 0.2, 0.8] {
        t.rod(on(x, 0.0), on(x + 0.22, 0.0), 0.17, RED).flat();
    }
    let head: Vec<P> = [
        (-1.3, 0.62),
        (-1.62, 0.52),
        (-1.86, 0.2),
        (-1.9, -0.18),
        (-1.78, -0.6),
        (-1.42, -0.34),
    ]
    .iter()
    .map(|q| {
        let p = off(axle, -nod, d * q.0, 0.0);
        (p.0, p.1 + q.1)
    })
    .collect();
    t.slab(&head, RED);
    t.dot(axle, 0.2, BRASS).metal();
    fx.tool(t);
    fx.dust((foot.0, foot.1 + 0.2), 1.5, s.on(PUMPS, PUMPS + 0.5), s.seed + 36);
}

/// It comes up too early, an arm's length short: it looks left, it looks right, nobody there. Down again, so fast that its hat
/// hangs in the air for a moment; and then it is right under the enemy and has it on its tip, spinning.
fn too_early(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let dir = s.dir();
    if s.b < DIVES + 0.2 {
        stands_to(fx, s, dive(s, shot));
    }
    let short = short_of(shot);
    let p0 = tunnel_at(s, shot, short);
    let u = short * eio(s.on(DIVES + 0.15, -1.4)) + (1.0 - short) * eio(s.on(-0.62, -0.08));
    let sinks = 1.0 - eio(s.on(1.6, 2.6));
    if s.b > DIVES && sinks > 0.0 {
        fx.ridge(&tunnel_line(s, shot, u.max(0.02)), 0.75, 1.15 * sinks);
        let head = tunnel_at(s, shot, u);
        if s.b < -1.4 || s.b > -0.62 && s.age < 0.0 {
            let n = (s.t * 7.0) as u64;
            fx.scraps(
                up(head, 0.4),
                (s.t * 7.0).fract() * 0.43,
                0.43,
                5,
                6.0,
                hex(0xf3e6cc),
                s.seed + n,
            );
            fx.dust(head, 1.0, (s.t * 5.0).fract(), s.seed + n);
        }
        if s.b < -1.4 {
            let ride = 0.16 * sin(s.b * TAU).abs();
            hat_in_hole(fx, head, ride, 0.22 * dir, 0.0, -0.8 * dir);
        }
    }
    let c = off(shot.at(1.0).0, shot.at(1.0).1, 1.0, 0.0);
    if s.b >= -1.4 {
        looks_about(fx, s, p0, c);
    }
    if s.age < -BURST {
        return;
    }
    // under the enemy: its tip in the middle of it, and up it goes
    let mouth = (c.0, c.1 + 2.05);
    let blow = s.blows.first();
    let gone = blow.is_none_or(|b| b.popped && b.age > 0.0);
    let goes = 1.0 - ei(s.on(2.05, 2.5));
    // (a dome it cannot lift)
    let lifts = if blow.is_some_and(|b| b.shielded) { 0.0 } else { 1.25 };
    let show = (1.35 * seg(s.now, -BURST, 0.0) + lifts * pop(s.on(0.1, 0.5))) * goes;
    fx.paper().poly(&blob(mouth, 0.95, 1.6, s.seed + 3), hex(0x2a1814), 1.0);
    let sway = 0.13 * sin(6.0 * s.b) * s.on(0.4, 1.0) + 0.04 * sin(s.t * 90.0) * fade(s.now, 0.3);
    // (it leans to the left: over the enemy's place stands what it has lost)
    let lean = 0.5 * pop(s.on(0.1, 0.5)) * goes * f64::from(u8::from(lifts > 0.0)) - 0.6 * sway;
    let on_it = |far: f64| (mouth.0 - far * sin(lean), mouth.1 - far * cos(lean));
    let tip = on_it(show);
    if show > 0.06 {
        let slows = 7.0 * s.now - 1.6 * s.now * s.now;
        drill(fx, up(tip, LOW + 0.5), -PI / 2.0 - lean, 1.12, -slows, 0.0, show / 1.12);
        fx.scraps(up(mouth, 0.5), s.age, 1.0, 9, 9.0, hex(0xf3e6cc), s.seed + 8);
        fx.dust(mouth, 1.7, seg(s.age, 0.0, 0.5), s.seed + 5);
    }
    if let Some(b) = blow.filter(|b| b.landed() && !b.shielded && !gone) {
        // it spins on the tip like a plate on a stick, slower and slower, and drops back on its mat
        let falls = s.on(2.05, 2.4);
        let rides = (1.0 - ei(falls)) * s.on(0.05, 0.2);
        let raised = (show - 1.35).max(0.0);
        let sits = on_it(show + 0.7);
        let dizzy = ring(s.since(2.4), 1.7, 0.9);
        fx.pose(
            b.ball,
            Pose {
                off: ((sits.0 - c.0) * rides + 0.3 * dizzy, (sits.1 - c.1) * rides),
                roll: dir * 360.0 * 6.0 * eo(seg(s.age, 0.0, 2.3 * s.beat)) + 26.0 * dizzy,
                squash: 0.14 * fade(s.age, 0.4) - 0.22 * fade(s.since(2.4), 0.2),
                way: PI / 2.0,
                lift: 1.4 * raised * rides,
                ..Pose::REST
            },
        );
        let n = (s.now * 9.0).floor();
        if s.b < 1.2 {
            let at = (tip.0, tip.1 + 0.2);
            let age = (s.now * 9.0).fract() / 3.0;
            fx.chips(
                up(at, MID + 0.8),
                Some(PI / 2.0),
                age,
                0.34,
                4,
                8.0,
                b.glass,
                s.seed + n as u64,
            );
        }
    }
    if gone && s.b > 0.5 {
        // (nobody on its tip: the hat comes over and sits down there itself)
        let u = s.on(0.5, 1.2);
        let p = along(p0, (tip.0, tip.1 + 0.15), eio(u));
        if goes > 0.05 {
            let at = up((p.0, p.1 - 2.0 * bump(u)), MID + 1.0 + 2.0 * bump(u));
            shako(
                fx,
                at,
                dir * TAU * eio(u) + 0.8 * sway,
                0.82 * goes,
                1.1 * sin(6.0 * s.b),
            );
        }
    }
}

/// How much of the way to the enemy the tunnel has when it comes up too early.
fn short_of(shot: &Shot) -> f64 {
    (1.0 - 4.4 / shot.len.max(6.0)).clamp(0.3, 0.7)
}

/// Too early, at `p0`: up it comes in its hat, looks to one side, to the other, starts, and is gone; the hat hangs in the air,
/// drops, lies there, and goes home by itself. The enemy is at `c`.
fn looks_about(fx: &mut Fx, s: &Strike, p0: P, c: P) {
    let dir = s.dir();
    let k = 0.82;
    let out = pop(s.on(-1.4, -1.15)) * (1.0 - ei(s.on(-0.74, -0.62)));
    let shown = 1.5 * out;
    let home = s.on(2.7, 3.1);
    fx.paper().oval(
        (p0.0, p0.1 + 0.2),
        0.95,
        0.45,
        0.0,
        hex(0x2a1814),
        0.9 * (1.0 - s.on(3.1, 3.6)),
    );
    let foot = p0.1 + 0.3;
    if shown > 0.05 {
        let cut = LONG - shown;
        drill(
            fx,
            up((p0.0, foot + cut), MID + 0.4),
            PI / 2.0,
            1.0,
            2.0 * s.b,
            cut,
            LONG,
        );
    }
    let gone = s.blows.first().is_none_or(|b| b.popped);
    if gone && s.b > 0.5 || home >= 1.0 {
        return;
    }
    // which way it looks: away from the enemy, then to it; and how high its hat is
    let side = if c.0 >= p0.0 { 1.0 } else { -1.0 };
    let face = side * lerp(-1.0, 1.0, eio(s.on(-1.02, -0.92)));
    let face = if face.abs() < 0.2 { 0.2 * side } else { face };
    let start = 0.35 * bump(s.on(-0.92, -0.74));
    let hangs = s.on(-0.74, -0.7);
    let drops = ei(s.on(-0.36, -0.12));
    let high = if hangs > 0.0 {
        1.5 * (1.0 - drops) + 0.25 * bump(s.on(-0.12, 0.1))
    } else {
        shown
    };
    // it looks after the drill, and hops into the hole
    let peeps = 0.4 * bump(s.on(1.0, 1.25)) + 0.4 * bump(s.on(1.5, 1.75)) + 0.9 * bump(s.on(2.5, 2.8));
    let lies_ = 0.42 * dir * drops * (1.0 - s.on(0.9, 1.1));
    let at = up((p0.0, foot - high - 0.1 - start - peeps), MID + 0.6 + 0.5 * high);
    let mut t = Tool::new(Place::facing(at, lies_).scaled(k * face, k * (1.0 - ei(home))));
    let sway = 0.9 * sin(9.0 * s.b) * (1.0 - hangs) + 0.6 * peeps;
    dress(&mut t, (0.0, 0.0), k, 1.0, sway);
    fx.tool(t);
    fx.dust(p0, 1.3, s.on(-1.4, -0.9), s.seed + 41);
    fx.scraps(up(p0, 0.5), s.since(-1.4), 0.8, 8, 7.0, hex(0xf3e6cc), s.seed + 42);
    if s.b >= -0.74 {
        fx.dust(p0, 1.1, s.on(-0.74, -0.35), s.seed + 43);
    }
}

/// The hat where the paper is torn: `duck` how far it has gone under (1 all of it).
fn hat_in_hole(fx: &mut Fx, head: P, ride: f64, lean: f64, duck: f64, sway: f64) {
    let k = 0.82;
    fx.paper()
        .oval((head.0, head.1 + 0.05), 0.95, 0.42, 0.0, hex(0x2a1814), 0.9);
    if duck >= 1.0 {
        return;
    }
    // (what is under the edge of the hole is not drawn: the hat gets shorter from below)
    let squeeze = 1.0 - duck;
    let at = (head.0, head.1 - ride + 0.08);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.2), lean).scaled(k, k * squeeze.max(0.05)));
    dress(&mut t, (0.0, 0.0), k * (0.4 + 0.6 * squeeze.min(1.0)), 1.0, sway);
    fx.tool(t);
}

/// Before it dives: the drill stands on its tip in its shako and marks time, left, right, left; it jumps.
fn stands_to(fx: &mut Fx, s: &Strike, hole: P) {
    let in_ = s.on(-4.0, -3.72);
    let up_ = ei(1.0 - in_);
    let since = s.since(-3.72);
    let step = (s.b * 2.0).floor();
    let f = s.b * 2.0 - step;
    let marks = s.b > -3.5 && s.b < -2.95;
    let lean = if marks {
        0.2 * bump(f) * if step.rem_euclid(2.0) > 0.5 { 1.0 } else { -1.0 }
    } else {
        0.0
    };
    let hop = if marks { 0.42 * bump(f) } else { 0.0 };
    // it crouches, jumps, and goes in head first, whirling
    let crouch = 0.2 * bump(s.on(-3.0, -2.72)) + 0.22 * fade(since, 0.2);
    let jump = bump(s.on(-2.78, DIVES + 0.02));
    let cut = LONG * eo(s.on(DIVES, DIVES + 0.16));
    let whirl = 0.7 * (s.b + 4.0).max(0.0) + 14.0 * seg(s.b, -2.9, -1.6) * seg(s.b, -2.9, -1.6);
    let k = BIG * (1.0 - crouch);
    let tip = (hole.0, hole.1 + 0.9 - 0.7 * s.on(-2.78, DIVES) - hop - 1.1 * jump);
    let h = MID + 0.6 + hop + 1.5 * jump;
    // (its tip points down the page: it stands)
    let way = PI / 2.0 + lean;
    let shown = polar(tip, way, cut * BIG);
    if cut < LONG {
        drill(
            fx,
            up((shown.0, shown.1 - 7.0 * up_), h + 3.0 * up_),
            way,
            k,
            whirl,
            cut,
            LONG,
        );
        let top = polar(shown, way, -LONG * k + 0.1);
        shako(
            fx,
            up((top.0, top.1 - 7.0 * up_ - 0.25 * jump), h + 0.2 + 3.0 * up_),
            -lean,
            0.82,
            0.6 * sin(s.b * PI * 2.0),
        );
    }
    fx.dust(hole, 1.4, seg(since, 0.0, 0.4), s.seed);
    fx.dust(hole, 1.9, seg(s.since(DIVES), 0.0, 0.5), s.seed + 1);
    fx.scraps(up(hole, 0.5), s.since(DIVES), 0.9, 10, 8.0, hex(0xf3e6cc), s.seed + 2);
    if s.b > -3.5 && s.b < -2.9 {
        fx.dust(hole, 0.9, f, s.seed + step.abs() as u64);
    }
}

/// The shako is thrown up as the drill bursts out and comes down on the enemy's head; then it dives after its drill and
/// rides home. `by` is how far that head is from its place.
fn flung_hat(fx: &mut Fx, s: &Strike, shot: &Shot, mouth: P, sits: bool, by: P) {
    let k = 0.82;
    let c = off(shot.at(1.0).0, shot.at(1.0).1, 1.0, 0.0);
    let c = (c.0 + by.0, c.1 + by.1);
    let brow = if sits {
        (c.0, c.1 - 0.5)
    } else {
        (c.0 - 1.2 * s.dir(), c.1 + 1.3)
    };
    let fly = seg(s.now, -BURST, 1.0 * s.beat);
    if fly < 1.0 {
        let p = along((mouth.0, mouth.1 - 1.2), brow, eio(fly));
        shako(
            fx,
            up((p.0, p.1 - 2.2 * bump(fly)), MID + 1.0 + 3.0 * bump(fly)),
            s.dir() * TAU * eio(fly),
            k * (1.0 + 0.2 * bump(fly)),
            1.2 * cos(fly * 9.0),
        );
        return;
    }
    hat_rests(fx, s, shot, mouth, brow, 1.0, 2.45, k, sits);
}

/// The shako on the head at `brow` since the beat `since`; at the beat `leaves` it hops down into the drill's hole at `mouth`
/// and rides home on its ridge. `sits`: that is somebody's head, which shakes.
#[allow(clippy::too_many_arguments)] // where it comes from, where it goes, and when
fn hat_rests(fx: &mut Fx, s: &Strike, shot: &Shot, mouth: P, brow: P, since: f64, leaves: f64, k: f64, sits: bool) {
    let sat = s.since(since);
    let home = eio(s.on(leaves + 0.45, 3.85));
    if home <= 0.0 {
        // on its head it turns with it, and stops askew
        let down = ei(s.on(leaves, leaves + 0.3));
        let p = along(brow, (mouth.0, mouth.1), down);
        let hop = 1.1 * bump(s.on(leaves, leaves + 0.3));
        let press = fade(sat, 0.18);
        shako(
            fx,
            up((p.0, p.1 + 0.2 * press - hop), MID + 0.9),
            0.16 * s.dir() + 0.3 * ring(sat, 2.4, 0.9) * f64::from(u8::from(sits)),
            k * (1.0 - 0.12 * press),
            1.1 * ring(sat, 3.0, 1.0),
        );
        if sits && s.b < since + 0.4 {
            fx.dust(brow, 1.1, seg(sat, 0.0, 0.3), s.seed + 6);
        }
    } else if home < 1.0 {
        let u = 1.0 - home;
        let p = tunnel_at(s, shot, u);
        let line = tunnel_line(s, shot, 1.0);
        let i = (u * 26.0) as usize;
        fx.ridge(
            &line[i.saturating_sub(3)..=(i + 3).min(26)],
            0.8,
            1.1 * bump(0.1 + 0.8 * home),
        );
        hat_in_hole(
            fx,
            p,
            0.16 * sin(s.b * TAU * 2.0).abs(),
            -0.24 * s.dir(),
            ei(seg(home, 0.88, 1.0)),
            0.9 * s.dir(),
        );
    }
}

/// What the drill leaves: the torn line of its tunnel over the page and the two holes at its ends.
fn tunnel(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let a = seg(s.b, 1.6, 2.6);
    if a <= 0.0 {
        return;
    }
    let line = tunnel_line(s, shot, 1.0);
    let torn: Vec<P> = line
        .iter()
        .enumerate()
        .map(|(i, p)| (p.0, p.1 + 0.16 * rnd2(s.seed, 60 + i as u64)))
        .collect();
    let (touch, end) = shot.at(1.0);
    let early = s.nth % 3 == 1;
    let mouth = if early {
        let c = off(touch, end, 1.0, 0.0);
        (c.0, c.1 + 2.05)
    } else {
        polar(touch, end, -1.78)
    };
    let between = if early {
        tunnel_at(s, shot, short_of(shot))
    } else {
        line[0]
    };
    let mut pen = fx.paper();
    let lit: Vec<P> = torn.iter().map(|p| (p.0 + 0.05, p.1 + 0.12)).collect();
    pen.stroke(&lit, 0.14, 0.14, WHITE, 0.5 * a)
        .stroke(&torn, 0.13, 0.09, hex(0x7a5c46), 0.8 * a);
    if falls_in(s) {
        // (the lid lies in its place again, and one sees the seam)
        let ring_ = sawn(off(touch, end, 1.0, 0.0), end + PI, s.dir(), 1.0);
        let lit: Vec<P> = ring_.iter().map(|p| (p.0 + 0.05, p.1 + 0.1)).collect();
        pen.stroke(&lit, 0.12, 0.12, WHITE, 0.5 * a)
            .stroke(&ring_, 0.12, 0.12, hex(0x6b4a36), 0.9 * a);
    }
    for (at, r) in [(line[0], 0.42), (between, 0.42), (mouth, 0.5)] {
        // (torn open: its pale edge stands up round the dark)
        pen.poly(
            &jagged(at, 1.75 * r, 9, 0.72, 0.25, 0.0, s.seed + 3),
            hex(0xa9886a),
            0.7 * a,
        )
        .poly(
            &jagged((at.0 - 0.03, at.1 - 0.05), 1.62 * r, 9, 0.72, 0.25, 0.0, s.seed + 3),
            hex(0xfff6e2),
            a,
        )
        .poly(&blob(at, 0.9 * r, 1.4, s.seed + 3), hex(0x4a2f22), a);
    }
}

// ---- HORN FLASH: what a crowd throws into a bell

/// The things: they are told apart by their number.
const DUCK: usize = 0;
const SNEAKER: usize = 1;
const CUP: usize = 2;
const TENNIS: usize = 3;
const BANANA: usize = 4;
const YELLOW: Col = hex(0xffd42e);
const TEAL: Col = hex(0x17b5ad);
const POP: Col = hex(0xff6f9f);
const FUZZ: Col = hex(0xd5ef3c);

/// One of the things, its middle at `at`, turned by `roll`, `k` its size, looking to the side `dir`, `flat` how hard it is
/// squashed.
fn thing(fx: &mut Fx, what: usize, at: P3, roll: f64, k: f64, dir: f64, flat: f64) {
    if k <= 0.03 {
        return;
    }
    let (w, h) = (k * (1.0 + 0.3 * flat), k * (1.0 - 0.42 * flat));
    let mut t = Tool::new(Place::facing(at, roll).scaled(w, h));
    let p = |x: f64, y: f64| (dir * x, y);
    match what {
        DUCK => {
            t.slab(
                &smooth(
                    &[
                        p(-1.0, 0.42),
                        p(-0.86, -0.18),
                        p(-0.3, -0.58),
                        p(0.44, -0.54),
                        p(0.86, -0.08),
                        p(0.6, 0.3),
                        p(0.0, 0.12),
                        p(-0.5, 0.14),
                        p(-1.0, 0.42),
                    ],
                    4,
                ),
                YELLOW,
            );
            t.dot(p(0.42, 0.56), 0.46 * k, YELLOW);
            t.slab(&[p(0.78, 0.74), p(1.26, 0.56), p(0.8, 0.36)], hex(0xff7a1f));
            t.dot(p(0.54, 0.7), 0.1 * k, INK).flat();
            t.taper(
                &smooth(&[p(-0.56, -0.02), p(-0.2, -0.26), p(0.22, -0.12)], 3),
                0.09 * k,
                0.05 * k,
                hex(0xe08b12),
            )
            .flat();
        }
        SNEAKER => {
            t.slab(
                &smooth(
                    &[
                        p(-0.98, -0.3),
                        p(-1.0, 0.3),
                        p(-0.92, 0.86),
                        p(-0.2, 0.9),
                        p(0.02, 0.3),
                        p(0.62, 0.06),
                        p(1.06, -0.12),
                        p(1.12, -0.34),
                    ],
                    3,
                ),
                TEAL,
            );
            t.slab(
                &smooth(&[p(0.66, 0.06), p(1.06, -0.1), p(1.16, -0.36), p(0.6, -0.36)], 3),
                CLOTH,
            );
            t.slab(&[p(-1.04, -0.3), p(-1.02, -0.62), p(1.18, -0.62), p(1.22, -0.3)], CLOTH);
            t.taper(&[p(-1.0, -0.46), p(1.18, -0.46)], 0.05 * k, 0.05 * k, RED)
                .flat();
            for (x, y) in [(-0.2, 0.66), (-0.08, 0.42), (0.14, 0.22)] {
                t.taper(
                    &[p(x - 0.24, y - 0.1), p(x + 0.16, y + 0.04)],
                    0.08 * k,
                    0.08 * k,
                    CLOTH,
                )
                .flat();
            }
            t.dot(p(-0.62, 0.4), 0.2 * k, CLOTH).flat();
        }
        CUP => {
            t.taper(&[p(0.12, 0.7), p(0.24, 1.42), p(0.66, 1.56)], 0.1 * k, 0.1 * k, POP);
            t.slab(&[p(-0.44, -0.92), p(-0.62, 0.6), p(0.62, 0.6), p(0.44, -0.92)], CLOTH);
            for x in [-0.36, 0.0, 0.36] {
                t.slab(
                    &[
                        p(0.74 * x - 0.08, -0.9),
                        p(x - 0.1, 0.58),
                        p(x + 0.1, 0.58),
                        p(0.74 * x + 0.08, -0.9),
                    ],
                    RED,
                )
                .flat();
            }
            t.slab(
                &[p(-0.74, 0.56), p(-0.66, 0.8), p(0.66, 0.8), p(0.74, 0.56)],
                hex(0xcfe6f2),
            );
        }
        TENNIS => {
            t.dot((0.0, 0.0), 0.6 * k, FUZZ);
            for side in [-1.0, 1.0] {
                t.taper(
                    &smooth(&[(side * 0.5, 0.42), (side * 0.2, 0.0), (side * 0.5, -0.42)], 4),
                    0.07 * k,
                    0.07 * k,
                    WHITE,
                )
                .flat();
            }
        }
        _ => {
            for (x, y, inside) in [
                (-1.0, -0.3, false),
                (1.0, -0.26, false),
                (-0.46, -0.78, true),
                (0.5, -0.74, true),
            ] {
                let peel = smooth(&[(0.0, 0.5), (0.5 * x, 0.42), (0.92 * x, 0.35 * y), (x, y)], 4);
                t.taper(&peel, 0.3 * k, 0.13 * k, YELLOW);
                if inside {
                    t.taper(&peel[3..], 0.16 * k, 0.06 * k, hex(0xfff6c4)).flat();
                }
                t.dot((x, y), 0.1 * k, hex(0x6b4524)).flat();
            }
            t.taper(&[(0.0, 0.46), (0.04, 0.92)], 0.24 * k, 0.16 * k, YELLOW);
            t.dot((0.05, 0.96), 0.17 * k, hex(0x6b4524));
        }
    }
    fx.tool(t);
}

/// When the bell coughs up the first of them, in beats.
const COUGH: f64 = -1.5;

/// When the shot `shot` leaves the bell, in beats, and which one after the other it is: the bell sweeps over them all from
/// one side to the other. Things that land together leave the bell one after another and fly the faster for it.
fn leaves(s: &Strike, shot: &Shot) -> (f64, usize) {
    let across = |o: &Shot| turn(s.way, o.at(0.0).1, 1.0) - s.way;
    let mine = across(shot);
    let rank = (s.shots.iter()).filter(|o| (across(o), o.i) < (mine, shot.i)).count();
    let last = s.shots.len().saturating_sub(1).max(1);
    let lands = s.b - shot.age / s.beat;
    if s.shots.iter().all(|o| (o.age - shot.age).abs() < 1e-6) {
        (lerp(COUGH, -0.62, rank as f64 / last as f64) + lands, rank)
    } else {
        (lands - 1.1, rank)
    }
}

/// Which thing the shot `i` is this turn.
fn kind(s: &Strike, i: usize) -> usize {
    (i * 2 + (rnd(s.seed, 12) * 4.99) as usize) % 5
}

/// How many things the crowd throws in, however many of them fly at somebody. The rest is stuck, until it drops out.
const THROWN_IN: usize = 5;

/// How many things are left in the bell when it has shot.
fn stuck(s: &Strike) -> usize {
    THROWN_IN.saturating_sub(s.shots.len())
}

/// When the `i`th of those drops out, in beats: a beat after the last shot has landed, one an eighth.
fn drops(s: &Strike, i: usize) -> f64 {
    let last = s.shots.iter().map(|o| s.b - o.age / s.beat).fold(0.0, f64::max);
    last + 1.0 + 0.5 * i as f64
}

fn horn_flash(fx: &mut Fx, s: &Strike) {
    let more = stuck(s);
    let n = s.shots.len() + more;
    // what has left last, and what leaves next
    let left: Vec<(f64, f64)> = {
        let mut all: Vec<(f64, f64)> = (s.shots.iter()).map(|o| (leaves(s, o).0, o.at(0.0).1)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all
    };
    let first = left.first().map_or(COUGH, |l| l.0);
    let cough = (left.iter())
        .map(|l| s.since(l.0))
        .filter(|&a| a >= 0.0)
        .fold(f64::INFINITY, f64::min);
    let coughs = cough.is_finite();
    let aim = {
        let next = left.iter().position(|l| l.0 > s.b).unwrap_or(left.len());
        let (from, to) = (next.saturating_sub(1), next.min(left.len().saturating_sub(1)));
        match (left.get(from), left.get(to)) {
            (Some(a), Some(b)) if next > 0 && b.0 > a.0 => turn(a.1, b.1, eio(seg(s.b, a.0 + 0.06, b.0 - 0.02))),
            (_, Some(b)) => b.1,
            _ => s.way,
        }
    };
    // the crowd: a thing on every eighth, in high bows from both sides of the page, into the bell
    let over = (s.me.0, s.me.1 - 2.5);
    let (mut gulp, mut full) = (0.0_f64, 0.0);
    for i in 0..n {
        let lands = -3.5 + 1.5 * i as f64 / n.max(4) as f64;
        let u = s.on(lands - 0.62, lands);
        let since = s.since(lands);
        if since >= 0.0 {
            gulp = gulp.max(fade(since, 0.24));
            full += 1.0 / n as f64;
            fx.shock(s.me, 1.9, seg(since, 0.0, 0.22), s.col);
        } else if u > 0.0 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let from = (over.0 + side * (3.6 + 1.6 * rnd(s.seed, 30 + i as u64)), over.1 + 3.4);
            let p = along(from, over, u);
            let at = (p.0, p.1 - 3.4 * bump(u) - 0.6 * (1.0 - u));
            thing(
                fx,
                kind(s, i),
                up(at, MID + 1.6 + 2.0 * bump(u)),
                side * 7.0 * u,
                0.9 * (1.0 - 0.45 * ei(seg(u, 0.75, 1.0))),
                side,
                0.0,
            );
        }
    }
    // the bell: up to catch, round to aim, and back
    let empty = if more > 0 { drops(s, more - 1) } else { 0.2 };
    let out = pop(s.on(-4.0, -3.72)) * (1.0 - ei(s.on(empty + 0.3, empty + 0.7)));
    let swings = eio(s.on(first - 0.45, first - 0.1));
    let hick = (0..more).map(|i| fade(s.since(drops(s, i)), 0.2)).fold(0.0, f64::max);
    let kick = if coughs { fade(cough, 0.24).max(0.5 * hick) } else { 0.0 };
    let dropped = (0..more).filter(|&i| drops(s, i) <= s.b).count();
    let gone = (left.iter().filter(|l| l.0 <= s.b).count() + dropped) as f64 / n as f64;
    let swell = (full - gone).max(0.0);
    // it shakes before it shoots, and once more: there is something left in there
    let trouble = if !coughs {
        seg(s.b, first - 0.6, first)
    } else if more > 0 && dropped == 0 {
        0.8 * s.on(drops(s, 0) - 0.6, drops(s, 0))
    } else {
        0.0
    };
    if out > 0.03 {
        let sway = 0.14 * sin(s.b * PI);
        let an = turn(-PI / 2.0 + sway, aim, swings) + 0.09 * trouble * sin(s.t * 55.0);
        let back = -0.5 * kick - 0.12 * trouble;
        let base = polar(s.me, an, 0.86 + back);
        let wide = 1.0 - 0.16 * gulp + 0.12 * kick + 0.1 * trouble * sin(s.t * 40.0).abs();
        let long = 1.62 * (1.0 - 0.22 * gulp + 0.16 * kick);
        let mut t = Tool::new(Place::along(up(base, MID + 0.7), an).scaled(out, out));
        t.bell(
            0.0,
            long,
            0.34 + 0.24 * swell,
            1.42 * wide,
            0.7,
            mix(CLOTH, hex(0xc9d3ea), 0.35),
        );
        t.taper(&[(0.0, -0.36), (0.0, 0.36)], 0.16 * out, 0.16 * out, BRASS)
            .metal();
        fx.tool(t);
        if coughs {
            fx.blast(
                up(polar(s.me, an, 2.4), MID + 0.4),
                an,
                3.0,
                0.8,
                s.col,
                cough / 0.34,
                3,
            );
        }
    }
    fx.pose(
        s.who,
        Pose {
            off: off((0.0, 0.0), aim, -0.24 * kick, 0.05 * trouble * sin(s.t * 61.0)),
            size: 1.0 + 0.16 * swell + 0.05 * trouble,
            squash: 0.16 * gulp - 0.2 * kick,
            way: if coughs { aim } else { 0.0 },
            ..Pose::REST
        },
    );
    for shot in &s.shots {
        flung(fx, s, shot);
    }
    for i in 0..more {
        drops_out(fx, s, i, aim);
    }
}

/// The `i`th thing that was stuck: a hiccup, and it drops out of the bell that points to `aim`, hops on, lower and lower,
/// and lies there in the middle of the page.
fn drops_out(fx: &mut Fx, s: &Strike, i: usize, aim: f64) {
    let since = s.since(drops(s, i));
    if since < 0.0 {
        return;
    }
    let what = kind(s, s.shots.len() + i);
    let n = i as f64;
    let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let from = polar(s.me, aim, 2.4);
    // (into the picture, which has gone on to the enemy's side, but not up to anybody)
    let rest = [
        (2.0 + 0.45 * n, side * (0.7 + 0.5 * n)),
        (1.5 + 0.3 * n, side * (0.5 + 0.4 * n)),
        (2.0 + 0.45 * n, -side * (0.7 + 0.5 * n)),
        (1.1, side * (0.5 + 0.5 * n)),
    ]
    .map(|(on, out)| off(from, aim, on, out))
    .into_iter()
    .find(|p| s.foes.iter().chain(s.mates.iter()).all(|f| dist(f.at, *p) > 2.1))
    .unwrap_or(off(from, aim, 1.1, 0.6 * side));
    // three hops: how far it has come with each, and how high they are
    let hops = [(0.0, 0.28, 0.46, 0.9), (0.28, 0.5, 0.34, 0.5), (0.5, 0.64, 0.2, 0.2)];
    let (mut on, mut high, mut flat) = (0.0, 0.0, 0.0);
    for (k, (t0, t1, share, up_)) in hops.into_iter().enumerate() {
        let u = seg(since, t0, t1);
        on += share * u;
        high += up_ * bump(u);
        flat += fade(since - t1, 0.1) * up_;
        let down = along(from, rest, on);
        fx.dust(
            down,
            0.8,
            seg(since, t1 - 0.02, t1 + 0.3),
            s.seed + 200 + 5 * i as u64 + k as u64,
        );
    }
    let p = along(from, rest, on);
    let lies = if what == CUP { side * PI / 2.0 * on } else { 0.0 };
    thing(
        fx,
        what,
        up((p.0, p.1 - 0.4 * high), 0.8 + high + 1.4 * (1.0 - on)),
        side * TAU * (on - 1.0) + lies + 0.14 * ring(since - 0.64, 3.0, 0.6),
        lerp(0.62, 0.96, seg(on, 0.0, 0.4)),
        s.dir(),
        flat,
    );
    if what == DUCK {
        // quack
        fx.blast(
            up((rest.0, rest.1 - 0.4), MID + 0.6),
            aim,
            1.9,
            1.0,
            YELLOW,
            (since - 0.7) / 0.34,
            3,
        );
    }
}

/// One thing out of the bell: it flies turning over, lands as what it is, and lies there.
fn flung(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let what = kind(s, shot.i);
    let seed = s.seed + 13 * shot.i as u64;
    let dir = s.dir();
    let k = 1.02;
    let v = seg(s.b, leaves(s, shot).0, s.b - shot.age / s.beat);
    let (touch, end) = shot.at(1.0);
    if shot.age < 0.0 {
        if v > 0.0 {
            let from = (1.7 / shot.len.max(1.8)).min(0.7);
            let (p, a) = shot.at(lerp(from, 1.0, v));
            let q = polar(p, a, -0.7 * v);
            fx.trail(
                LOW,
                &[shot.at(lerp(from, 1.0, (v - 0.3).max(0.0))).0, q],
                0.7,
                s.col,
                0.7,
            );
            thing(
                fx,
                what,
                up((q.0, q.1 - 1.1 * bump(v)), MID + 0.8 + 1.8 * bump(v)),
                dir * (TAU * 1.5 * (v - 1.0)),
                k * (0.75 + 0.25 * v),
                dir,
                -0.25,
            );
        }
        return;
    }
    if shot.on == On::Page && !fx.seen(touch, 3.0) {
        return;
    }
    let c = off(touch, end, 1.0, 0.0);
    let blow = (s.blows.iter()).find(|b| (b.age - shot.age).abs() < 1e-3 && dist(b.at, c) < 0.7);
    let on_ball = blow.is_some_and(|b| b.landed() && !b.popped && !b.shielded);
    let side = if rnd(seed, 1) > 0.5 { 1.0 } else { -1.0 };
    let flat = fade(shot.age, 0.16) - 0.4 * ring(shot.age - 0.08, 5.0, 0.3);
    match what {
        BANANA if on_ball => {
            // it hangs over the ball's head like a wig, and the ball slips about under it
            let slips = ring(shot.age, 1.6, 1.9);
            let falls = s.on(2.6, 3.0);
            if let Some(b) = blow {
                fx.pose(
                    b.ball,
                    Pose {
                        off: (0.5 * slips, 0.0),
                        roll: 30.0 * slips,
                        ..Pose::REST
                    },
                );
            }
            let at = (
                c.0 + 0.62 * slips + 1.7 * side * falls,
                c.1 - 0.86 + 1.9 * ei(falls) - 0.9 * bump(falls),
            );
            thing(
                fx,
                what,
                up(at, MID + 0.8),
                0.45 * slips + 1.2 * side * falls,
                1.16,
                dir,
                0.6 * flat,
            );
        }
        _ => {
            // off the ball, two hops, and there it lies
            let one = seg(shot.age, 0.06, 0.5);
            let two = seg(shot.age, 0.5, 0.78);
            let far = 1.35 + 0.5 * eo(one) + 0.5 * two;
            let rest = off(c, end + PI, far * 0.75, side * far * 0.95 * eo(one));
            let p = along(polar(touch, end, -0.6), rest, eo(one));
            let hop = 2.4 * bump(one) + 0.7 * bump(two);
            let spin = side * (TAU * eo(one))
                + if what == TENNIS {
                    side * 4.0 * two
                } else {
                    0.16 * ring(shot.age - 0.78, 3.0, 0.8)
                };
            let lies = match what {
                CUP => side * PI / 2.0 * eo(one),
                _ => 0.0,
            };
            thing(
                fx,
                what,
                up((p.0, p.1 - 0.35 * hop), 0.8 + hop + 1.4 * (1.0 - one)),
                spin + lies,
                k,
                dir,
                flat,
            );
        }
    }
    match what {
        CUP => {
            fx.crown(up(touch, LOW), 2.4, seg(shot.age, -0.03, 0.6), POP, seed + 1);
            fx.splash(up(touch, 1.5), Some(end + PI), shot.age, 0.8, 9, 8.0, POP, seed + 2);
        }
        SNEAKER => {
            fx.dust(touch, 1.6, seg(shot.age, 0.0, 0.45), seed + 3);
        }
        DUCK => {
            // quack
            let q = up(polar(touch, end, -0.6), MID + 0.6);
            fx.blast(q, end + PI, 2.6, 1.3, YELLOW, shot.age / 0.4, 3);
        }
        _ => {}
    }
}

/// What the things leave: the cup's puddle, the sneaker's sole, the skid of what slipped.
fn litter(fx: &mut Fx, s: &Strike) {
    for shot in &s.shots {
        let a = seg(shot.age, 0.05, 0.3);
        let (touch, end) = shot.at(1.0);
        if a <= 0.0 || shot.on == On::Page || !fx.seen(touch, 3.0) {
            continue;
        }
        let seed = s.seed + 13 * shot.i as u64;
        match kind(s, shot.i) {
            CUP => {
                let c = polar(touch, end, 0.6);
                fx.soak(c, 1.75, hex(0xffa9c2), a, seed);
            }
            SNEAKER => {
                let c = polar(touch, end, -1.0);
                sole(fx, c, end, 1.5, 0.9 * a);
            }
            TENNIS => {
                let mut pen = fx.stain();
                for (d, r) in [(-0.2, 0.42), (-1.7, 0.34), (-2.7, 0.26)] {
                    let q = off(touch, end, d, 0.5 * d);
                    pen.oval(q, r, 0.8 * r, end, hex(0xc9cf8c), 0.9 * a);
                }
            }
            _ => {}
        }
    }
}

// ---- DOUBLE TIME: its trousers go without it

/// How big the trousers are, and how far their hips stand from what they kick.
const WAIST: f64 = 0.98;
const REACH: f64 = 1.95;
/// When they run off, in beats, and when they run home.
const OFF: f64 = -2.0;
const HOME: f64 = 2.7;

/// Where the trousers stand to kick what the shot `shot` goes for (the ground under them), and which way they face there.
fn stance(s: &Strike, shot: &Shot) -> (P, f64) {
    let (touch, end) = shot.at(1.0);
    let side = if cos(end).abs() > 0.25 {
        cos(end).signum()
    } else {
        s.dir()
    };
    ((touch.0 - side * REACH, touch.1 + 1.05), side)
}

fn double_time(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let second = s.shots.get(1).unwrap_or(first);
    let ground = (s.me.0, s.me.1 + 2.55);
    let ((a, face), (b, face2)) = (stance(s, first), stance(s, second));
    let dir = s.dir();
    let home = s.b >= HOME;
    // under it: the ball stands on them and marks time with them
    if s.b < OFF {
        let grown = pop(s.on(-4.0, -3.7));
        let steps = 2.0 * (s.b + 3.5);
        let marks = s.b > -3.5;
        let feet = if marks { gait(steps, 0.0, 0.95) } else { AT_EASE };
        let f = steps - steps.floor();
        let bob = if marks { 0.16 * bump(f) } else { 0.0 };
        let off_ = -0.75 * grown - bob;
        fx.pose(
            s.who,
            Pose {
                off: (0.0, off_),
                lift: 0.5 * grown,
                roll: if marks {
                    7.0 * bump(f) * if steps.floor().rem_euclid(2.0) > 0.5 { 1.0 } else { -1.0 }
                } else {
                    0.0
                },
                ..Pose::REST
            },
        );
        trousers(
            fx,
            up((ground.0, ground.1 - 0.1), LOW),
            Walk {
                dir,
                k: WAIST * grown.max(0.05),
                feet,
            },
            0.1 - bob,
            0.0,
            0.3 * sin(s.b * PI * 2.0),
        );
        if marks {
            let foot = (ground.0 + 0.3 * dir, ground.1);
            fx.dust(foot, 0.9, 1.6 * f, s.seed + steps.floor().abs() as u64);
        }
        return;
    }
    // it drops: whoever wore them looks after them
    let dropped = s.since(OFF);
    let fall = ei(seg(dropped, 0.0, 0.16));
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.75 * (1.0 - fall)),
            squash: -0.26 * fade(dropped - 0.16, 0.3),
            way: PI / 2.0,
            roll: if home {
                0.0
            } else {
                12.0 * dir * seg(dropped, 0.3, 0.6) * (1.0 - s.on(HOME - 0.4, HOME))
            },
            ..Pose::REST
        },
    );
    fx.dust(s.me, 1.4, seg(dropped, 0.16, 0.55), s.seed + 40);
    let (at, facing, feet, low, lean, flap) = if s.b < -0.42 {
        // off they go, twice as fast
        let u = seg(s.b, OFF, -0.42);
        let steps = 9.0 * u + 0.5;
        (
            along(ground, a, lerp(u, eio(u), 0.4)),
            dir,
            gait(steps, 1.5, 0.75),
            0.2,
            0.42,
            1.0,
        )
    } else if s.b < 0.5 {
        // the run-up's last jump, and the left boot
        let j = s.on(-0.42, 0.0);
        let back = s.on(0.16, 0.5);
        let leg = kick(j, back);
        (
            (a.0, a.1 - 0.7 * bump(0.5 * j + 0.5 * back)),
            face,
            leg,
            0.12,
            -0.3 * j * (1.0 - back),
            0.7,
        )
    } else if s.b < 1.5 {
        // round they whirl, and the right one
        let j = s.on(0.5, 1.0);
        let back = s.on(1.16, 1.5);
        let whirl = if j < 0.55 { -face2 } else { face2 };
        let [near, far] = kick(seg(j, 0.45, 1.0), back);
        let p = along(a, b, eio(j));
        (
            (p.0, p.1 - 1.1 * bump(j) - 0.5 * bump(back)),
            whirl,
            [far, near],
            0.1,
            -0.35 * j * (1.0 - back),
            if j < 0.55 { -1.0 } else { 1.0 },
        )
    } else if !home {
        // heels together. And who has done all this? They look into themselves
        let click = s.since(2.0);
        let look = eio(s.on(2.1, 2.28)) * (1.0 - s.on(HOME - 0.12, HOME));
        let spread = 0.5 * bump(s.on(1.7, 2.0));
        let feet = [((0.1 + spread, 0.0), 0.0), ((-0.1 - spread, 0.0), 0.0)];
        fx.shock(b, 1.2, seg(click, 0.0, 0.2), WHITE);
        let shudder = 0.07 * sin(s.t * 60.0) * s.on(2.4, 2.5);
        (
            (b.0 + shudder, b.1),
            face2,
            feet,
            0.3 * look,
            0.85 * look,
            0.2 * ring(click, 3.0, 0.5),
        )
    } else {
        let u = s.on(HOME, 4.0);
        (along(b, ground, u), -dir, gait(14.0 * u, 1.6, 0.8), 0.24, 0.5, 1.2)
    };
    moth(fx, s, b);
    let left = 1.0 - ei(s.on(3.86, 4.0));
    let runs = s.b < -0.42 || home;
    let bob = if runs { 0.12 * sin(s.b * TAU * 2.0).abs() } else { 0.0 };
    trousers(
        fx,
        up((at.0, at.1 - bob), MID + 0.5),
        Walk {
            dir: facing,
            k: WAIST * left.max(0.02),
            feet,
        },
        low,
        lean,
        flap,
    );
    if runs && left > 0.5 {
        let n = (s.b * 4.0).floor();
        fx.dust((at.0 - 0.5 * facing, at.1), 1.0, s.b * 4.0 - n, s.seed + n.abs() as u64);
    }
    // (its own two kicks: what comes of them later is no boot's)
    for b in s.blows.iter().filter(|b| b.slot <= 2 && !b.friendly) {
        let side = if b.slot == 0 { face } else { face2 };
        // the boot's print stays on the glass for a moment; the kick lifts the ball
        if b.landed() && !b.popped && !b.shielded {
            let up_ = bump(seg(b.age, 0.0, 0.34));
            fx.pose(
                b.ball,
                Pose {
                    off: (0.36 * side * up_, -0.5 * up_),
                    lift: up_,
                    roll: 40.0 * side * up_,
                    ..Pose::REST
                },
            );
        }
        fx.dust(b.at, 1.7, seg(b.age, 0.0, 0.45), s.seed + 50 + b.i as u64);
        let c = polar(b.rim, b.way + PI, 0.3);
        fx.blast(up(c, MID + 0.2), b.way, 2.6, 1.2, s.col, b.now / 0.3, 3);
    }
}

/// What lives in empty trousers: a moth flutters out as they look into themselves over `at`.
fn moth(fx: &mut Fx, s: &Strike, at: P) {
    let u = s.on(2.2, 3.7);
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let p = (
        at.0 + 0.5 * s.dir() + 1.1 * sin(TAU * 1.3 * u) + 1.5 * s.dir() * u,
        at.1 - 2.3 - 2.6 * u - 0.3 * sin(TAU * 4.0 * u),
    );
    let k = (0.95 * pop(seg(u, 0.0, 0.1)) * (1.0 - ei(seg(u, 0.85, 1.0)))).max(0.02);
    let open = 0.3 + 0.7 * sin(s.t * 34.0).abs();
    let mut t = Tool::new(Place::facing(up(p, MID + 2.2), 0.3 * sin(TAU * 2.0 * u)).scaled(k, k));
    for side in [-1.0, 1.0] {
        let w = |x: f64, y: f64| (side * x * open, y);
        t.slab(
            &smooth(
                &[w(0.02, 0.04), w(0.3, 0.44), w(0.66, 0.42), w(0.6, 0.06), w(0.02, 0.0)],
                3,
            ),
            hex(0xe9d9b4),
        );
        t.slab(
            &smooth(
                &[
                    w(0.02, 0.02),
                    w(0.46, 0.0),
                    w(0.46, -0.32),
                    w(0.2, -0.36),
                    w(0.02, -0.04),
                ],
                3,
            ),
            hex(0xc7ad7e),
        );
        t.dot(w(0.44, 0.28), 0.08 * k, hex(0x7d5f3c)).flat();
    }
    t.taper(&[(0.0, 0.2), (0.0, -0.28)], 0.1 * k, 0.07 * k, hex(0x6d5236));
    fx.tool(t);
}

/// A kick: `j` how far its leg is swung (0 far back, 1 stretched out in front at the height of a ball's middle), `back` how
/// far it is down again. The kicking foot comes first.
fn kick(j: f64, back: f64) -> Feet {
    let swing = ei(j);
    let reach = (
        (lerp(-1.0, 1.32, swing), lerp(0.75, 0.86, swing) - 0.5 * bump(swing)),
        lerp(-0.9, 0.75, swing),
    );
    let rest = AT_EASE[0];
    let d = eio(back);
    [
        (along(reach.0, rest.0, d), lerp(reach.1, rest.1, d)),
        ((lerp(0.0, -0.2, d), 0.0), 0.0),
    ]
}

/// What the boots leave: their steps over the page.
fn steps(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    let (a, _) = stance(s, first);
    let from = (s.me.0, s.me.1 + 2.55);
    let way = angle(from, a);
    let n = (dist(from, a) / 0.95) as i32;
    for i in 1..n {
        let side = if i % 2 == 0 { 0.24 } else { -0.24 };
        sole(
            fx,
            off(from, way, 0.95 * f64::from(i), side),
            way,
            0.95,
            0.75 * seg(s.b, 0.0, 0.3),
        );
    }
}

// ---- COMPANY FRONT: the whole row

/// How far a marcher gets in a beat (balls), and how big they are.
const PACE: f64 = 3.5;
const TALL: f64 = 0.8;
/// When they step off.
const STEP_OFF: f64 = -2.0;
/// How far from one to the next in the row, at the least.
const APART: f64 = 3.5;
/// How far before a ball the one who treads on it is on the blow: his boot comes down on its near edge, so that one sees
/// whom he treads on; then he walks right over it.
const TREADS: f64 = 0.95;

/// How far one of the row that treads on nobody is behind.
const LAGS: f64 = 1.5;
/// How far beside a ball one of them must stand to hide nothing of it, on its right and on its left (where his bell is
/// between them), and how far before it he hides it with his head.
const BROAD: (f64, f64) = (1.9, 2.6);
const HIGH_AS: f64 = 4.2;

/// The row: whether it comes down the page (else across it), and where each of them marches.
struct Row {
    down: bool,
    dir: f64,
    lanes: Vec<Lane>,
}

/// Where one of the row marches: which of the wave's blows is his, where he treads on somebody; his place in the row `q`;
/// where he is on his way when `b` is 0. One who would hide a ball that is trodden on before his own marches `aside` of
/// his place until that has happened, and steps in from the one beat to the other of `steps`.
struct Lane {
    own: Option<usize>,
    q: f64,
    on: f64,
    aside: f64,
    steps: (f64, f64),
}

impl Row {
    fn new(s: &Strike) -> Row {
        let rolls = rolls(s);
        let down = rolls.first().is_some_and(|b| sin(b.way) > 0.7);
        let dir = if down { 1.0 } else { s.dir() };
        // a blow's place in the row, and how far on it lies along the way they march
        let put = |p: P| if down { (p.0, p.1) } else { (p.1, dir * p.0) };
        let hits: Vec<(f64, f64)> = (rolls.iter())
            .map(|b| {
                let (q, on) = put(b.at);
                (q, on - PACE * 0.5 * b.slot as f64 - TREADS)
            })
            .collect();
        let (lo, hi) = if down {
            let (x, wide) = (s.to.0, s.page.0);
            if x > 0.5 * wide {
                (0.5 * wide + 1.2, wide - 0.9)
            } else {
                (0.9, 0.5 * wide - 1.2)
            }
        } else {
            (2.6, s.page.1 - 0.3)
        };
        // one goes right over each ball it hits, the others stand evenly between them
        let mut places: Vec<(f64, Option<usize>)> = hits.iter().enumerate().map(|(j, h)| (h.0, Some(j))).collect();
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut ends = vec![lo - APART];
        ends.extend(places.iter().map(|p| p.0));
        ends.push(hi + APART);
        for gap in ends.windows(2) {
            let n = ((gap[1] - gap[0]) / APART).floor().max(1.0);
            places.extend((1..n as i32).map(|i| (lerp(gap[0], gap[1], f64::from(i) / n), None)));
        }
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        let start = put(s.to).1;
        let beat = |j: usize| 0.5 * rolls[j].slot as f64;
        let lanes = places
            .into_iter()
            .map(|(q, own)| {
                if let Some(j) = own {
                    // his boot is on his ball on its eighth; does he stand before one that is trodden on earlier?
                    let on = hits[j].1;
                    let hidden = (0..j).rev().find(|&i| {
                        let past = on + PACE * beat(i) - (hits[i].1 + PACE * beat(i) + TREADS);
                        (q - hits[i].0).abs() < BROAD.1 && (-1.0..HIGH_AS).contains(&past)
                    });
                    let (aside, steps) = hidden.map_or((0.0, (0.0, 1.0)), |i| {
                        let off_ = q - hits[i].0;
                        let aside = if off_ >= 0.0 {
                            (BROAD.0 - off_).max(0.0)
                        } else {
                            -BROAD.1 - off_
                        };
                        (aside, (beat(i) + 0.1, beat(j) - 0.04))
                    });
                    return Lane {
                        own,
                        q,
                        on,
                        aside,
                        steps,
                    };
                }
                // the row bends between those; who treads on nobody hangs back a little, so that one sees the ball past him
                let (mut sum, mut all) = (0.0, 0.0);
                let near = hits.iter().map(|h| (h.0 - q).abs()).fold(APART, f64::min);
                for &(at, on) in &hits {
                    let k = 1.0 / ((at - q) * (at - q) + 0.02);
                    (sum, all) = (sum + k * on, all + k);
                }
                let on = if all > 0.0 {
                    sum / all - LAGS * near / APART
                } else {
                    start
                };
                Lane {
                    own,
                    q,
                    on,
                    aside: 0.0,
                    steps: (0.0, 1.0),
                }
            })
            .collect();
        Row { down, dir, lanes }
    }

    /// The ground under the one in the lane `i` at the beat `b`.
    fn at(&self, i: usize, b: f64) -> P {
        let lane = &self.lanes[i];
        let on = lane.on + PACE * b.max(STEP_OFF);
        let q = lane.q + lane.aside * (1.0 - eio(seg(b, lane.steps.0, lane.steps.1)));
        if self.down { (q, on) } else { (self.dir * on, q) }
    }

    /// Which way they march.
    fn way(&self) -> f64 {
        if self.down {
            PI / 2.0
        } else if self.dir > 0.0 {
            0.0
        } else {
            PI
        }
    }
}

/// One of the row: a note in the band's red coat, a sousaphone round it. It stands on the middle of `place`; `bob`
/// how far it is lifted by its step, `sunk` how far its shako has slipped down (none: it has lost it).
fn marcher(fx: &mut Fx, place: Place, walk: Walk, bob: f64, sunk: Option<f64>, sway: f64) {
    let Walk { dir, k, feet } = walk;
    let mut t = Tool::new(place.scaled(k, k));
    let hip = (0.0, HIPS - 0.12 + bob);
    let p = |x: f64, y: f64| (dir * x, hip.1 + y);
    let put = |i: usize| (dir * feet[i].0.0, ANKLE + feet[i].0.1);
    leg(&mut t, (hip.0 - 0.1 * dir, hip.1), put(1), feet[1].1, dir, k, true);
    leg(&mut t, (hip.0 + 0.1 * dir, hip.1), put(0), feet[0].1, dir, k, false);
    // the coil goes round behind it, over the shoulder
    let coil = |a0: f64, a1: f64| -> Vec<P> {
        (0..=8)
            .map(|i| {
                let a = lerp(a0, a1, f64::from(i) / 8.0);
                let (x, y) = (1.02 * cos(a), 0.66 * sin(a));
                p(0.02 + x * 0.88 + y * 0.35, 0.74 - x * 0.42 + y * 0.8)
            })
            .collect()
    };
    t.taper(&coil(0.1, PI - 0.1), 0.19 * k, 0.19 * k, mix(BRASS, INK, 0.18))
        .metal();
    t.slab(
        &[
            p(-0.5, -0.2),
            p(-0.58, 1.02),
            p(-0.3, 1.26),
            p(0.34, 1.26),
            p(0.58, 1.0),
            p(0.5, -0.2),
        ],
        RED,
    );
    t.slab(&[p(-0.52, 0.94), p(-0.36, 1.12), p(0.52, 0.02), p(0.48, -0.18)], CLOTH)
        .flat();
    t.slab(
        &[p(-0.52, -0.24), p(-0.52, -0.02), p(0.52, -0.02), p(0.52, -0.24)],
        CLOTH,
    );
    // the pipe up its back; its head is a note's, under the shako
    t.taper(
        &smooth(&[p(-0.8, 0.9), p(-1.0, 1.9), p(-0.5, 2.6), p(0.5, 2.7)], 3),
        0.19 * k,
        0.26 * k,
        BRASS,
    )
    .metal();
    t.dot(p(0.0, 1.6), 0.46 * k, hex(0x201a2c));
    if let Some(sunk) = sunk {
        dress(&mut t, p(0.0, 1.8 - 0.5 * sunk), 0.7 * k, dir * 0.7, sway);
    }
    t.taper(&coil(PI - 0.2, TAU + 0.2), 0.22 * k, 0.22 * k, BRASS).metal();
    // the bell over it all, turned to where they go
    let mouth = p(1.36, 2.66);
    t.slab(
        &[
            p(0.62, 2.92),
            p(1.08, 3.12),
            p(1.36, 3.78),
            p(1.36, 1.54),
            p(1.08, 2.18),
            p(0.62, 2.42),
        ],
        CLOTH,
    );
    t.oval(mouth, 0.5, 1.14, CLOTH);
    t.oval((mouth.0 + 0.05 * dir, mouth.1), 0.36, 0.88, hex(0xc7d0e6))
        .flat();
    t.oval((mouth.0 + 0.08 * dir, mouth.1), 0.2, 0.5, hex(0x34202c)).flat();
    fx.tool(t);
}

fn company_front(fx: &mut Fx, s: &Strike) {
    stars(fx, s, 1.1);
    let row = Row::new(s);
    let count = row.lanes.len();
    let steps = 2.0 * (s.b - STEP_OFF);
    // the drum major is who leads: it shakes with every step
    let since = (s.b * 2.0 - (s.b * 2.0).floor()) * 0.5 * s.beat;
    if s.b < 3.0 {
        fx.pose(
            s.who,
            Pose {
                off: (0.0, -0.2 * bump(seg(since, 0.0, 0.2))),
                ..Pose::REST
            },
        );
    }
    for i in 0..count {
        // they fall in, one after another
        let from = -4.0 + 1.1 * i as f64 / count as f64;
        let u = s.on(from, from + 0.3);
        if u <= 0.0 {
            continue;
        }
        let ground = row.at(i, s.b);
        let drop = 1.0 - ei(u);
        let still = s.b < STEP_OFF;
        let feet = if s.b < -2.75 {
            AT_EASE
        } else if still {
            // knees up, and hold it
            let k = pop(s.on(-2.75, -2.5));
            [((0.34 * k, 1.05 * k), -0.3 * k), AT_EASE[1]]
        } else {
            gait(steps, 1.5, 0.95)
        };
        let landed = fade(s.since(from + 0.3), 0.2);
        let f = steps - steps.floor();
        let bob = if still { -0.3 * landed } else { 0.16 * bump(f) - 0.05 };
        let seen = fx.seen((ground.0, ground.1 - 1.0), 2.6);
        if !seen {
            continue;
        }
        let over = s.blows.iter().any(|b| dist((b.at.0, b.at.1), ground) < 2.2);
        let h = if over || row.lanes[i].q > 0.0 && s.b > -1.0 {
            MID + 0.3
        } else {
            LOW
        };
        let h = h + 0.02 * i as f64 + 5.0 * drop;
        let sway = 0.5 * sin(s.b * TAU + 0.6 * i as f64);
        marcher(
            fx,
            Place::facing(up((ground.0, ground.1 + 0.35 - 7.0 * drop), h), 0.0),
            Walk {
                dir: row.dir,
                k: TALL,
                feet,
            },
            bob,
            Some(0.0),
            sway,
        );
        fx.dust(
            (ground.0, ground.1 + 0.4),
            1.0,
            seg(s.since(from + 0.3), 0.0, 0.4),
            s.seed + i as u64,
        );
        if !still {
            let heel = polar(ground, row.way(), 0.4);
            fx.dust(
                (heel.0, heel.1 + 0.4),
                0.8,
                f * 1.5,
                s.seed + 20 + i as u64 + steps.floor() as u64,
            );
        }
    }
    for b in (rolls(s).into_iter()).filter(|b| b.landed() && !b.popped && !b.shielded) {
        // flat under the boot, until the boot is gone; then it springs up again
        let flat = lerp(0.45, 1.0, seg(b.age, 0.0, 0.12)) * (1.0 - eo(seg(b.age, 0.36, 0.48)));
        let boing = ring(b.age - 0.42, 3.4, 0.7);
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, 0.45 * flat - 0.4 * boing.max(0.0)),
                squash: -0.6 * flat + 0.3 * boing,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        fx.dust(b.at, 1.9, seg(b.age, 0.0, 0.5), s.seed + 60 + b.i as u64);
    }
    straggler(fx, s, &row);
}

/// The small one: late, its shako over its eyes, two steps for each of theirs. It trips over the first ball they have
/// trodden on and falls flat on it, brass and all; the ball springs up again and throws it after the others, head over
/// heels and right into its shako.
fn straggler(fx: &mut Fx, s: &Strike, row: &Row) {
    // its foot catches, it lies there on the beat, it is thrown, it lands
    const TRIPS: f64 = 1.75;
    const FLOP: f64 = 2.0;
    const UP: f64 = 2.75;
    const LANDS: f64 = 3.2;
    /// How far before the ball its foot catches, and how far it is thrown.
    const SHORT: f64 = 1.2;
    const THROWN: f64 = 4.2;
    const K: f64 = 0.6;
    let first = rolls(s).first().copied();
    let lane = row.lanes.iter().position(|lane| lane.own == Some(0)).unwrap_or(0);
    let b = s.b;
    let way = row.way();
    // the ball it falls on lies there, on the way of the first of the row
    let ball = polar(row.at(lane, 0.0), way, TREADS);
    let on = -SHORT
        + if b < TRIPS {
            PACE * (b - TRIPS)
        } else if b < LANDS {
            THROWN * seg(b, UP, LANDS)
        } else {
            THROWN + 2.0 * PACE * (b - LANDS)
        };
    // how far it lies: over its own feet slowly and then all at once, and up again as it is thrown
    let lies = if b < UP {
        ei(seg(b, TRIPS, FLOP))
    } else {
        1.0 - seg(b, UP, LANDS)
    };
    let mut ground = polar(ball, way, on);
    if row.down {
        // (it falls to the side it looks to: its belly on the ball all the same)
        ground = (ground.0 - 1.4 * lies, ground.1 + SHORT * lies);
    }
    if b < -2.6 || !fx.seen(ground, 4.0) {
        return;
    }
    if let Some(hit) = first.filter(|b| !b.popped && !b.shielded) {
        // the ball: flat again under it, and up
        let flat = seg(b, FLOP - 0.04, FLOP + 0.06) * (1.0 - seg(b, UP, UP + 0.08));
        let boing = ring(s.since(UP), 3.4, 0.7);
        fx.pose(
            hit.ball,
            Pose {
                off: (0.0, 0.3 * flat - 0.35 * boing.max(0.0)),
                squash: -0.42 * flat + 0.28 * boing,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let steps = b * 4.0;
    let (roll, high, feet, bob, sunk) = if !(TRIPS..LANDS).contains(&b) {
        (
            0.0,
            0.0,
            gait(steps, 1.7, 0.8),
            0.14 * bump(steps - steps.floor()),
            Some(1.0),
        )
    } else if b < UP {
        // there it lies and kicks
        let kicks = sin(s.since(FLOP) * 24.0) * fade(s.since(FLOP), 0.4) * seg(b, FLOP, FLOP + 0.1);
        let bounce = 0.08 * ring(s.since(FLOP), 5.0, 0.2);
        let feet = [
            ((0.3 + 0.35 * kicks, 0.5 * lies), -0.7 * lies),
            ((-0.3 - 0.35 * kicks, 0.2 * lies), -0.5 * lies),
        ];
        let hat = if b < FLOP { Some(1.0) } else { None };
        (1.5 * lies - bounce, 0.0, feet, 0.0, hat)
    } else {
        // head over heels
        let u = seg(b, UP, LANDS);
        let feet = [((0.5, 0.35), -0.4), ((-0.4, 0.2), 0.5)];
        (lerp(1.5, TAU, u), 3.2 * bump(u), feet, 0.0, None)
    };
    marcher(
        fx,
        Place::facing(up((ground.0, ground.1 + 0.6 - high), MID + 0.7), row.dir * roll),
        Walk {
            dir: row.dir,
            k: K,
            feet,
        },
        bob,
        sunk,
        sin(s.t * 20.0),
    );
    if (FLOP..LANDS).contains(&b) {
        // its shako rolls on, and waits where it will come down
        let gone = eo(seg(b, FLOP, FLOP + 0.7));
        let at = lerp(1.9, THROWN - SHORT, gone);
        shako(
            fx,
            up(off(ball, way, at, 0.35 - 0.9 * bump(seg(b, FLOP, FLOP + 0.35))), 0.9),
            row.dir * TAU * gone,
            0.42,
            0.3,
        );
    }
    let dust = [(FLOP, 0.6, 1.7), (LANDS, THROWN - SHORT, 1.1)];
    for (i, (at, on, r)) in dust.into_iter().enumerate() {
        fx.dust(
            polar(ball, way, on),
            r,
            seg(s.since(at), 0.0, 0.4),
            s.seed + 90 + i as u64,
        );
    }
    if !(TRIPS..LANDS).contains(&b) {
        fx.dust(
            (ground.0 - 0.4 * cos(way), ground.1 + 0.7),
            0.7,
            steps - steps.floor(),
            s.seed + 95 + steps.abs() as u64,
        );
    }
}

/// What the row leaves: its steps in ranks over the half it marched on.
fn trodden(fx: &mut Fx, s: &Strike) {
    let row = Row::new(s);
    let way = row.way();
    for i in 0..row.lanes.len() {
        for n in 0..5 {
            // each boot comes down on an eighth
            let b = 0.5 * f64::from(n);
            let a = seg(s.b, b, b + 0.1);
            let side = if n % 2 == 0 { 0.2 } else { -0.2 };
            let at = off(row.at(i, b), way, 0.45, side);
            sole(fx, (at.0, at.1 + 0.4), way, 1.05, 0.8 * a);
        }
    }
}
