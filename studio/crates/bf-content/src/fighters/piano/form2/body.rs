//! The piano itself: a little grand behind its ball. Its two candle flames are its eyes (the wick is the pupil), its teeth
//! are real keys on a lip of red felt, its brass pedals are its feet, and its wax is its health. Every number is a pixel
//! from the middle of its ball (22 pixels in radius).
//!
//! A [`Look`] is all of that at one moment, and any two can be mixed ([`Look::mix`]). [`back`] is drawn behind the ball and
//! [`front`] before it.

use bf_core::dmath;

use super::board::*;
use super::hammers;

/// The shapes of a flame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Flame {
    /// Itself.
    #[default]
    Tall,
    /// Wide awake.
    Wide,
    /// Narrowed.
    Slit,
    /// Afraid.
    Pin,
    /// Blown flat by a blow.
    Flat,
    /// Out: smoke.
    Out,
    /// Not there at all.
    Gone,
}

const TALL: [&str; 17] = [
    ".....o....",
    "....oo....",
    "....oOo...",
    "...oOOo...",
    "...oOOoo..",
    "..ooOOOo..",
    "..oOOYOOo.",
    ".ooOYYOOo.",
    ".oOOYYYOo.",
    "ooOYYYYOoo",
    "oOOYWWYYOo",
    "oOYYWWWYOo",
    "oOYWWWWYOo",
    "oOYWkkWYOo",
    "oOOYkkYYOo",
    ".oOYkkYOo.",
    "..oOkkOo..",
];
const WIDE: [&str; 19] = [
    "......o......",
    ".....ooo.....",
    "..o..oOo.....",
    "..oo.oOOo.o..",
    "..oOooOOooo..",
    ".oOOOOOOOOo..",
    ".oOOYOOYOOoo.",
    "ooOYYYYYYOOo.",
    "oOOYYWWYYYOoo",
    "oOYYWWWWYYOOo",
    "oOYWWWWWWYYOo",
    "oOYWWWWWWWYOo",
    "oOYWWkkkWWYOo",
    "oOYWWkkkWWYOo",
    "oOYWWkkkWWYOo",
    "oOOYWkkkWYOOo",
    ".oOYYkkkYYOo.",
    ".ooOOYYYOOoo.",
    "...ooOOOoo...",
];
const SLIT: [&str; 6] = [
    ".o......o.",
    ".oo....oo.",
    "oOOooooOOo",
    "oOYYOOYYOo",
    "oOYkkkkYOo",
    ".ooOOOOoo.",
];
const PIN: [&str; 5] = ["..o..", ".oO..", ".oYOo", "oOWYo", ".okO."];
const FLAT: [&str; 8] = [
    "............ooo..",
    ".......ooooOOo...",
    "...ooooOOOOOoooo.",
    ".ooOOYYYYOOOOOo..",
    "ooOYkkWWYYYOooo..",
    ".oOYkkWWYYOOo....",
    "..ooOYYYOOoo.....",
    "....ooooo........",
];

fn fire(ch: u8) -> Rgb {
    match ch {
        b'o' => [226, 84, 20],
        b'O' => [255, 150, 34],
        b'Y' => [255, 214, 84],
        b'W' => [255, 250, 214],
        _ => [40, 24, 30],
    }
}

/// One eye: its shape, how far its tip leans (pixels), which way it looks (-1, 0, 1), its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Eye {
    pub(super) kind: Flame,
    pub(super) lean: f64,
    pub(super) look: i32,
}

pub(super) fn eye(kind: Flame, lean: f64, look: i32) -> Eye {
    Eye { kind, lean, look }
}

/// A flame with its foot at `at`. `t`: the smoke's clock; `away`: the way a blow bends it (-1, 1).
fn flame(b: &mut Board, e: Eye, at: P2, size: f64, t: f64, away: f64) {
    let rows: &[&str] = match e.kind {
        Flame::Tall => &TALL,
        Flame::Wide => &WIDE,
        Flame::Slit => &SLIT,
        Flame::Pin => &PIN,
        Flame::Flat => &FLAT,
        Flame::Out => {
            for (i, (dx, dy, r)) in [
                (0.0, -5.0, 2.6),
                (2.0, -11.0, 2.2),
                (-1.0, -17.0, 1.8),
                (2.0, -22.0, 1.2),
            ]
            .into_iter()
            .enumerate()
            {
                let up = (t * 9.0).rem_euclid(6.0);
                let mut q = b.part((at.0, at.1 - 14.0), 14.0, 20.0);
                q.disc(
                    (at.0 + dx + 1.4 * dmath::sin(3.0 * t + i as f64), at.1 + dy - up),
                    r * (1.0 - 0.1 * up),
                    [230, 226, 236],
                );
                q.outline([96, 92, 112]);
                b.stamp(&q);
            }
            return;
        }
        Flame::Gone => return,
    };
    let mut rows: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
    if e.look != 0 && matches!(e.kind, Flame::Tall | Flame::Wide) {
        // the wick steps toward what it sees, and the core closes behind it
        let n = if e.kind == Flame::Tall { 2 } else { 3 };
        for r in &mut rows {
            let Some(i) = r.find('k') else { continue };
            let long = r.matches('k').count();
            let mut c: Vec<u8> = r.replace('k', "W").into_bytes();
            let room = |j: i32| {
                let at = |j: i32| c[j.clamp(0, c.len() as i32 - 1) as usize];
                at(j) != b'.' && at(j + long as i32 - 1) != b'.'
            };
            let far = i as i32 + n * e.look;
            let j = if room(far) { far } else { i as i32 + e.look };
            for q in 0..long {
                let at = (j + q as i32).clamp(0, c.len() as i32 - 1) as usize;
                c[at] = b'k';
            }
            *r = String::from_utf8(c).unwrap_or_default();
        }
    }
    if (size - 1.0).abs() > 0.02 {
        let n = ((rows.len() as f64 * size).round() as usize).max(3);
        let pick = |i: usize, of: usize, n: usize| (i * of / n).min(of - 1);
        let m = ((rows[0].len() as f64 * size).round() as usize).max(3);
        rows = (0..n)
            .map(|j| {
                let r = rows[pick(j, rows.len(), n)].as_bytes();
                (0..m).map(|i| char::from(r[pick(i, r.len(), m)])).collect()
            })
            .collect();
    }
    // (it burns: its tip is never still)
    let flick = match e.kind {
        Flame::Tall | Flame::Wide => (1.1 * dmath::sin(17.0 * t)).round(),
        Flame::Pin => (0.9 * dmath::sin(60.0 * t)).round(),
        _ => 0.0,
    };
    let mut q = b.part((at.0, at.1 - 10.0), 24.0, 22.0);
    let at = if e.kind == Flame::Flat {
        (at.0 + 4.0 * away, at.1)
    } else {
        at
    };
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    q.letters(&rows, at, fire, e.lean + flick, e.kind == Flame::Flat && away < 0.0);
    q.outline([92, 26, 14]);
    b.stamp(&q);
}

// ------------------------------------------------------------------ the lid: twelve corners, the same ones in every shape

const LID_OPEN: [P2; 12] = [
    (-37.0, 6.0),
    (-41.4, -23.9),
    (-38.1, -44.6),
    (-30.2, -54.9),
    (-19.0, -58.4),
    (-9.0, -54.9),
    (0.0, -45.7),
    (10.1, -37.7),
    (22.4, -33.1),
    (33.6, -25.0),
    (40.3, -13.5),
    (38.1, 6.0),
];
const LID_CAP: [P2; 12] = [
    (-30.0, -9.0),
    (-32.0, -15.0),
    (-29.0, -22.0),
    (-23.0, -28.0),
    (-14.0, -31.0),
    (-5.0, -31.0),
    (4.0, -29.0),
    (12.0, -27.0),
    (20.0, -24.0),
    (26.0, -20.0),
    (30.0, -14.0),
    (29.0, -9.0),
];
const LID_HIDE: [P2; 12] = [
    (-31.0, 9.0),
    (-34.0, -4.0),
    (-31.0, -18.0),
    (-24.0, -27.0),
    (-14.0, -31.0),
    (-5.0, -31.0),
    (4.0, -29.0),
    (13.0, -26.0),
    (21.0, -22.0),
    (28.0, -14.0),
    (33.0, -2.0),
    (31.0, 9.0),
];
/// An edge in soot.
const SOOTED: Rgb = [90, 84, 96];

pub(super) fn lid(b: &mut Board, s: &Look) {
    let shut = s.shut.clamp(0.0, 2.0);
    let shape = if shut <= 1.0 {
        morph(&LID_OPEN, &LID_CAP, shut)
    } else {
        morph(&LID_CAP, &LID_HIDE, shut - 1.0)
    };
    let mut p: Vec<P2> = shape
        .iter()
        .map(|q| {
            let r = turn(*q, s.lid_tilt, (0.0, 6.0));
            (r.0, r.1 - s.lid_lift)
        })
        .collect();
    if s.chip {
        // a corner is gone
        let (a, c, d) = (p[8], p[9], p[10]);
        p.splice(9..10, [lerp2(a, c, 0.5), (c.0 - 7.0, c.1 + 7.0), lerp2(c, d, 0.8)]);
    }
    let sooty = s.soot > 0.5;
    let edge = if sooty { SOOTED } else { RIM };
    let mut c = b.sub();
    c.poly(&p, if sooty { [36, 34, 40] } else { LAC[1] });
    if !sooty {
        // one wide and one narrow shine, cut off by the lid's own edge
        let n = p.len() as f64;
        let mid = (
            p.iter().map(|q| q.0).sum::<f64>() / n,
            p.iter().map(|q| q.1).sum::<f64>() / n,
        );
        let k = 1.0 - 0.45 * shut.min(1.0);
        let strip = |x: [f64; 4]| -> Vec<P2> {
            let y = [40.0, 40.0, -40.0, -40.0];
            let q: Vec<P2> = (0..4).map(|i| (mid.0 + x[i], mid.1 + y[i] * k)).collect();
            turned(&q, s.lid_tilt, mid)
        };
        let mut shine = b.sub();
        shine.poly(&strip([-27.0, -16.0, 0.0, -11.0]), LAC[2]);
        shine.poly(&strip([-12.0, -8.0, 8.0, 4.0]), LAC[3]);
        let mut inner = b.sub();
        let small: Vec<P2> = p.iter().map(|q| lerp2(*q, mid, 0.13)).collect();
        inner.poly_by(&small, INK, 0.0);
        c.stamp_in(&shine, &inner);
    }
    let last = if shut < 0.5 { p.len() - 3 } else { p.len() - 2 };
    for i in 1..=last {
        c.line(p[i], p[i + 1], 1.2, edge);
    }
    if shut < 0.5 {
        c.line(p[0], p[1], 1.2, edge);
    }
    c.outline2(INK);
    b.stamp(&c);
}

// ------------------------------------------------------------------ the mouth

/// The gum line: from the left end (0) to the right one (1); its ends are `bend` pixels higher than its middle.
fn arc(t: f64, bend: f64) -> P2 {
    let v = 2.0 * t - 1.0;
    (37.0 * v, 26.0 - bend * v * v)
}

/// White keys of the grin, C to G, and after which of an octave a black one follows.
const WHITES: usize = 12;
const BLACK_AFTER: [bool; 7] = [true, true, false, true, true, true, false];

fn grin(b: &mut Board, s: &Look) {
    let (white, groove) = if s.soot > 0.5 {
        ([198, 192, 196], [150, 144, 150])
    } else {
        (IV[0], IV[1])
    };
    let up = 14.0;
    let bend = s.bend;
    let dip = |t: f64| s.wave.map_or(0.0, |w| 4.0 * (1.0 - (t - w).abs() * 5.0).max(0.0));
    // how the keys fan out: they stand across the arc
    let fan = |t: f64| (2.0 * t - 1.0) * 2.0 * bend / 37.0;
    let mut c = b.sub();
    let top: Vec<P2> = (0..=24).map(|i| arc(f64::from(i) / 24.0, bend)).collect();
    let low: Vec<P2> = top
        .iter()
        .enumerate()
        .map(|(i, q)| (q.0 - 3.0 * fan(i as f64 / 24.0), q.1 + up))
        .collect();
    let gum: Vec<P2> = top
        .iter()
        .map(|q| (q.0, q.1 - 4.0))
        .chain(low.iter().rev().copied())
        .collect();
    c.poly(&gum, LAC[0]);
    for i in 0..WHITES {
        let (l, r) = (i as f64 / WHITES as f64, (i + 1) as f64 / WHITES as f64);
        let d = dip((l + r) / 2.0);
        let (p0, p1) = (arc(l, bend), arc(r, bend));
        let (q0, q1) = ((p0.0 - fan(l) * 3.0, p0.1 + up), (p1.0 - fan(r) * 3.0, p1.1 + up));
        if s.gaps[0] == i || s.gaps[1] == i {
            c.poly(&[p0, p1, q1, q0], [44, 12, 26]);
            continue;
        }
        let dn = |q: P2| (q.0, q.1 + d);
        c.poly(&[dn(p0), dn(p1), dn(q1), dn(q0)], white);
        c.line((q0.0 + 1.0, q0.1 + d - 1.0), (q1.0 - 1.0, q1.1 + d - 1.0), 1.6, groove);
        c.line(dn(p1), dn(q1), 1.0, IV[2]);
    }
    for i in 0..WHITES - 1 {
        if BLACK_AFTER[i % 7] && ![i, i + 1].iter().any(|g| s.gaps.contains(g)) {
            let t = (i + 1) as f64 / WHITES as f64;
            let ((x, y), d) = (arc(t, bend), dip(t));
            c.rod((x, y + d), (x - fan(t) * 1.8, y + 7.0 + d), 1.9, 1.9, EB[0]);
        }
    }
    let felt = if s.soot > 0.5 { [92, 40, 46] } else { FELT[0] };
    let line: Vec<P2> = top.iter().map(|q| (q.0, q.1 - 2.0)).collect();
    c.path(&line, 3.0, felt);
    c.outline(INK);
    b.stamp(&c);
}

/// The red felt that stays in its face while its teeth lie on the ropes.
pub(super) fn lip(b: &mut Board, s: &Look) {
    let mut c = b.sub();
    let p: Vec<P2> = (0..=16)
        .map(|i| {
            let v = 2.0 * f64::from(i) / 16.0 - 1.0;
            let zig = if i % 2 == 1 { s.zig } else { -s.zig };
            (s.wide * v, 28.0 - s.bend * v * v + zig)
        })
        .collect();
    let up = |d: f64| -> Vec<P2> { p.iter().map(|q| (q.0, q.1 - d)).collect() };
    c.path(&p, 8.0, FELT[1]);
    c.path(&up(1.0), 5.5, FELT[0]);
    c.path(&up(3.0)[1..16], 1.2, [255, 120, 124]);
    c.outline(INK);
    b.stamp(&c);
}

// ------------------------------------------------------------------ the case, the prop, the candle arms, the pedals

pub(super) fn case(b: &mut Board, sooty: bool) {
    let mut c = b.sub();
    c.poly(
        &[
            (-35.0, -3.0),
            (35.0, -3.0),
            (38.0, 8.0),
            (37.0, 22.0),
            (29.0, 28.0),
            (-29.0, 28.0),
            (-37.0, 22.0),
            (-38.0, 8.0),
        ],
        LAC[0],
    );
    c.line((-34.0, -1.0), (34.0, -1.0), 1.4, if sooty { SOOTED } else { RIM });
    c.outline(INK);
    b.stamp(&c);
}

/// The stick its lid stands on.
pub(super) fn prop(b: &mut Board) {
    let mut c = b.part((26.0, -15.0), 14.0, 26.0);
    c.line((29.0, 2.0), (23.0, -29.0), 2.0, [92, 104, 156]);
    c.disc((23.0, -30.0), 1.6, BRASS[1]);
    c.outline(INK);
    b.stamp(&c);
}

/// The candle arm on side `s` (-1, 1), moved by `d`. The top of its candle.
pub(super) fn arm(b: &mut Board, s: f64, wax: f64, d: P2) -> P2 {
    let p = (s * 33.0 + d.0, -9.0 + d.1);
    let mut c = b.part(p, 26.0, 30.0);
    c.path(
        &[
            (s * 27.0, 13.0),
            (s * 34.0, 12.0),
            (s * 35.0 + d.0 * 0.5, 3.0 + d.1 * 0.5),
            (p.0, p.1 + 2.0),
        ],
        3.2,
        BRASS[0],
    );
    c.line((s * 27.0, 12.0), (s * 33.0, 11.0), 1.0, BRASS[1]);
    c.outline(INK);
    let mut e = b.part(p, 26.0, 30.0);
    e.ellipse((p.0, p.1 + 1.0), 7.0, 2.6, BRASS[0]);
    e.line((p.0 - 5.0, p.1), (p.0 + 3.0, p.1), 1.0, BRASS[1]);
    let top = p.1 - wax;
    e.poly_by(
        &[(p.0 - 3.5, top), (p.0 + 3.5, top), (p.0 + 3.5, p.1), (p.0 - 3.5, p.1)],
        IV[0],
        0.0,
    );
    e.line((p.0 + 3.0, top + 1.0), (p.0 + 3.0, p.1 - 1.0), 1.4, IV[1]);
    // a drip
    let x = p.0 - 3.0 * s;
    e.line((x, top + 1.0), (x, top + (wax - 1.0).min(5.0)), 2.0, IV[0]);
    e.outline(INK);
    c.stamp(&e);
    b.stamp(&c);
    (p.0, top)
}

/// A grand's pedal, its toe down.
const FOOT: [P2; 10] = [
    (-2.5, -9.0),
    (2.5, -9.0),
    (3.5, -4.0),
    (6.0, 0.0),
    (6.5, 4.0),
    (4.5, 7.0),
    (-4.5, 7.0),
    (-6.5, 4.0),
    (-6.0, 0.0),
    (-3.5, -4.0),
];

/// One foot: a brass rod from its hip to the pedal at `at`, which is turned by `deg` (0: its toe to us).
pub(super) fn pedal(b: &mut Board, hip: P2, at: P2, deg: f64, k: f64) {
    let mid = lerp2(hip, at, 0.5);
    let far = ((hip.0 - at.0).abs().max((hip.1 - at.1).abs()) * 0.5 + 16.0).max(20.0);
    let mut c = b.part(mid, far, far);
    let p = placed(&turned(&FOOT, deg, (0.0, 0.0)), at, k);
    let top = lerp2(p[0], p[1], 0.5);
    // (a leg that reaches far is a strong one: it has to be seen on a telephone)
    let long = ((hip.0 - top.0).abs().max((hip.1 - top.1).abs()) / 60.0).min(1.0);
    c.line(hip, top, 3.0 + 1.6 * long, BRASS[2]);
    c.line(
        (hip.0 - 0.8 - 0.5 * long, hip.1),
        (top.0 - 0.8 - 0.5 * long, top.1),
        1.2 + 0.8 * long,
        BRASS[1],
    );
    c.outline(INK);
    let mut d = b.part(at, 14.0, 14.0);
    d.bevel(&p, BRASS, 1.8);
    d.outline(INK);
    c.stamp(&d);
    b.stamp(&c);
}

// ------------------------------------------------------------------ all of it

/// The mouth: the grin of keys, or only the lip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Mouth {
    #[default]
    Grin,
    Lip,
}

/// Where a foot is (from the middle of the ball) and how it is turned.
pub(super) type Foot = (P2, f64);

/// How it looks at one moment.
#[derive(Clone, Debug)]
pub(super) struct Look {
    /// The whole body, degrees; the lid: 0 open, 1 a cap, 2 pulled down over everything; how it is turned and lifted.
    pub(super) tilt: f64,
    pub(super) shut: f64,
    pub(super) lid_tilt: f64,
    pub(super) lid_lift: f64,
    pub(super) eyes: [Eye; 2],
    pub(super) size: f64,
    /// Pixels of candle left; how far each arm is moved.
    pub(super) wax: f64,
    pub(super) arms: [P2; 2],
    pub(super) mouth: Mouth,
    pub(super) bend: f64,
    pub(super) wide: f64,
    pub(super) zig: f64,
    /// White keys that are missing (99: none), a dip that runs through them (0 to 1).
    pub(super) gaps: [usize; 2],
    pub(super) wave: Option<f64>,
    pub(super) feet: [Foot; 2],
    pub(super) chip: bool,
    pub(super) soot: f64,
    /// The way a blow bends the flames.
    pub(super) away: f64,
    /// Its lid is down, and it looks out through the slit: where to (-1 to 1).
    pub(super) slit: Option<f64>,
    /// A hammer its foot holds by the head, to poke with: where the head and the end of the handle are (from the middle of the ball).
    pub(super) pole: Option<(P2, P2)>,
}

impl Default for Look {
    fn default() -> Look {
        Look {
            tilt: 0.0,
            shut: 0.0,
            lid_tilt: 0.0,
            lid_lift: 0.0,
            eyes: [eye(Flame::Tall, 0.0, 0); 2],
            size: 1.0,
            wax: 12.0,
            arms: [(0.0, 0.0); 2],
            mouth: Mouth::Grin,
            bend: 13.0,
            wide: 37.0,
            zig: 0.0,
            gaps: [99; 2],
            wave: None,
            feet: [((-11.0, 47.0), 8.0), ((11.0, 47.0), -8.0)],
            chip: false,
            soot: 0.0,
            away: 1.0,
            slit: None,
            pole: None,
        }
    }
}

impl Look {
    /// On the way from this one to `b`: the numbers glide, and what is one thing or the other changes halfway.
    pub(super) fn mix(&self, b: &Look, u: f64) -> Look {
        let near = if u < 0.5 { self } else { b };
        let foot = |i: usize| {
            let (p, q) = (self.feet[i], b.feet[i]);
            (lerp2(p.0, q.0, u), lerp(p.1, q.1, u))
        };
        let one = |i: usize| Eye {
            lean: lerp(self.eyes[i].lean, b.eyes[i].lean, u),
            ..near.eyes[i]
        };
        Look {
            tilt: lerp(self.tilt, b.tilt, u),
            shut: lerp(self.shut, b.shut, u),
            lid_tilt: lerp(self.lid_tilt, b.lid_tilt, u),
            lid_lift: lerp(self.lid_lift, b.lid_lift, u),
            eyes: [one(0), one(1)],
            size: lerp(self.size, b.size, u),
            wax: lerp(self.wax, b.wax, u),
            arms: [lerp2(self.arms[0], b.arms[0], u), lerp2(self.arms[1], b.arms[1], u)],
            bend: lerp(self.bend, b.bend, u),
            wide: lerp(self.wide, b.wide, u),
            zig: lerp(self.zig, b.zig, u),
            feet: [foot(0), foot(1)],
            soot: lerp(self.soot, b.soot, u),
            ..near.clone()
        }
    }
}

/// The board of the whole body, its ball's middle at `at` on the picture.
fn board(at: P2, s: &Look) -> Board {
    Board::new(at, 84, 84).tilt(s.tilt)
}

/// The legs, which may reach far: drawn on their own.
pub(super) fn legs(at: P2, s: &Look) -> Board {
    let far = s
        .feet
        .iter()
        .map(|(p, _)| *p)
        .chain(s.pole.map(|p| p.1))
        .map(|p| p.0.abs().max(p.1.abs()))
        .fold(60.0, f64::max);
    let r = far as i32 + 20;
    let mut b = Board::new(at, r, r);
    if let Some((head, end)) = s.pole {
        hammers::pole(&mut b, head, end);
    }
    for (i, (p, deg)) in s.feet.iter().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let hip = turn((side * 11.0, 28.0), s.tilt, (0.0, 0.0));
        pedal(&mut b, hip, *p, *deg, 1.0);
    }
    b
}

/// What is behind its ball: the legs, the open lid, the case, the prop.
pub(super) fn back(at: P2, s: &Look) -> Board {
    let mut b = board(at, s);
    let sooty = s.soot > 0.5;
    if s.shut < 0.5 {
        lid(&mut b, s);
    }
    case(&mut b, sooty);
    if s.shut < 0.5 {
        prop(&mut b);
    }
    b
}

/// What is in front of it: the lid as a cap, the mouth, the arms, the candles and the flames, or the lid over all of it.
pub(super) fn front(at: P2, s: &Look, t: f64) -> Board {
    let mut b = board(at, s);
    if (0.5..1.5).contains(&s.shut) {
        lid(&mut b, s);
    }
    match s.mouth {
        Mouth::Grin => grin(&mut b, s),
        Mouth::Lip => lip(&mut b, s),
    }
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let top = arm(&mut b, side, s.wax, s.arms[i]);
        if s.shut < 1.5 {
            flame(&mut b, s.eyes[i], top, s.size, t + 2.0 * i as f64, s.away);
        }
    }
    if s.shut >= 1.5 {
        lid(&mut b, s);
        let mut c = b.sub();
        c.poly(&[(-29.0, 9.0), (29.0, 9.0), (31.0, 11.5), (-31.0, 11.5)], LAC[0]);
        b.stamp(&c);
        if let Some(to) = s.slit {
            let mut q = b.sub();
            q.line((-23.0, 5.0), (23.0, 5.0), 5.0, [255, 150, 34]);
            q.line((-21.0, 5.0), (21.0, 5.0), 2.6, [255, 240, 170]);
            for x in [-9.0, 9.0] {
                let x = x + 6.0 * to;
                q.line((x, 4.0), (x, 6.0), 3.0, [40, 24, 30]);
            }
            q.outline(INK);
            b.stamp(&q);
        }
    }
    b
}
