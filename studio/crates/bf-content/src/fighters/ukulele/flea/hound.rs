//! The giant dog of BLESS YOU, drawn as shapes: every number is in pixels from its NOSE, down is plus. What it does when is
//! [`super::sneeze`]; here is what it looks like doing it: a [`Face`], and any two of them can be mixed.

use bf_core::dmath;
use bf_picture::camera::V3;

use super::ink::{Fit, INK, Mask, P2, PINK, Pen, WHITE, lerp, lerp_p, rnd};

const NOSE: V3 = [84.0, 52.0, 72.0];
const FUR: V3 = [247.0, 228.0, 190.0];
const FUR_D: V3 = [214.0, 176.0, 134.0];
const BROWN: V3 = [166.0, 98.0, 58.0];
const BROWN_D: V3 = [118.0, 64.0, 48.0];
const TONGUE_D: V3 = [206.0, 78.0, 122.0];
/// The vet's cone: plastic, and its shade.
const CONE: V3 = [214.0, 234.0, 244.0];
const CONE_D: V3 = [160.0, 194.0, 216.0];

/// An ear, from its root round its tip and back; the right one (the left is its mirror).
type Ear = [P2; 9];
const HANG: Ear = [
    (34.0, -90.0),
    (52.0, -95.0),
    (68.0, -80.0),
    (77.0, -52.0),
    (77.0, -26.0),
    (66.0, -16.0),
    (54.0, -26.0),
    (49.0, -48.0),
    (42.0, -66.0),
];
const LIFT: Ear = [
    (34.0, -90.0),
    (48.0, -104.0),
    (70.0, -104.0),
    (87.0, -86.0),
    (90.0, -62.0),
    (80.0, -52.0),
    (68.0, -60.0),
    (58.0, -70.0),
    (44.0, -70.0),
];
const FLY: Ear = [
    (30.0, -78.0),
    (40.0, -94.0),
    (54.0, -106.0),
    (74.0, -114.0),
    (90.0, -110.0),
    (91.0, -98.0),
    (78.0, -88.0),
    (62.0, -78.0),
    (46.0, -66.0),
];
const BACK: Ear = [
    (34.0, -88.0),
    (50.0, -94.0),
    (68.0, -84.0),
    (82.0, -62.0),
    (92.0, -36.0),
    (88.0, -24.0),
    (74.0, -28.0),
    (58.0, -46.0),
    (44.0, -66.0),
];
const UP: Ear = [
    (24.0, -88.0),
    (30.0, -106.0),
    (44.0, -128.0),
    (56.0, -134.0),
    (64.0, -124.0),
    (63.0, -108.0),
    (58.0, -94.0),
    (52.0, -84.0),
    (42.0, -76.0),
];
const FLOP: Ear = [
    (26.0, -96.0),
    (44.0, -102.0),
    (58.0, -88.0),
    (58.0, -60.0),
    (50.0, -34.0),
    (34.0, -26.0),
    (20.0, -38.0),
    (17.0, -62.0),
    (20.0, -84.0),
];

/// An eye: how wide and tall, how far its lid is down (1: shut), how much higher the lid's inner end is, and the pupil: where
/// in the eye, how big.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Eye {
    size: P2,
    lid: f64,
    slant: f64,
    pupil: P2,
    r: f64,
}

const fn eye(w: f64, h: f64, lid: f64, slant: f64, px: f64, py: f64, r: f64) -> Eye {
    Eye {
        size: (w, h),
        lid,
        slant,
        pupil: (px, py),
        r,
    }
}

const SHUT: Eye = eye(17.0, 17.0, 1.0, 0.0, 0.0, 0.0, 0.0);

/// What its mouth does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mouth {
    /// Asleep, the tongue out of a corner.
    Slack,
    Tiny,
    /// Open, before a sneeze, and wide open.
    Ah,
    Aah,
    /// It had something to do, and it cannot remember what.
    Hm,
    Choo,
    Smile,
}

/// The whole head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Face {
    /// How far the head is lifted in its cone (minus: up), how much of its height above the nose is left (it leans back), how
    /// wide it is.
    dy: f64,
    up: f64,
    sx: f64,
    /// The left one on the picture first.
    eyes: [Eye; 2],
    /// How far the lower lids push up.
    low: f64,
    ears: [Ear; 2],
    /// The ears fall over the face instead of behind it.
    over: [bool; 2],
    pub(super) mouth: Mouth,
    /// How far the mouth is open, in pixels.
    open: f64,
    /// The brows' heights over the eyes, if it has any, and how they slant.
    brow: [Option<f64>; 2],
    slant: f64,
    /// 0 as they are, 1 and 2 flared.
    nostril: f64,
    /// The eyes are screwed shut, and it blows.
    tight: bool,
}

impl Face {
    /// How far its nose is off its place.
    pub(super) fn nose_dy(&self) -> f64 {
        self.dy
    }
}

pub(super) const ASLEEP: Face = Face {
    dy: 0.0,
    up: 1.0,
    sx: 1.0,
    eyes: [SHUT; 2],
    low: 0.0,
    ears: [HANG, HANG],
    over: [false, false],
    mouth: Mouth::Slack,
    open: 0.0,
    brow: [None, None],
    slant: 0.0,
    nostril: 0.0,
    tight: false,
};
pub(super) const AWAKE: Face = Face {
    eyes: [SHUT, eye(20.0, 23.0, 0.30, -2.0, -1.0, 5.0, 7.0)],
    ears: [HANG, LIFT],
    ..ASLEEP
};
/// The left pupil has seen it first.
pub(super) const ONE_CROSSED: Face = Face {
    eyes: [
        eye(21.0, 26.0, 0.0, 0.0, 12.0, 14.0, 7.0),
        eye(21.0, 26.0, 0.0, 0.0, 4.0, 1.0, 7.0),
    ],
    ears: [LIFT, LIFT],
    mouth: Mouth::Tiny,
    ..ASLEEP
};
pub(super) const CROSSED: Face = Face {
    eyes: [
        eye(21.0, 26.0, 0.0, 0.0, 12.0, 14.0, 7.0),
        eye(21.0, 26.0, 0.0, 0.0, -13.0, 11.0, 7.0),
    ],
    ..ONE_CROSSED
};
pub(super) const AH: Face = Face {
    dy: -12.0,
    up: 0.90,
    eyes: [
        eye(19.0, 17.0, 0.26, 5.0, 4.0, -9.0, 6.0),
        eye(19.0, 17.0, 0.20, 5.0, -4.0, -10.0, 6.0),
    ],
    low: 0.22,
    ears: [BACK, BACK],
    mouth: Mouth::Ah,
    open: 34.0,
    brow: [Some(-4.0), Some(-10.0)],
    slant: 5.0,
    nostril: 1.0,
    ..ASLEEP
};
pub(super) const AAH: Face = Face {
    dy: -24.0,
    up: 0.79,
    sx: 0.96,
    eyes: [
        eye(20.0, 20.0, 1.0, 0.0, 0.0, 0.0, 0.0),
        eye(20.0, 22.0, 0.76, 7.0, -3.0, 3.0, 5.0),
    ],
    low: 0.0,
    ears: [BACK, BACK],
    mouth: Mouth::Aah,
    open: 52.0,
    brow: [Some(6.0), Some(4.0)],
    slant: 6.0,
    nostril: 2.0,
    ..ASLEEP
};
pub(super) const FORGOT: Face = Face {
    eyes: [
        eye(19.0, 21.0, 0.34, -2.0, 5.0, 0.0, 6.0),
        eye(22.0, 27.0, 0.0, 0.0, 6.0, -12.0, 6.0),
    ],
    ears: [HANG, LIFT],
    mouth: Mouth::Hm,
    brow: [Some(2.0), None],
    ..ASLEEP
};
/// Both eyes on whoever played that note.
pub(super) const HEARD: Face = Face {
    eyes: [
        eye(22.0, 27.0, 0.0, 0.0, 0.0, 16.0, 5.0),
        eye(22.0, 27.0, 0.0, 0.0, 0.0, 16.0, 5.0),
    ],
    ears: [UP, UP],
    mouth: Mouth::Tiny,
    ..ASLEEP
};
pub(super) const CHOO: Face = Face {
    dy: -4.0,
    up: 0.88,
    sx: 1.03,
    ears: [FLY, FLY],
    mouth: Mouth::Choo,
    open: 36.0,
    nostril: 2.0,
    tight: true,
    ..ASLEEP
};
/// WHO WAS THAT? It looks `x` pixels to a side.
pub(super) const fn who(x: f64) -> Face {
    let e = eye(23.0, 27.0, 0.0, 0.0, x, 0.0, 4.0);
    Face {
        up: 0.82,
        eyes: [e, e],
        ears: [UP, UP],
        mouth: Mouth::Tiny,
        ..ASLEEP
    }
}
pub(super) const AGAIN: Face = Face {
    ears: [FLOP, HANG],
    over: [true, false],
    mouth: Mouth::Smile,
    ..ASLEEP
};

/// From one face to another: what can glide glides, the rest changes halfway.
pub(super) fn between(a: &Face, b: &Face, u: f64) -> Face {
    if u <= 0.0 {
        return *a;
    }
    if u >= 1.0 {
        return *b;
    }
    let l = |x: f64, y: f64| lerp(x, y, u);
    let near = if u < 0.5 { a } else { b };
    let eyes = std::array::from_fn(|i| {
        let (p, q) = (&a.eyes[i], &b.eyes[i]);
        Eye {
            size: lerp_p(p.size, q.size, u),
            lid: l(p.lid, q.lid),
            slant: l(p.slant, q.slant),
            pupil: lerp_p(p.pupil, q.pupil, u),
            r: l(p.r, q.r),
        }
    });
    let ears = std::array::from_fn(|i| std::array::from_fn(|j| lerp_p(a.ears[i][j], b.ears[i][j], u)));
    Face {
        dy: l(a.dy, b.dy),
        up: l(a.up, b.up),
        sx: l(a.sx, b.sx),
        eyes,
        low: l(a.low, b.low),
        ears,
        over: near.over,
        mouth: near.mouth,
        open: match (a.open > 0.0, b.open > 0.0) {
            (true, true) => l(a.open, b.open),
            _ => near.open,
        },
        brow: near.brow,
        slant: near.slant,
        nostril: l(a.nostril, b.nostril),
        tight: near.tight,
    }
}

/// What moves on it besides its face.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Alive {
    /// The bubble at its nose (pixels across, 0: none).
    pub(super) bubble: f64,
    /// Its right ear twitches, from 0 to 1.
    pub(super) twitch: f64,
    /// Its paws: 0 not there, 1 on the ropes; and how far apart they slide.
    pub(super) paws: f64,
    pub(super) slide: f64,
    /// How high it holds the right one (pixels).
    pub(super) thump: f64,
    /// It trembles, in pixels.
    pub(super) shiver: P2,
}

fn mirror(pts: &[P2]) -> Vec<P2> {
    pts.iter().map(|p| (-p.0, p.1)).collect()
}

/// The dog, its nose at the fit's origin. `front`: with its muzzle over its paws (awake); asleep the ring hides that.
#[allow(clippy::too_many_lines)]
pub(super) fn draw(pen: &mut Pen<'_>, at: &Fit, f: &Face, live: &Alive) {
    let k = at.ky;
    let head = Fit {
        o: (at.o.0 + live.shiver.0 * k, at.o.1 + (f.dy + live.shiver.1) * k),
        kx: at.kx * f.sx,
        up: f.up,
        ..*at
    };
    // the cone stays; only the head moves in it
    let cone = Fit {
        o: (at.o.0, at.o.1 + (f.dy / 3.0).max(-2.0) * k),
        ..*at
    };
    let (ax, ay, cy) = if f.tight {
        (92.0, 60.0, -50.0)
    } else {
        (91.0, 64.0, -48.0)
    };
    let ring = |d: f64| cone.ell((0.0, cy), ax - d, ay - d, 0.0);
    pen.obj(&ring(0.0), WHITE, None, (0, 0), 2);
    pen.put(&ring(3.0), PINK);
    pen.put(&ring(6.0), INK);
    let inner = ring(7.0);
    pen.put(&inner, CONE);
    pen.put(&cone.ell((0.0, cy + 6.0), ax - 24.0, ay - 16.0, 0.0), CONE_D);
    for deg in [196.0_f64, 222.0, 318.0, 344.0, 168.0, 12.0] {
        let g = deg.to_radians();
        let far = (dmath::cos(g) * ax, cy + dmath::sin(g) * ay);
        pen.put(&cone.line(&[(0.0, cy + 6.0), far], 1.2).and(&inner), WHITE);
    }
    for y in [-44.0, -28.0] {
        pen.obj(&cone.ell((80.0, y), 2.6, 2.6, 0.0), PINK, None, (0, 0), 1);
    }
    // the paws
    if live.paws > 0.02 {
        for s in [-1.0, 1.0] {
            let c = (
                s * (66.0 + 8.0 * live.slide),
                24.0 + 6.0 * live.slide + 14.0 * (1.0 - live.paws) - if s > 0.0 { live.thump } else { 0.0 },
            );
            pen.obj(&at.ell(c, 19.0, 12.0 * live.paws, 0.0), FUR, Some(FUR_D), (0, -5), 2);
            for t in [-7.0, s, 8.0] {
                pen.put(&at.line(&[(c.0 + t, c.1 + 3.0), (c.0 + t, c.1 + 10.0)], 2.0), INK);
            }
        }
    }
    // the ears, behind the skull
    let ear = |pen: &mut Pen<'_>, i: usize| {
        let mut pts = f.ears[i];
        if i == 1 && live.twitch > 0.0 {
            for (p, u) in pts.iter_mut().zip(&UP) {
                *p = lerp_p(*p, *u, 0.5 * live.twitch);
            }
        }
        let (pts, sh) = if i == 0 { (mirror(&pts), 4) } else { (pts.to_vec(), -4) };
        pen.obj(&head.blob(&pts), BROWN, Some(BROWN_D), (sh, -5), 2);
    };
    for i in 0..2 {
        if !f.over[i] {
            ear(pen, i);
        }
    }
    // the tuft, the skull with the bridge of the nose, the patch
    let tuft = [
        (-12.0, -92.0),
        (-11.0, -101.0),
        (-17.0, -107.0),
        (-6.0, -104.0),
        (-3.0, -112.0),
        (3.0, -103.0),
        (13.0, -109.0),
        (10.0, -100.0),
        (17.0, -98.0),
        (12.0, -90.0),
    ];
    pen.obj(&head.poly(&tuft), FUR, None, (0, 0), 2);
    let skull = head.ell((0.0, -63.0), 45.0, 37.0, 0.0).or(&head.poly(&[
        (-30.0, -50.0),
        (30.0, -50.0),
        (36.0, 2.0),
        (-36.0, 2.0),
    ]));
    pen.obj(&skull, FUR, None, (0, 0), 2);
    let patch = head.ell((30.0, -73.0), 27.0, 33.0, 0.0).and(&skull);
    pen.put(&patch, BROWN);
    pen.put(&skull.rim(-3, 0).and(&head.ell((0.0, -60.0), 60.0, 50.0, 0.0)), FUR_D);
    mouth(pen, &head, f, &patch);
    if f.tight {
        // the eyes screwed shut, wrinkles over the nose
        for s in [-1.0, 1.0] {
            for l in [
                [(11.0, -62.0), (40.0, -80.0)],
                [(11.0, -62.0), (42.0, -58.0)],
                [(10.0, -84.0), (30.0, -96.0)],
            ] {
                pen.put(&head.line(&l.map(|(x, y)| (s * x, y)), 5.0), INK);
            }
        }
        for (y, w) in [(-48.0, 10.0), (-40.0, 15.0), (-32.0, 20.0)] {
            pen.put(&head.line(&[(-w, y - 4.0), (0.0, y), (w, y - 4.0)], 2.0), BROWN_D);
        }
    } else {
        for i in 0..2 {
            if !f.over[i] {
                eye_of(pen, &head, f, i);
            }
        }
    }
    // the nose
    let nose = head.blob(&[
        (-34.0, -8.0),
        (-21.0, -19.0),
        (0.0, -20.0),
        (21.0, -19.0),
        (34.0, -8.0),
        (31.0, 8.0),
        (16.0, 16.0),
        (0.0, 19.0),
        (-16.0, 16.0),
        (-31.0, 8.0),
    ]);
    pen.obj(&nose, NOSE, None, (0, 0), 2);
    pen.put(&head.ell((-13.0, -13.0), 11.0, 3.4, 0.0).and(&nose), WHITE);
    let hole = (6.0 + 2.0 * f.nostril, 4.0 + 2.5 * f.nostril);
    for s in [-1.0, 1.0] {
        pen.put(&head.ell((s * 20.0, 5.0), hole.0, hole.1, s * -0.35).and(&nose), INK);
    }
    pen.put(&head.line(&[(0.0, 8.0), (0.0, 19.0)], 2.0), INK);
    for i in 0..2 {
        if f.over[i] {
            ear(pen, i);
        }
    }
    if live.bubble > 0.5 {
        let r = live.bubble;
        let c = (-26.0, 14.0 + 0.4 * r);
        pen.obj(&head.ell(c, r, r, 0.0), CONE, Some(CONE_D), (-2, -3), 1);
        pen.put(&head.ell((c.0 - 0.35 * r, c.1 - 0.4 * r), 2.0, 2.0, 0.0), WHITE);
    }
}

/// The lower jaw, what is in the mouth, and the jowls over it.
#[allow(clippy::too_many_lines)]
fn mouth(pen: &mut Pen<'_>, head: &Fit, f: &Face, patch: &Mask) {
    let quiet = matches!(f.mouth, Mouth::Slack | Mouth::Tiny | Mouth::Hm | Mouth::Smile);
    if quiet {
        pen.obj(&head.ell((0.0, 24.0), 25.0, 13.0, 0.0), FUR, Some(FUR_D), (0, -5), 2);
    }
    if f.mouth == Mouth::Slack {
        let tongue = [
            (8.0, 20.0),
            (22.0, 20.0),
            (25.0, 30.0),
            (20.0, 40.0),
            (12.0, 40.0),
            (8.0, 31.0),
        ];
        pen.obj(&head.blob(&tongue), PINK, Some(TONGUE_D), (-3, -2), 2);
        pen.put(&head.line(&[(16.0, 24.0), (16.0, 33.0)], 1.2), TONGUE_D);
    }
    if !quiet {
        let (d, w) = (
            f.open,
            match f.mouth {
                Mouth::Ah => 24.0,
                Mouth::Aah => 31.0,
                _ => 36.0,
            },
        );
        let jaw = head.ell((0.0, 14.0 + d * 0.55), w + 5.0, d * 0.55 + 7.0, 0.0);
        pen.obj(&jaw, FUR, Some(FUR_D), (0, -5), 2);
        let inside = head.ell((0.0, 14.0 + d * 0.45), w, d * 0.55 + 2.0, 0.0);
        pen.put(&inside, INK);
        if f.mouth == Mouth::Choo {
            let tongue = [
                (-15.0, 34.0),
                (0.0, 30.0),
                (15.0, 34.0),
                (20.0, 43.0),
                (14.0, 52.0),
                (0.0, 48.0),
                (-10.0, 53.0),
                (-19.0, 44.0),
            ];
            pen.obj(&head.blob(&tongue), PINK, Some(TONGUE_D), (0, -5), 1);
        } else {
            let y = 14.0 + d * 0.72;
            pen.put(&head.ell((0.0, y + 4.0), w * 0.72, d * 0.28, 0.0).and(&inside), PINK);
            pen.put(&head.line(&[(0.0, y), (0.0, y + 8.0)], 1.2).and(&inside), TONGUE_D);
        }
    }
    let choo = f.mouth == Mouth::Choo;
    let j = match f.mouth {
        Mouth::Ah => (26.0, 8.0, 28.0, 20.0),
        Mouth::Aah => (27.0, 4.0, 27.0, 18.0),
        Mouth::Choo => (44.0, -4.0, 30.0, 15.0),
        _ => (25.0, 11.0, 29.0, 22.0),
    };
    let rot = if choo { 0.31 } else { 0.0 };
    let mut jowls = head
        .ell((-j.0, j.1), j.2, j.3, rot)
        .or(&head.ell((j.0, j.1), j.2, j.3, -rot));
    if choo {
        for s in [-1.0, 1.0] {
            let hairs = [(60.0, -24.0), (80.0, -26.0), (72.0, -14.0), (84.0, -8.0), (60.0, 0.0)];
            jowls = jowls.or(&head.poly(&hairs.map(|(x, y)| (s * x, y))));
        }
    }
    pen.obj(&jowls, FUR, Some(FUR_D), (0, -5), 2);
    pen.put(
        &head.poly(&[(-28.0, -36.0), (28.0, -36.0), (35.0, -4.0), (-35.0, -4.0)]),
        FUR,
    );
    pen.put(
        &head
            .poly(&[(3.0, -46.0), (12.0, -46.0), (22.0, -30.0), (14.0, -30.0)])
            .and(patch),
        BROWN,
    );
    if quiet {
        pen.put(&head.line(&[(0.0, 18.0), (0.0, 31.0)], 2.0), INK);
    }
    if !choo {
        let dy = if quiet { 0.0 } else { -4.0 };
        for s in [-1.0, 1.0] {
            for (x, y) in [(41.0, 9.0), (46.0, 17.0), (36.0, 19.0)] {
                pen.put(&head.ell((s * x, y + dy), 1.4, 1.4, 0.0), BROWN_D);
            }
        }
    }
    let teeth: Option<[P2; 4]> = match f.mouth {
        Mouth::Ah => Some([(3.0, 24.0), (11.0, 22.0), (11.0, 27.0), (4.0, 29.0)]),
        Mouth::Aah => Some([(3.0, 22.0), (12.0, 22.0), (11.0, 31.0), (4.0, 31.0)]),
        Mouth::Choo => Some([(2.0, 17.0), (13.0, 17.0), (12.0, 28.0), (3.0, 28.0)]),
        _ => None,
    };
    if let Some(t) = teeth {
        for s in [-1.0, 1.0] {
            pen.obj(&head.poly(&t.map(|(x, y)| (s * x, y))), WHITE, None, (0, 0), 1);
        }
    }
    match f.mouth {
        Mouth::Tiny => {
            pen.put(&head.ell((0.0, 31.0), 6.0, 4.0, 0.0), INK);
            pen.put(&head.ell((0.0, 32.0), 3.0, 2.0, 0.0), TONGUE_D);
        }
        Mouth::Hm => pen.put(
            &head.line(&[(0.0, 31.0), (9.0, 32.0), (20.0, 28.0), (27.0, 20.0)], 3.0),
            INK,
        ),
        Mouth::Smile => {
            let l = [
                (-38.0, 14.0),
                (-34.0, 21.0),
                (-22.0, 27.0),
                (-8.0, 27.0),
                (0.0, 22.0),
                (8.0, 27.0),
                (22.0, 27.0),
                (34.0, 21.0),
                (38.0, 14.0),
            ];
            pen.put(&head.line(&l, 2.0), INK);
        }
        _ => {}
    }
}

/// One eye with its lids and its brow.
fn eye_of(pen: &mut Pen<'_>, head: &Fit, f: &Face, i: usize) {
    let s = if i == 0 { -1.0 } else { 1.0 };
    let (e, c) = (&f.eyes[i], (s * 26.0, -70.0));
    let (rx, ry) = e.size;
    let ball = head.ell(c, rx, ry, 0.0);
    let (fur, dark) = if i == 1 { (BROWN, BROWN_D) } else { (FUR, FUR_D) };
    if e.lid >= 0.97 {
        // a lid as big as the eye and one fat curve: asleep it hangs, before a sneeze it is squeezed upwards
        pen.put(&ball, fur);
        let (k, y) = if f.mouth == Mouth::Aah { (-7.0, 9.0) } else { (7.0, 3.0) };
        let l: Vec<P2> = (-8..=8)
            .map(|j| {
                let t = f64::from(j) / 8.0;
                (c.0 + 17.0 * t, c.1 + y + k * (1.0 - t * t).max(0.0).sqrt())
            })
            .collect();
        pen.put(&head.line(&l, 3.0), INK);
    } else {
        pen.obj(&ball, WHITE, None, (0, 0), 2);
        pen.put(&ball.minus(&head.ell((c.0 - s, c.1 + 3.0), rx, ry, 0.0)), CONE_D);
        let p = (c.0 + e.pupil.0, c.1 + e.pupil.1);
        let pupil = head.ell(p, e.r, e.r + 1.0, 0.0).and(&ball);
        pen.put(&pupil, INK);
        pen.put(&head.ell((p.0 - 2.0, p.1 - 3.0), 1.9, 1.9, 0.0).and(&pupil), WHITE);
        let k = head.ky;
        if f.low > 0.02 {
            // the lower lid pushes up: this is what makes it a sneeze
            let o = head.p((c.0, c.1 + ry - 2.0 * ry * f.low));
            let lid = ball.only(|x, y| {
                let u = (x as f64 + 0.5 - o.0) / (rx * k);
                y as f64 > o.1 + 4.0 * k * u * u
            });
            pen.put(&lid, fur);
            pen.put(&lid.rim(0, 2), INK);
        }
        if e.lid > 0.02 {
            let o = head.p((c.0, c.1 - ry + 2.0 * ry * e.lid));
            let edge = |x: i64| o.1 + s * (x as f64 + 0.5 - o.0) / rx * e.slant;
            pen.put(&ball.only(|x, y| (y as f64) < edge(x)), fur);
            pen.put(
                &ball.only(|x, y| (y as f64) < edge(x) && y as f64 >= edge(x) - 4.0),
                dark,
            );
            pen.put(
                &ball.only(|x, y| (y as f64) >= edge(x) && (y as f64) < edge(x) + 3.0),
                INK,
            );
        }
    }
    if let Some(b) = f.brow[i] {
        let y = c.1 - ry - 5.0 + 0.5 * b;
        let l = [
            (c.0 - s * 9.0, y - f.slant),
            (c.0 + s, y - 2.0),
            (c.0 + s * 10.0, y + f.slant),
        ];
        pen.put(&head.line(&l, 4.0), INK);
    }
}

/// The two puffs from its nostrils, `u` from 0 to 1.
pub(super) fn snort(pen: &mut Pen<'_>, at: &Fit, u: f64) {
    if u >= 1.0 {
        return;
    }
    let big = at.scaled(0.7 + 0.5 * u);
    for s in [-1.0, 1.0] {
        let q = |x: f64, y: f64| (s * x, y);
        let mut m = Mask::default();
        if u < 0.45 {
            m = big.poly(&[q(17.0, 7.0), q(26.0, 2.0), q(70.0, 4.0), q(72.0, 30.0), q(40.0, 50.0)]);
        }
        for (j, (x, y, r)) in [
            (72.0, 6.0, 8.0),
            (79.0, 17.0, 8.0),
            (73.0, 29.0, 8.0),
            (64.0, 38.0, 8.0),
            (52.0, 45.0, 8.0),
            (40.0, 48.0, 7.0),
        ]
        .into_iter()
        .enumerate()
        {
            // (they come apart, smaller and smaller)
            let r = r * (1.0 - u * (0.6 + 0.6 * rnd(j as u64, 3))).max(0.0);
            m = m.or(&big.ell(q(x, y), r, r, 0.0));
        }
        pen.obj(&m, WHITE, Some(CONE_D), (0, -4), 2);
    }
}
