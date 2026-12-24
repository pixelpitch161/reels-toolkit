//! BAD HAIR DAY: Medusa behind the ring, her ten blue snakes, her beams, how she turns to stone and falls to pieces; the blue snake
//! that lifts ours out by the scruff, and the one hair that is left over the back rope.
//!
//! Her origin is the bridge of her nose, between the eyes; x to the right, y down. Draw her on a canvas of her own, turn that grey
//! with [`petrify`], crack it with [`cracks`], break it with [`crumble`], lay it on the picture BEHIND the ring, and then draw the
//! two hairs that hang over the ropes again ([`Medusa::over_ropes`]).

use super::body::{Node, Paint, Skin, slices, tube};
use super::canvas::{Canvas, Pt, Rgb, STONE, poly_cells, whole};
use super::head::{Head, Jaw, Pose, Small, View, head_back, head_front, small_head};

const SKIN: [Rgb; 7] = [
    [8, 22, 24],
    [26, 62, 58],
    [50, 100, 84],
    [88, 146, 112],
    [136, 190, 138],
    [196, 228, 170],
    [236, 250, 214],
];
const LIP: Rgb = [124, 34, 66];
const LIP_HI: Rgb = [176, 70, 96];
const LIP_DK: Rgb = [84, 22, 48];
const GUMS: Rgb = [24, 6, 18];
const TOOTH: Rgb = [240, 242, 216];
const TOOTH_LOW: Rgb = [206, 212, 190];
const TUSK: Rgb = [255, 255, 244];
/// Her light.
const ACID: Rgb = [212, 255, 48];
const ACID_HI: Rgb = [250, 255, 214];
/// The eyes, from the bridge of the nose.
const EYE: i32 = 32;

/// Her eyes, with the brows that belong to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Eyes {
    #[default]
    Asleep,
    /// Open and glowing.
    Open,
    /// Wide with horror.
    Horror,
}

/// Her mouth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Mouth {
    #[default]
    Closed,
    Snarl,
    Open,
}

/// One of her hairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hair {
    pub head: Small,
    /// How far its lower half has swung to the right, in pixels.
    pub sway: i32,
    /// It is somewhere else: biting, or it got away.
    pub gone: bool,
}

/// The whole of her: `hair[0]` are the five on the left, `hair[1]` the five on the right, from the crown down; number 4 hangs over
/// the ropes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Medusa {
    pub eyes: Eyes,
    pub mouth: Mouth,
    pub hair: [[Hair; 5]; 2],
}

/// The sides, in the order of [`Medusa::hair`].
const SIDES: [i32; 2] = [-1, 1];

impl Medusa {
    /// `lid` 3: the hair sleeps; 0: it is awake.
    pub fn new(eyes: Eyes, mouth: Mouth, lid: u8) -> Medusa {
        let hair = Hair {
            head: Small {
                lid,
                tongue: lid < 3,
                ..Small::default()
            },
            sway: 0,
            gone: false,
        };
        Medusa {
            eyes,
            mouth,
            hair: [[hair; 5]; 2],
        }
    }

    /// Changes every hair: `f` gets the side (-1, 1), the number and the hair.
    pub fn each_hair(&mut self, mut f: impl FnMut(i32, usize, &mut Hair)) {
        for (side, five) in SIDES.into_iter().zip(&mut self.hair) {
            for (i, h) in five.iter_mut().enumerate() {
                f(side, i, h);
            }
        }
    }

    /// The hairs `numbers` hiss, on both sides.
    pub fn hissing(mut self, numbers: &[usize]) -> Medusa {
        self.each_hair(|_, i, h| h.head.open = numbers.contains(&i));
        self
    }

    /// Everything of her, on a canvas just big enough.
    pub fn picture(&self, at: Pt) -> Canvas {
        let mut c = Canvas::new(at.0 - 176, at.1 - 100, 353, 256);
        self.draw(&mut c, at);
        c
    }

    /// Draws all of her.
    pub fn draw(&self, c: &mut Canvas, at: Pt) {
        for i in [0, 1, 2, 4] {
            self.pair(c, at, i);
        }
        for s in SIDES {
            let p = tables::SCALP.map(|(a, b)| node(at, s, (a, b), 9.0));
            tube(c, &p, &HAIR_PAINT);
        }
        face(c, at, self.eyes, self.mouth);
        self.pair(c, at, 3);
    }

    /// The two hairs that hang over the ropes: again, after the ring.
    pub fn over_ropes(&self, c: &mut Canvas, at: Pt) {
        self.pair(c, at, 4);
    }

    fn pair(&self, c: &mut Canvas, at: Pt, i: usize) {
        for (side, five) in SIDES.into_iter().zip(&self.hair) {
            if !five[i].gone {
                one_hair(c, at, side, i, &five[i]);
            }
        }
    }
}

const HAIR_PAINT: Paint<'static> = Paint {
    skin: Skin::Blue,
    band: 22.0,
    first: super::body::FIRST_KEY,
    scales: false,
    belly_up: false,
    lumps: &[],
    behind: &[],
};

fn node(at: Pt, side: i32, (a, b): Pt, r: f64) -> Node {
    Node::new(f64::from(at.0 + side * a), f64::from(at.1 + b), 0.0, r)
}

/// How far the lower half of each hair hangs to the side when it rests, so that no two sides are alike.
const REST: [[i32; 5]; 2] = [[0, 3, -2, 2, -2], [4, -3, 3, -2, 3]];

/// A resting hair's nodes, root first.
fn hair_nodes(at: Pt, side: i32, i: usize, sway: i32) -> Vec<Node> {
    let (p, w) = (tables::HAIR[i], REST[usize::from(side > 0)][i] + sway);
    let last = (p.len() - 1) as f64;
    let nodes = p.iter().enumerate().map(|(j, &q)| {
        let mut n = node(at, side, q, 9.5 - 2.5 * j as f64 / last);
        if j > 1 {
            n.x += f64::from(w);
            n.y += f64::from(w.abs());
        }
        n
    });
    nodes.collect()
}

/// One hair, `side` -1 left or 1 right, number `i` from the crown down.
pub(super) fn one_hair(c: &mut Canvas, at: Pt, side: i32, i: usize, h: &Hair) {
    let p = hair_nodes(at, side, i, h.sway);
    tube(c, &p, &HAIR_PAINT);
    let end = p[p.len() - 1];
    let head = Small {
        mirror: side < 0,
        ..h.head
    };
    small_head(c, (whole(end.x), whole(end.y)), &head);
}

// ---- the face ----------------------------------------------------------------------------------------------------------------

/// Which half a shape is for (-1 the left only, 1 the right only: points are given for the right half; 0 both, 2 as given), its
/// colour, its points as x, y, x, y ...
type Row = (i8, Rgb, &'static [i8]);

fn points(at: Pt, side: i32, p: &[i8]) -> Vec<Pt> {
    p.as_chunks::<2>()
        .0
        .iter()
        .map(|q| (at.0 + side * i32::from(q[0]), at.1 + i32::from(q[1])))
        .collect()
}

fn rows(c: &mut Canvas, at: Pt, rows: &[Row]) {
    for &(half, col, p) in rows {
        let sides: &[i32] = match half {
            0 => &SIDES,
            -1 => &[-1],
            _ => &[1],
        };
        for &s in sides {
            c.poly(&points(at, s, p), col);
        }
    }
}

fn lines(c: &mut Canvas, at: Pt, p: &[i8], col: Rgb, w: i32) {
    for s in SIDES {
        c.path(&points(at, s, p), col, w);
    }
}

/// A box given for the right half, on side `s`.
fn half_rect(c: &mut Canvas, at: Pt, s: i32, (a0, b0, a1, b1): (i32, i32, i32, i32), col: Rgb) {
    let (p, q) = (at.0 + s * a0, at.0 + s * a1);
    c.rect(p.min(q), at.1 + b0, p.max(q), at.1 + b1, col);
}

/// Her face alone.
pub(super) fn face(c: &mut Canvas, at: Pt, eyes: Eyes, mouth: Mouth) {
    let (x, y) = at;
    let grown = |s: i32, q: &[i8]| {
        let (a, b) = (i32::from(q[0]), i32::from(q[1]));
        (x + (a * s * 103).div_euclid(100), y + b + if b > 0 { 2 } else { -2 })
    };
    let left = tables::FACE.as_chunks::<2>().0.iter().map(|q| grown(-1, q));
    let right = tables::FACE.as_chunks::<2>().0.iter().rev().map(|q| grown(1, q));
    c.poly(&left.chain(right).collect::<Vec<_>>(), SKIN[0]);
    rows(c, at, &[(0, SKIN[3], tables::FACE)]);
    rows(c, at, tables::BASE);
    if eyes != Eyes::Asleep {
        rows(c, at, tables::SOCKET);
    }
    match eyes {
        Eyes::Asleep => {
            rows(c, at, tables::BROW_CALM);
            rows(c, at, tables::LIDS_SHUT);
            for (i, p) in tables::LASHES.iter().enumerate() {
                lines(c, at, p, SKIN[0], if i == 0 { 2 } else { 1 });
            }
        }
        Eyes::Open => {
            rows(c, at, tables::BROW_ANGRY);
            lines(c, at, &[3, -20, 4, -10], SKIN[1], 2); // the frown
            rows(c, at, &[(0, ACID, tables::EYE_OPEN), (0, ACID_HI, tables::EYE_CORE)]);
            rows(c, at, &[(0, [20, 60, 40], &[29, -8, 33, -8, 33, 6, 29, 6])]);
        }
        Eyes::Horror => {
            rows(c, at, tables::BROW_FEAR);
            for s in SIDES {
                let round = tables::EYE_WIDE.as_chunks::<2>().0.iter().map(|q| {
                    let (a, b) = (i32::from(q[0]), i32::from(q[1]));
                    (
                        x + s * (a + if a > 30 { 1 } else { -1 }),
                        y + b + if b > 0 { 1 } else { -1 },
                    )
                });
                c.poly(&round.collect::<Vec<_>>(), SKIN[0]);
            }
            rows(c, at, &[(0, [240, 244, 226], tables::EYE_WIDE)]);
            for s in SIDES {
                let x = x + EYE * s;
                c.disc(x, y - 2, 6, SKIN[1]);
                c.disc(x, y - 2, 5, ACID);
                c.rect(x - 1, y - 4, x, y, [10, 20, 10]);
            }
        }
    }
    lines(c, at, &[13, 22, 8, 29], SKIN[1], 1);
    match mouth {
        Mouth::Closed => {
            rows(c, at, tables::CHIN);
            rows(c, at, tables::MOUTH_CLOSED);
            lines(c, at, &[0, 48, 8, 47, 16, 47, 27, 46], LIP_DK, 1);
        }
        Mouth::Snarl => {
            lines(c, at, &[16, 20, 27, 30, 34, 44], SKIN[1], 2);
            rows(c, at, tables::CHIN);
            rows(c, at, tables::MOUTH_SNARL);
            for s in SIDES {
                for a in [1, 7] {
                    half_rect(c, at, s, (a, 35, a + 4, 40), TOOTH);
                }
                for a in [2, 8] {
                    half_rect(c, at, s, (a, 47, a + 3, 50), TOOTH_LOW);
                }
                c.mass(&points(at, s, &[13, 34, 20, 35, 17, 49]), TUSK, SKIN[0]);
            }
        }
        Mouth::Open => {
            lines(c, at, &[16, 20, 25, 32, 28, 50], SKIN[1], 2);
            rows(c, at, tables::MOUTH_OPEN);
            for s in SIDES {
                half_rect(c, at, s, (1, 35, 5, 39), TOOTH);
                c.mass(&points(at, s, &[7, 35, 13, 37, 10, 49]), TUSK, SKIN[0]);
            }
        }
    }
}

// ---- stone -------------------------------------------------------------------------------------------------------------------

/// Turns everything on her canvas grey that lies within `r` px of one of her eyes (0 at the hit, 90 the face, 190 the last hair).
/// The front is ragged and runs three pixels white.
pub(super) fn petrify(layer: &mut Canvas, at: Pt, r: i32) {
    layer.recolour(|x, y, q| {
        let d = |s: i32| (x - at.0 + s * EYE).pow(2) + (y - at.1).pow(2);
        let d = d(1).min(d(-1));
        let r1 = r + (x.div_euclid(5) * 7 + y.div_euclid(4) * 11).rem_euclid(5) * 2;
        if d <= (r1 - 3).pow(2) || (d <= r1 * r1 && r >= 190) {
            let g = (i32::from(q[0]) * 35 + i32::from(q[1]) * 50 + i32::from(q[2]) * 15) / 100;
            STONE[(g / 30).min(7) as usize]
        } else if d <= r1 * r1 {
            [255, 255, 232]
        } else {
            q
        }
    });
}

/// How many cracks there are.
pub(super) const CRACKS: usize = tables::CRACKS.len();

/// The first `n` cracks in the stone face.
pub(super) fn cracks(c: &mut Canvas, at: Pt, n: usize) {
    for p in tables::CRACKS.iter().take(n) {
        c.path(&points((at.0 + 1, at.1), 1, p), STONE[7], 1);
        c.path(&points(at, 1, p), STONE[0], 2);
    }
}

/// The middles of the pieces she breaks into, from her nose. The forehead, the cheeks, the jaw, then the hair on both sides.
const PIECES: [Pt; 20] = [
    (-34, -46),
    (4, -58),
    (38, -40),
    (-36, 0),
    (2, 4),
    (38, 4),
    (-42, 36),
    (0, 34),
    (42, 32),
    (-16, 66),
    (18, 68),
    (-60, -84),
    (60, -86),
    (-98, -52),
    (100, -48),
    (-122, 10),
    (124, 14),
    (-92, 58),
    (94, 64),
    (150, 108),
];

/// Which piece a place belongs to: the nearest middle, so that stone breaks along straight lines.
fn piece(x: i32, y: i32) -> usize {
    let far = |p: &Pt| (x - p.0).pow(2) + (y - p.1).pow(2);
    // the last one stands for both lowest hairs
    let near = (0..PIECES.len()).min_by_key(|&i| far(&PIECES[i])).unwrap_or(0);
    if near == 17 && far(&(-150, 108)) < far(&PIECES[17]) {
        PIECES.len()
    } else {
        near
    }
}

/// She falls to pieces: `u` from 0 (whole) to 1 (everything is gone behind the ring). `layer` is her grey, cracked canvas. The jaw
/// goes first and what it carried follows; the pieces drop 380 px, drift apart and turn a little, and dust stands where she was.
pub(super) fn crumble(layer: &Canvas, at: Pt, u: f64) -> Canvas {
    let u = u.clamp(0.0, 1.0);
    let mut out = Canvas::new(layer.x0 - 24, layer.y0, layer.w + 48, layer.h + 170);
    let labels: Vec<u8> = (0..layer.w * layer.h)
        .map(|i| piece(layer.x0 + i % layer.w - at.0, layer.y0 + i / layer.w - at.1) as u8)
        .collect();
    let label = |x: i32, y: i32| {
        let (i, j) = (x - layer.x0, y - layer.y0);
        let inside = i >= 0 && j >= 0 && i < layer.w && j < layer.h;
        if inside {
            labels[(j * layer.w + i) as usize]
        } else {
            u8::MAX
        }
    };
    let mut boxes = [(i32::MAX, i32::MAX, i32::MIN, i32::MIN); PIECES.len() + 1];
    layer.each(|x, y, _, _| {
        let b = &mut boxes[usize::from(label(x, y))];
        *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
    });
    // the highest pieces first, so that the lower ones fall in front of them
    let mut order: Vec<usize> = (0..boxes.len()).filter(|&i| boxes[i].0 <= boxes[i].2).collect();
    order.sort_by_key(|&i| boxes[i].3);
    for i in order {
        let fall = Fall::of(i, u);
        drop_piece(&mut out, layer, boxes[i], &fall, |x, y| usize::from(label(x, y)) == i);
    }
    dust(&mut out, at, u);
    out
}

/// Where a piece is on its way down.
struct Fall {
    dx: f64,
    dy: f64,
    /// Cosine and sine of how far it has turned.
    turn: (f64, f64),
}

impl Fall {
    fn of(i: usize, u: f64) -> Fall {
        let (x, y) = PIECES.get(i).copied().unwrap_or((-150, 108));
        // the lower, the sooner; the hair a little after the face it hangs on
        let late = 0.30 - 0.0018 * f64::from(y + 90) + if x.abs() > 60 { 0.10 } else { 0.0 } + 0.02 * (i % 3) as f64;
        let t = ((u - late) / (1.0 - late)).clamp(0.0, 1.0);
        let loose = (u / late.max(0.05)).min(1.0); // it cracks loose first
        let way = [1.0, -1.0, 0.6, -0.7][i % 4];
        let a = way * (0.03 * loose + 0.75 * t);
        // a small angle: these two series are exact enough
        let (cos, sin) = (1.0 - a * a / 2.0 + a * a * a * a / 24.0, a - a * a * a / 6.0);
        Fall {
            dx: f64::from(x) * (0.02 * loose + 0.22 * t) + 6.0 * way * t,
            dy: 2.0 * loose + 380.0 * t * t,
            turn: (cos, sin),
        }
    }
}

/// Draws one piece of `layer` (the pixels in the box `b` that are `mine`) where it has fallen to, with a dark lower and a light upper
/// edge.
fn drop_piece(out: &mut Canvas, layer: &Canvas, b: (i32, i32, i32, i32), f: &Fall, mine: impl Fn(i32, i32) -> bool) {
    let (mx, my) = (f64::from(b.0 + b.2) / 2.0, f64::from(b.1 + b.3) / 2.0);
    let (cos, sin) = f.turn;
    let (rx, ry) = (f64::from(b.2 - b.0) / 2.0 + 1.0, f64::from(b.3 - b.1) / 2.0 + 1.0);
    let (hx, hy) = (rx * cos.abs() + ry * sin.abs(), rx * sin.abs() + ry * cos.abs());
    let (cx, cy) = (mx + f.dx, my + f.dy);
    let solid = |x: i32, y: i32| layer.get(x, y).filter(|_| mine(x, y));
    let whole_yet = f.dy <= 0.0;
    for y in whole(cy - hy).max(out.y0)..=whole(cy + hy).min(out.y0 + out.h - 1) {
        for x in whole(cx - hx).max(out.x0)..=whole(cx + hx).min(out.x0 + out.w - 1) {
            let (a, b) = (f64::from(x) - cx, f64::from(y) - cy);
            let (sx, sy) = (whole(mx + a * cos + b * sin), whole(my - a * sin + b * cos));
            if let Some(col) = solid(sx, sy) {
                let cut = |i: i32, j: i32| !mine(sx + i, sy + j) && layer.amount(sx + i, sy + j) > 0;
                let col = if whole_yet {
                    col
                } else if cut(0, 1) || cut(1, 0) {
                    STONE[0]
                } else if cut(0, -1) || cut(-1, 0) {
                    STONE[7]
                } else {
                    col
                };
                out.px(x, y, col);
            }
        }
    }
}

/// The dust that wells up all along the back ropes while she falls, hangs there as one bank, and thins out.
fn dust(c: &mut Canvas, at: Pt, u: f64) {
    /// The distance between two puffs, and how many there are to either side.
    const GAP: i32 = 17;
    const SIDE: i32 = 10;
    let puffs = [1, 0]
        .into_iter()
        .flat_map(|row| (-SIDE..=SIDE).map(move |i| (i, row)))
        .filter_map(|(i, row)| {
            let odd = (i * 7 + row * 5).rem_euclid(6);
            // first where the jaw comes down, last at the corners
            let from = 0.10 + 0.021 * f64::from(i.abs()) + 0.10 * f64::from(row) + 0.015 * f64::from(odd);
            let t = ((u - from) / (1.0 - from)).clamp(0.0, 1.0);
            let big = soft((t / 0.45).min(1.0)) * f64::from(15 + odd - row * 2 - i.abs() / 2);
            let x = i * GAP + row * 8;
            let y = f64::from(66 + x.abs() * 66 / 100 - row * 13 + odd) - 26.0 * t;
            (t > 0.0).then(|| (at.0 + x, at.1 + whole(y), whole(big)))
        });
    let mut own = Canvas::new(c.x0, c.y0, c.w, c.h);
    own.billow(&puffs.collect::<Vec<_>>(), [[60, 62, 66], [78, 80, 84], [94, 96, 100]]);
    own.fade(
        whole(86.0 * (1.0 - soft(((u - 0.62) / 0.38).clamp(0.0, 1.0)))) as u32,
        100,
    );
    c.stamp(&own);
}

// ---- her light ---------------------------------------------------------------------------------------------------------------

/// The two beams from her eyes to the floor: the left one ends on `spots.0`, the right one on `spots.1` (the enemy's middle when they
/// have closed on it). `clear` is false where her face is: there only the edges are drawn. The light is see-through.
pub(super) fn beams(c: &mut Canvas, at: Pt, spots: (Pt, Pt), clear: impl Fn(i32, i32) -> bool) {
    let mut lit = Lit::new(c);
    let apart = (spots.0.0 - spots.1.0).abs() + (spots.0.1 - spots.1.1).abs();
    // far apart each has a spot of its own; as they close they run into one wide one
    let one = 1.0 - (f64::from(apart) / 40.0).min(1.0);
    let (rx, shift) = (36 + whole(8.0 * one), whole(8.0 * (1.0 - one)));
    for (s, (ex, ey)) in [(-1, spots.0), (1, spots.1)] {
        let (x, y) = (at.0 + EYE * s, at.1 + 4);
        lit.next += 1;
        poly_cells(
            &[
                (x - 6, y),
                (x + 6, y),
                (ex + 8 * s + 28, ey + 20),
                (ex + 8 * s - 28, ey + 20),
            ],
            |x, y| lit.beam(x, y),
        );
        for j in -23..=23 {
            for i in (-rx..=rx).filter(|i| i * i * 23 * 23 + j * j * rx * rx <= (23 * rx) * (23 * rx)) {
                lit.spot(ex + 8 * s + i - (8 - shift) * s, ey + 16 + j);
            }
        }
    }
    lit.paint(c, clear);
}

/// Which pixels a beam lies on: 0 none, 1 one, 2 both.
struct Lit {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    n: Vec<u8>,
    /// The beam that lit a pixel last, so that none counts twice.
    by: Vec<u8>,
    next: u8,
}

impl Lit {
    fn new(c: &Canvas) -> Lit {
        // one pixel more all round, so that a beam that leaves the window has no edge along its border
        let (w, h) = (c.w + 2, c.h + 2);
        Lit {
            x0: c.x0 - 1,
            y0: c.y0 - 1,
            w,
            h,
            n: vec![0; (w * h) as usize],
            by: vec![0; (w * h) as usize],
            next: 0,
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let (i, j) = (x - self.x0, y - self.y0);
        (i >= 0 && j >= 0 && i < self.w && j < self.h).then(|| (j * self.w + i) as usize)
    }

    fn beam(&mut self, x: i32, y: i32) {
        if let Some(i) = self.at(x, y).filter(|&i| self.by[i] != self.next) {
            self.by[i] = self.next;
            self.n[i] += 1;
        }
    }

    fn spot(&mut self, x: i32, y: i32) {
        if let Some(i) = self.at(x, y) {
            self.n[i] = self.n[i].max(1);
        }
    }

    fn paint(&self, c: &mut Canvas, clear: impl Fn(i32, i32) -> bool) {
        for y in c.y0..c.y0 + c.h {
            for x in c.x0..c.x0 + c.w {
                let n = |x: i32, y: i32| self.at(x, y).map_or(1, |i| self.n[i]);
                let here = n(x, y);
                if here == 0 {
                    continue;
                }
                if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(a, b)| n(x + a, y + b) == 0)
                {
                    c.px(x, y, ACID);
                } else if clear(x, y) {
                    c.mix(x, y, ACID, if here == 1 { 38 } else { 60 }, 100);
                }
            }
        }
    }
}

/// The same light thrown back: a bar from the clean glass of the ball at `ball` into each of her eyes, and a flash on the glass.
pub(super) fn rebound(c: &mut Canvas, at: Pt, ball: Pt) {
    for s in SIDES {
        let (a, b) = ((ball.0 - 6 * s, ball.1 - 14), (at.0 + EYE * s, at.1));
        c.line(a, b, [40, 60, 10], 7);
        c.line(a, b, ACID, 5);
        c.line(a, b, [255, 255, 240], 2);
    }
    let flash = [
        (-3, -14),
        (0, -34),
        (3, -14),
        (22, -11),
        (3, -8),
        (0, 10),
        (-3, -8),
        (-22, -11),
    ];
    c.poly(&flash.map(|(a, b)| (ball.0 + a, ball.1 + b)), [255, 255, 240]);
}

// ---- blue snakes that go somewhere -------------------------------------------------------------------------------------------

/// The top back rope as a line on the screen; what is behind it is hidden below it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rope {
    pub a: (f64, f64),
    pub b: (f64, f64),
}

impl Rope {
    /// Its height on the screen over `x`.
    pub fn y(&self, x: f64) -> f64 {
        let wide = self.b.0 - self.a.0;
        if wide.abs() < 1e-6 {
            return self.a.1;
        }
        self.a.1 + (self.b.1 - self.a.1) * (x - self.a.0) / wide
    }
}

/// A blue snake on its way to bite something: draw [`Reach::back`], the thing in its jaws, [`Reach::front`].
#[derive(Clone, Debug)]
pub(super) struct Reach {
    path: Vec<Node>,
    /// The rope it comes over, if it does; and whether its head is still behind it.
    rope: Option<(Rope, bool)>,
    joint: Pt,
    pub head: Head,
}

/// 0 to 1 and back into a soft start and a soft end.
fn soft(u: f64) -> f64 {
    u * u * (3.0 - 2.0 * u)
}

fn between(a: (f64, f64), b: (f64, f64), u: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// Where along a neck its nodes are.
const NECK: [f64; 6] = [0.0, 0.3, 0.55, 0.8, 0.95, 1.0];

impl Reach {
    /// The rest of the neck, from `from` (which it leaves in the direction `out`) to the head whose mouth is at `mouth`; half as thick
    /// as `r` says at its two ends.
    fn neck(from: (f64, f64), out: (f64, f64), mouth: (f64, f64), head: Head, r: (f64, f64)) -> Reach {
        let m = head.pose.mouth(head.jaw);
        let joint = (whole(mouth.0) - m.0, whole(mouth.1) - m.1);
        let (jx, jy) = (f64::from(joint.0), f64::from(joint.1));
        let (nx, ny) = head.pose.neck();
        let far = dist((jx, jy), from);
        let stem = (0.32 * far).clamp(14.0, 70.0);
        let root = (from.0 + out.0 * stem, from.1 + out.1 * stem);
        let nape = (jx + nx * stem * 0.8, jy + ny * stem * 0.8);
        let mid = between(root, nape, 0.5);
        let bow = (0.18 * far).min(26.0);
        let mid = (mid.0 + (out.0 + nx) * 0.5 * bow, mid.1 + (out.1 + ny) * 0.5 * bow);
        let way = [from, root, mid, nape, (jx + nx * 8.0, jy + ny * 8.0), (jx, jy)];
        let path = NECK
            .iter()
            .zip(way)
            .map(|(u, p)| Node::new(p.0, p.1, 0.0, r.0 + (r.1 - r.0) * u));
        Reach {
            path: path.collect(),
            rope: None,
            joint,
            head,
        }
    }

    /// Bends the neck towards other places for its nodes: `much` 0 not at all, 1 all the way.
    fn bend(&mut self, to: [(f64, f64); 6], much: f64) {
        for (n, to) in self.path.iter_mut().zip(to) {
            (n.x, n.y) = between((n.x, n.y), to, much);
        }
    }

    /// Where its mouth is.
    #[cfg(test)]
    pub fn mouth(&self) -> Pt {
        let m = self.head.pose.mouth(self.head.jaw);
        (self.joint.0 + m.0, self.joint.1 + m.1)
    }

    /// The neck, and the inside of the mouth.
    pub fn back(&self, c: &mut Canvas) {
        let mut own = Canvas::new(c.x0, c.y0, c.w, c.h);
        let t = tube(&mut own, &self.path, &HAIR_PAINT);
        if let Some((rope, _)) = self.rope {
            // it is behind the rope up to where it is wholly above it for the first time
            let over = t
                .slices
                .0
                .iter()
                .find(|s| s.y + s.r < rope.y(s.x))
                .map_or(f64::MAX, |s| s.arc);
            own.clear_where(|x, y, _| f64::from(y) > rope.y(f64::from(x)) && t.before(x, y, over));
        }
        c.stamp(&own);
        self.half(c, head_back);
    }

    /// The jaws and the head.
    pub fn front(&self, c: &mut Canvas) {
        self.half(c, head_front);
    }

    fn half(&self, c: &mut Canvas, draw: fn(&mut Canvas, Pt, &Head)) {
        if let Some((rope, true)) = self.rope {
            let mut own = Canvas::new(self.joint.0 - 70, self.joint.1 - 70, 141, 141);
            draw(&mut own, self.joint, &self.head);
            own.clear_where(|x, y, _| f64::from(y) > rope.y(f64::from(x)));
            c.stamp(&own);
        } else {
            draw(c, self.joint, &self.head);
        }
    }
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt()
}

fn blue(pose: Pose, jaw: Jaw) -> Head {
    Head {
        pose,
        jaw,
        brow: true,
        skin: Skin::Blue,
        ..Head::default()
    }
}

/// When the blue snake looks over the rope: before that it is behind it.
pub(super) const PEEP: f64 = 0.35;

/// The blue snake that comes over the back `rope` at `x` and takes ours by the scruff of its neck, which is at `to`: `u` from 0 (all of
/// it behind the rope) over [`PEEP`] (it looks over it) to 1 (its teeth are there). While it carries ours let `to` be the scruff and
/// `u` 1; when it goes down behind the rope again, `u` back from [`PEEP`] to 0.
pub(super) fn scruff(rope: Rope, x: f64, to: Pt, u: f64, jaw: Jaw) -> Reach {
    let u = u.clamp(0.0, 1.0);
    let to = (f64::from(to.0), f64::from(to.1));
    let side = if to.0 < x { -1.0 } else { 1.0 };
    // the look over the rope: all of its head is above it
    let px = x + side * 26.0;
    let peep = (px, rope.y(px - 22.0).min(rope.y(px + 22.0)) - 12.0);
    let mouth = if u < PEEP {
        between((px, peep.1 + 96.0), peep, soft(u / PEEP))
    } else {
        between(peep, to, soft((u - PEEP) / (1.0 - PEEP)))
    };
    let head = blue(
        Pose {
            view: View::Toward,
            mirror: side < 0.0,
            ..Pose::RIGHT
        },
        jaw,
    );
    let m = head.pose.mouth(jaw);
    let j = (mouth.0 - f64::from(m.0), mouth.1 - f64::from(m.1));
    // close to its foot the neck is a hook: up beside the foot and round in a circle of 23 px into the head
    let hook = |right: f64, up: f64| (j.0 - side * right, j.1 - up);
    let foot = (x, (rope.y(x) + 26.0).max(j.1 + 50.0));
    let ring = [hook(37.0, -18.0), hook(26.0, 20.0), hook(9.0, 7.0), hook(0.0, 0.0)];
    let stem = (
        between(foot, ring[0], 0.5).0 - side * 5.0,
        between(foot, ring[0], 0.5).1,
    );
    let mut r = Reach::neck(foot, (0.0, -1.0), mouth, head, (10.0, 9.5));
    r.rope = Some((rope, u < PEEP));
    let near = 1.0 - ((dist(j, (x, j.1)) - 8.0) / 40.0).clamp(0.0, 1.0);
    r.bend([foot, stem, ring[0], ring[1], ring[2], ring[3]], soft(near));
    if u >= PEEP {
        // it never lies on the rope
        for (n, room) in r.path[1..4].iter_mut().zip([12.0, 24.0, 16.0]) {
            n.y = n.y.min(rope.y(n.x) - room);
        }
    }
    r
}

/// Hair number `i` on `side` (-1 left, 1 right) shoots into the ring and bites at `to`: `u` from 0 (as it hangs) over 0.3 (drawn back)
/// to 1 (its teeth are there); back again the same way. Mark that hair as `gone` meanwhile. The hairs 4 and 2 are the ones for it.
pub(super) fn hair_bite(at: Pt, side: i32, i: usize, to: Pt, u: f64, jaw: Jaw) -> Reach {
    let u = u.clamp(0.0, 1.0);
    let rest = slices(&hair_nodes(at, side, i, 0));
    let hang = NECK.map(|q| rest.at(q * rest.length())).map(|s| (s.x, s.y));
    let (root, end, to) = (hang[0], hang[5], (f64::from(to.0), f64::from(to.1)));
    let far = dist(to, end).max(1.0);
    let (dx, dy) = ((to.0 - end.0) / far, (to.1 - end.1) / far);
    let head = blue(Pose::along(dx, dy), jaw);
    let m = head.pose.mouth(jaw);
    let start = (end.0 + f64::from(m.0), end.1 + f64::from(m.1));
    let away = (start.0 - dx * 12.0 - 10.0 * f64::from(side), start.1 - dy * 30.0);
    let mouth = if u < 0.3 {
        between(start, away, soft(u / 0.3))
    } else {
        between(away, to, ((u - 0.3) / 0.7) * ((u - 0.3) / 0.7))
    };
    let (ox, oy) = (hang[1].0 - root.0, hang[1].1 - root.1);
    let long = dist(hang[1], root).max(1.0);
    let mut r = Reach::neck(root, (ox / long, oy / long), mouth, head, (9.5, 9.0));
    // it leaves her head the way it always hangs, and is as it hangs at first
    r.path[1].x += f64::from(side) * 6.0;
    let j = (f64::from(r.joint.0), f64::from(r.joint.1));
    let moved = |p: (f64, f64), q: f64| (p.0 + (j.0 - end.0) * q, p.1 + (j.1 - end.1) * q);
    let mut own = hang;
    for (p, q) in own.iter_mut().zip([0.0, 0.1, 0.4, 0.8, 1.0, 1.0]) {
        *p = moved(*p, q);
    }
    r.bend(own, 1.0 - soft((u / 0.62).min(1.0)));
    r
}

/// The one hair that got away, over the back rope: it copies whatever our snake's head does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Survivor {
    /// As in [`Head`].
    pub lid: u8,
    pub pupil: Pt,
    pub tongue: bool,
    /// It flops over the rope on its back.
    pub belly_up: bool,
    /// Its head's place swings this far to the side, in pixels.
    pub sway: f64,
    /// How far it has come up: 0 behind the rope, 1 all the way.
    pub up: f64,
}

impl Default for Survivor {
    fn default() -> Self {
        Survivor {
            lid: 3,
            pupil: (0, 0),
            tongue: false,
            belly_up: false,
            sway: 0.0,
            up: 1.0,
        }
    }
}

impl Survivor {
    /// Doing what our snake's head does.
    pub fn copying(h: &Head) -> Survivor {
        Survivor {
            lid: h.lid,
            pupil: h.pupil,
            tongue: h.tongue,
            belly_up: h.skin == Skin::Cream,
            ..Survivor::default()
        }
    }
}

/// Draws it: its neck comes up behind the `rope` at `x`, its head hangs over it to the `side` (-1 left, 1 right).
pub(super) fn survivor(c: &mut Canvas, rope: Rope, x: f64, side: i32, s: &Survivor) {
    const LOOKS: [(f64, f64); 5] = [
        (0.0, 31.0),
        (12.0, -27.0),
        (-2.0, -67.0),
        (-24.0, -73.0),
        (-36.0, -61.0),
    ];
    const FLOPS: [(f64, f64); 5] = [(0.0, 31.0), (2.0, -8.0), (-11.0, -24.0), (-25.0, -8.0), (-28.0, 18.0)];
    let (base, side) = (rope.y(x), f64::from(side));
    let shape = if s.belly_up { FLOPS } else { LOOKS };
    let down = (1.0 - s.up.clamp(0.0, 1.0)) * 110.0;
    let mut path: Vec<Node> = Vec::with_capacity(5);
    for (i, (a, b)) in shape.into_iter().enumerate() {
        let swing = s.sway * [0.0, 0.2, 0.6, 0.9, 1.0][i];
        path.push(Node::new(
            x - side * a + swing,
            base + b + down,
            0.0,
            if i < 2 { 8.0 } else { 7.2 },
        ));
    }
    let end = path[4];
    let at = (whole(end.x + side), whole(end.y) + 4);
    let mut own = Canvas::new(whole(x) - 80, whole(base) - 110, 161, 200);
    let how = Paint {
        belly_up: s.belly_up,
        scales: true,
        ..HAIR_PAINT
    };
    tube(&mut own, &path, &how);
    let small = Small {
        lid: s.lid,
        pupil: s.pupil,
        tongue: s.tongue,
        mirror: side < 0.0,
        mild: true,
        belly_up: s.belly_up,
        ..Small::default()
    };
    small_head(&mut own, at, &small);
    // the half of it on this side of its bend is in front of the rope, once it has come over it
    let over = x + side * if s.belly_up { 14.0 } else { 12.0 };
    own.clear_where(|px, py, _| {
        let (px, py) = (f64::from(px), f64::from(py));
        py > rope.y(px) && ((px - over) * side < 0.0 || s.up < 0.7)
    });
    c.stamp(&own);
}

/// Her face and her hair as numbers. Drawn by hand.
#[rustfmt::skip]
mod tables {
    use super::{GUMS, LIP, LIP_DK, LIP_HI, Pt, Row, SKIN};

    pub(super) const SCALP: [Pt; 4] = [(-4, -74), (18, -80), (40, -68), (62, -48)];
    pub(super) const FACE: &[i8] = &[0, -70, 34, -68, 54, -52, 63, -26, 64, 0, 58, 24, 47, 46, 30, 64, 12, 74, 0, 76];
    pub(super) const BASE: &[Row] = &[
        (-1, SKIN[4], &[0, -68, 32, -66, 50, -50, 58, -26, 40, -22, 0, -18]),
        (1, SKIN[4], &[0, -68, 32, -66, 44, -54, 30, -28, 0, -20]),
        (1, SKIN[2], &[52, -52, 63, -26, 64, 0, 58, 24, 47, 46, 30, 64, 40, 36, 50, 8, 50, -22]),
        (-1, SKIN[2], &[56, 8, 58, 24, 47, 46, 30, 64, 12, 74, 24, 58, 38, 38]),
        (0, SKIN[1], &[48, 16, 40, 34, 28, 52, 34, 34]), (1, SKIN[4], &[54, 2, 46, 14, 22, 20, 20, 10]),
        (-1, SKIN[5], &[56, 2, 48, 15, 22, 21, 20, 10]),
        (2, SKIN[4], &[-6, -6, 5, -6, 7, 14, 13, 22, 8, 28, -8, 28, -13, 22, -7, 14]),
        (2, SKIN[2], &[1, -6, 5, -6, 7, 14, 13, 22, 8, 28, 2, 28, 3, 16]),
        (2, SKIN[5], &[-3, -2, 0, -2, 1, 18, -3, 23]), (0, SKIN[0], &[4, 25, 9, 23, 10, 26, 5, 28]),
    ];
    pub(super) const SOCKET: &[Row] = &[
        (0, SKIN[1], &[8, -4, 18, -12, 44, -18, 56, -10, 50, 8, 28, 13, 12, 8]),
        (0, SKIN[0], &[10, -3, 22, -10, 44, -15, 53, -9, 47, 5, 28, 9, 14, 6]),
    ];
    pub(super) const BROW_ANGRY: &[Row] = &[
        (0, SKIN[0], &[4, -2, 8, -12, 26, -22, 50, -30, 60, -18, 46, -19, 24, -10]),
        (-1, SKIN[5], &[5, -6, 9, -13, 27, -23, 49, -29, 56, -21, 44, -21, 23, -13]),
        (1, SKIN[4], &[5, -6, 9, -13, 27, -23, 49, -29, 56, -21, 44, -21, 23, -13]),
    ];
    pub(super) const BROW_CALM: &[Row] = &[
        (0, SKIN[0], &[8, -18, 24, -26, 44, -26, 58, -16, 44, -21, 24, -21]),
        (0, SKIN[5], &[10, -19, 25, -25, 43, -25, 53, -19, 43, -22, 25, -22]),
    ];
    pub(super) const BROW_FEAR: &[Row] = &[
        (0, SKIN[0], &[6, -28, 22, -26, 42, -20, 58, -10, 42, -15, 22, -20]),
        (0, SKIN[5], &[8, -27, 22, -24, 42, -18, 52, -13, 42, -16, 22, -22]),
    ];
    pub(super) const LIDS_SHUT: &[Row] = &[
        (0, SKIN[3], &[10, -2, 22, -11, 44, -14, 54, -6, 48, 4, 28, 8, 14, 5]),
        (-1, SKIN[4], &[13, -2, 23, -9, 43, -12, 50, -6, 28, 0]), (1, SKIN[4], &[13, -2, 23, -9, 40, -11, 28, -1]),
    ];
    pub(super) const CHIN: &[Row] = &[(0, SKIN[4], &[2, 58, 13, 57, 20, 60, 10, 67, 0, 68])];
    pub(super) const MOUTH_CLOSED: &[Row] = &[
        (0, LIP, &[0, 42, 6, 40, 16, 43, 26, 47, 16, 51, 6, 53, 0, 53]), (0, LIP_HI, &[2, 44, 7, 42, 14, 45, 6, 46]),
        (0, LIP_HI, &[0, 49, 8, 49, 4, 51]),
    ];
    pub(super) const MOUTH_SNARL: &[Row] = &[
        (0, LIP, &[0, 33, 8, 30, 22, 31, 33, 38, 28, 48, 14, 53, 0, 53]),
        (0, GUMS, &[0, 36, 9, 34, 21, 34, 29, 39, 24, 46, 11, 50, 0, 50]), (0, LIP_HI, &[2, 31, 9, 28, 20, 30, 9, 31]),
    ];
    pub(super) const MOUTH_OPEN: &[Row] = &[
        (0, LIP, &[0, 31, 10, 31, 20, 36, 23, 46, 21, 58, 13, 66, 0, 68]),
        (0, GUMS, &[0, 35, 9, 35, 16, 39, 18, 47, 16, 57, 10, 62, 0, 63]), (0, LIP_DK, &[0, 54, 8, 55, 9, 60, 0, 62]),
    ];
    pub(super) const LASHES: [&[i8]; 5] = [
        &[10, 1, 16, 6, 28, 9, 42, 7, 54, -2], &[18, 7, 15, 12], &[27, 9, 26, 15], &[37, 8, 39, 14], &[47, 4, 52, 9],
    ];
    pub(super) const EYE_OPEN: &[i8] = &[13, 1, 24, -6, 42, -10, 50, -6, 44, 4, 26, 7];
    pub(super) const EYE_CORE: &[i8] = &[18, 1, 26, -4, 41, -7, 46, -5, 41, 2, 27, 4];
    pub(super) const EYE_WIDE: &[i8] = &[12, 0, 20, -11, 34, -15, 48, -10, 52, -1, 44, 9, 28, 12, 17, 8];
    pub(super) const HAIR: [&[Pt]; 5] = [
        &[(30, -48), (58, -74), (92, -72), (112, -48), (110, -26)],
        &[(46, -36), (86, -54), (124, -34), (142, -2), (138, 18)],
        &[(54, -18), (84, -26), (104, 0), (98, 30), (112, 54)],
        &[(12, -72), (34, -78), (56, -64), (66, -40), (60, -16), (70, 4)],
        &[(58, 4), (76, 16), (76, 42), (90, 70), (128, 82), (146, 104)],
    ];
    pub(super) const CRACKS: [&[i8]; 9] = [
        &[-32, 4, -38, 14, -34, 24, -42, 38, -38, 50], &[-34, 24, -24, 30], &[32, 4, 40, 12, 36, 26, 46, 34],
        &[36, 26, 28, 34, 30, 44], &[20, -20, 12, -34, 18, -46, 10, -60], &[12, -34, 2, -40],
        &[-20, -16, -28, -34, -22, -48], &[4, 56, -4, 64, 2, 74], &[50, -4, 60, -14, 56, -30],
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn she_falls_out_of_sight() {
        let at = (180, 88);
        let mut m = Medusa::new(Eyes::Horror, Mouth::Open, 0).picture(at);
        petrify(&mut m, at, 200);
        let (whole, gone) = (crumble(&m, at, 0.0), crumble(&m, at, 1.0));
        assert!(whole.amount(180, 120) == 255);
        assert!(gone.bounds().is_none_or(|b| b.1 > at.1 + 170));
    }

    #[test]
    fn a_bite_arrives_where_it_should() {
        let r = hair_bite((180, 88), 1, 4, (196, 300), 1.0, Jaw::Open);
        assert_eq!(r.mouth(), (196, 300));
    }

    #[test]
    fn a_neck_never_jumps() {
        let rope = Rope {
            a: (190.0, 169.0),
            b: (290.0, 235.0),
        };
        let bites: [&dyn Fn(f64) -> Reach; 3] = [
            &|u| hair_bite((180, 88), 1, 4, (196, 300), u, Jaw::Gaping),
            &|u| hair_bite((180, 88), -1, 2, (196, 300), u, Jaw::Gaping),
            &|u| scruff(rope, 262.0, (170, 268), u, Jaw::Gaping),
        ];
        for bite in bites {
            for i in 0..100 {
                let (a, b) = (bite(f64::from(i) / 100.0), bite(f64::from(i + 1) / 100.0));
                let far = a.path.iter().zip(&b.path).map(|(a, b)| dist((a.x, a.y), (b.x, b.y)));
                assert!(far.fold(0.0, f64::max) < 9.0, "{i}");
            }
        }
    }
}
