//! The dog the enemy turns into: ears, a tail, hind legs that scratch, lumps, and the paw marks it leaves on itself. Drawn in
//! the enemy's own colour, so every opponent is its own dog. A pose ([`Mutt`]) is numbers only, in pixels from the ball's
//! middle; what it does when is in [`super::acts`].

use bf_core::dmath::{self, TAU};
use bf_picture::camera::V3;

use super::ink::{Fit, INK, Mask, P2, PINK, PLUM, Pen, WHITE, lerp, lerp_p, mix, pop};

/// What kind of dog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Breed {
    /// Long ears that hang (brass).
    #[default]
    Hound,
    /// Wide, wavy ones (woodwinds).
    Spaniel,
    /// Ears that stand up, their tips folded (strings).
    Pointed,
    /// Short ones, and heavy jowls it does not have to show (all the others).
    Bulldog,
}

impl Breed {
    pub(super) fn of(name: &str) -> Breed {
        const BRASS: [&str; 9] = [
            "TRUMPET",
            "TROMBONE",
            "TUBA",
            "HORN",
            "CORNET",
            "EUPHONIUM",
            "BUGLE",
            "CIMBASSO",
            "SOUSAPHONE",
        ];
        const REED: [&str; 11] = [
            "FLUTE",
            "PICCOLO",
            "CLARINET",
            "SAX",
            "OBOE",
            "BASSOON",
            "RECORDER",
            "SARRUSOPHONE",
            "SOPRILLO",
            "HARMONICA",
            "OCARINA",
        ];
        const STRING: [&str; 8] = [
            "VIOLIN", "VIOLA", "CELLO", "BASS", "HARP", "GUITAR", "BANJO", "ELECTRIC",
        ];
        let has = |all: &[&str]| all.iter().any(|w| name.contains(w));
        if name == "ENGLISH HORN" {
            Breed::Spaniel
        } else if has(&BRASS) {
            Breed::Hound
        } else if has(&REED) {
            Breed::Spaniel
        } else if has(&STRING) && !name.contains("DRUM") {
            Breed::Pointed
        } else {
            Breed::Bulldog
        }
    }
}

/// Its fur, from the enemy's colour.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Coat {
    pub(super) breed: Breed,
    fur: V3,
    light: V3,
    ear: V3,
    dark: V3,
    /// The lumps need a white rim: the ball is pink or red itself.
    rim: bool,
}

impl Coat {
    pub(super) fn of(name: &str, col: V3) -> Coat {
        // a very dark one is lifted until it stands off its outline
        let c: V3 = std::array::from_fn(|i| col[i].max([78.0, 72.0, 92.0][i]));
        let tone = |k: f64, by: V3| -> V3 { std::array::from_fn(|i| (c[i] * k + by[i]).min(255.0)) };
        Coat {
            breed: Breed::of(name),
            fur: c,
            light: mix(c, WHITE, 0.45),
            ear: tone(0.78, [14.0, 0.0, 8.0]),
            dark: tone(0.58, [26.0, 0.0, 14.0]),
            rim: c[0] > 190.0 && c[1] < 170.0,
        }
    }

    pub(super) fn ear(&self) -> V3 {
        self.ear
    }
}

/// An ear: from its root over its bend to its tip.
pub(super) type Ear = [P2; 3];
/// The right one of each pair (the left is its mirror).
const HANG: Ear = [(15.0, -16.0), (33.0, -22.0), (30.0, 10.0)];
const HALF: Ear = [(13.0, -17.0), (26.0, -32.0), (37.0, -14.0)];
const ALERT: Ear = [(12.0, -17.0), (19.0, -46.0), (39.0, -36.0)];
const OVER: Ear = [(13.0, -16.0), (17.0, -30.0), (10.0, 2.0)];
const FLOOR: Ear = [(14.0, 8.0), (28.0, 6.0), (41.0, 15.0)];

/// How the ears are held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ears {
    Hang,
    Half,
    Alert,
    Over,
    Floor,
}

/// A leg: hip, knee, paw, and which way its sole looks (radians, 0 to the right, down is plus). All at the hip: folded away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hind {
    pub(super) hip: P2,
    pub(super) knee: P2,
    pub(super) paw: P2,
    pub(super) sole: f64,
}

impl Hind {
    pub(super) const fn new(hip: P2, knee: P2, paw: P2, sole: f64) -> Hind {
        Hind { hip, knee, paw, sole }
    }

    /// Away: under the ball.
    const AWAY: Hind = Hind::new((8.0, 8.0), (10.0, 10.0), (10.0, 12.0), 1.57);

    fn out(&self) -> f64 {
        super::ink::dist(self.hip, self.paw)
    }
}

/// How the enemy stands there as a dog.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mutt {
    pub(super) off: P2,
    pub(super) sx: f64,
    pub(super) sy: f64,
    pub(super) turn: f64,
    /// The left ear and the right one, in the picture's sense.
    ears: [Ear; 2],
    /// Its hind legs: the left one and the right one (as if it were the right one: mirrored when it is drawn).
    pub(super) hind: [Hind; 2],
    /// Its front paws on the floor before it, or over its head: where, and how much of them is there.
    pub(super) front: P2,
    pub(super) paws: f64,
    /// Its four feet run on the spot.
    pub(super) runs: f64,
    /// The tail: how far it is up, how hard it wags.
    pub(super) tail: f64,
    pub(super) wag: f64,
    /// Which hind legs are drawn over the ball.
    pub(super) over: [bool; 2],
}

impl Mutt {
    pub(super) const REST: Mutt = Mutt {
        off: (0.0, 0.0),
        sx: 1.0,
        sy: 1.0,
        turn: 0.0,
        ears: [HANG, HANG],
        hind: [Hind::AWAY, Hind::AWAY],
        front: (11.0, 24.0),
        paws: 0.0,
        runs: 0.0,
        tail: 0.6,
        wag: 0.4,
        over: [false, false],
    };

    pub(super) fn ears(mut self, left: Ears, right: Ears) -> Mutt {
        let of = |e: Ears| match e {
            Ears::Hang => HANG,
            Ears::Half => HALF,
            Ears::Alert => ALERT,
            Ears::Over => OVER,
            Ears::Floor => FLOOR,
        };
        self.ears = [of(left), of(right)];
        self
    }

    /// Its hind leg on `side` (-1 the picture's left).
    pub(super) fn leg(mut self, side: f64, h: Hind) -> Mutt {
        self.hind[usize::from(side > 0.0)] = h;
        self
    }

    /// The tips of the ears moved by `d` pixels (the wind of its own way), the bends half as far.
    pub(super) fn blown(mut self, d: P2) -> Mutt {
        for (i, ear) in self.ears.iter_mut().enumerate() {
            let s = if i == 0 { -1.0 } else { 1.0 };
            for (q, w) in ear.iter_mut().skip(1).zip([0.45, 1.0]) {
                *q = (q.0 + s * d.0 * w, q.1 + d.1 * w);
            }
        }
        self
    }

    /// The mean of some of them.
    pub(super) fn mean(all: &[Mutt]) -> Mutt {
        let n = all.len().max(1) as f64;
        let f = |g: &dyn Fn(&Mutt) -> f64| all.iter().map(g).sum::<f64>() / n;
        let p = |g: &dyn Fn(&Mutt) -> P2| (f(&|m| g(m).0), f(&|m| g(m).1));
        let last = all.last().copied().unwrap_or(Mutt::REST);
        Mutt {
            off: p(&|m| m.off),
            sx: f(&|m| m.sx),
            sy: f(&|m| m.sy),
            turn: f(&|m| m.turn),
            ears: std::array::from_fn(|i| std::array::from_fn(|j| p(&|m| m.ears[i][j]))),
            hind: std::array::from_fn(|i| Hind {
                hip: p(&|m| m.hind[i].hip),
                knee: p(&|m| m.hind[i].knee),
                paw: p(&|m| m.hind[i].paw),
                sole: f(&|m| m.hind[i].sole),
            }),
            front: p(&|m| m.front),
            paws: f(&|m| m.paws),
            runs: f(&|m| m.runs),
            tail: f(&|m| m.tail),
            wag: last.wag,
            over: last.over,
        }
    }
}

/// How much of the dog has come out: its ears, its tail.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Grown {
    pub(super) ears: f64,
    pub(super) tail: f64,
}

/// One leg, from the hip to the pads. `s`: -1 for the picture's left.
pub(super) fn leg(pen: &mut Pen<'_>, f: &Fit, c: &Coat, h: &Hind, s: f64) {
    if h.out() < 9.0 {
        return;
    }
    let g = f.mirrored(s < 0.0);
    let (k, p) = (h.knee, h.paw);
    let hair = |a: P2, by: [P2; 3]| g.poly(&by.map(|d| (a.0 + d.0, a.1 + d.1)));
    let (co, si) = (dmath::cos(h.sole), dmath::sin(h.sole));
    // along the sole, and out of it
    let toe = |t: f64, out: f64| (p.0 - si * t + co * out, p.1 + co * t + si * out);
    let mut m = g
        .line(&[h.hip, k], 13.0)
        .or(&g.line(&[k, p], 9.0))
        .or(&hair(k, [(4.0, -4.0), (12.0, 5.0), (0.0, 7.0)]))
        .or(&hair(h.hip, [(6.0, 4.0), (9.0, 13.0), (14.0, 5.0)]))
        .or(&g.ell(p, 7.0, 11.0, h.sole));
    for t in [-8.0, 0.0, 8.0] {
        m = m.or(&g.ell(toe(t, 5.0), 4.0, 4.0, 0.0));
    }
    pen.obj(&m, c.light, Some(c.fur), (-2, -3), 2);
    pen.put(&g.ell(toe(0.0, 1.0), 3.4, 5.0, h.sole), PINK);
    for t in [-8.0, 0.0, 8.0] {
        pen.put(&g.ell(toe(t, 6.0), 2.0, 2.0, 0.0), PINK);
    }
}

/// One ear.
fn ear(pen: &mut Pen<'_>, f: &Fit, c: &Coat, e: &Ear, s: f64, grown: f64) {
    if grown <= 0.02 {
        return;
    }
    let k = pop(grown);
    let at = |q: P2| (e[0].0 + (q.0 - e[0].0) * k, e[0].1 + (q.1 - e[0].1) * k);
    // (short ears, and long wide ones, are the same line, cut or stretched)
    let (len, r0, r1) = match c.breed {
        Breed::Hound => (1.0, 5.5, 8.5),
        Breed::Spaniel => (0.94, 6.5, 10.5),
        Breed::Pointed => (1.0, 9.0, 2.6),
        Breed::Bulldog => (0.66, 6.0, 7.0),
    };
    let (a, b, z) = (e[0], at(e[1]), at(e[2]));
    let mut m = Mask::default();
    let g = f.mirrored(s < 0.0);
    for i in 0..=10 {
        let u = len * f64::from(i) / 10.0;
        let q = lerp_p(lerp_p(a, b, u), lerp_p(b, z, u), u);
        let r = lerp(r0, r1, u) * (0.5 + 0.5 * k);
        m = m.or(&g.ell(q, r, r, 0.0));
    }
    pen.obj(&m, c.ear, Some(c.dark), (if s < 0.0 { 2 } else { -2 }, -3), 2);
}

/// Two ears that look out of something, upright at the fit's origin.
pub(super) fn ears_out(pen: &mut Pen<'_>, f: &Fit, c: &Coat) {
    for s in [-1.0, 1.0] {
        ear(pen, f, c, &[(5.0, 6.0), (13.0, -26.0), (30.0, -12.0)], s, 1.0);
    }
}

/// What lies behind the ball: the tail, and a leg that is not on its own glass.
pub(super) fn behind(pen: &mut Pen<'_>, f: &Fit, c: &Coat, m: &Mutt, g: Grown, t: f64, back: f64) {
    if g.tail > 0.02 {
        // on the side away from the leg that works
        let s = -back;
        let w = dmath::sin(TAU * t * 5.0) * 9.0 * m.wag;
        let k = pop(g.tail);
        let (rx, ry) = (22.0 * m.sx, 22.0 * m.sy);
        let tip = (
            s * (rx * 0.75 + (18.0 + 4.0 * m.tail) * k) + w * 0.4,
            8.0 - (34.0 * m.tail) * k + w.abs() * 0.2 - ry * 0.1,
        );
        let mid = (s * (rx * 0.85 + 16.0 * k), 10.0);
        let mut mask = Mask::default();
        for i in 0..=8 {
            let u = f64::from(i) / 8.0;
            let q = lerp_p(lerp_p((s * rx * 0.7, 10.0), mid, u), lerp_p(mid, tip, u), u);
            let r = 4.0 + 2.6 * dmath::sin(u * 2.6);
            mask = mask.or(&f.ell(q, r, r, 0.0));
        }
        pen.obj(&mask, c.fur, Some(c.dark), (-2, -2), 2);
        pen.put(&f.ell(tip, 3.4, 3.4, 0.0), c.light);
    }
    if m.runs > 0.05 {
        // four feet, too fast to see: three ghosts of each
        for (i, x) in [-20.0, -9.0, 9.0, 20.0].into_iter().enumerate() {
            for j in 0..2 {
                let g = TAU * (t * 9.0 + 0.27 * i as f64 + 0.5 * f64::from(j));
                let q = (x + 7.0 * dmath::cos(g), 22.0 + 4.5 * dmath::sin(g));
                pen.obj(
                    &f.ell(q, 5.5 * m.runs, 4.0 * m.runs, 0.0),
                    if j == 0 { c.light } else { c.fur },
                    None,
                    (0, 0),
                    1,
                );
            }
        }
    }
    for (i, h) in m.hind.iter().enumerate().filter(|&(i, _)| !m.over[i]) {
        leg(pen, f, c, h, if i == 0 { -1.0 } else { 1.0 });
    }
}

/// What lies on the ball: the ears, the lumps, the paws it has over its head, a leg that is on its own glass.
pub(super) fn before(pen: &mut Pen<'_>, f: &Fit, c: &Coat, m: &Mutt, g: Grown, lumps: &[Lump]) {
    for (i, e) in m.ears.iter().enumerate() {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let e = e.map(|q| (q.0 * lerp(1.0, m.sx, 0.7), q.1 * lerp(1.0, m.sy, 0.7)));
        ear(pen, f, c, &e, s, g.ears);
    }
    for l in lumps {
        lump(pen, f, c, l);
    }
    for (i, h) in m.hind.iter().enumerate().filter(|&(i, _)| m.over[i]) {
        leg(pen, f, c, h, if i == 0 { -1.0 } else { 1.0 });
    }
    if m.paws > 0.05 {
        for s in [-1.0, 1.0] {
            let q = (s * m.front.0, m.front.1);
            pen.obj(
                &f.ell(q, 8.5 * m.paws, 6.0 * m.paws, 0.0),
                c.light,
                Some(c.fur),
                (0, -3),
                2,
            );
            for x in [-3.0, 3.0] {
                pen.put(
                    &f.line(&[(q.0 + x, q.1 + 0.5), (q.0 + x, q.1 + 4.0 * m.paws)], 1.4),
                    c.dark,
                );
            }
        }
    }
}

/// A flea bite: where, how big (1 as it stays), and how red.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lump {
    pub(super) at: P2,
    pub(super) k: f64,
}

fn lump(pen: &mut Pen<'_>, f: &Fit, c: &Coat, l: &Lump) {
    if l.k <= 0.05 {
        return;
    }
    let r = 5.6 * l.k;
    let m = f.ell(l.at, r, r * 0.92, 0.0);
    if c.rim {
        pen.put(&m.grow(3), WHITE);
    }
    pen.obj(&m, PINK, Some(PLUM), (-1, -2), 2);
    pen.put(
        &f.ell((l.at.0 - 0.3 * r, l.at.1 - 0.4 * r), 0.36 * r, 0.3 * r, 0.0),
        WHITE,
    );
}

/// The mark of a paw on its own glass, `r` pixels across, turned by `th`.
pub(super) fn mark(pen: &mut Pen<'_>, f: &Fit, at: P2, k: f64, th: f64) {
    if k <= 0.05 {
        return;
    }
    let (co, si) = (dmath::cos(th) * k, dmath::sin(th) * k);
    let q = |x: f64, y: f64| (at.0 + x * co - y * si, at.1 + x * si + y * co);
    let mut m = f.ell(q(0.0, 1.8), 3.6 * k, 2.9 * k, th);
    for (x, y) in [(-4.0, -2.2), (0.0, -4.0), (4.0, -2.2)] {
        m = m.or(&f.ell(q(x, y), 1.7 * k, 1.9 * k, 0.0));
    }
    pen.glaze(&m.grow(1), INK, 0.55);
    pen.put(&m, PINK);
}
