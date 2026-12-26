//! OPHICLEIDE's show ([`Show`]): its four attacks as Bar Fight's page draws them. As in its Boxing it is the most famous
//! snake in the world, one actor in all four: a brass tube of a snake with round keys for spots and emerald eyes, its own
//! glass ball the rattle on its tail. It is sly, and it is never to blame.
//!
//! - Ordinary, Whiplash (wave, plain hit): its own ball jerks it back and cracks it like a whip, head first into the enemy.
//!   Three ends by count: its jaws come apart, it bolts the enemy whole, a bulge as big as a ball goes down its neck, does
//!   not agree with it, and comes up again; the vet's cone comes down its neck, and now it bites and bites and does not
//!   reach; it jumps out of its own skin, which hangs over the enemy like a nightcap, and stands there in its shorts.
//!   It is thrown over the top or under it, where no other ball lies, in the middle row this way once and that way once.
//! - LV2, FORBIDDEN FRUIT (FREEZE): a tree shoots up beside the enemy, and a snake hangs out of it with an apple. The
//!   enemy bites; it gets dark; the snake drops the apple at its feet and points with its tongue: that one did it. The
//!   bolt comes, the garden withers, and a fig leaf comes down on what the enemy is ashamed of: it stays under it for as
//!   long as it is frozen.
//! - LV3, SNAKE (TRAP): the old game on the old telephone. It slides in under the enemy, whose glass is the food; the snake
//!   crawls in over its edge, turns into squares and bites. It goes on running, round the enemy: into its own tail.
//! - LOW, BAD HAIR DAY (EVERY BALL): Medusa at the beauty parlour, asleep, her hair in curlers, cucumber on her eyes. The
//!   snake borrows the slices one by one, puts them on its own eyes, and she wakes: whoever she looks at is stone. Then it
//!   holds up the mirror. The camera keeps her in the picture (`page/camera/acts.rs`).

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wants, Wear, Worn, grow, hex, luma,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(whiplash).hit(Hit { dust: 0.6, ..Hit::FULL }),
    lv2: Act::new(forbidden_fruit)
        .marks(garden_was)
        .hit(Hit { dust: 0.5, ..Hit::FULL }),
    lv3: Act::new(snake).marks(burnt_in).hit(Hit { dust: 0.3, ..Hit::FULL }),
    // (Medusa sits between the shooter and all it strikes, wakes, and sees herself in the mirror)
    low: Act::new(bad_hair_day)
        .marks(parlour_was)
        .hit(Hit {
            dust: 0.3,
            light: 0.55,
            ..Hit::FULL
        })
        .camera(Wants::Shooter((4.4, 0.0), 2.9), -4.0, 3.4),
    wears: Some(wears),
};

/// What an attack leaves on a ball: the leaf of shame; the game that goes on round it.
fn wears(fx: &mut Fx, w: &Worn) {
    match w.what {
        Wear::Frozen => ashamed(fx, w),
        Wear::Left => runs_on(fx, w),
        _ => {}
    }
}

/// Its old brass, the bands across its back; its keys and the rings they sit in.
const HIDE: Col = hex(0xd9a92c);
const BAND: Col = hex(0x8f6a16);
const KEY: Col = hex(0xffe98f);
const KEY_RING: Col = hex(0x6b4a0e);
/// Its eyes, their bright side; its mouth, its throat, its tongue and its fangs.
const EMERALD: Col = hex(0x2fd884);
const EMERALD_HI: Col = hex(0xb6ffd2);
const MOUTH: Col = hex(0xd8325a);
const THROAT: Col = hex(0x5a1030);
const TONGUE: Col = hex(0xf2304a);
const FANG: Col = hex(0xfffbee);

// ---- the snake

/// How thick it is at its neck and at its tail.
const THICK: f64 = 0.43;
const THIN: f64 = 0.27;
/// How big its head is, and how far before the end of its neck the tip of its nose is.
const HEAD: f64 = 1.16;
const NOSE: f64 = 1.98 * HEAD;
/// From one key to the next along its back, and where the first one sits behind its head.
const KEYS: f64 = 1.02;
const FIRST: f64 = 0.62;

/// What its face does.
#[derive(Clone, Copy)]
struct Face {
    /// How far its jaws are open, 0 to 1.
    open: f64,
    /// How far its lids are up: 1 wide open, 0.5 sly, 0 shut.
    lid: f64,
    /// Where its pupil is: 1 ahead, -1 behind it.
    look: f64,
    /// Its brow: 1 furious, 0 none, -1 frightened.
    brow: f64,
    /// How big its eye is (1 as it is, 1.35 with fright).
    eye: f64,
    /// How far its tongue is out.
    tongue: f64,
    /// Its pupil runs round and round: where it is, in turns.
    daze: Option<f64>,
    /// What colour its skin has turned, and how far (sick, ashamed, without its brass).
    hue: (Col, f64),
}

impl Face {
    /// Its skin and the bands on it, as they are now.
    fn skin(&self) -> (Col, Col) {
        let (col, k) = self.hue;
        (mix(HIDE, col, k), mix(BAND, mix(col, INK, 0.35), k))
    }
}

/// It looks at you.
const CALM: Face = Face {
    open: 0.0,
    lid: 0.82,
    look: 0.35,
    brow: 0.0,
    eye: 1.0,
    tongue: 0.0,
    daze: None,
    hue: (HIDE, 0.0),
};
/// It is about to bite you.
const MEAN: Face = Face {
    open: 0.12,
    lid: 0.9,
    look: 0.5,
    brow: 1.0,
    eye: 1.0,
    tongue: 1.0,
    daze: None,
    hue: (HIDE, 0.0),
};
/// It had no idea.
const SCARED: Face = Face {
    open: 0.55,
    lid: 1.0,
    look: 0.4,
    brow: -1.0,
    eye: 1.38,
    tongue: 0.0,
    daze: None,
    hue: (HIDE, 0.0),
};

/// `p` turned by `a` about `c` (y up, so a positive one turns it up).
fn about(c: P, p: P, a: f64) -> P {
    let (x, y) = (p.0 - c.0, p.1 - c.1);
    (c.0 + x * cos(a) - y * sin(a), c.1 + x * sin(a) + y * cos(a))
}

/// An ellipse's points round `c`, those above `cut` of its height left out (1 keeps all of it).
fn under(c: P, rx: f64, ry: f64, cut: f64) -> Vec<P> {
    (0..24)
        .map(|i| {
            let a = f64::from(i) * TAU / 24.0;
            (c.0 + rx * cos(a), c.1 + ry * sin(a).min(cut))
        })
        .collect()
}

/// An eye on `t` round `c`, `r` big: emerald with a slit, its lid down to `lid`, its pupil moved by `look`.
fn eye(t: &mut Tool, c: P, r: f64, f: &Face, tall: f64) {
    let (rx, ry) = (r * 0.94, r * tall);
    let (hide, band) = f.skin();
    t.oval(c, rx + 0.075, ry + 0.075, INK).flat();
    if f.lid < 0.12 {
        // shut: a lid with its lashes' line
        t.oval(c, rx, ry, hide).flat();
        t.taper(
            &[
                (c.0 - rx, c.1 - 0.1 * ry),
                (c.0, c.1 - 0.5 * ry),
                (c.0 + rx, c.1 - 0.1 * ry),
            ],
            0.05,
            0.05,
            INK,
        )
        .flat();
        return;
    }
    t.oval(c, rx, ry, EMERALD).flat();
    t.slab(&under((c.0, c.1 - 0.0), 0.86 * rx, 0.9 * ry, -0.15), EMERALD_HI)
        .flat();
    if let Some(turn) = f.daze {
        // it sees stars: a small pupil that runs round and round
        t.oval(c, rx, ry, EMERALD_HI).flat();
        let p = polar(c, TAU * turn, 0.45 * r);
        t.dot(p, 0.36 * r, INK).flat();
        return;
    }
    let at = (c.0 + 0.36 * rx * f.look, c.1);
    let slit = if f.brow < -0.3 {
        (0.2 * r, 0.34 * r)
    } else {
        (0.24 * r, 0.8 * ry)
    };
    t.oval(at, slit.0, slit.1, INK).flat();
    t.dot((c.0 - 0.32 * rx, c.1 + 0.4 * ry), 0.24 * r, WHITE).flat();
    if f.lid < 0.95 {
        // the lid comes down over it
        let y = lerp(-1.0, 1.0, f.lid);
        let mut lid: Vec<P> = (0..=12)
            .map(|i| {
                let a = lerp(0.0, PI, f64::from(i) / 12.0);
                (c.0 + (rx + 0.03) * cos(a), c.1 + ((ry + 0.03) * sin(a)).max(y * ry))
            })
            .collect();
        lid.push((c.0 - rx, c.1 + y * ry));
        t.slab(&lid, mix(hide, band, 0.35)).flat();
        t.taper(
            &[(c.0 - rx - 0.05, c.1 + y * ry), (c.0 + rx + 0.05, c.1 + y * ry)],
            0.05,
            0.05,
            INK,
        )
        .flat();
    }
}

/// Its head seen from the side on `t`: the end of its neck at the page's middle, looking along x.
fn profile(t: &mut Tool, f: &Face) {
    jaw(t, f);
    skull(t, f);
}

/// Where its jaws hang in its head, and the points of a part of it, turned up by `a` round there.
fn hinged(pts: &[P], a: f64) -> Vec<P> {
    (pts.iter().map(|&p| about((0.42, -0.12), p, a)))
        .map(|(x, y)| (x * HEAD, y * HEAD))
        .collect()
}

/// How far its two jaws are turned up.
fn gape(f: &Face) -> (f64, f64) {
    (0.42 * f.open, -0.72 * f.open)
}

/// What of its head lies under a thing between its jaws: the inside of its mouth, its tongue, its lower jaw.
fn jaw(t: &mut Tool, f: &Face) {
    let k = HEAD;
    let (upper, lower) = gape(f);
    let (hide, band) = f.skin();
    let on = |x: f64, y: f64, a: f64| hinged(&[(x, y)], a)[0];
    let part = hinged;
    // the eye on its other side looks over its brow
    t.dot(on(1.2, 0.66, upper), 0.2 * k * f.eye, INK).flat();
    t.dot(on(1.2, 0.68, upper), 0.13 * k * f.eye, EMERALD).flat();
    if f.open > 0.06 {
        t.slab(
            &[
                on(0.4, -0.05, 0.0),
                on(1.72, -0.02, upper),
                on(1.62, -0.16, 0.5 * (upper + lower)),
                on(1.66, -0.18, lower),
                on(0.42, -0.3, lower),
            ],
            MOUTH,
        )
        .flat();
        t.slab(
            &[
                on(0.4, -0.05, 0.0),
                on(1.12, -0.05, upper),
                on(1.02, -0.16, 0.5 * (upper + lower)),
                on(1.1, -0.2, lower),
                on(0.42, -0.3, lower),
            ],
            THROAT,
        )
        .flat();
    }
    // its tongue: a red fork
    if f.tongue > 0.02 {
        let a = 0.5 * (upper + lower);
        let long = f.tongue;
        let root = on(1.3, -0.14, a);
        let fork = on(1.9 + 0.42 * long, -0.12, a);
        t.taper(&[root, fork], 0.075, 0.065, TONGUE).flat();
        for up_ in [0.17, -0.17] {
            t.taper(&[fork, on(2.0 + 0.72 * long, -0.12 + up_, a)], 0.065, 0.045, TONGUE)
                .flat();
        }
    }
    // the lower jaw, its fang
    let jaw = [
        (0.1, -0.12),
        (0.9, -0.14),
        (1.45, -0.1),
        (1.84, -0.04),
        (1.9, -0.17),
        (1.66, -0.35),
        (1.15, -0.5),
        (0.55, -0.56),
        (0.02, -0.48),
        (-0.2, -0.3),
    ];
    t.slab(&part(&jaw, lower), mix(hide, band, 0.45));
    if f.open > 0.2 {
        t.slab(&part(&[(1.5, -0.12), (1.72, -0.07), (1.64, 0.2)], lower), FANG)
            .flat();
    }
}

/// What of it lies over that: its fangs, its skull, its eye.
fn skull(t: &mut Tool, f: &Face) {
    let k = HEAD;
    let (upper, _) = gape(f);
    let (hide, _) = f.skin();
    let on = |x: f64, y: f64, a: f64| hinged(&[(x, y)], a)[0];
    let part = hinged;
    // the upper fangs hang over it, also when it holds its mouth shut
    let long = lerp(0.3, 0.66, seg(f.open, 0.0, 0.5));
    t.slab(&part(&[(1.42, -0.02), (1.74, 0.0), (1.63, -long)], upper), FANG);
    if f.open > 0.2 {
        t.slab(
            &part(&[(1.06, -0.04), (1.28, -0.04), (1.18, -0.72 * long)], upper),
            FANG,
        );
    }
    let skull = [
        (-0.2, 0.36),
        (0.12, 0.56),
        (0.5, 0.72),
        (0.95, 0.76),
        (1.36, 0.6),
        (1.74, 0.4),
        (1.98, 0.2),
        (2.02, 0.03),
        (1.9, -0.07),
        (1.4, -0.08),
        (0.9, -0.12),
        (0.45, -0.2),
        (0.0, -0.34),
        (-0.2, -0.3),
    ];
    t.slab(&part(&skull, upper), hide);
    // the light along its brow and its cheek's key
    t.slab(
        &part(&[(0.2, 0.52), (0.55, 0.64), (0.62, 0.52), (0.3, 0.42)], upper),
        mix(hide, WHITE, 0.45),
    )
    .flat();
    let (ring_, key) = if f.hue.1 > 0.9 {
        (hide, mix(hide, LIPS, 0.55))
    } else {
        (KEY_RING, KEY)
    };
    t.dot(on(0.42, 0.02, upper), 0.24 * k, ring_).flat();
    t.dot(on(0.42, 0.02, upper), 0.175 * k, key).flat();
    t.dot(on(1.84, 0.2, upper), 0.055 * k, INK).flat();
    let c = on(1.0, 0.34, upper);
    eye(t, c, 0.31 * k * f.eye, f, 1.08);
    if f.brow > 0.3 {
        let b = f.brow;
        t.slab(
            &part(
                &[
                    (0.62, 0.86),
                    (1.42, 0.62 - 0.12 * b),
                    (1.42, 0.44 - 0.12 * b),
                    (0.62, 0.7),
                ],
                upper,
            ),
            INK,
        )
        .flat();
    } else if f.brow < -0.3 {
        t.taper(&[on(0.74, 0.86, upper), on(1.24, 1.06, upper)], 0.07, 0.07, INK)
            .flat();
    }
}

/// Its head as it looks at you, on `t`: its middle at the page's middle. Broad at the cheeks, a smile from one to the
/// other, two small fangs over its lip.
fn front(t: &mut Tool, f: &Face) {
    let k = HEAD;
    let at = |pts: &[P]| -> Vec<P> { pts.iter().map(|&(x, y)| (x * k, y * k)).collect() };
    let drop = 0.5 * f.open;
    if f.open > 0.06 {
        // its mouth open: the jaw below it
        t.slab(
            &at(&[
                (-0.74, -0.4),
                (0.74, -0.4),
                (0.5, -0.8 - drop),
                (0.0, -0.94 - drop),
                (-0.5, -0.8 - drop),
            ]),
            mix(HIDE, BAND, 0.45),
        );
        t.slab(
            &at(&[(-0.6, -0.4), (0.6, -0.4), (0.38, -0.68 - drop), (-0.38, -0.68 - drop)]),
            THROAT,
        )
        .flat();
    }
    t.slab(
        &at(&[
            (-0.3, 0.86),
            (0.3, 0.86),
            (0.62, 0.68),
            (0.84, 0.3),
            (1.02, -0.14),
            (0.92, -0.46),
            (0.5, -0.74),
            (0.0, -0.82),
            (-0.5, -0.74),
            (-0.92, -0.46),
            (-1.02, -0.14),
            (-0.84, 0.3),
            (-0.62, 0.68),
        ]),
        HIDE,
    );
    // the pattern on its brow, a key on each cheek
    t.slab(&at(&[(0.0, 0.8), (0.18, 0.56), (0.0, 0.2), (-0.18, 0.56)]), BAND)
        .flat();
    for x in [-1.0, 1.0] {
        t.dot((0.74 * k * x, -0.3 * k), 0.17 * k, KEY_RING).flat();
        t.dot((0.74 * k * x, -0.3 * k), 0.12 * k, KEY).flat();
        t.dot((0.1 * k * x, -0.24 * k), 0.05 * k, INK).flat();
    }
    if f.tongue > 0.02 {
        let y = -0.6 - 0.7 * f.tongue;
        t.taper(&at(&[(0.0, -0.54), (0.0, y)]), 0.075, 0.07, TONGUE).flat();
        for x in [-0.18, 0.18] {
            t.taper(&at(&[(0.0, y), (x, y - 0.26 * f.tongue)]), 0.065, 0.05, TONGUE)
                .flat();
        }
    }
    for x in [-0.27, 0.27] {
        t.slab(&at(&[(x - 0.08, -0.5), (x + 0.08, -0.5), (x, -0.74)]), FANG)
            .flat();
    }
    t.taper(
        &at(&[(-0.6, -0.3), (-0.34, -0.48), (0.0, -0.54), (0.34, -0.48), (0.6, -0.3)]),
        0.06,
        0.06,
        INK,
    )
    .flat();
    for x in [-1.0, 1.0] {
        let side = Face {
            look: f.look * x,
            daze: f.daze.map(|d| d * x),
            ..*f
        };
        let c = (0.44 * k * x, 0.2 * k);
        eye(t, c, 0.33 * k * f.eye, &side, 1.05);
        if f.brow > 0.3 {
            t.taper(&at(&[(0.8 * x, 0.76), (0.14 * x, 0.44)]), 0.08, 0.09, INK)
                .flat();
        } else if f.brow < -0.3 {
            t.taper(&at(&[(0.74 * x, 0.76), (0.26 * x, 0.96)]), 0.07, 0.07, INK)
                .flat();
        }
    }
}

/// Its body along `pts`, tail first, over the page at `h`: the tube, its bands and its keys, counted from the head's end
/// (`from` further on, for a stretch that is not the last). `lump`: how far behind its head a whole ball sits in it. `lit`
/// whitens the key a way from the head.
fn body(
    fx: &mut Fx,
    h: f64,
    pts: &[P],
    (thin, thick): (f64, f64),
    from: f64,
    lump: Option<f64>,
    lit: &dyn Fn(f64) -> f64,
) {
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    if pts.len() < 2 || long < 0.12 {
        return;
    }
    let k = 1.0 / grow(h);
    let mut t = Tool::new(Place::page(h));
    t.taper(pts, thin * k, thick * k, HIDE);
    // (how far `d` behind the head's end, where that is and which way the body runs there, and how thick it is)
    let at = |d: f64| {
        let u = 1.0 - (d - from) / long;
        let (p, a) = along_path(pts, u);
        (p, a, lerp(thin, thick, u.clamp(0.0, 1.0)))
    };
    if let Some(d) = lump {
        let (p, a, _) = at(d);
        let round: Vec<P> = (0..24)
            .map(|i| {
                let an = f64::from(i) * TAU / 24.0;
                let slim = 1.0 - 0.18 * cos(2.0 * an);
                off(p, a, 1.5 * cos(an) * k, 1.16 * slim * sin(an) * k)
            })
            .collect();
        t.slab(&round, HIDE);
        t.slab(
            &[
                off(p, a, 0.8, -0.5),
                off(p, a, 0.3, -0.78),
                off(p, a, -0.4, -0.76),
                off(p, a, 0.2, -0.56),
            ],
            mix(HIDE, WHITE, 0.5),
        )
        .flat();
    }
    let first = ((from - FIRST) / KEYS).ceil().max(0.0) as u32;
    let mut i = first;
    loop {
        let d = FIRST + KEYS * f64::from(i);
        if d > from + long + 0.6 {
            break;
        }
        // the band before the key
        let (a, b) = (d - 0.62, d - 0.4);
        if a > from + 0.05 && b < from + long - 0.05 {
            let (p, pa, pr) = at(b);
            let (q, qa, qr) = at(a);
            t.slab(
                &[
                    off(p, pa, 0.0, -0.93 * pr),
                    off(q, qa, 0.0, -0.93 * qr),
                    off(q, qa, 0.05, 0.0),
                    off(q, qa, 0.0, 0.93 * qr),
                    off(p, pa, 0.0, 0.93 * pr),
                    off(p, pa, 0.05, 0.0),
                ],
                BAND,
            )
            .flat();
        }
        if d > from + 0.1 && d < from + long - 0.12 {
            let (p, _, r) = at(d);
            let glow = lit(d).clamp(0.0, 1.0);
            let r = 0.62 * r * (1.0 + 0.3 * glow);
            t.dot(p, r * k, KEY_RING).flat();
            t.dot(p, 0.74 * r * k, mix(KEY, WHITE, glow)).flat();
        }
        i += 1;
    }
    fx.tool(t);
}

/// No key is lit.
fn dark(_: f64) -> f64 {
    0.0
}

/// How many steps a plain bow of its body is drawn in.
const STEPS: u32 = 10;

/// How many steps its body bends in.
const BENDS: usize = 40;

/// How its body lies: the angle each of its steps runs at, seen as if it looked to the right.
type Bend = [f64; BENDS];

/// Its body's points from `from` on, `long` balls of it, bent as `bend` says; `dir` -1 where it looks to the left.
fn laid(from: P, dir: f64, bend: &Bend, long: f64) -> Vec<P> {
    let step = long / BENDS as f64;
    let mut p = (0.0, 0.0);
    let mut out = Vec::with_capacity(BENDS + 1);
    out.push(from);
    for a in bend {
        p = (p.0 + step * cos(*a), p.1 + step * sin(*a));
        out.push((from.0 + dir * p.0, from.1 + p.1));
    }
    out
}

/// The shooter's turns so far, from 0: turns are two bars long and go to and fro.
fn turns_before(s: &Strike) -> u32 {
    (((s.t - s.now) / s.beat - 4.0) / 16.0).round().max(0.0) as u32
}

/// When the balls of a match's first turn land on their mats: it aims under the fight bill.
const LANDED: f64 = -0.15;

/// Whether its ball is still on its way from the bill to its mat.
fn not_there_yet(s: &Strike) -> bool {
    s.t - s.now < 4.5 * s.beat && s.b < LANDED
}

/// Its ball rattles: `k` strong.
fn rattle(fx: &mut Fx, s: &Strike, k: f64) {
    if k < 0.03 {
        return;
    }
    fx.pose(
        s.who,
        Pose {
            off: (0.09 * k * sin(s.t * 88.0), 0.03 * k * sin(s.t * 71.0)),
            roll: 9.0 * k * sin(s.t * 80.0),
            ..Pose::REST
        },
    );
    for (side, i) in [(0.0, 0), (PI, 1), (0.0, 2), (PI, 3)] {
        let r = 1.42 + 0.34 * f64::from(i / 2) + 0.05 * sin(s.t * 80.0);
        fx.arc3(up(s.me, MID + 0.4), r, side - 0.42, side + 0.42, 0.13, WHITE, 0.95 * k);
    }
}

// ---- Whiplash

/// The three ways it ends, by count.
#[derive(Clone, Copy, PartialEq)]
enum End {
    /// It bolts the enemy whole and cannot keep it down.
    Gulp,
    /// The cone from the vet, so that it cannot bite.
    Cone,
    /// It jumps out of its own skin.
    Skin,
}

/// Without its skin; what it wears under it; its hearts.
const PINK: Col = hex(0xff9dbb);
const PINK_HI: Col = hex(0xffd3df);
const HEART: Col = hex(0xe8263c);
/// Sick to its stomach, and what comes up with the enemy.
const SICK: Col = hex(0x8fc24a);
const SLIME: Col = hex(0xc9f07a);
/// The vet's cone: how far before its neck its wide end is, and how wide that is.
const CONE: P = (2.72, 1.72);

/// How its body lies at the hit, from its ball's rim along the shot's own way to where its neck ends, `stand` short of the
/// enemy's middle: as bends and their length, and which way it looks there.
struct Crack {
    from: P,
    bend: Bend,
    long: f64,
    neck: P,
    way: f64,
}

fn struck(shot: &Shot, to: P, dir: f64, stand: f64) -> Crack {
    let (touch, way) = shot.at(1.0);
    // nose first onto the glass, whatever way its line comes in; where something stopped the shot, there
    let (neck, way) = if dist(touch, to) < 1.7 {
        let way = turn(way, angle(touch, to), 0.75);
        (polar(to, way, -stand), way)
    } else {
        (polar(touch, way, 1.02 - stand), way)
    };
    let short = stand - 1.02;
    let (u0, u1) = (0.94 / shot.len.max(1.0), 1.0 - short / shot.len.max(short + 1.0));
    let end = shot.at(u1).0;
    let pts: Vec<P> = (0..=BENDS)
        .map(|i| {
            let u = i as f64 / BENDS as f64;
            let p = shot.at(lerp(u0, u1, u)).0;
            (p.0 + (neck.0 - end.0) * u * u, p.1 + (neck.1 - end.1) * u * u)
        })
        .collect();
    let mut bend = [0.0; BENDS];
    for (i, b) in bend.iter_mut().enumerate() {
        let (p, q) = (pts[i], pts[i + 1]);
        *b = angle((p.0 * dir, p.1), (q.0 * dir, q.1));
    }
    Crack {
        from: pts[0],
        bend,
        long: pts.windows(2).map(|w| dist(w[0], w[1])).sum(),
        neck,
        way,
    }
}

/// What it is after the hit: how far it has drawn back along its own line, its face, how big its head is, and how far
/// behind it what it has bolted sits.
struct After {
    away: f64,
    face: Face,
    big: f64,
    lump: Option<f64>,
}

/// When what it has bolted comes up again.
const UP: f64 = 1.5;

/// It has the enemy between its jaws: shut, gulp, down it goes; it does not agree with it; and out it comes again.
fn gulps(s: &Strike, meal: bool, hard: bool) -> After {
    let b = s.b;
    let shut = eo(seg(b, 0.26, 0.42));
    let mut face = Face {
        open: 1.32 * (1.0 - shut),
        brow: 1.0 - shut,
        look: 0.6,
        lid: lerp(1.0, 0.45, seg(b, 0.45, 0.6)),
        ..CALM
    };
    if hard {
        // on a dome its teeth ring
        face = Face {
            open: 0.95 + 0.1 * sin(s.t * 70.0) * fade(s.age, 0.8),
            ..SCARED
        };
        return After {
            away: 1.3 * eo(seg(b, 0.6, 1.2)),
            face,
            big: 1.32,
            lump: None,
        };
    }
    if !meal {
        // nothing but shards left of it: it chews, and licks its lips
        face.open = (1.32 * (1.0 - shut)).max(0.34 * sin(TAU * b).abs() * seg(b, 0.45, 0.6) * (1.0 - seg(b, 2.0, 2.1)));
        face.tongue = bump(seg(b, 2.1, 2.7));
        face.lid = lerp(1.0, 0.5, shut);
        return After {
            away: 0.9 * eo(seg(b, 0.45, 0.9)),
            face,
            big: lerp(1.32, 1.12, shut),
            lump: None,
        };
    }
    // down to here, there it sits, and back it comes
    let down = eio(seg(b, 0.45, 0.92));
    let back = ei(seg(b, UP - 0.32, UP));
    let lump = (b > 0.36 && b < UP).then(|| lerp(lerp(-0.9, 2.9, down), -0.9, back));
    let ill = seg(b, 0.95, 1.15);
    let out = seg(b, UP - 0.03, UP + 0.06);
    if ill > 0.0 {
        face = Face {
            lid: 1.0,
            eye: 1.0 + 0.4 * ill,
            brow: -ill,
            look: -0.5 + 1.0 * back,
            open: 1.25 * out * (1.0 - 0.75 * seg(b, UP + 0.25, UP + 0.6)),
            tongue: seg(b, UP + 0.1, UP + 0.4) * (1.0 - seg(b, 2.6, 2.9)),
            hue: (SICK, 0.6 * ill * (1.0 - seg(b, 2.3, 3.0))),
            ..CALM
        };
    }
    let trembles = 0.06 * sin(s.t * 62.0) * seg(b, 1.0, 1.15) * (1.0 - out);
    After {
        away: 1.55 * eo(seg(b, 0.42, 0.75)) - 0.5 * bump(seg(b, UP - 0.12, UP + 0.25)) + trembles,
        face,
        big: 1.32 - 0.14 * shut + 0.12 * bump(seg(b, UP - 0.15, UP + 0.3)),
        lump,
    }
}

/// It wants to bite again; the cone does not reach.
fn coned(s: &Strike) -> After {
    let b = s.b;
    let nip = |at: f64| bump(seg(b, at - 0.2, at + 0.16));
    let bites = nip(1.0) + nip(1.5) + nip(2.0);
    let sad = seg(b, 2.2, 2.4);
    let face = if b < 0.5 {
        Face {
            daze: Some(s.now * 1.6),
            lid: 1.0,
            open: 0.2,
            ..CALM
        }
    } else {
        Face {
            open: 0.9 * bites * (1.0 - seg(b, 2.05, 2.15)),
            lid: lerp(1.0, 0.4, sad),
            brow: lerp(1.0, 0.0, sad),
            look: lerp(0.8, -0.2, sad),
            tongue: 0.9 * seg(b, 1.62, 1.8) * (1.0 - seg(b, 1.9, 2.0)),
            ..CALM
        }
    };
    After {
        away: 3.1 * eo(seg(b, 0.1, 0.45)) - 0.8 * bites,
        face,
        big: 1.0,
        lump: None,
    }
}

/// It has nothing on but its shorts.
fn bared(s: &Strike) -> After {
    let b = s.b;
    let shame = seg(b, 1.05, 1.5);
    After {
        away: 3.3 * eo(seg(b, 0.12, 0.6)) + 0.05 * sin(s.t * 50.0) * seg(b, 1.0, 1.4),
        face: Face {
            lid: 1.0,
            look: lerp(0.8, -0.9, eio(seg(b, 0.7, 0.95))) + 1.4 * eio(seg(b, 1.5, 1.7)),
            brow: -1.0,
            eye: 1.4,
            open: 0.5 * fade(s.age, 0.5) + 0.22 * shame,
            hue: (mix(PINK, HEART, 0.45 * shame), 1.0),
            ..CALM
        },
        big: 1.0,
        lump: None,
    }
}

/// Its ball jerks it back, twice, and cracks it like a whip, head first into the enemy. How it ends goes by count.
fn whiplash(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = s.dir();
    let end = [End::Gulp, End::Cone, End::Skin][s.nth % 3];
    let prey = s.blows.iter().find(|b| b.slot == 0);
    let stand = if end == End::Gulp { 2.0 } else { 1.02 + NOSE };
    let Crack {
        from,
        bend: lies,
        long,
        neck,
        way,
    } = struck(shot, s.to, dir, stand);
    let bare = not_there_yet(s);
    let before = turns_before(s).min(4);
    // how it lies as it threatens: a short S toward the enemy
    let aim = lies[0].clamp(-0.6, 0.6);
    let ready: Bend = std::array::from_fn(|i| {
        let u = i as f64 / BENDS as f64;
        lerp(aim, 0.0, u) + 0.95 * sin(TAU * u + 0.5)
    });
    // and thrown back over its ball, all the way round behind it: over the top or under it, where no other ball lies, and
    // in the middle this way once and that way once
    let over = match s.me.1 {
        y if y < 6.5 => 1.0,
        y if y > 11.0 => -1.0,
        _ if before.is_multiple_of(2) => -1.0,
        _ => 1.0,
    };
    let back: Bend = std::array::from_fn(|i| {
        let u = i as f64 / BENDS as f64;
        over * (1.25 + 3.5 * u) + 0.1 * sin(s.t * 50.0) * u
    });
    let b = s.b;
    let out = pop(seg(b, -4.0, -3.6));
    // two jerks: half the way back, all of it
    let jerk = 0.45 * eo(seg(b, -3.0, -2.7)) + 0.55 * eo(seg(b, -2.0, -1.65));
    let lash = seg(b, -0.8, 0.0);
    let bend: Bend = std::array::from_fn(|i| {
        let u = i as f64 / BENDS as f64;
        // the crack runs along it from its ball to its head
        let run = eio(seg(1.55 * ei(lash.sqrt()) - 0.55 * u, 0.0, 1.0));
        let threat = lerp(ready[i], back[i], jerk);
        lerp(threat, lies[i], if b >= 0.0 { 1.0 } else { run })
    });
    let far = lerp(3.0 * out, 5.1, jerk);
    let far = lerp(far, long, if b >= 0.0 { 1.0 } else { ei(lash) });
    let start = lerp(0.0, 1.0, if b >= 0.0 { 1.0 } else { seg(lash, 0.0, 0.3) });
    let rim = if bare { 0.1 } else { 0.94 };
    let root = along(
        polar(s.me, if dir > 0.0 { bend[0] } else { PI - bend[0] }, rim),
        from,
        start,
    );
    let mut pts = laid(root, dir, &bend, far);
    // its nose is flat at the hit and springs back; the line's end is where that leaves its neck
    let age = s.age.max(0.0);
    let flat = match age {
        _ if b < 0.0 || end == End::Gulp => 0.0,
        age if age < 0.02 => 1.0,
        age => fade(age, 0.3) + 0.35 * ring(age, 5.0, 0.6),
    };
    let last = pts[pts.len() - 1];
    let hold = if b >= 0.0 { 1.0 } else { seg(lash, 0.6, 1.0) };
    let tip = polar(neck, way, 0.5 * NOSE * flat);
    let steps = (pts.len() - 1) as f64;
    for (i, p) in pts.iter_mut().enumerate() {
        let u = i as f64 / steps;
        *p = (
            p.0 + (tip.0 - last.0) * u * u * hold,
            p.1 + (tip.1 - last.1) * u * u * hold,
        );
    }
    let mut face = MEAN;
    let mut big = 1.0;
    if b < -3.0 {
        face.tongue = bump(2.0 * seg(b, -3.9, -3.3)).max(bump(seg(b, -3.4, -3.05)));
    } else if b < 0.0 && end == End::Gulp {
        // hungry: with every jerk its jaws come further apart
        face.tongue = 0.0;
        face.open = 0.12 + 0.4 * eo(seg(b, -3.0, -2.8)) + 0.35 * eo(seg(b, -2.0, -1.8)) + 0.45 * eo(seg(b, -1.0, -0.6));
        big = 1.0 + 0.32 * seg(b, -1.0, -0.4);
    } else if b < 0.0 {
        face = SCARED;
        face.open = 0.35 + 0.3 * jerk;
        face.tongue = seg(lash, 0.2, 0.6);
    }
    if !bare {
        rattle(fx, s, fade(s.since(-4.0), 0.55));
    }
    if b < 0.0 {
        // the ball is the hand that holds the whip
        let pull = 0.5 * fade(s.since(-3.0), 0.5) + 0.62 * fade(s.since(-2.0), 0.6) + 0.35 * seg(b, -2.0, -0.9);
        let throw = eo(seg(lash, 0.0, 0.5));
        fx.pose(
            s.who,
            Pose {
                off: (dir * (0.75 * throw - pull * (1.0 - throw)), 0.0),
                squash: 0.16 * pull,
                way: 0.0,
                ..Pose::REST
            },
        );
    }
    let meal = prey.filter(|p| !p.popped && !p.shielded);
    let mut lump = None;
    // after it, it goes home
    let home = eio(s.on(2.4, 3.65));
    if b >= 0.0 {
        let after = match end {
            End::Gulp => gulps(s, meal.is_some(), prey.is_some_and(|p| p.shielded)),
            End::Cone => coned(s),
            End::Skin => bared(s),
        };
        let left = (long - after.away) * (1.0 - home);
        pts = pts_short(&pts, left / long);
        (face, big, lump) = (after.face, after.big, after.lump);
    }
    let (head, a) = along_path(&pts, 1.0);
    let a = if b < 0.0 {
        turn(a, way, seg(lash, 0.55, 1.0))
    } else {
        // (what wants to bite again looks at whom)
        let eager = if end == End::Cone { eo(seg(b, 0.1, 0.5)) } else { 0.0 };
        turn(turn(way, angle(head, s.to), eager), a, home)
    };
    // the skin comes off it from its ball to its head
    let peeled = if end == End::Skin { seg(b, -0.6, -0.08) } else { 0.0 };
    if peeled > 0.0 {
        naked(fx, &pts_short(&pts, peeled), peeled >= 1.0);
    }
    if peeled < 1.0 {
        let rest: Vec<P> = (0..=20)
            .map(|i| along_path(&pts, lerp(peeled, 1.0, f64::from(i) / 20.0)).0)
            .collect();
        let thin = lerp(THIN, THICK, peeled);
        body(fx, MID + 0.7, &rest, (thin, THICK), 0.0, lump, &dark);
    }
    // (its crown stays on the same side from the crack on, however steep it lies)
    let crown = if b < -0.5 || (cos(a) >= 0.0) == (dir > 0.0) {
        1.0
    } else {
        -1.0
    };
    let place =
        |h: f64| Place::along(up(head, MID + h), a).scaled(big * (1.0 - 0.5 * flat), big * crown * (1.0 + 0.4 * flat));
    if end == End::Cone && b > 0.02 {
        // it comes down its neck from behind and sits
        let on = ei(seg(b, 0.02, 0.5));
        let total: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
        let (p, pa) = along_path(&pts, 1.0 - 7.0 * (1.0 - on) / total.max(7.1));
        let pa = turn(pa, a, on);
        let k = 1.0 + 0.16 * ring(s.since(0.5), 4.0, 0.4);
        let seat = Place::along(up(p, MID + 0.9), pa).scaled(1.0, k);
        cone(fx, seat, true);
        let mut t = Tool::new(place(1.0));
        profile(&mut t, &face);
        fx.tool(t);
        cone(fx, seat, false);
        for at in [1.0, 1.5, 2.0] {
            let age = s.since(at);
            if (0.0..0.4).contains(&age) {
                let rim = polar(p, pa, CONE.0);
                fx.arc3(
                    up(rim, MID + 1.4),
                    0.5 + 2.4 * age,
                    pa - 0.7,
                    pa + 0.7,
                    0.13,
                    WHITE,
                    fade(age, 0.3),
                );
                if let Some(ball) = meal {
                    let shove = 0.2 * fade(age, 0.3);
                    fx.pose(
                        ball.ball,
                        Pose {
                            off: polar((0.0, 0.0), way, shove),
                            squash: -0.8 * shove,
                            way,
                            ..Pose::REST
                        },
                    );
                }
            }
        }
        return;
    }
    if end == End::Gulp && b < 0.3 {
        // the enemy lies between its jaws: one under it, one over it
        let mut under = Tool::new(place(-0.2));
        jaw(&mut under, &face);
        fx.tool(under);
        let mut over = Tool::new(place(0.9));
        skull(&mut over, &face);
        fx.tool(over);
    } else {
        let mut t = Tool::new(place(1.0));
        profile(&mut t, &face);
        fx.tool(t);
    }
    if end == End::Skin && b >= 0.0 {
        let Some(p) = prey else { return };
        old_skin(fx, s, p.at, p.popped);
    }
    if let (End::Gulp, Some(ball)) = (end, meal) {
        swallowed(fx, s, ball.ball, ball.at, polar(head, a, 1.5), way);
    }
}

/// The enemy goes down its neck, and comes up again: it lands on its own mat with slime on its head.
fn swallowed(fx: &mut Fx, s: &Strike, ball: usize, at: P, mouth: P, way: f64) {
    let b = s.b;
    if b < 0.24 {
        return;
    }
    let from = (mouth.0 - at.0, mouth.1 - at.1);
    if b < UP {
        let u = seg(b, 0.24, 0.42);
        fx.pose(
            ball,
            Pose {
                off: polar((0.0, 0.0), way, -0.9 * u),
                size: if u < 1.0 { 1.0 - 0.45 * u } else { 0.0 },
                ..Pose::REST
            },
        );
        return;
    }
    let u = seg(b, UP, UP + 0.24);
    let land = s.since(UP + 0.24);
    fx.pose(
        ball,
        Pose {
            off: (from.0 * (1.0 - u), from.1 * (1.0 - u)),
            lift: 1.6 * bump(u),
            size: lerp(0.6, 1.0, u),
            squash: -0.26 * ring(land, 3.0, 0.5),
            way: PI / 2.0,
            roll: 360.0 * (1.0 - u),
            ..Pose::REST
        },
    );
    fx.splash(up(mouth, MID + 1.0), Some(way), s.since(UP), 0.5, 7, 7.0, SLIME, s.seed);
    if land >= 0.0 {
        fx.splash(up(at, MID + 0.6), None, land, 0.45, 8, 4.5, SLIME, s.seed + 3);
        // it runs down over it
        let run = seg(land, 0.0, 1.0);
        let k = 1.0 - seg(b, 3.0, 3.4);
        let mut t = Tool::new(Place::facing(up(at, MID + 0.5), 0.0).scaled(k, k));
        t.slab(
            &[
                (-0.9, 0.5),
                (-0.55, 0.92),
                (0.0, 1.1),
                (0.55, 0.92),
                (0.9, 0.5),
                (0.5, 0.42),
                (0.1, 0.55),
                (-0.4, 0.4),
            ],
            SLIME,
        );
        for (x, y, r) in [(-0.62, -0.1, 0.17), (-0.12, -0.75, 0.2), (0.6, -0.4, 0.16)] {
            t.taper(&[(x, 0.55), (x, lerp(0.4, y, run))], 0.13, r, SLIME);
        }
        t.oval((-0.3, 0.78), 0.2, 0.09, WHITE).flat();
        if k > 0.03 {
            fx.tool(t);
        }
    }
}

/// The cone from the vet at `seat`: its far wall (behind the head) or its near one.
fn cone(fx: &mut Fx, seat: Place, far: bool) {
    let (x, r) = CONE;
    let wall = [(-0.35, 0.56), (x, r), (x, -r), (-0.35, -0.56)];
    let mut t = Tool::new(seat);
    if far {
        t.slab(&wall, hex(0xd3e4f4));
        t.oval((x, 0.0), 0.36, r, hex(0xb9d2ea)).flat();
    } else {
        // what one sees through, its rim, its strap with a red cross's colours but no cross
        t.slab(&wall, WHITE).glass(0.38);
        for side in [-1.0, 1.0] {
            t.taper(&[(-0.35, 0.56 * side), (x, r * side)], 0.1, 0.12, WHITE);
        }
        let rim: Vec<P> = (0..=12)
            .map(|i| {
                let an = lerp(PI / 2.0, 1.5 * PI, f64::from(i) / 12.0);
                (x + 0.36 * cos(an), r * sin(an))
            })
            .collect();
        t.taper(&rim, 0.12, 0.12, WHITE);
        t.bar(-0.62, -0.66, -0.2, 0.66, hex(0x5fa8e6));
    }
    fx.tool(t);
}

/// Its body without its skin along `pts`, tail first, and its shorts, once all of it is out.
fn naked(fx: &mut Fx, pts: &[P], all: bool) {
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    if long < 0.12 {
        return;
    }
    let k = 1.0 / grow(MID + 0.7);
    let mut t = Tool::new(Place::page(MID + 0.7));
    t.taper(pts, 0.8 * THIN * k, 0.92 * THICK * k, PINK);
    let mut d = 0.7;
    while d < long - 0.3 {
        // the rings of its belly
        let (p, a) = along_path(pts, 1.0 - d / long);
        let r = 0.6 * lerp(THICK, THIN, d / long);
        t.taper(&[off(p, a, 0.0, -r), off(p, a, 0.0, r)], 0.05 * k, 0.05 * k, PINK_HI)
            .flat();
        d += 0.42;
    }
    fx.tool(t);
    if !all || long < 3.4 {
        return;
    }
    let (p, a) = along_path(pts, 1.0 - 2.1 / long);
    let mut t = Tool::new(Place::along(up(p, MID + 0.8), a));
    let linen = hex(0xfdfcff);
    t.slab(
        &[
            (0.85, 0.6),
            (0.85, -0.6),
            (-0.75, -0.95),
            (-0.95, -0.1),
            (-0.5, 0.0),
            (-0.95, 0.1),
            (-0.75, 0.95),
        ],
        linen,
    );
    t.bar(0.72, -0.64, 0.98, 0.64, HEART);
    for c in [(0.3, 0.27), (-0.1, -0.42), (-0.44, 0.52)] {
        heart(&mut t, c, 0.27);
    }
    fx.tool(t);
}

/// A heart on `t` round `c`, `r` big.
fn heart(t: &mut Tool, c: P, r: f64) {
    for x in [-0.46, 0.46] {
        t.dot((c.0 + x * r, c.1 + 0.3 * r), 0.56 * r, HEART).flat();
    }
    t.slab(
        &[
            (c.0 - 0.98 * r, c.1 + 0.16 * r),
            (c.0 + 0.98 * r, c.1 + 0.16 * r),
            (c.0, c.1 - r),
        ],
        HEART,
    )
    .flat();
}

/// What it has jumped out of: its skin, empty, hangs over the enemy like a nightcap (over the bare mat: like a sock).
fn old_skin(fx: &mut Fx, s: &Strike, at: P, gone: bool) {
    let (b, dir) = (s.b, s.dir());
    let on = eo(seg(b, 0.02, 0.4));
    if on <= 0.0 {
        return;
    }
    let slips = ei(seg(b, 2.9, 3.6));
    let k = lerp(0.6, 1.0, on) * (1.0 - slips);
    if k < 0.03 {
        return;
    }
    let sway = 0.35 * ring(s.since(0.4), 1.6, 1.4);
    let c = (
        at.0 + 1.4 * dir * slips,
        at.1 + if gone { 0.7 } else { 0.0 } + 0.8 * slips,
    );
    let seat = Place::facing(up(c, MID + 1.1), 0.0).scaled(-dir * k, k);
    let hang: Vec<P> = (0..=12)
        .map(|i| {
            let u = f64::from(i) / 12.0;
            let an = lerp(0.35 * PI, 1.36 * PI, u) + sway * u;
            (-0.95 + 0.95 * cos(an) - 0.25 * u, 0.86 + 0.8 * sin(an) - 0.95 * u * u)
        })
        .collect();
    let mut t = Tool::new(seat);
    t.taper(&hang, 0.52, 0.34, HIDE);
    if !gone {
        t.slab(
            &[
                (-1.0, 0.2),
                (-0.86, 0.66),
                (-0.5, 1.06),
                (0.0, 1.22),
                (0.5, 1.06),
                (0.86, 0.66),
                (1.0, 0.2),
                (0.72, 0.36),
                (0.4, 0.2),
                (0.05, 0.4),
                (-0.34, 0.2),
                (-0.7, 0.38),
            ],
            HIDE,
        );
        t.slab(&[(-0.62, 0.72), (0.62, 0.72), (0.5, 0.92), (-0.5, 0.92)], BAND)
            .flat();
    }
    for i in [3, 6, 9] {
        let p = hang[i];
        t.dot(p, 0.27, KEY_RING).flat();
        t.dot(p, 0.19, KEY).flat();
    }
    fx.tool(t);
    // its face, with nobody in it
    let end = hang[hang.len() - 1];
    let p = seat.point(end);
    let limp = Face {
        open: 0.3,
        lid: 0.0,
        tongue: 1.0,
        ..CALM
    };
    let falls = 0.5 * PI + dir * (0.8 * sway - 0.25);
    let mut t = Tool::new(Place::along(up(p, MID + 1.15), falls).scaled(0.62 * k, 0.62 * k));
    profile(&mut t, &limp);
    fx.tool(t);
}

/// The first `u` of the line `pts`.
fn pts_short(pts: &[P], u: f64) -> Vec<P> {
    let n = pts.len().max(2) as u32;
    (0..n)
        .map(|i| along_path(pts, u * f64::from(i) / f64::from(n - 1)).0)
        .collect()
}

// ---- FORBIDDEN FRUIT

/// Its apple, the apple's flesh; the tree's leaves in three tones, brown as they wither; its trunk.
const APPLE: Col = hex(0xe0262f);
const FLESH: Col = hex(0xfff2cf);
const LEAF: Col = hex(0x43a03a);
const LEAF_HI: Col = hex(0x86d24c);
const LEAF_LO: Col = hex(0x1f6b34);
const DEAD: Col = hex(0xa0692c);
const BARK: Col = hex(0x9a6238);
const BARK_LO: Col = hex(0x5e371f);
/// The grass it stands in; the cloud; the bolt.
const GRASS: Col = hex(0x79bf4a);
const GRASS_LO: Col = hex(0x3f8a3a);
const CLOUD: Col = hex(0x5d5b86);
const CLOUD_HI: Col = hex(0x9b99c4);
const BOLT: Col = hex(0xffd42e);
/// The fig leaf.
const FIG: Col = hex(0x55b93f);
const FIG_HI: Col = hex(0x94e061);
const FIG_VEIN: Col = hex(0xe2f7ac);

/// Where the foot of the tree stands from the enemy, toward the shooter, and how high its crown's middle is over that.
const TREE: P = (3.75, 3.0);
const CROWN: f64 = 4.1;

/// The apple on `t` round `c`, `r` big, `bites` taken out of it on the side `to` it (1 the right), black by `burnt`.
fn apple(t: &mut Tool, c: P, r: f64, bites: f64, to: f64, burnt: f64) {
    let char = |c: Col| mix(c, hex(0x2c2630), 0.88 * burnt);
    let red = char(APPLE);
    t.taper(
        &[(c.0, c.1 + 0.7 * r), (c.0 + 0.14 * r, c.1 + 1.35 * r)],
        0.13 * r,
        0.1 * r,
        BARK_LO,
    )
    .flat();
    t.slab(
        &[
            (c.0 + 0.12 * r, c.1 + 1.02 * r),
            (c.0 + 0.55 * r, c.1 + 1.45 * r),
            (c.0 + 1.1 * r, c.1 + 1.4 * r),
            (c.0 + 0.75 * r, c.1 + 1.02 * r),
        ],
        char(LEAF_HI),
    );
    t.oval((c.0 - 0.34 * r, c.1), 0.72 * r, 0.92 * r, red);
    t.oval((c.0 + 0.34 * r, c.1), 0.72 * r, 0.92 * r, red);
    t.oval((c.0, c.1 - 0.06 * r), 0.8 * r, 0.8 * r, red).flat();
    t.oval((c.0 - 0.5 * r, c.1 + 0.36 * r), 0.2 * r, 0.28 * r, char(hex(0xffb0a0)))
        .flat();
    if bites > 0.05 {
        for (x, y, k) in [(0.98, 0.42, 0.42), (0.86, -0.02, 0.5), (0.98, -0.44, 0.4)] {
            t.dot((c.0 + to * x * r, c.1 + y * r), k * r * bites, char(FLESH))
                .flat();
        }
        for (x, y) in [(0.52, 0.3), (0.4, -0.1), (0.54, -0.42)] {
            t.dot((c.0 + to * x * r, c.1 + y * r), 0.12 * r * bites, char(hex(0xe8c98a)))
                .flat();
        }
    }
}

/// The fig leaf on `t`, its stalk up, `k` big.
fn fig(t: &mut Tool, k: f64) {
    const HALF: [P; 13] = [
        (0.07, 0.6),
        (0.24, 0.74),
        (0.54, 0.86),
        (0.84, 0.74),
        (0.88, 0.44),
        (0.64, 0.24),
        (0.94, 0.14),
        (1.08, -0.1),
        (0.94, -0.38),
        (0.62, -0.42),
        (0.42, -0.32),
        (0.42, -0.66),
        (0.22, -0.96),
    ];
    let mut pts: Vec<P> = HALF.iter().map(|p| (p.0 * k, p.1 * k)).collect();
    pts.push((0.0, -1.06 * k));
    pts.extend(HALF.iter().rev().map(|p| (-p.0 * k, p.1 * k)));
    t.taper(&[(0.0, 0.5 * k), (0.03 * k, 1.05 * k)], 0.09 * k, 0.07 * k, LEAF_LO)
        .flat();
    t.slab(&pts, FIG);
    for x in [-1.0, 1.0] {
        t.oval((-0.5 * k * x, 0.55 * k), 0.2 * k, 0.16 * k, FIG_HI).flat();
    }
    t.oval((0.0, -0.45 * k), 0.17 * k, 0.32 * k, FIG_HI).flat();
    for tip in [(0.62, 0.62), (-0.62, 0.62), (0.8, -0.1), (-0.8, -0.1), (0.0, -0.86)] {
        t.taper(&[(0.0, 0.42 * k), (tip.0 * k, tip.1 * k)], 0.05 * k, 0.03 * k, FIG_VEIN)
            .flat();
    }
}

/// The tree, its foot at the page point `foot`: `k` of its size, `dead` of its leaves brown, `bare` of them gone. What
/// stands behind the snake is drawn first (`front` false), its crown after it.
fn tree(fx: &mut Fx, s: &Strike, foot: P, k: f64, dead: f64, bare: f64, front: bool) {
    if k < 0.04 {
        return;
    }
    let sway = 0.03 * sin(s.t * 3.0) + 0.09 * ring(s.since(-3.5), 2.0, 0.8);
    let place = Place::facing(up(foot, MID + 0.3), 0.0).scaled(1.0 * k, k * lerp(1.0, 1.06, k));
    if !front {
        let mut t = Tool::new(place);
        t.slab(
            &[
                (-1.0, -0.25),
                (-0.5, 0.35),
                (-0.42, 1.4),
                (-0.5 + sway, 3.2),
                (0.5 + sway, 3.2),
                (0.42, 1.4),
                (0.52, 0.35),
                (0.95, -0.2),
                (0.45, -0.1),
                (0.12, -0.35),
                (-0.4, -0.1),
            ],
            BARK,
        );
        t.taper(&[(-0.14, 0.2), (-0.1, 1.2)], 0.06, 0.04, BARK_LO).flat();
        t.taper(&[(0.2, 0.9), (0.16, 2.0)], 0.05, 0.04, BARK_LO).flat();
        fx.tool(t);
        return;
    }
    let tone = |c: Col| mix(c, DEAD, dead);
    let left = 1.0 - 0.85 * bare;
    let mut t = Tool::new(Place {
        at: up(foot, MID + 1.3),
        ..place
    });
    let c = (2.0 * sway, CROWN);
    let lobes = [
        (-1.55, -0.55, 1.12, LEAF_LO),
        (1.6, -0.5, 1.14, LEAF_LO),
        (0.0, -0.75, 1.2, LEAF_LO),
        (-1.2, 0.6, 1.14, LEAF),
        (1.2, 0.65, 1.16, LEAF),
        (0.0, 1.15, 1.22, LEAF),
        (0.05, 0.12, 1.3, LEAF),
    ];
    for (x, y, r, col) in lobes {
        t.dot((c.0 + x, c.1 + y), r * left, tone(col));
    }
    for (x, y, r) in [
        (-1.45, 0.95, 0.42),
        (0.9, 1.05, 0.44),
        (-0.2, 1.65, 0.5),
        (-0.35, 0.45, 0.5),
    ] {
        t.dot((c.0 + x, c.1 + y), r * left, tone(LEAF_HI)).flat();
    }
    if dead < 0.5 {
        for (x, y) in [(-1.75, -0.35), (-0.75, -0.85), (1.55, 0.15), (0.35, 0.85), (-0.9, 1.25)] {
            t.dot((c.0 + x, c.1 + y), 0.24, APPLE);
        }
    }
    fx.tool(t);
}

/// The cloud round `c`, `k` of its size.
fn cloud(fx: &mut Fx, c: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(c, 5.0), 0.0).scaled(k, k));
    for (x, y, r) in [
        (-2.5, -0.25, 0.85),
        (2.5, -0.25, 0.85),
        (-1.2, -0.45, 0.95),
        (1.2, -0.45, 0.95),
        (0.0, -0.4, 1.0),
        (-1.55, 0.35, 1.05),
        (1.6, 0.35, 1.0),
        (0.0, 0.7, 1.3),
    ] {
        t.dot((x, y), r, CLOUD);
    }
    for (x, y, r) in [
        (-1.8, 0.7, 0.45),
        (1.35, 0.72, 0.45),
        (-0.3, 1.2, 0.6),
        (-2.7, 0.0, 0.32),
        (2.4, 0.05, 0.3),
    ] {
        t.dot((x, y), r, CLOUD_HI).flat();
    }
    fx.tool(t);
}

/// The bolt of every picture book from `p` down to `q`, `k` wide.
fn zigzag(fx: &mut Fx, p: P, q: P, k: f64) {
    const RIM: [P; 11] = [
        (0.0, 0.147),
        (0.162, 0.074),
        (0.162, 0.196),
        (0.518, 0.042),
        (0.518, 0.164),
        (1.0, 0.0),
        (0.632, -0.01),
        (0.625, -0.122),
        (0.263, -0.01),
        (0.259, -0.069),
        (0.0, 0.042),
    ];
    let (long, way) = (dist(p, q), angle(p, q));
    let h = MID + 2.5;
    let mut t = Tool::new(Place::page(h));
    let shape = |w: f64, by: f64| -> Vec<P> {
        RIM.iter()
            .map(|&(on, side)| off(p, way, on * long, -long * (by + (side - by) * w) * k))
            .collect()
    };
    t.slab(&shape(1.0, 0.04), BOLT).flat();
    t.slab(&shape(0.46, 0.035), hex(0xfffdf0)).flat();
    fx.tool(t);
}

/// Where the enemy's bite is: the point of the apple before the enemy as it hangs lowest.
fn bait(c: P, dir: f64) -> P {
    (c.0 - 1.2 * dir, c.1 + 0.1)
}

/// The tree, the snake in it with the apple, the bite, the cloud, the bolt; and it was never there.
fn forbidden_fruit(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let c = s.aim.unwrap_or(s.to);
    let dir = s.dir();
    let foot = (c.0 - dir * TREE.0, c.1 + TREE.1);
    let b = s.b;
    let gone = eio(s.on(3.2, 4.2));
    // a garden
    let lawn = eo(s.on(-4.0, -3.2)) * (1.0 - gone);
    if lawn > 0.02 {
        let withered = s.on(0.4, 1.6);
        let mid = (c.0 - 1.6 * dir, c.1 + 1.6);
        let edge = |k: f64| -> Vec<P> {
            (0..36)
                .map(|i| {
                    let a = f64::from(i) * TAU / 36.0;
                    let r = lawn * k * (1.0 + if i % 2 == 0 { 0.035 } else { -0.02 });
                    (mid.0 + 4.7 * r * cos(a), mid.1 + 2.7 * r * sin(a))
                })
                .collect()
        };
        let (lo, hi) = (
            mix(GRASS_LO, hex(0x4b3a22), withered),
            mix(GRASS, hex(0x8a7040), withered),
        );
        let mut pen = fx.paper();
        pen.poly(&edge(1.0), lo, 1.0).poly(&edge(0.9), hi, 1.0);
        for i in 0..16u64 {
            let p = polar(mid, TAU * rnd(s.seed, i), lawn * (0.6 + 2.0 * rnd(s.seed + 1, i)));
            let p = (mid.0 + 1.6 * (p.0 - mid.0), p.1);
            let bloom = [hex(0xffffff), hex(0xffd0e4), hex(0xffe25a)][(i % 3) as usize];
            pen.disc(p, 0.12, mix(bloom, hi, withered), 1.0);
        }
    }
    // the dark comes with the bite, and goes with the cloud
    fx.dim(0.5 * eio(s.on(-1.0, -0.25)) * (1.0 - eio(s.on(0.8, 2.2))));
    let grown = pop(s.on(-3.85, -3.2)) * (1.0 - gone);
    let dead = s.on(0.1, 1.0);
    let bare = eio(s.on(0.6, 2.4));
    tree(fx, s, foot, grown, dead, bare, false);
    climbs(fx, s, foot, dir, grown);
    tree(fx, s, foot, grown, dead, bare, true);
    fruit(fx, s, c, dir, grown);
    // leaves shaken loose as it shoots up, and all of them as it dies
    let crown = (foot.0, foot.1 - CROWN);
    fx.scraps(up(crown, 3.0), s.since(-3.4), 1.1, 7, 4.0, LEAF_HI, s.seed + 5);
    fx.scraps(up(crown, 3.5), s.since(0.5), 1.6, 12, 4.6, DEAD, s.seed + 6);
    enemy_bites(fx, s, c, dir);
    // the cloud: first over the snake; that points; then over the enemy
    if b > -1.0 && b < 2.6 {
        let come = eo(s.on(-0.95, -0.55));
        let over = eio(s.on(-0.52, -0.12));
        let away = ei(s.on(1.0, 2.6));
        let x = lerp(foot.0 + 0.6 * dir, c.0 + 1.5 * dir, over);
        let at = (x, c.1 - 4.1 - 7.0 * (1.0 - come) - 8.0 * away);
        let kick = 0.25 * fade(s.since(0.0).max(0.0), 0.2);
        cloud(fx, (at.0, at.1 - kick), 1.0);
        if s.now >= -1e-9 && s.now < 0.42 {
            // (from the far side: over the ball the number stands)
            let from = (c.0 + 3.1 * dir, at.1 + 0.8);
            let to = (c.0 + 0.72 * dir, c.1 - 0.72);
            let thin = 1.0 - 0.75 * seg(s.now, 0.22, 0.42);
            zigzag(fx, from, to, 1.6 * thin * dir);
            fx.lit(up((c.0, c.1 - 1.0), 3.0), hex(0xfff0a0), 0.9 * fade(s.now, 0.42), 5.0);
        }
    }
    if s.age > 0.0 {
        fx.scorch((c.0, c.1 + 0.2), 2.3, 0.85 * eo(seg(s.age, 0.0, 0.1)), s.seed);
        for i in 0..5u64 {
            let u = seg(s.now, 0.12 + 0.13 * i as f64, 1.0 + 0.13 * i as f64);
            let p = (c.0 + 0.7 * (rnd(s.seed + 3, i) - 0.5), c.1 - 0.9 - 1.6 * u);
            fx.puff(up(p, MID + 1.0), 0.5, hex(0x6b6470), u, s.seed + 40 + i);
        }
    }
}

/// The snake: over the grass, round the trunk, out of the leaves with its apple; how it hangs there says what it thinks.
fn climbs(fx: &mut Fx, s: &Strike, foot: P, dir: f64, grown: f64) {
    if grown < 0.2 {
        return;
    }
    let come = eio(s.on(-3.9, -3.1)) * (1.0 - eio(s.on(3.0, 3.8)));
    let from = polar(s.me, angle(s.me, foot), 0.94);
    let hem = (foot.0 - 0.75 * dir, foot.1 - 0.25);
    let way = angle(from, hem);
    let far = dist(from, hem);
    let ground: Vec<P> = (0..=30)
        .map(|i| {
            let u = f64::from(i) / 30.0 * come;
            let side = 0.62 * sin(TAU * (0.35 * far * u / 2.0) - 5.0 * s.beat * s.b.min(0.0)) * bump(u.min(0.98));
            off(along(from, hem, u), way, 0.0, side)
        })
        .collect();
    body(fx, 0.9, &ground, (THIN, THICK), 2.2, None, &dark);
    if s.b < -3.15 || s.b > 3.4 {
        return;
    }
    for (i, y) in [0.75, 1.85].into_iter().enumerate() {
        let y = foot.1 - y;
        let round = curve(
            (foot.0 - 0.62 * dir, y + 0.12),
            (foot.0, y + 0.42),
            (foot.0 + 0.62 * dir, y - 0.42),
            STEPS,
        );
        body(
            fx,
            MID + 0.6 + 0.05 * i as f64,
            &round,
            (THICK, THICK),
            0.35,
            None,
            &dark,
        );
    }
}

/// Its neck out of the leaves, its head, the apple in its mouth: it swings it before the enemy; as it gets dark it looks
/// up, drops the bitten apple at the enemy's feet, draws back into its tree and points with its tongue: that one did it.
fn fruit(fx: &mut Fx, s: &Strike, c: P, dir: f64, grown: f64) {
    if s.b < -3.1 || s.b > 3.9 || grown < 0.3 {
        return;
    }
    let out = pop(s.on(-3.1, -2.6)) * (1.0 - eio(s.on(3.2, 3.8)));
    let root = (c.0 - 3.4 * dir, c.1 - 1.0);
    // it lowers the apple, lifts it, lowers it: on the eighths
    let sway = if s.b < -1.0 { sin(PI * (s.b + 0.5)) } else { 0.0 };
    let bitten = s.b >= -1.0;
    let hang = (c.0 - (3.0 - 0.35 * sway) * dir, c.1 - 1.75 - 0.3 * sway);
    let look_up = eo(s.on(-0.85, -0.65));
    let back = eio(s.on(-0.55, -0.3));
    let neck_end = along(hang, (hang.0 - 0.2 * dir, hang.1 - 0.4), look_up);
    let neck_end = along(neck_end, (c.0 - 3.5 * dir, c.1 - 1.5), back);
    let neck_end = along(root, neck_end, out);
    // its head hangs down at its prey; looks up; points
    let tilt = lerp(0.75, -0.55, look_up);
    let tilt = lerp(tilt, 0.3, back);
    let tilt = lerp(tilt, -0.1, eo(s.on(1.3, 1.7)));
    let bend = [
        root,
        (root.0 + 0.1 * dir, root.1 - 0.8),
        (neck_end.0 - 0.45 * dir, neck_end.1 - 0.6 + 0.3 * tilt.min(0.0)),
        neck_end,
    ];
    let neck = smooth(&bend, 8);
    body(fx, MID + 1.7, &neck, (THICK, THICK), 0.0, None, &dark);
    let way = if dir > 0.0 { tilt } else { PI - tilt };
    let face = if s.b < -1.0 {
        Face {
            lid: 0.52,
            look: 0.7,
            open: 0.16,
            ..CALM
        }
    } else if s.b < -0.5 {
        Face {
            lid: 1.0,
            look: 0.2,
            eye: 1.25,
            brow: -1.0,
            open: 0.1,
            ..CALM
        }
    } else if s.b < 1.3 {
        // its tongue points at the enemy, its eye looks at nobody
        let poke = 0.8 + 0.5 * sin(TAU * 2.0 * s.b);
        Face {
            lid: 0.9,
            look: -0.8,
            brow: -1.0,
            tongue: s.on(-0.35, -0.2) * poke,
            open: 0.05,
            ..CALM
        }
    } else {
        Face {
            lid: 0.42,
            look: 0.8,
            ..CALM
        }
    };
    let mut t = Tool::new(Place::along(up(neck_end, MID + 1.9), way));
    profile(&mut t, &face);
    fx.tool(t);
    // the apple, by its stalk between its teeth
    let mouth = off(neck_end, way, 1.62 * HEAD, 0.0);
    let drop = s.on(-0.6, -0.3);
    let at = along((mouth.0, mouth.1 + 0.62), evidence(c, dir), ei(drop));
    if s.b < 2.6 {
        let burnt = if s.b >= 0.0 { 1.0 } else { 0.0 };
        let swing = 0.3 * sway * dir - 1.4 * eo(drop);
        let mut t = Tool::new(Place::facing(up(at, lerp(MID + 2.0, 0.4, drop)), swing));
        let size = lerp(0.6, 0.52, drop) * (1.0 - eio(s.on(2.0, 2.6)));
        apple(&mut t, (0.0, 0.0), size, if bitten { 1.0 } else { 0.0 }, dir, burnt);
        fx.tool(t);
    }
    if !bitten {
        // it gleams
        for i in 0..3u64 {
            let u = (s.t * 1.7 + 0.33 * i as f64).fract();
            let p = polar(at, 2.1 * i as f64 + 0.6, 0.95);
            let r = 0.3 * bump(u);
            let w = 0.26 * r;
            let mut t = Tool::new(Place::facing(up(p, MID + 2.1), 0.0));
            t.slab(
                &[
                    (0.0, r),
                    (w, w),
                    (r, 0.0),
                    (w, -w),
                    (0.0, -r),
                    (-w, -w),
                    (-r, 0.0),
                    (-w, w),
                ],
                WHITE,
            )
            .flat();
            fx.tool(t);
        }
    }
}

/// Where the bitten apple lies when the light comes: at the feet of the one that bit it.
fn evidence(c: P, dir: f64) -> P {
    (c.0 - 1.1 * dir, c.1 + 1.0)
}

/// The enemy cannot help it: it leans to the apple, and bites.
fn enemy_bites(fx: &mut Fx, s: &Strike, c: P, dir: f64) {
    let Some(ball) = s
        .blows
        .first()
        .map(|b| b.ball)
        .or(s.foes.iter().find(|f| dist(f.at, c) < 0.6).map(|f| f.ball))
    else {
        return;
    };
    let to = bait(c, dir);
    let want = 0.16 * s.on(-2.6, -2.0) + 0.12 * s.on(-1.8, -1.3);
    let hop = if s.b < -1.0 {
        ei(s.on(-1.3, -1.0))
    } else {
        1.0 - eo(s.on(-1.0, -0.7))
    };
    if s.b < 0.0 {
        let k = (want * (1.0 - s.on(-0.9, -0.5))).max(0.62 * hop);
        let shy = seg(s.b, -0.5, -0.2) * 0.05 * sin(s.t * 60.0);
        fx.pose(
            ball,
            Pose {
                off: ((to.0 - c.0) * k + shy, (to.1 - c.1) * k),
                lift: 0.5 * hop,
                squash: 0.14 * hop,
                way: angle(c, to),
                ..Pose::REST
            },
        );
    }
    let at = off(to, 0.0, 0.0, 0.2);
    fx.splash(up(at, MID + 1.5), None, s.since(-1.0), 0.5, 8, 5.0, FLESH, s.seed + 9);
    if s.b >= -1.0 && s.b < -0.6 {
        let u = s.on(-1.0, -0.65);
        for i in 0..6u64 {
            let a = i as f64 * TAU / 6.0 + 0.3;
            fx.streaks(
                up(polar(at, a, 0.9 + 0.7 * u), MID + 2.0),
                a,
                0.5 * (1.0 - u) + 0.1,
                0.05,
                WHITE,
                1.0 - u,
            );
        }
    }
}

/// A leaf over what it is ashamed of: it rocks down out of the dead tree, stays, and goes as its turn is over.
fn ashamed(fx: &mut Fx, w: &Worn) {
    let c = w.at;
    let fall = eio(seg(w.b, 0.9, 2.6));
    let rest = (c.0, c.1 + 0.62);
    if w.b < 0.9 {
        return;
    }
    let gone = w.ended.map_or(0.0, |e| seg(e, 0.0, 0.7));
    if gone >= 1.0 {
        return;
    }
    let rock = sin(PI * 3.0 * fall) * (1.0 - fall);
    let mut at = (rest.0 + 1.9 * rock, rest.1 - 5.6 * (1.0 - fall));
    let pat = ring(w.age - 2.6 * w.beat, 4.0, 0.5);
    let mut roll = 0.6 * rock + 0.1 * sin(w.t * 7.0) * seg(w.b, 3.0, 3.4);
    let mut h = MID + 0.6 + 2.0 * (1.0 - fall);
    if gone > 0.0 {
        at = (
            at.0 + 3.0 * eo(gone) * if w.side == 0 { 1.0 } else { -1.0 },
            at.1 - 1.4 * bump(gone),
        );
        roll += 7.0 * gone;
        h += 2.0 * bump(gone);
    }
    // it blushes, and holds the leaf tight
    let shy = seg(w.b, 2.6, 3.2) * (1.0 - gone);
    if shy > 0.05 && w.ended.is_none() {
        fx.pose(
            w.ball,
            Pose {
                off: (0.035 * sin(w.t * 44.0) * shy, 0.0),
                ..Pose::REST
            },
        );
        let mut t = Tool::new(Place::facing(up(c, MID + 0.3), 0.0));
        for x in [-0.52, 0.52] {
            t.oval((x, 0.12), 0.25, 0.17, hex(0xff5c8a)).flat().glass(0.75 * shy);
        }
        fx.tool(t);
    }
    let k = 0.98 * (1.0 + 0.14 * pat) * (1.0 - 0.6 * ei(gone));
    let mut t = Tool::new(Place::facing(up(at, h), roll));
    fig(&mut t, k);
    fx.tool(t);
}

/// What stays of the garden: the burnt star, brown leaves, and an apple core.
fn garden_was(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let a = s.on(0.3, 1.0);
    if a <= 0.0 {
        return;
    }
    fx.scorch((c.0, c.1 + 0.2), 2.2, 0.7 * a, s.seed);
    let dir = s.dir();
    for i in 0..7u64 {
        let p = polar(
            (c.0 - 3.0 * dir, c.1 + 1.0),
            TAU * rnd(s.seed + 2, i),
            0.6 + 1.5 * rnd(s.seed + 4, i),
        );
        fx.paper().oval(
            p,
            0.24,
            0.12,
            3.0 * rnd(s.seed + 8, i),
            mix(DEAD, BARK_LO, 0.4 * rnd(s.seed, i)),
            0.9 * a,
        );
    }
}

// ---- SNAKE

/// The old phone: its shell, the frame round its screen, its screen lit and dark, what the screen draws in, its keys.
const SHELL: Col = hex(0x5b83c9);
const SHELL_HI: Col = hex(0x86aae6);
const FRAME: Col = hex(0x26304e);
const SCREEN: Col = hex(0xbcd553);
const SCREEN_LO: Col = hex(0xa6c144);
const SCREEN_OFF: Col = hex(0x59663a);
const PIXEL: Col = hex(0x35491a);
const RUBBER: Col = hex(0xe9edf6);

/// How many squares its screen has each way, a ball's radius each: the enemy is as big as two by two of them.
const SQUARES: i32 = 8;

/// The squares the snake goes over, from the edge it comes in at: once round the enemy, up to it on the one, and then
/// round it as close as it can get, to where it bites itself. As seen from the left; the first column is 0.
const ROUTE: [(i32, i32); 32] = [
    (0, 1),
    (1, 1),
    (2, 1),
    (3, 1),
    (4, 1),
    (5, 1),
    (6, 1),
    (6, 2),
    (6, 3),
    (6, 4),
    (6, 5),
    (6, 6),
    (5, 6),
    (4, 6),
    (3, 6),
    (2, 6),
    (1, 6),
    (1, 5),
    (1, 4),
    (2, 4),
    (2, 3),
    (2, 2),
    (3, 2),
    (4, 2),
    (5, 2),
    (5, 3),
    (5, 4),
    (5, 5),
    (4, 5),
    (3, 5),
    (2, 5),
    (2, 4),
];
/// Where on it the head stands as it bites the enemy, and the dots it eats on its way there.
const BITES: usize = 19;
const DOTS: [usize; 3] = [4, 10, 15];

/// The square `at` of the screen round the enemy at `c`.
fn square(c: P, dir: f64, (i, j): (i32, i32)) -> P {
    let half = f64::from(SQUARES - 1) / 2.0;
    (c.0 + dir * (f64::from(i) - half), c.1 + f64::from(j) - half)
}

/// A box with round corners from (`x0`, `y0`) to (`x1`, `y1`), its corners `r` round.
fn round_box(x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> Vec<P> {
    let corners = [
        (x1 - r, y1 - r, 0.0),
        (x0 + r, y1 - r, 1.0),
        (x0 + r, y0 + r, 2.0),
        (x1 - r, y0 + r, 3.0),
    ];
    corners
        .iter()
        .flat_map(|&(x, y, q)| {
            (0..=5).map(move |i| {
                let a = (q + f64::from(i) / 5.0) * PI / 2.0;
                (x + r * cos(a), y + r * sin(a))
            })
        })
        .collect()
}

/// Which step of its route the snake's head is on at the beat `b` of the turn: sixteenths, then twice as fast, a bite on
/// the one; from the next beat on round and round.
fn step_at(b: f64) -> usize {
    let n = if b < -2.0 {
        4.0 * (b + 3.0)
    } else if b < 0.0 {
        4.0 + 8.0 * (b + 2.0)
    } else if b < 1.0 {
        BITES as f64
    } else {
        BITES as f64 + 4.0 * (b - 1.0)
    };
    let most = if b < 1.0 { BITES } else { ROUTE.len() - 1 };
    ((n + 1e-6).floor().max(0.0) as usize).min(most)
}

/// How many squares long it is with its head on the step `n`.
fn length_at(n: usize) -> usize {
    5 + 2 * DOTS.iter().filter(|&&d| n >= d).count() + usize::from(n > BITES)
}

/// Which way it goes from the step `n`: 0 right, 1 down, 2 left, 3 up, on the screen.
fn heading(n: usize, dir: f64) -> usize {
    let m = n.min(ROUTE.len() - 2);
    let ((a, b), (c, d)) = (ROUTE[m], ROUTE[m + 1]);
    match (((c - a) as f64 * dir) as i32, d - b) {
        (1, _) => 0,
        (-1, _) => 2,
        (_, 1) => 1,
        _ => 3,
    }
}

/// The phone round the enemy at `c`, pushed `by` out of its place, its screen `lit`, the key for the way `press` down.
fn phone(fx: &mut Fx, c: P, by: P, lit: f64, press: Option<usize>) {
    let mut t = Tool::new(Place::facing(up((c.0 + by.0, c.1 + by.1), 0.45), 0.0));
    // its stub of an aerial, its shell
    t.slab(&round_box(-4.5, 6.0, -3.3, 8.9, 0.5), FRAME);
    t.slab(&round_box(-5.15, -12.4, 5.15, 6.9, 2.7), SHELL);
    t.slab(&round_box(-4.8, -12.05, 4.8, 6.55, 2.4), mix(SHELL, SHELL_HI, 0.45))
        .flat();
    for i in -2..=2 {
        let x = 0.55 * f64::from(i);
        t.slab(&round_box(x - 0.15, 5.5, x + 0.15, 6.1, 0.14), FRAME).flat();
    }
    t.slab(&round_box(-4.55, -4.85, 4.55, 4.95, 0.9), FRAME);
    let bright = |c: Col| mix(SCREEN_OFF, c, lit);
    t.slab(&round_box(-4.16, -4.16, 4.16, 4.16, 0.1), bright(SCREEN)).flat();
    let half = f64::from(SQUARES) / 2.0;
    for i in 1..SQUARES {
        let x = f64::from(i) - half;
        t.bar(x - 0.03, -half, x + 0.03, half, bright(SCREEN_LO)).flat();
        t.bar(-half, x - 0.03, half, x + 0.03, bright(SCREEN_LO)).flat();
    }
    let edge = mix(SCREEN_OFF, PIXEL, 0.3 + 0.7 * lit);
    for (x0, y0, x1, y1) in [
        (-4.08, 3.96, 4.08, 4.08),
        (-4.08, -4.08, 4.08, -3.96),
        (-4.08, -4.08, -3.96, 4.08),
        (3.96, -4.08, 4.08, 4.08),
    ] {
        t.bar(x0, y0, x1, y1, edge).flat();
    }
    // its keys, all of them blank
    t.slab(&round_box(-1.5, -6.55, 1.5, -5.65, 0.42), RUBBER);
    t.slab(&round_box(-3.9, -6.75, -2.5, -5.95, 0.38), RUBBER);
    t.slab(&round_box(2.5, -6.75, 3.9, -5.95, 0.38), RUBBER);
    for row in 0..4 {
        for col in 0..3 {
            let (x, y) = (3.0 * f64::from(col - 1), -7.75 - 1.22 * f64::from(row));
            let key = match (col, row) {
                (2, 1) => Some(0),
                (1, 2) => Some(1),
                (0, 1) => Some(2),
                (1, 0) => Some(3),
                _ => None,
            };
            let down = key.is_some() && key == press;
            let (rx, ry) = if down { (0.98, 0.36) } else { (1.12, 0.45) };
            t.oval((x, y), 1.2, 0.53, FRAME).flat();
            t.oval(
                (x, y + if down { -0.06 } else { 0.05 }),
                rx,
                ry,
                if down { SCREEN } else { RUBBER },
            );
        }
    }
    fx.tool(t);
}

/// What the face of the snake of squares does.
#[derive(Clone, Copy, PartialEq)]
enum Mood {
    /// It hunts.
    Cool,
    /// It has you between its teeth.
    Bites,
    /// It has eaten.
    Full,
    /// It has seen its own tail.
    Oh,
}

/// The snake in squares: its head on the step `n` of its route, `long` squares of it, moved `by`; `fat` is the square
/// behind its head that is swollen by what it ate.
fn blocks(fx: &mut Fx, c: P, dir: f64, (n, long): (usize, usize), mood: Mood, (fat, white): (f64, f64), t_: f64) {
    let h = 0.9;
    let at = |k: usize| square(c, dir, ROUTE[k]);
    let tail = n.saturating_sub(long - 1);
    let mut t = Tool::new(Place::page(h));
    for k in (tail..n).rev() {
        // one square of it, with what joins it to the next one
        let (p, q) = (at(k), at(k + 1));
        let back = (n - k) as f64;
        let swell = 1.0 + 0.3 * (1.0 - (back - fat).abs()).max(0.0);
        let r = if k == tail && tail > 0 { 0.3 } else { 0.42 * swell };
        let (x0, x1) = (p.0.min(q.0) - r, p.0.max(q.0) + r);
        let (y0, y1) = (p.1.min(q.1) - r, p.1.max(q.1) + r);
        let col = if k % 2 == 0 { HIDE } else { mix(HIDE, BAND, 0.55) };
        t.slab(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], mix(col, WHITE, white));
    }
    for k in tail..n {
        let p = at(k);
        let r = if k == tail && tail > 0 { 0.12 } else { 0.24 };
        for (r, col) in [(r, KEY_RING), (0.66 * r, mix(KEY, WHITE, white))] {
            t.slab(
                &[
                    (p.0 - r, p.1 - r),
                    (p.0 + r, p.1 - r),
                    (p.0 + r, p.1 + r),
                    (p.0 - r, p.1 + r),
                ],
                col,
            )
            .flat();
        }
    }
    fx.tool(t);
    // its head: a square that looks at you, its eyes where it goes
    let mut p = at(n);
    let go = heading(n, dir);
    let (fx_, fy) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][go];
    let (mut wide, open) = match mood {
        Mood::Bites => (0.86, 0.5),
        Mood::Oh => (0.7, 0.2),
        _ => (0.7, 0.0),
    };
    if mood == Mood::Bites {
        p = (p.0 + 0.3 * dir, p.1 - 0.42);
    }
    if mood == Mood::Full {
        wide += 0.05 * sin(t_ * 20.0).abs();
    }
    let mut t = Tool::new(Place::facing(up(p, MID + 0.6), 0.0));
    let sq =
        |x: f64, y: f64, rx: f64, ry: f64| [(x - rx, y - ry), (x + rx, y - ry), (x + rx, y + ry), (x - rx, y + ry)];
    if mood == Mood::Cool && n % 2 == 0 {
        // its tongue: three pixels
        let (tx, ty) = (fx_, -fy);
        t.slab(
            &sq(
                tx * (wide + 0.2),
                ty * (wide + 0.2),
                0.12 + 0.12 * tx.abs(),
                0.12 + 0.12 * ty.abs(),
            ),
            TONGUE,
        )
        .flat();
        for side in [-0.2, 0.2] {
            t.slab(
                &sq(
                    tx * (wide + 0.5) + side * ty.abs(),
                    ty * (wide + 0.5) + side * tx.abs(),
                    0.1,
                    0.1,
                ),
                TONGUE,
            )
            .flat();
        }
    }
    t.slab(&sq(0.0, 0.0, wide, wide), mix(HIDE, WHITE, white));
    let big = if mood == Mood::Oh { 0.31 } else { 0.25 };
    let lid = if mood == Mood::Full { 0.5 } else { 1.0 };
    for x in [-0.34 * wide / 0.7, 0.34 * wide / 0.7] {
        let y = 0.2;
        t.slab(&sq(x, y, big + 0.06, big + 0.06), INK).flat();
        t.slab(&sq(x, y, big, big), EMERALD).flat();
        let pupil = if mood == Mood::Oh { 0.09 } else { 0.12 };
        let look = if mood == Mood::Full {
            (0.0, -0.06)
        } else {
            (0.13 * fx_, -0.1 * fy)
        };
        t.slab(
            &sq(x + look.0, y + look.1, pupil, if mood == Mood::Oh { 0.1 } else { 0.19 }),
            INK,
        )
        .flat();
        t.slab(&sq(x - 0.12, y + 0.13, 0.06, 0.06), WHITE).flat();
        if lid < 1.0 {
            t.slab(&sq(x, y + 0.16, big + 0.02, 0.13), mix(HIDE, BAND, 0.5)).flat();
        }
    }
    if open > 0.0 {
        let (rx, ry) = if mood == Mood::Bites { (0.62, 0.3) } else { (0.18, 0.13) };
        let y = -0.42 * wide / 0.7;
        t.slab(&sq(0.0, y, rx + 0.05, ry + 0.05), INK).flat();
        t.slab(&sq(0.0, y, rx, ry), MOUTH).flat();
        if mood == Mood::Bites {
            for x in [-0.42, 0.42] {
                t.slab(&sq(x, y + 0.12, 0.13, 0.18), FANG).flat();
            }
        }
    } else {
        t.slab(&sq(0.0, -0.38, 0.36, 0.045), INK).flat();
        if mood == Mood::Full {
            t.slab(&sq(0.4, -0.3, 0.05, 0.1), INK).flat();
            t.slab(&sq(-0.4, -0.3, 0.05, 0.1), INK).flat();
        }
    }
    fx.tool(t);
}

/// The dots on the screen it has not eaten yet, and the marks round its real food.
fn food(fx: &mut Fx, c: P, dir: f64, b: f64) {
    let n = step_at(b);
    let mut t = Tool::new(Place::page(0.8));
    let mut any = false;
    let mut dot = |t: &mut Tool, p: P, r: f64| {
        t.slab(
            &[
                (p.0 - r, p.1 - r),
                (p.0 + r, p.1 - r),
                (p.0 + r, p.1 + r),
                (p.0 - r, p.1 + r),
            ],
            PIXEL,
        )
        .flat();
        any = true;
    };
    for d in DOTS {
        if n < d || b < -3.0 {
            dot(&mut t, square(c, dir, ROUTE[d]), 0.2);
        }
    }
    // (they wink on every eighth)
    if b < -0.5 && (2.0 * b).rem_euclid(1.0) < 0.6 {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            for i in 0..3 {
                let i = f64::from(i);
                dot(&mut t, (c.0 + x * (1.42 - 0.22 * i), c.1 + y * 1.42), 0.11);
                dot(&mut t, (c.0 + x * 1.42, c.1 + y * (1.42 - 0.22 * i)), 0.11);
            }
        }
    }
    if any {
        fx.tool(t);
    }
}

/// The game, from the phone that comes in under the enemy to the bite; after it what it left on the ball goes on with it.
fn snake(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let c = s.aim.unwrap_or(s.to);
    let dir = s.dir();
    let b = s.b;
    let left_on = s.given.iter().any(|g| g.what == Wear::Left);
    if b >= 0.0 && left_on {
        return;
    }
    if b < 0.0 {
        let come = eo(s.on(-4.0, -3.4));
        let lit = s.on(-3.45, -3.2);
        phone(
            fx,
            c,
            (0.0, 24.0 * (1.0 - come)),
            lit,
            (b >= -3.0).then(|| heading(step_at(b), dir)),
        );
        if come > 0.5 {
            // the enemy hops onto its screen
            if let Some(f) = s.foes.iter().find(|f| dist(f.at, c) < 0.6) {
                let hop = bump(s.on(-3.8, -3.3));
                fx.pose(
                    f.ball,
                    Pose {
                        lift: 1.2 * hop,
                        ..Pose::REST
                    },
                );
            }
        }
        crawls_in(fx, s, c, dir);
        if b >= -3.35 {
            food(fx, c, dir, b);
        }
        if b >= -3.0 {
            let n = step_at(b);
            blocks(fx, c, dir, (n, length_at(n)), Mood::Cool, (-9.0, 0.0), s.t);
        }
        return;
    }
    // nothing stayed on it (the ball is gone, or a dome took it): it has won, and the phone goes
    let away = ei(s.on(2.4, 3.8));
    phone(fx, c, (0.0, 24.0 * away), 1.0 - s.on(2.0, 2.3), None);
    if away < 0.02 {
        let mood = if b < 0.4 { Mood::Bites } else { Mood::Full };
        blocks(
            fx,
            c,
            dir,
            (BITES, length_at(BITES)),
            mood,
            (8.0 * s.on(0.2, 1.6), 0.0),
            s.t,
        );
    }
}

/// The smooth snake from its ball to the edge of the screen, where it turns into squares, and its tail that is pulled in
/// after it.
fn crawls_in(fx: &mut Fx, s: &Strike, c: P, dir: f64) {
    if s.b < -3.95 || s.b > -1.4 {
        return;
    }
    let door = square(c, dir, (-1, 1));
    let door = (door.0 + 0.42 * dir, door.1);
    let from = polar(s.me, angle(s.me, door), 0.94);
    let far = dist(from, door);
    let (head, tail) = (eio(s.on(-3.95, -3.0)), ei(s.on(-2.9, -1.5)));
    if head - tail < 0.02 {
        return;
    }
    let way = angle(from, door);
    let pts: Vec<P> = (0..=34)
        .map(|i| {
            let u = lerp(tail, head, f64::from(i) / 34.0);
            let side = 0.8 * sin(0.3 * TAU * far * u / 2.0 - 9.0 * s.on(-4.0, -1.5)) * bump(u);
            off(along(from, door, u), way, 0.0, side)
        })
        .collect();
    let thin = lerp(THIN, THICK, tail);
    body(fx, 0.95, &pts, (thin, THICK), 0.0, None, &dark);
    if s.b < -3.0 {
        let (p, a) = along_path(&pts, 1.0);
        let mut t = Tool::new(Place::along(up(p, MID + 0.5), a));
        profile(
            &mut t,
            &Face {
                tongue: bump(3.0 * s.on(-3.8, -3.0) % 1.0),
                ..MEAN
            },
        );
        fx.tool(t);
    }
}

/// The game goes on round the ball it has bitten: it is longer now, it cannot stop, and there is only one way.
fn runs_on(fx: &mut Fx, w: &Worn) {
    let c = w.at;
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let over = w.ended.unwrap_or(0.0);
    let n = if w.ended.is_some() {
        ROUTE.len() - 1
    } else {
        step_at(w.b.max(0.0)).min(ROUTE.len() - 2)
    };
    // the end: it winks, bursts, the light goes out, and the phone falls off the page
    let away = ei(seg(over, 0.55, 1.2));
    let lit = 1.0 - seg(over, 0.38, 0.5);
    let press = (w.b >= 1.0 && w.ended.is_none()).then(|| heading(n, dir));
    phone(fx, c, (0.0, 24.0 * away), lit, press);
    if over < 0.3 {
        let mood = match w.b {
            _ if w.ended.is_some() => Mood::Oh,
            b if b < 0.4 => Mood::Bites,
            b if b < 2.2 => Mood::Full,
            _ => Mood::Oh,
        };
        let wink = w.ended.is_some() && ((over * 14.0) as u32).is_multiple_of(2);
        let fat = if w.b < 1.6 { 9.0 * seg(w.b, 0.25, 1.5) } else { -9.0 };
        blocks(
            fx,
            c,
            dir,
            (n, length_at(n)),
            mood,
            (fat, if wink { 0.8 } else { 0.0 }),
            w.t,
        );
    } else if over < 1.1 {
        // its squares fly
        let age = over - 0.3;
        for (i, k) in (n - length_at(n) + 1..=n).enumerate() {
            let p = square(c, dir, ROUTE[k]);
            let a = angle(c, p) + 0.5 * (rnd(w.seed, i as u64) - 0.5);
            let speed = 7.0 + 6.0 * rnd(w.seed + 1, i as u64);
            let q = polar(p, a, speed * age * (1.0 - 0.3 * age));
            let h = MID + 7.0 * age - 11.0 * age * age;
            let r = 0.42 * (1.0 - seg(age, 0.45, 0.8));
            if h > 0.1 && r > 0.03 {
                let mut t = Tool::new(Place::facing(up(q, h), (6.0 + 5.0 * rnd(w.seed + 2, i as u64)) * age));
                t.slab(
                    &[(-r, -r), (r, -r), (r, r), (-r, r)],
                    if i % 2 == 0 { HIDE } else { mix(HIDE, BAND, 0.55) },
                );
                t.slab(
                    &[
                        (-0.4 * r, -0.4 * r),
                        (0.4 * r, -0.4 * r),
                        (0.4 * r, 0.4 * r),
                        (-0.4 * r, 0.4 * r),
                    ],
                    KEY,
                )
                .flat();
                fx.tool(t);
            }
        }
    }
    if let Some(e) = w.ended {
        let hop = bump(seg(e, 0.3, 0.95));
        fx.pose(
            w.ball,
            Pose {
                lift: 3.2 * hop,
                roll: 360.0 * seg(e, 0.3, 0.95),
                ..Pose::REST
            },
        );
    } else if w.b < 0.8 {
        // it is chewed
        fx.pose(
            w.ball,
            Pose {
                squash: -0.12 * sin(w.t * 30.0).abs() * (1.0 - seg(w.b, 0.3, 0.8)),
                ..Pose::REST
            },
        );
    }
}

/// What stays on the paper: the last game, burnt in.
fn burnt_in(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let a = 0.75 * s.on(3.0, 3.6);
    if a <= 0.0 {
        return;
    }
    let dir = s.dir();
    let mut pen = fx.stain();
    for (k, &sq) in ROUTE[8..ROUTE.len() - 1].iter().enumerate() {
        let p = square(c, dir, sq);
        let r = 0.4;
        let col = if k % 2 == 0 { hex(0x93a45c) } else { hex(0xa9b773) };
        pen.poly(
            &[
                (p.0 - r, p.1 - r),
                (p.0 + r, p.1 - r),
                (p.0 + r, p.1 + r),
                (p.0 - r, p.1 + r),
            ],
            col,
            a,
        );
    }
}

// ---- BAD HAIR DAY

/// Her skin in three tones; her hair, its belly and its back; its curlers.
const SKIN: Col = hex(0x7cc48d);
const SKIN_HI: Col = hex(0xb6e8b6);
const SKIN_LO: Col = hex(0x458c69);
const HAIR: Col = hex(0x4f8ccc);
const HAIR_HI: Col = hex(0xa9d3f2);
const HAIR_LO: Col = hex(0x2b4f7e);
const CURLER: Col = hex(0xff86b6);
const CURLER_LO: Col = hex(0xc94f84);
const LIPS: Col = hex(0xb5395f);
const TOWEL: Col = hex(0xf4f6fb);
/// The light of her eyes.
const GAZE: Col = hex(0xf0ff5c);
/// A slice of cucumber: its rind, its flesh, its seeds.
const RIND: Col = hex(0x2f7d32);
const CUKE: Col = hex(0xe6f5b8);
const SEED: Col = hex(0xa9cb5e);
/// Stone, dark and light.
const STONE: [Col; 2] = [hex(0x55545f), hex(0xd6d5de)];
/// How many snakes her hair has.
const LOCKS: usize = 11;
/// Where her eyes are from her face's middle, to either side and up, and how big they are.
const EYES: P = (0.95, 0.35);
const EYE: f64 = 0.74;

/// `col` turned to stone by `k`.
fn petrified(col: Col, k: f64) -> Col {
    let l = luma(col) / 255.0;
    mix(col, mix(STONE[0], STONE[1], l), k)
}

/// How she is.
struct Lady {
    /// How big she stands there, 1 in full.
    k: f64,
    /// Her hair: 0 asleep in its curlers, 1 on end.
    wake: f64,
    /// Her lids: 0 shut, 1 wide open.
    peep: f64,
    /// Which slices lie on her eyes: the near one, the far one.
    slices: [bool; 2],
    /// Where her pupils look, across and up, -1 to 1.
    look: P,
    /// How much of her is stone, from her eyes out, 0 to 1.
    stone: f64,
    /// Her mouth: 0 a blissful smile, 1 a snarl, 2 a small round oh.
    mouth: u32,
    /// How far the cracks have run through her.
    crack: f64,
}

/// Where the parlour is: halfway between the snake's ball and the ones she will look at, clear of both. In the turn of the
/// K.O. the camera goes to the last ball and to nothing else: there she sits close by that.
fn parlour(s: &Strike) -> P {
    if let Some(b) = s.blows.iter().find(|b| b.last) {
        return (b.at.0 - 3.1 * s.dir(), (b.at.1 - 2.3).clamp(6.2, 13.2));
    }
    (lerp(s.me.0, s.to.0, 0.5), s.me.1.clamp(6.2, 13.2))
}

/// A slice of cucumber on `t`.
fn slice(t: &mut Tool, c: P, r: f64) {
    t.dot(c, r, RIND);
    t.dot(c, 0.84 * r, CUKE).flat();
    t.dot(c, 0.5 * r, mix(CUKE, SEED, 0.45)).flat();
    for i in 0..6 {
        let a = TAU * f64::from(i) / 6.0 + 0.3;
        t.taper(
            &[polar(c, a, 0.28 * r), polar(c, a, 0.5 * r)],
            0.05 * r,
            0.09 * r,
            WHITE,
        )
        .flat();
    }
}

/// One snake of her hair, from `root` toward `way`: asleep it hangs in a curl, awake it stands on end and hisses.
#[allow(clippy::too_many_arguments)]
fn lock(fx: &mut Fx, h: f64, root: P, way: f64, (long, fat): (f64, f64), curl: f64, m: &Lady, i: u64, t_: f64) {
    let tone = |c: Col, d: f64| petrified(c, seg(1.9 * m.stone - d, 0.0, 0.5));
    let live = m.wake * (1.0 - seg(m.stone, 0.5, 0.8));
    let steps = 9u32;
    let mut pts = vec![root];
    let mut a = way;
    for j in 1..=steps {
        let u = f64::from(j) / f64::from(steps);
        a = way + curl * u * u * (1.0 - m.wake) + 0.42 * sin(TAU * (1.1 * u - 1.6 * t_) + i as f64) * u * live;
        let p = *pts.last().unwrap_or(&root);
        pts.push(polar(p, a, long * lerp(0.86, 1.18, m.wake) / f64::from(steps)));
    }
    let g = 1.0 / grow(h);
    let mut t = Tool::new(Place::page(h));
    t.taper(&pts, 0.3 * fat * g, 0.23 * fat * g, tone(HAIR, 0.9));
    for w in pts.windows(2).skip(1).step_by(2) {
        t.taper(w, 0.13 * fat * g, 0.13 * fat * g, tone(HAIR_LO, 0.9)).flat();
    }
    fx.tool(t);
    let end = pts[steps as usize];
    let mut t = Tool::new(Place::along(up(end, h + 0.05), a).scaled(fat, fat));
    if m.wake > 0.5 {
        t.slab(
            &[
                (0.1, 0.0),
                (0.92, 0.34),
                (0.98, 0.18),
                (0.6, 0.0),
                (0.98, -0.2),
                (0.88, -0.36),
            ],
            tone(MOUTH, 1.2),
        );
        t.slab(
            &[
                (-0.16, 0.26),
                (0.2, 0.44),
                (0.62, 0.42),
                (0.98, 0.3),
                (0.96, 0.16),
                (0.5, 0.04),
                (-0.16, 0.0),
            ],
            tone(HAIR, 1.2),
        );
        t.slab(
            &[
                (-0.16, -0.24),
                (0.3, -0.38),
                (0.92, -0.34),
                (0.94, -0.2),
                (0.5, -0.02),
                (-0.16, 0.0),
            ],
            tone(HAIR, 1.2),
        );
        t.dot((0.36, 0.26), 0.17, INK).flat();
        t.dot((0.36, 0.26), 0.12, tone(GAZE, 1.2)).flat();
    } else {
        t.oval((0.3, 0.0), 0.52, 0.36, tone(HAIR, 1.2));
        t.oval((0.42, 0.14), 0.3, 0.12, tone(HAIR_HI, 1.2)).flat();
        t.taper(&[(0.2, 0.1), (0.36, 0.0), (0.52, 0.1)], 0.045, 0.045, INK)
            .flat();
    }
    fx.tool(t);
}

/// The way the lock `i` grows, from her face's middle: 0 to the right, up from there.
fn comb(i: usize) -> f64 {
    lerp(-0.12, PI + 0.12, i as f64 / (LOCKS - 1) as f64)
}

/// One curler round `p`, turned by `turn`.
fn curler(fx: &mut Fx, h: f64, p: P, turn: f64, k: f64, stone: f64) {
    let mut t = Tool::new(Place::facing(up(p, h), turn).scaled(k, k));
    let (pink, deep) = (petrified(CURLER, stone), petrified(CURLER_LO, stone));
    t.slab(
        &[
            (-0.5, -0.28),
            (0.5, -0.28),
            (0.56, 0.0),
            (0.5, 0.28),
            (-0.5, 0.28),
            (-0.56, 0.0),
        ],
        pink,
    );
    for x in [-0.28, 0.0, 0.28] {
        t.taper(&[(x, -0.26), (x + 0.04, 0.0), (x, 0.26)], 0.045, 0.045, deep)
            .flat();
    }
    fx.tool(t);
}

/// She herself round `c`: her hair, the towel round her shoulders, her face.
fn medusa(fx: &mut Fx, s: &Strike, c: P, m: &Lady) {
    let (dir, t_) = (s.dir(), s.t);
    let tone = |col: Col, d: f64| petrified(col, seg(1.9 * m.stone - d, 0.0, 0.5));
    let h = LOW + 0.1;
    let root = |a: f64| (c.0 + 1.9 * m.k * cos(a), c.1 - m.k * (0.7 + 1.55 * sin(a)));
    for i in 0..LOCKS {
        let u = i as f64 / (LOCKS - 1) as f64;
        let a = comb(i);
        let side = if u < 0.5 { 1.0 } else { -1.0 };
        let way = -lerp(a, PI / 2.0, 0.22 * m.wake);
        // it stays clear of the balls round it
        let mut long = 2.2 + 0.3 * f64::from(i as u32 % 2);
        while long > 0.6 && room(s, polar(root(a), way, 1.18 * long + 0.7)) < 1.5 {
            long -= 0.2;
        }
        lock(
            fx,
            h + 0.02 * (i % 2) as f64,
            root(a),
            way,
            (long * m.k, m.k),
            2.3 * side,
            m,
            i as u64,
            t_,
        );
    }
    let mut t = Tool::new(Place::facing(up(c, h + 0.3), 0.0).scaled(m.k, m.k));
    // the towel round her shoulders
    t.taper(
        &[(-2.0, -2.5), (-1.25, -3.05), (0.0, -3.25), (1.25, -3.05), (2.0, -2.5)],
        0.46,
        0.46,
        tone(TOWEL, 1.2),
    );
    t.taper(
        &[(-1.5, -3.1), (0.0, -3.42), (1.5, -3.1)],
        0.07,
        0.07,
        tone(hex(0xa9c4ea), 1.2),
    )
    .flat();
    // her face: broad above, narrow at the chin
    let face = |k: f64, up_: f64| -> Vec<P> {
        (0..36)
            .map(|i| {
                let a = f64::from(i) * TAU / 36.0;
                let jaw = 1.0 - 0.3 * (-sin(a)).max(0.0) * (-sin(a)).max(0.0);
                (
                    2.2 * k * jaw * cos(a),
                    up_ + k * if sin(a) > 0.0 { 2.35 } else { 2.95 } * sin(a),
                )
            })
            .collect()
    };
    t.slab(&face(1.0, 0.0), tone(SKIN_LO, 0.5));
    t.slab(&face(0.9, 0.16), tone(SKIN, 0.5)).flat();
    t.oval((-1.15, -0.72), 0.5, 0.34, tone(mix(SKIN, LIPS, 0.35), 0.4))
        .flat();
    t.oval((1.15, -0.72), 0.5, 0.34, tone(mix(SKIN, LIPS, 0.35), 0.4))
        .flat();
    // the band that keeps the hair out of her face, with a bow
    let band = [(-2.1, 0.95), (-1.3, 1.5), (0.0, 1.72), (1.3, 1.5), (2.1, 0.95)];
    t.taper(&band, 0.34, 0.34, tone(CURLER, 0.8));
    t.slab(&[(0.0, 1.7), (-0.75, 2.2), (-0.8, 1.35)], tone(CURLER, 0.8));
    t.slab(&[(0.0, 1.7), (0.75, 2.2), (0.8, 1.35)], tone(CURLER, 0.8));
    t.dot((0.0, 1.72), 0.24, tone(CURLER_LO, 0.8));
    // her nose, her beauty spot
    t.taper(
        &[(-0.2, -0.62), (0.0, -0.76), (0.2, -0.62)],
        0.06,
        0.06,
        tone(SKIN_LO, 0.2),
    )
    .flat();
    t.dot((1.05, -1.25), 0.09, INK).flat();
    for (i, x) in [-dir, dir].into_iter().enumerate() {
        let e = (EYES.0 * x, EYES.1);
        if m.slices[i] {
            slice(&mut t, e, EYE);
        } else if m.peep < 0.08 {
            t.oval(e, EYE, 0.8 * EYE, tone(SKIN_HI, 0.0)).flat();
            t.taper(
                &[(e.0 - 0.6, e.1 - 0.1), (e.0, e.1 - 0.42), (e.0 + 0.6, e.1 - 0.1)],
                0.075,
                0.075,
                INK,
            )
            .flat();
            for l in [-0.45, 0.0, 0.45] {
                t.taper(&[(e.0 + l, e.1 - 0.32), (e.0 + 1.4 * l, e.1 - 0.62)], 0.055, 0.045, INK)
                    .flat();
            }
        } else {
            let ry = 0.95 * EYE * m.peep;
            t.oval(e, EYE + 0.1, ry + 0.1, INK).flat();
            t.oval(e, EYE, ry, tone(GAZE, -0.1)).flat();
            t.oval(e, 0.72 * EYE, 0.8 * ry, tone(mix(GAZE, WHITE, 0.6), -0.1))
                .flat();
            let p = (e.0 + 0.28 * m.look.0, e.1 + 0.24 * m.look.1);
            t.oval(p, 0.15, (0.55 * EYE).min(0.8 * ry), INK).flat();
        }
        // her brow
        let angry = if m.mouth == 1 { 0.3 } else { -0.2 };
        let y = e.1 + 0.86 + 0.1 * m.peep;
        if m.peep > 0.08 {
            t.taper(
                &[(e.0 - 0.62 * x, y - angry), (e.0 + 0.62 * x, y + angry)],
                0.13,
                0.1,
                INK,
            )
            .flat();
        }
    }
    match m.mouth {
        0 => {
            t.taper(
                &[(-0.72, -1.42), (-0.4, -1.74), (0.0, -1.84), (0.4, -1.74), (0.72, -1.42)],
                0.13,
                0.13,
                tone(LIPS, 0.7),
            )
            .flat();
        }
        1 => {
            t.oval((0.0, -1.72), 0.98, 0.66, tone(LIPS, 0.7)).flat();
            t.oval((0.0, -1.72), 0.78, 0.46, THROAT).flat();
            for x in [-0.44, 0.44] {
                t.slab(&[(x - 0.17, -1.34), (x + 0.17, -1.34), (x, -1.92)], FANG).flat();
            }
        }
        _ => {
            t.oval((0.0, -1.7), 0.42, 0.44, tone(LIPS, 0.7)).flat();
            t.oval((0.0, -1.7), 0.24, 0.26, THROAT).flat();
        }
    }
    // the cracks run through her
    if m.crack > 0.0 {
        for line in [
            [
                (0.2, 2.3),
                (-0.3, 1.2),
                (0.25, 0.4),
                (-0.35, -0.7),
                (0.3, -1.5),
                (-0.1, -2.9),
            ],
            [
                (-2.1, 0.5),
                (-1.4, -0.1),
                (-0.9, -0.5),
                (-0.35, -0.7),
                (0.5, -0.4),
                (1.1, -0.9),
            ],
            [
                (2.1, 0.4),
                (1.5, 0.0),
                (0.9, 0.8),
                (0.25, 0.4),
                (-0.5, 0.9),
                (-1.2, 1.5),
            ],
        ] {
            t.taper(&pts_short(&line, m.crack), 0.09, 0.05, INK).flat();
        }
    }
    fx.tool(t);
    // asleep, her hair is in curlers; as it stands up they fly off
    for i in (0..LOCKS).step_by(2) {
        let a = comb(i);
        let p = polar(root(a), -a, 0.55 * m.k);
        if m.wake < 0.5 {
            curler(fx, h + 0.35, p, PI / 2.0 - a, m.k, 0.0);
        }
    }
}

/// How far `p` is from the middle of the ball next to it.
fn room(s: &Strike, p: P) -> f64 {
    (s.foes.iter().chain(&s.mates))
        .map(|f| f.at)
        .chain([s.me])
        .map(|at| dist(at, p))
        .fold(99.0, f64::min)
}

/// The curlers as they fly off her hair, `age` seconds ago, and roll out on the page.
fn curlers_off(fx: &mut Fx, s: &Strike, c: P, age: f64) {
    for i in (0..LOCKS).step_by(2) {
        let a = comb(i);
        let from = (c.0 + 2.5 * cos(a), c.1 - 0.7 - 2.1 * sin(a));
        let to = fallen(s, c, i as u64);
        let u = seg(age, 0.0, 0.62);
        let p = along(from, to, eo(u));
        let turn = PI / 2.0 - a + (1.0 - eo(u)) * 9.0 + rnd(s.seed, i as u64) * TAU;
        curler(fx, 0.3 + 3.4 * bump(u), p, turn, 1.0, 0.0);
    }
}

/// Where the curler `i` comes to lie: round her, not among the balls.
fn fallen(s: &Strike, c: P, i: u64) -> P {
    let x = -s.dir() * lerp(-2.2, 3.6, rnd(s.seed + 5, i));
    let y = if i.is_multiple_of(4) { -4.6 } else { 4.4 } + 1.1 * rnd(s.seed + 6, i);
    (c.0 + x, (c.1 + y).clamp(1.0, 16.8))
}

/// The hand mirror: pink, its glass turned to her. Round `p`, its handle up to `grip`.
fn mirror(fx: &mut Fx, h: f64, p: P, grip: P, shine: f64) {
    let g = 1.0 / grow(h);
    let mut t = Tool::new(Place::page(h));
    t.taper(&[grip, (p.0, p.1 - 1.2)], 0.17 * g, 0.2 * g, CURLER_LO);
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(p, h + 0.05), 0.0));
    t.oval((0.0, 0.0), 1.0, 1.3, CURLER);
    t.oval((0.0, 0.0), 0.78, 1.07, mix(hex(0xbfe6ff), GAZE, 0.8 * shine))
        .flat();
    t.slab(&[(-0.5, 0.1), (0.1, 0.85), (0.32, 0.7), (-0.42, -0.25)], WHITE)
        .flat();
    fx.tool(t);
}

/// Her eyes' light: which ball it is on, from the first blow to the last, swinging from one to the next.
fn gaze(s: &Strike) -> Option<(P, f64)> {
    let mut blows: Vec<(f64, P)> = s.blows.iter().map(|w| (w.now, w.at)).collect();
    blows.sort_by(|a, b| b.0.total_cmp(&a.0));
    let first = blows.first()?;
    let last = blows.last()?;
    if first.0 < 0.0 || last.0 > 0.3 {
        return None;
    }
    let mut at = first.1;
    for w in blows.windows(2) {
        // it leaves the one an instant before it strikes the next
        at = along(at, w[1].1, eio(seg(w[1].0, -0.12, 0.0)));
    }
    Some((at, fade(last.0, 0.3).max(f64::from(last.0 < 0.12))))
}

/// Medusa at the beauty parlour, cucumber on her eyes. The snake borrows the slices, puts them on its own eyes, and
/// wakes her: whoever she looks at is stone. Then it politely holds up a mirror.
fn bad_hair_day(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let c = parlour(s);
    let b = s.b;
    let mut m = Lady {
        k: pop(s.on(-4.0, -3.45)) * (1.0 + 0.012 * sin(PI * b)),
        wake: 0.0,
        peep: 0.0,
        slices: [b < -2.5, b < -1.5],
        look: (dir, 0.0),
        stone: 0.0,
        mouth: 0,
        crack: 0.0,
    };
    if (-0.5..0.0).contains(&b) {
        // a lid twitches
        m.peep = 0.3 * eo(s.on(-0.5, -0.35)) + 0.1 * sin(s.t * 40.0);
        m.wake = 0.25 * s.on(-0.5, 0.0);
    } else if b >= 0.0 {
        m.peep = 1.0 + 0.25 * fade(s.now.max(0.0), 0.35);
        m.wake = 1.0;
        m.mouth = if b < 2.2 { 1 } else { 2 };
        m.stone = s.on(2.3, 2.9);
        m.crack = eo(s.on(2.9, 3.25));
        m.look = (dir, 0.0);
    }
    let gone = b >= CRUMBLES;
    let light = gaze(s);
    if m.k > 0.04 && !gone {
        medusa(fx, s, c, &m);
    }
    if b >= 0.0 {
        curlers_off(fx, s, c, s.now);
    }
    if gone {
        rubble(fx, s, c, s.since(CRUMBLES));
    }
    let eye = |x: f64| (c.0 + EYES.0 * x, c.1 - EYES.1);
    if let Some((to, k)) = light {
        for x in [-1.0, 1.0] {
            let e = eye(x);
            let end = along(to, e, 0.75 / dist(to, e).max(1.0));
            fx.beam(up(e, MID + 0.3), up(end, MID + 0.3), 0.34 * k, GAZE, k);
        }
        // (its light comes out with it: no lamp is switched on)
        let comes = eo(seg(s.now, 0.0, 0.14));
        fx.lit(
            up(along(c, to, 0.6 * comes), MID),
            GAZE,
            lerp(LEAKS, 0.5, comes) * k,
            5.0,
        );
    } else if b < 0.0 {
        fx.lit(up(c, MID), GAZE, LEAKS * s.on(-0.5, -0.1), 5.0);
    }
    stones(fx, s);
    hairdresser(fx, s, c, dir);
}

/// When she falls to pieces, beats.
const CRUMBLES: f64 = 3.3;
/// How much of her look's light comes out from under a lid that twitches.
const LEAKS: f64 = 0.2;

/// What her look does: grey stone all round a ball, that cracks and falls off it in the end.
fn stones(fx: &mut Fx, s: &Strike) {
    let off_ = 3.55;
    for w in &s.blows {
        if w.popped || w.now < 0.0 || w.shielded {
            continue;
        }
        let at = s
            .foes
            .iter()
            .chain(&s.mates)
            .find(|f| f.ball == w.ball)
            .map_or(w.at, |f| f.at);
        if s.b < off_ {
            let k = eo(seg(w.now, 0.0, 0.16));
            let mut t = Tool::new(Place::facing(up(at, MID + 0.05), 0.0));
            t.dot((0.0, 0.0), 1.03 / grow(MID), mix(STONE[0], STONE[1], 0.62))
                .flat()
                .glass(0.74 * k);
            for i in 0..7u64 {
                let p = polar((0.0, 0.0), TAU * rnd(s.seed + 31, i), 0.75 * rnd(s.seed + 32, i));
                t.dot(p, 0.07 + 0.06 * rnd(s.seed + 33, i), STONE[0])
                    .flat()
                    .glass(0.6 * k);
            }
            let u = eo(s.on(3.05, 3.5));
            if u > 0.0 {
                for i in 0..3u64 {
                    let a = TAU * (0.33 * i as f64 + 0.1);
                    let line = [
                        (0.0, 0.0),
                        polar((0.0, 0.0), a, 0.4),
                        polar((0.0, 0.0), a + 0.35, 0.7),
                        polar((0.0, 0.0), a - 0.1, 1.0),
                    ];
                    t.taper(&pts_short(&line, u), 0.07, 0.04, INK).flat();
                }
            }
            fx.tool(t);
        } else {
            fx.chips(
                up(at, MID),
                None,
                s.since(off_),
                0.5,
                9,
                7.0,
                STONE[1],
                s.seed + w.ball as u64,
            );
        }
    }
}

/// She falls to pieces: her stones drop, bounce and lie; `age` seconds after it.
fn rubble(fx: &mut Fx, s: &Strike, c: P, age: f64) {
    for i in 0..22u64 {
        let a = TAU * rnd(s.seed + 41, i);
        let r = if i < 9 { 1.7 } else { 3.6 } * rnd(s.seed + 42, i).sqrt();
        let from = (c.0 + r * cos(a), c.1 - r * sin(a));
        let to = pebble(s, c, i);
        let u = seg(age, 0.02 * rnd(s.seed + 43, i), 0.38);
        let p = along(from, to, ei(u));
        let size = if i < 9 { 0.72 } else { 0.42 } * lerp(1.0, 0.45, seg(age, 0.3, 0.6));
        let turn = 5.0 * u * (rnd(s.seed + 44, i) - 0.5) + TAU * rnd(s.seed + 45, i);
        let mut t = Tool::new(Place::facing(up(p, 0.5 + 1.2 * bump(u)), turn));
        let pts: Vec<P> = (0..6)
            .map(|j| {
                polar(
                    (0.0, 0.0),
                    TAU * f64::from(j) / 6.0,
                    size * (0.75 + 0.4 * rnd(s.seed + 46 + i, u64::from(j as u32))),
                )
            })
            .collect();
        t.slab(&pts, mix(STONE[0], STONE[1], 0.45 + 0.4 * rnd(s.seed + 47, i)));
        fx.tool(t);
    }
    for i in 0..5u64 {
        let p = (c.0 + (i as f64 - 2.0) * 1.1, c.1 + 2.4 + 0.5 * rnd(s.seed + 48, i));
        fx.puff(up(p, 0.8), 1.0, hex(0xc9c8d2), seg(age, 0.1, 0.75), s.seed + 50 + i);
    }
}

/// Where her stone `i` comes to lie.
fn pebble(s: &Strike, c: P, i: u64) -> P {
    (
        c.0 + 5.2 * (rnd(s.seed + 51, i) - 0.5),
        c.1 + 2.1 + 1.5 * rnd(s.seed + 52, i),
    )
}

/// The snake at its work: it plucks the slices off her eyes, one, two, wears them itself, and holds up the mirror.
fn hairdresser(fx: &mut Fx, s: &Strike, c: P, dir: f64) {
    let b = s.b;
    let eye = |x: f64| (c.0 + EYES.0 * x, c.1 - EYES.1);
    let come = eio(s.on(-3.9, -3.2));
    let leave = eio(s.on(3.5, 4.2));
    let way = if dir > 0.0 { 0.7 } else { PI - 0.7 };
    let wait = (c.0 - 3.4 * dir, c.1 - 3.2);
    let pluck = |x: f64| polar(eye(x), way, 0.3 - NOSE);
    let h = MID + 0.9;
    let out = polar(s.me, angle(s.me, wait), 0.94);
    // where the end of its neck is
    let over = (c.0 - 0.5 * dir, c.1 - 4.1);
    // the mirror goes where neither it nor the head that holds it is over a ball
    let hand = |glass: P| (c.0 + 1.9 * dir, glass.1 - 2.9);
    let free = |glass: P| room(s, glass).min(room(s, hand(glass)));
    let glass = (0..12)
        .map(|i| (c.0 + 3.0 * dir, c.1 + 0.6 - 0.4 * f64::from(i)))
        .filter(|&glass| hand(glass).1 > 1.2)
        .reduce(|p, q| if free(q) > free(p) + 0.05 { q } else { p })
        .unwrap_or(c);
    let hold = hand(glass);
    let mut at = along(out, wait, come);
    at = along(at, pluck(-dir), eio(s.on(-2.95, -2.5)));
    at = along(at, wait, eio(s.on(-2.45, -2.1)));
    at = along(at, pluck(dir), eio(s.on(-1.95, -1.5)));
    at = along(at, over, eio(s.on(-1.45, -1.0)));
    at = along(at, hold, eio(s.on(1.3, 1.9)));
    at = along(at, out, leave);
    let bulge = (
        (out.0 + at.0) / 2.0 - 0.6 * dir,
        out.1.min(at.1) - 1.3 * come * (1.0 - leave),
    );
    let body_ = curve(out, bulge, at, STEPS);
    body(fx, h, &body_, (THIN, THICK), 0.0, None, &dark);
    let side = if cos(way) >= 0.0 { -1.0 } else { 1.0 };
    if b < -1.2 {
        // from the side: its mouth plucks
        let bite = bump(seg(b, -2.95, -2.48)) + bump(seg(b, -1.95, -1.48));
        let first = b >= -2.0;
        let mut t = Tool::new(Place::along(up(at, h + 0.3), way));
        profile(
            &mut t,
            &Face {
                open: 0.1 + 0.7 * bite,
                brow: 0.0,
                look: 0.6,
                ..CALM
            },
        );
        fx.tool(t);
        let mouth = off(at, way, NOSE - 0.1, 0.0);
        let own = off(at, way, 1.0 * HEAD, 0.36 * HEAD * side);
        if (-2.5..-1.5).contains(&b) || first {
            // the first slice: from its mouth, up in the air, onto its own eye
            let u = seg(b, -2.25, -1.98);
            let p = along(mouth, own, u);
            let p = (p.0, p.1 - 1.4 * bump(u));
            let mut t = Tool::new(Place::facing(up(p, h + 0.6), 6.0 * bump(u)));
            slice(&mut t, (0.0, 0.0), lerp(EYE, 0.5, u));
            fx.tool(t);
        }
        if b >= -1.5 {
            let mut t = Tool::new(Place::facing(up(mouth, h + 0.6), 0.0));
            slice(&mut t, (0.0, 0.0), EYE);
            fx.tool(t);
        }
        return;
    }
    // from the front: a slice on each eye, and a smile
    let slip = seg(s.since(2.75), 0.0, 0.3);
    let mut t = Tool::new(Place::facing(up(at, h + 0.3), 0.05 * sin(s.t * 6.0)));
    let tongue = bump(s.on(-0.8, -0.45)).max(bump(s.on(0.9, 1.25)));
    front(
        &mut t,
        &Face {
            lid: if b > 3.05 && b < 3.4 { 0.0 } else { 1.0 },
            tongue,
            ..CALM
        },
    );
    for (i, x) in [-1.0, 1.0].into_iter().enumerate() {
        let u = if i == 1 { slip } else { 0.0 };
        if u < 1.0 {
            slice(&mut t, (0.51 * x, 0.23 - 2.6 * u * u), 0.47);
        }
    }
    fx.tool(t);
    // the mirror, politely
    let show = eo(s.on(1.75, 2.1)) * (1.0 - eio(s.on(3.3, 3.6)));
    if show > 0.03 {
        let grip = (at.0, at.1 + 0.85);
        let p = along(grip, glass, show);
        let shine = s.on(2.0, 2.1) * (1.0 - s.on(2.6, 3.0));
        mirror(fx, h + 0.5, p, grip, shine);
        let k = eo(s.on(2.0, 2.1)) * (1.0 - s.on(2.5, 2.7));
        if k > 0.02 {
            for x in [-1.0, 1.0] {
                fx.beam(
                    up(eye(x), MID + 0.3),
                    up((p.0 - 0.4 * dir, p.1 + 0.25 * x), MID + 0.3),
                    0.3 * k,
                    GAZE,
                    k,
                );
            }
        }
    }
}

/// What stays of the parlour: her stones, her curlers, two slices of cucumber.
fn parlour_was(fx: &mut Fx, s: &Strike) {
    let c = parlour(s);
    let a = s.on(3.9, 4.4);
    if a <= 0.0 {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..22u64 {
        let p = pebble(s, c, i);
        pen.oval(p, 0.26, 0.17, 3.0 * rnd(s.seed, i), STONE[0], 0.85 * a);
        pen.oval((p.0, p.1 - 0.05), 0.18, 0.1, 3.0 * rnd(s.seed, i), STONE[1], 0.85 * a);
    }
    for i in (0..LOCKS).step_by(2) {
        let p = fallen(s, c, i as u64);
        pen.oval(p, 0.5, 0.26, TAU * rnd(s.seed, i as u64), CURLER_LO, a);
        pen.oval((p.0, p.1 - 0.06), 0.4, 0.17, TAU * rnd(s.seed, i as u64), CURLER, a);
    }
    for (x, y) in [(-1.6, 3.7), (0.4, 4.1)] {
        let p = (c.0 + x * s.dir(), c.1 + y);
        pen.disc(p, 0.5, RIND, a);
        pen.disc(p, 0.41, CUKE, a);
        pen.disc(p, 0.22, SEED, a);
    }
}
