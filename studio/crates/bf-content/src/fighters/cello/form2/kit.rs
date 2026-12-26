//! What the reworked Cello draws with: its sprites (`sprites.txt`: the fruit, the worm, the hat, the post's faces, the bow's
//! frog and tip), and the two things that are drawn by formula because they bend and turn: its bow, a cello bow that opens
//! into an archer's ([`Bow`]), and its one arrow ([`Arrow`]).
//!
//! Lines, words, dust and stars are the Vibraphone's ([`super::pen`]). The light comes from the top left. Everything is hard
//! pixels.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;

use super::pen::{P2, dist, fill, lerp, line, put};

/// The dark edge of everything, and the line round it on a dark ground.
pub(super) const EDGE: V3 = [22.0, 14.0, 26.0];
pub(super) const PALE: V3 = [204.0, 206.0, 228.0];
/// The fletching: the red vane and its barbs, the cream one and its barbs. The feather in the hat has the same colours.
const RED: [V3; 2] = [[226.0, 40.0, 44.0], [140.0, 16.0, 38.0]];
const CREAM: [V3; 2] = [[255.0, 240.0, 208.0], [212.0, 186.0, 152.0]];
const HAIR: [V3; 2] = [[255.0, 255.0, 250.0], [255.0, 240.0, 208.0]];
/// The bow's varnish: the pale stripe, the middle, its own rust.
pub(super) const WOOD: [V3; 3] = [[255.0, 190.0, 124.0], [228.0, 122.0, 60.0], [196.0, 84.0, 40.0]];
/// Steel and silver: light, middle, dark.
pub(super) const STEEL: [V3; 3] = [[214.0, 226.0, 240.0], [156.0, 170.0, 196.0], [96.0, 108.0, 138.0]];
const THREAD: V3 = [50.0, 42.0, 60.0];

pub(super) fn dirp(a: f64) -> P2 {
    (dmath::cos(a), dmath::sin(a))
}

/// The angle from `a` to `b` on the picture.
pub(super) fn angle(a: P2, b: P2) -> f64 {
    dmath::atan2(b.1 - a.1, b.0 - a.0)
}

/// The shorter turn from `a` to `b`.
pub(super) fn turn(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(TAU);
    if d > PI { d - TAU } else { d }
}

/// From angle `a` to angle `b` the short way.
pub(super) fn lerp_a(a: f64, b: f64, u: f64) -> f64 {
    a + turn(a, b) * u
}

/// Whether the side of a line with this normal looks to the light.
fn lit(n: P2) -> bool {
    -0.55 * n.0 - 0.83 * n.1 > 0.0
}

// ------------------------------------------------------------------ sprites

/// A picture in letters. Every one faces right; `anchor` is the letter that is put on the place it is drawn at.
#[derive(Clone, Debug)]
pub(super) struct Sprite {
    pub(super) w: usize,
    pub(super) h: usize,
    pub(super) anchor: P2,
    px: Vec<u8>,
}

struct Book {
    all: BTreeMap<String, Sprite>,
    ink: BTreeMap<u8, V3>,
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        let mut b = Book {
            all: BTreeMap::new(),
            ink: BTreeMap::new(),
        };
        let mut at: Option<String> = None;
        for row in include_str!("sprites.txt").lines() {
            if let Some(rest) = row.strip_prefix("; ") {
                // "; A = 255,210,210"
                if let Some((key, col)) = rest.split_once(" = ")
                    && key.len() == 1
                {
                    let c: Vec<f64> = col.split(',').filter_map(|v| v.trim().parse().ok()).collect();
                    if let [r, g, b_] = c[..] {
                        b.ink.insert(key.as_bytes()[0], [r, g, b_]);
                    }
                }
            } else if let Some(rest) = row.strip_prefix("# ") {
                // "# NAME width height scale 1 anchor x,y ; what it is"
                let w: Vec<&str> = rest.split_whitespace().collect();
                let n = |i: usize| w.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
                let xy = w
                    .iter()
                    .position(|v| *v == "anchor")
                    .and_then(|i| w.get(i + 1))
                    .and_then(|v| v.split_once(','))
                    .and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
                    .unwrap_or((0.0, 0.0));
                let name = w.first().copied().unwrap_or("").to_string();
                b.all.insert(
                    name.clone(),
                    Sprite {
                        w: n(1),
                        h: n(2),
                        anchor: xy,
                        px: Vec::new(),
                    },
                );
                at = Some(name);
            } else if !row.is_empty()
                && let Some(s) = at.as_ref().and_then(|n| b.all.get_mut(n))
            {
                s.px.extend(row.bytes());
            }
        }
        b
    })
}

/// The sprite called `name`.
///
/// # Panics
/// When there is none.
pub(super) fn sprite(name: &str) -> &'static Sprite {
    book()
        .all
        .get(name)
        .unwrap_or_else(|| panic!("no sprite {name} in the Cello's sprites.txt"))
}

/// The colour of a letter.
pub(super) fn ink(letter: u8) -> V3 {
    book().ink.get(&letter).copied().unwrap_or(EDGE)
}

/// How a sprite is laid on the picture: its scale across and down, mirrored, turned round its anchor (radians), how
/// see-through, with a pale line round its dark edge, and what becomes of its colours.
#[derive(Clone, Copy)]
pub(super) struct Put<'a> {
    pub(super) k: P2,
    pub(super) left: bool,
    pub(super) th: f64,
    pub(super) a: f64,
    pub(super) pale: bool,
    /// Its letter and that letter's colour, to the colour drawn (`None`: not drawn).
    pub(super) tone: Option<&'a dyn Fn(u8, V3) -> Option<V3>>,
}

impl Default for Put<'_> {
    fn default() -> Self {
        Put {
            k: (1.0, 1.0),
            left: false,
            th: 0.0,
            a: 1.0,
            pale: false,
            tone: None,
        }
    }
}

impl Sprite {
    fn letter(&self, x: i64, y: i64) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return b'.';
        }
        self.px.get(y as usize * self.w + x as usize).copied().unwrap_or(b'.')
    }

    /// Where the letter `q` lies on the picture when the sprite is drawn with its anchor at `at`.
    pub(super) fn place(&self, at: P2, q: P2, o: &Put<'_>) -> P2 {
        let x = (q.0 - self.anchor.0) * o.k.0 * if o.left { -1.0 } else { 1.0 };
        let y = (q.1 - self.anchor.1) * o.k.1;
        let (c, s) = (dmath::cos(o.th), dmath::sin(o.th));
        (at.0 + x * c - y * s, at.1 + x * s + y * c)
    }

    /// The sprite with its anchor at `at`.
    pub(super) fn draw(&self, arr: &mut Img<f32>, at: P2, o: &Put<'_>) {
        let (sw, sh) = (self.w as f64 * o.k.0, self.h as f64 * o.k.1);
        if sw < 0.5 || sh < 0.5 || o.a <= 0.0 || !(at.0.is_finite() && at.1.is_finite()) {
            return;
        }
        let turned = o.th.abs() > 1e-6;
        // the sprite's own middle on the picture (whole pixels, so that nothing crawls when it only slides)
        let mid = self.place(at, ((self.w as f64 - 1.0) / 2.0, (self.h as f64 - 1.0) / 2.0), o);
        let c = if turned {
            mid
        } else {
            (
                (mid.0 - sw / 2.0).round() + sw / 2.0,
                (mid.1 - sh / 2.0).round() + sh / 2.0,
            )
        };
        let (co, si) = (dmath::cos(o.th), dmath::sin(o.th));
        let r = 0.5 * dmath::hypot(sw, sh);
        let (hx, hy) = if turned { (r, r) } else { (sw / 2.0, sh / 2.0) };
        let read = |x: i64, y: i64| -> u8 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
            let u = if o.left { -u } else { u };
            self.letter(
                ((u + sw / 2.0) / o.k.0).floor() as i64,
                ((v + sh / 2.0) / o.k.1).floor() as i64,
            )
        };
        let ink = &book().ink;
        let (y0, y1) = ((c.1 - hy - 1.0).max(0.0) as i64, (c.1 + hy + 1.0).min(H as f64) as i64);
        let (x0, x1) = ((c.0 - hx - 1.0).max(0.0) as i64, (c.0 + hx + 1.0).min(W as f64) as i64);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let l = read(x, y);
                if l == b'.' {
                    if o.pale
                        && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .any(|&(i, j)| read(x + i, y + j) == b'O')
                    {
                        put(arr, x, y, PALE, 0.8 * o.a);
                    }
                    continue;
                }
                let col = ink.get(&l).copied().unwrap_or(EDGE);
                if let Some(col) = o.tone.map_or(Some(col), |f| f(l, col)) {
                    put(arr, x, y, col, o.a);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ strokes

/// A line of `w` pixels through `pts`, with a dark edge of `edge` pixels round it. `tone`: its colour by how far across it
/// is (-1 to 1, 1 on the side that looks to the light) and how far along (pixels).
pub(super) fn stroke(arr: &mut Img<f32>, pts: &[P2], w: f64, edge: f64, tone: impl Fn(f64, f64) -> V3) {
    let far = w / 2.0 + edge;
    let on = |lo: f64, hi: f64, most: usize| {
        let a = (lo - far - 1.0).clamp(0.0, most as f64) as usize;
        (a, ((hi + far + 2.0).clamp(0.0, most as f64) as usize).max(a))
    };
    let bound = |f: fn(&P2) -> f64| {
        let v = pts.iter().map(f);
        (v.clone().fold(f64::MAX, f64::min), v.fold(f64::MIN, f64::max))
    };
    if pts.len() < 2 || pts.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return;
    }
    let ((lx, hx), (ly, hy)) = (bound(|p| p.0), bound(|p| p.1));
    let ((x0, x1), (y0, y1)) = (on(lx, hx, W), on(ly, hy, H));
    let (bw, bh) = (x1 - x0, y1 - y0);
    if bw == 0 || bh == 0 {
        return;
    }
    // the nearest place on the line for every pixel near it: how far, how far across, how far along
    let mut near: Vec<(f64, f64, f64)> = vec![(f64::MAX, 0.0, 0.0); bw * bh];
    let mut gone = 0.0;
    for s in pts.windows(2) {
        let (dx, dy) = (s[1].0 - s[0].0, s[1].1 - s[0].1);
        let l = dmath::hypot(dx, dy);
        if l < 1e-6 {
            continue;
        }
        let n = (-dy / l, dx / l);
        let side = if lit(n) { 1.0 } else { -1.0 };
        let (sx, sy) = (
            on(s[0].0.min(s[1].0), s[0].0.max(s[1].0), W),
            on(s[0].1.min(s[1].1), s[0].1.max(s[1].1), H),
        );
        for y in sy.0.max(y0)..sy.1.min(y1) {
            for x in sx.0.max(x0)..sx.1.min(x1) {
                let (cx, cy) = (x as f64 + 0.5 - s[0].0, y as f64 + 0.5 - s[0].1);
                let u = ((cx * dx + cy * dy) / (l * l)).clamp(0.0, 1.0);
                let (ex, ey) = (cx - dx * u, cy - dy * u);
                let d = dmath::hypot(ex, ey);
                let at = &mut near[(y - y0) * bw + x - x0];
                if d < at.0 {
                    *at = (d, side * (ex * n.0 + ey * n.1), gone + u * l);
                }
            }
        }
        gone += l;
    }
    let hw = w / 2.0;
    for (i, &(d, v, al)) in near.iter().enumerate() {
        if d <= far {
            let col = if d <= hw { tone(v / hw, al) } else { EDGE };
            put(arr, (x0 + i % bw) as i64, (y0 + i / bw) as i64, col, 1.0);
        }
    }
}

/// A filled shape with a dark edge.
pub(super) fn shape(arr: &mut Img<f32>, pts: &[P2], col: V3, edge: f64) {
    if edge > 0.0 {
        for j in 0..pts.len() {
            line(arr, pts[j], pts[(j + 1) % pts.len()], 2.0 * edge + 0.6, EDGE, 1.0);
        }
    }
    fill(arr, pts, col, 1.0);
}

// ------------------------------------------------------------------ the bow

/// How far open it is when it is strung as an archer's bow and not drawn.
pub(super) const STRUNG: f64 = 0.35;

/// One size of the bow: how long it is along the stick, its stick's and its hair's thickness, how far it bends at rest,
/// strung and drawn, the size of its ends, the ends, its dark edge, its silver winding.
#[derive(Debug)]
pub(super) struct Size {
    long: f64,
    thick: f64,
    hair: f64,
    phi: [f64; 3],
    unit: f64,
    frog: &'static str,
    tip: &'static str,
    /// Where the hair is tied, from the frog's anchor and from the tip's.
    ties: [P2; 2],
    edge: f64,
    wind: f64,
}

/// The bow it fights with, the one it leans out over the ropes with, and the one that sweeps the ring.
pub(super) static STD: Size = Size {
    long: 180.0,
    thick: 7.0,
    hair: 3.0,
    phi: [-0.10, 0.50, 1.18],
    unit: 0.88,
    frog: "FROG_7",
    tip: "TIP_7",
    ties: [(12.0, 8.0), (11.0, 10.0)],
    edge: 1.6,
    wind: 8.0,
};
pub(super) static LOW: Size = Size {
    long: 340.0,
    thick: 12.0,
    hair: 5.0,
    phi: [-0.08, 0.50, 0.95],
    unit: 1.55,
    frog: "FROG_12",
    tip: "TIP_12",
    ties: [(22.0, 15.0), (20.0, 17.0)],
    edge: 2.0,
    wind: 14.0,
};
pub(super) static GIANT: Size = Size {
    long: 320.0,
    thick: 11.0,
    hair: 8.0,
    phi: [-0.04, 0.50, 0.95],
    unit: 2.0,
    frog: "FROG_BIG",
    tip: "TIP_BIG",
    ties: [(29.0, 19.0), (26.0, 22.0)],
    edge: 2.0,
    wind: 0.0,
};

/// The bow as it is held: the middle of its stick, which way an arrow on it flies (its hair is on the other side), how far
/// it is open (0 a cello bow, [`STRUNG`] an archer's, 1 fully drawn), and how long it is drawn (1: its own length).
#[derive(Clone, Copy, Debug)]
pub(super) struct Bow {
    pub(super) size: &'static Size,
    pub(super) grip: P2,
    pub(super) alpha: f64,
    pub(super) open: f64,
    pub(super) k: f64,
    /// Which end is the frog's: the lower one, if this is not said.
    pub(super) flip: Option<bool>,
    /// How far the hair swings (pixels), after a shot.
    pub(super) wob: f64,
    /// Its bend, when it is not `open` that says it (the bow of a Cello that has lost).
    pub(super) phi: Option<f64>,
    /// Seconds since its hair snapped.
    pub(super) snapped: Option<f64>,
}

/// One end of the bow: where on the stick (-1 to 1), its place, its turn, mirrored, the sprite, where the hair is tied.
struct End {
    s: f64,
    p: P2,
    th: f64,
    left: bool,
    name: &'static str,
    tie: P2,
}

impl Bow {
    pub(super) fn new(size: &'static Size, grip: P2, alpha: f64, open: f64) -> Bow {
        Bow {
            size,
            grip,
            alpha,
            open,
            k: 1.0,
            flip: None,
            wob: 0.0,
            phi: None,
            snapped: None,
        }
    }

    /// The bow laid along `way` (from its frog to its tip), its hair to the left of that way (`left`) or to the right.
    pub(super) fn laid(size: &'static Size, grip: P2, way: f64, left: bool) -> Bow {
        // towards the head: (Ay, -Ax), or (-Ay, Ax) when it is flipped
        let (alpha, flip) = if left {
            (way + PI / 2.0, false)
        } else {
            (way - PI / 2.0, true)
        };
        Bow {
            flip: Some(flip),
            ..Bow::new(size, grip, alpha, 0.0)
        }
    }

    /// How long its stick is drawn.
    pub(super) fn long(&self) -> f64 {
        self.size.long * self.k
    }

    fn bend(&self) -> f64 {
        let [rest, strung, drawn] = self.size.phi;
        self.phi.unwrap_or(if self.open < STRUNG {
            lerp(rest, strung, self.open / STRUNG)
        } else {
            lerp(strung, drawn, (self.open - STRUNG) / (1.0 - STRUNG))
        })
    }

    /// Forward, and along the bow to its head.
    fn frame(&self) -> (P2, P2) {
        let a = dirp(self.alpha);
        let b = if self.flip.unwrap_or(a.0 < 0.0) {
            (-a.1, a.0)
        } else {
            (a.1, -a.0)
        };
        (a, b)
    }

    /// The place `s` (-1 the screw, 1 the nose) of the stick's middle line, and how far the stick has turned there.
    fn on(&self, phi: f64, s: f64) -> (P2, f64) {
        let ((ax, ay), (bx, by)) = self.frame();
        let l = self.long();
        let th = phi * s;
        let (a, b) = if phi.abs() < 1e-3 {
            (0.0, l / 2.0 * s)
        } else {
            let r = l / (2.0 * phi);
            (-r * (1.0 - dmath::cos(th)), r * dmath::sin(th))
        };
        ((self.grip.0 + ax * a + bx * b, self.grip.1 + ay * a + by * b), th)
    }

    /// Its two ends, the frog's first.
    fn ends(&self, phi: f64) -> [End; 2] {
        let sz = self.size;
        let ((ax, ay), (bx, by)) = self.frame();
        let l = self.long();
        // (a short bow has small ends)
        let u = sz.unit * self.k.min(1.0);
        let at = |s: f64, name: &'static str, tie: P2| {
            let (p, th) = self.on(phi, s);
            let t = (
                -dmath::sin(th) * ax + dmath::cos(th) * bx,
                -dmath::sin(th) * ay + dmath::cos(th) * by,
            );
            let left = t.0 * -ay - t.1 * -ax < 0.0;
            let rot = if left {
                dmath::atan2(-t.1, -t.0)
            } else {
                dmath::atan2(t.1, t.0)
            };
            let (hx, hy) = (if left { -tie.0 } else { tie.0 } * self.k, tie.1 * self.k);
            let (c, si) = (dmath::cos(rot), dmath::sin(rot));
            End {
                s,
                p,
                th: rot,
                left,
                name,
                tie: (p.0 + hx * c - hy * si, p.1 + hx * si + hy * c),
            }
        };
        [
            at(-1.0 + 40.0 * u / l, sz.frog, sz.ties[0]),
            at(1.0 - 34.0 * u / l, sz.tip, sz.ties[1]),
        ]
    }

    /// Where an arrow sits on the hair, and how long the hair is.
    fn hair(&self) -> (P2, f64) {
        let sz = self.size;
        let phi = self.bend();
        let [f, t] = self.ends(phi);
        let [f0, t0] = self.ends(sz.phi[1]);
        let long = dist(f0.tie, t0.tie);
        let half = dist(f.tie, t.tie) / 2.0;
        let back = if phi > sz.phi[1] {
            (long * long / 4.0 - half * half).max(0.0).sqrt()
        } else {
            0.0
        };
        let (a, _) = self.frame();
        let m = ((f.tie.0 + t.tie.0) / 2.0, (f.tie.1 + t.tie.1) / 2.0);
        ((m.0 - a.0 * back, m.1 - a.1 * back), long)
    }

    /// Where an arrow sits on the hair.
    pub(super) fn nock(&self) -> P2 {
        self.hair().0
    }

    /// The bow that a ball at `c` holds out in front of itself: its nock is on the line the arrow flies.
    pub(super) fn held(size: &'static Size, c: P2, alpha: f64, open: f64, far: f64, off: f64) -> Bow {
        let mut b = Bow::new(size, c, alpha, open);
        let ((ax, ay), (bx, by)) = b.frame();
        b.grip = (c.0 + ax * far - bx * off, c.1 + ay * far - by * off);
        b
    }

    /// Draws it.
    pub(super) fn draw(&self, arr: &mut Img<f32>) {
        let sz = self.size;
        let phi = self.bend();
        let l = self.long();
        if l < 8.0 {
            return;
        }
        let ends = self.ends(phi);
        let (a, _) = self.frame();
        let strand = |v: f64, _: f64| HAIR[usize::from(v <= 0.1)];
        let ribbon = |v: f64, _: f64| {
            if v < -0.62 || (v - 0.18).abs() < 0.13 {
                CREAM[1]
            } else if v > 0.45 {
                HAIR[0]
            } else {
                HAIR[1]
            }
        };
        let (nock, long) = self.hair();
        let (f, t) = (ends[0].tie, ends[1].tie);
        let edge = 0.8 * sz.edge;
        if let Some(since) = self.snapped {
            self.limp(arr, [f, t], long, since);
        } else if phi > sz.phi[1] + 1e-6 {
            // the V, its corner a little round
            let near = |q: P2| {
                let d = dist(q, nock).max(1e-6);
                (nock.0 + (q.0 - nock.0) * 3.0 / d, nock.1 + (q.1 - nock.1) * 3.0 / d)
            };
            stroke(arr, &[f, near(f), near(t), t], sz.hair, edge, strand);
        } else {
            let pts: Vec<P2> = (0..=16)
                .map(|i| {
                    let u = f64::from(i) / 16.0;
                    let w = self.wob * dmath::sin(PI * u);
                    (lerp(f.0, t.0, u) + a.0 * w, lerp(f.1, t.1, u) + a.1 * w)
                })
                .collect();
            if sz.hair >= 8.0 {
                stroke(arr, &pts, sz.hair, edge, ribbon);
            } else {
                stroke(arr, &pts, sz.hair, edge, strand);
            }
        }
        // the stick
        let u = sz.unit * self.k.min(1.0);
        let (s0, s1) = (ends[0].s - 20.0 * u / l, ends[1].s);
        let pts: Vec<P2> = (0..=28)
            .map(|i| self.on(phi, lerp(s0, s1, f64::from(i) / 28.0)).0)
            .collect();
        stroke(arr, &pts, sz.thick, sz.edge, |v, _| {
            WOOD[if v > 0.3 {
                0
            } else if v > -0.3 {
                1
            } else {
                2
            }]
        });
        // the silver thread round its middle, where it is held
        if sz.wind > 0.0 {
            let w = sz.wind * self.k.min(1.0);
            let pts: Vec<P2> = [-w, 0.0, w].iter().map(|s| self.on(phi, s * 2.0 / l).0).collect();
            stroke(arr, &pts, sz.thick + 1.5, edge, |v, al| {
                if ((al + 2.0) as i64) % 4 == 0 && al > 1.0 && al < 2.0 * w - 1.0 {
                    THREAD
                } else if v > 0.25 {
                    STEEL[0]
                } else if v > -0.4 {
                    STEEL[1]
                } else {
                    STEEL[2]
                }
            });
        }
        for e in &ends {
            sprite(e.name).draw(
                arr,
                e.p,
                &Put {
                    k: (self.k.min(1.0), self.k.min(1.0)),
                    left: e.left,
                    th: e.th,
                    ..Put::default()
                },
            );
        }
    }

    /// The two limp ends of its hair, `since` seconds after it snapped.
    fn limp(&self, arr: &mut Img<f32>, ties: [P2; 2], long: f64, since: f64) {
        let fall = 1.0 - dmath::exp(-5.0 * since);
        let swing = 7.0 * since.min(1.5);
        for k in 0..2 {
            let (mut p, q) = (ties[k], ties[1 - k]);
            let d0 = angle(p, q);
            let dd = turn(d0, PI / 2.0);
            let mut pts = vec![p];
            for j in 0..12 {
                let u = f64::from(j + 1) / 12.0;
                let a = d0
                    + dd * (fall * (0.55 + 0.9 * u)).min(1.0)
                    + (1.1 * dmath::exp(-3.0 * since) + 0.38) * dmath::sin(2.4 * PI * u + swing + 2.1 * k as f64) * u;
                p = (p.0 + dmath::cos(a) * long / 24.0, p.1 + dmath::sin(a) * long / 24.0);
                pts.push(p);
            }
            stroke(arr, &pts, self.size.hair, 0.8 * self.size.edge, |v, _| {
                HAIR[usize::from(v <= 0.1)]
            });
            // single hairs that stand off
            for z in [-1.0, 1.0] {
                let one: Vec<P2> = pts
                    .iter()
                    .take(11)
                    .enumerate()
                    .map(|(i, q)| {
                        let i = i as f64;
                        (q.0 + z * 2.5 * i / 12.0 * (1.0 + i / 12.0), q.1 + z * i / 6.0)
                    })
                    .collect();
                stroke(arr, &one, 1.0, 0.0, |_, _| HAIR[1]);
            }
        }
    }
}

/// How far the hair swings `age` seconds after a shot, for a bow that swings `most` pixels.
pub(super) fn twang(age: f64, most: f64) -> f64 {
    if age < 0.0 {
        return 0.0;
    }
    most * dmath::exp(-3.2 * age) * dmath::cos(TAU * 7.0 * age)
}

// ------------------------------------------------------------------ the arrow

/// What is on the end of its arrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tip {
    Steel,
    Heart,
    /// It sticks in something: no point to be seen.
    In,
}

/// Its one arrow: where its point is, which way that flies, how long and how thick it is drawn, what its point is, and how
/// far its tail is swung aside (pixels).
#[derive(Clone, Copy, Debug)]
pub(super) struct Arrow {
    pub(super) tip: P2,
    pub(super) alpha: f64,
    pub(super) len: f64,
    pub(super) u: f64,
    pub(super) head: Tip,
    pub(super) bend: f64,
}

/// Its length on the bow.
pub(super) const ARROW: f64 = 128.0;

impl Arrow {
    pub(super) fn new(tip: P2, alpha: f64, len: f64) -> Arrow {
        Arrow {
            tip,
            alpha,
            len,
            u: 1.0,
            head: Tip::Steel,
            bend: 0.0,
        }
    }

    /// The arrow whose nock is at `nock`.
    pub(super) fn from(nock: P2, alpha: f64, len: f64) -> Arrow {
        let a = dirp(alpha);
        Arrow::new((nock.0 + a.0 * len, nock.1 + a.1 * len), alpha, len)
    }

    /// Its other end.
    pub(super) fn tail(&self) -> P2 {
        self.at(self.len, 0.0)
    }

    /// `q` pixels behind its point, `b` pixels aside.
    fn at(&self, q: f64, b: f64) -> P2 {
        let a = dirp(self.alpha);
        let y = self.bend * dmath::pow((q / self.len.max(1.0)).max(0.0), 1.6) + b;
        (self.tip.0 - a.0 * q - a.1 * y, self.tip.1 - a.1 * q + a.0 * y)
    }

    pub(super) fn draw(&self, arr: &mut Img<f32>) {
        let (u, len) = (self.u, self.len);
        if len < 4.0 {
            return;
        }
        let edge = if u > 1.3 { 2.0 } else { 1.2 };
        let first = match self.head {
            Tip::Steel => 11.0 * u,
            Tip::Heart => 14.0,
            Tip::In => 0.0,
        };
        let shaft: Vec<P2> = (0..=10)
            .map(|i| self.at(lerp(first, len, f64::from(i) / 10.0), 0.0))
            .collect();
        stroke(arr, &shaft, 4.0 * u, edge, |v, _| CREAM[usize::from(v < -0.25)]);
        let a = dirp(self.alpha);
        for side in [1.0, -1.0] {
            // the vane on the light's side is the red one
            let up = lit((-a.1 * side, a.0 * side));
            let col = if up { RED } else { CREAM };
            let vane = [
                self.at(len - 24.0 * u, side * 1.2 * u),
                self.at(len - 18.0 * u, side * 8.4 * u),
                self.at(len, side * 8.4 * u),
                self.at(len - 6.0 * u, side * 1.2 * u),
            ];
            shape(arr, &vane, col[0], edge);
            for k in 0..3 {
                let k = 5.0 * f64::from(k);
                let (p, q) = (
                    self.at(len - (18.5 - k) * u, side * 1.8 * u),
                    self.at(len - (13.5 - k) * u, side * 7.9 * u),
                );
                line(arr, p, q, 1.0 * u, col[1], 1.0);
            }
        }
        match self.head {
            Tip::In => {}
            Tip::Steel => {
                let rim = [
                    self.at(0.0, 0.0),
                    self.at(17.0 * u, 8.5 * u),
                    self.at(12.5 * u, 0.0),
                    self.at(17.0 * u, -8.5 * u),
                ];
                shape(arr, &rim, STEEL[1], edge);
                for side in [1.0, -1.0] {
                    let up = lit((-a.1 * side, a.0 * side));
                    let half = [
                        self.at(1.5 * u, 0.0),
                        self.at(16.0 * u, side * 7.2 * u),
                        self.at(12.5 * u, 0.0),
                    ];
                    fill(arr, &half, STEEL[if up { 0 } else { 2 }], 1.0);
                }
            }
            Tip::Heart => sprite("HEART_HEAD").draw(
                arr,
                self.at(14.0, 0.0),
                &Put {
                    k: (u, u),
                    th: self.alpha,
                    ..Put::default()
                },
            ),
        }
    }
}

/// How far its tail is aside `age` seconds after it struck; one that is `nailed` hums on for a beat.
pub(super) fn quiver(age: f64, nailed: bool) -> f64 {
    if age < 0.0 {
        return 0.0;
    }
    let (hum, hz) = if nailed { (0.6, 5.0) } else { (0.0, 5.5) };
    10.0 * dmath::exp(-2.2 * (age - hum).max(0.0)) * dmath::sin(TAU * hz * age)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: P2, b: P2) {
        assert!(dist(a, b) < 0.15, "{a:?} is not {b:?}");
    }

    /// The table of the reference drawing (`sheet.png`), so that the port cannot drift.
    #[test]
    fn the_bow_bends_as_it_was_designed() {
        let at = |size, open| {
            let b = Bow::new(size, (0.0, 0.0), 0.0, open);
            let e = b.ends(b.bend());
            (e[0].p, e[1].p, e[0].tie, e[1].tie, b.nock())
        };
        let (f, t, e0, e1, _) = at(&STD, 0.0);
        near(f, (2.9, 72.3));
        near(t, (3.1, -75.0));
        near(e0, (-6.0, 61.0));
        near(e1, (-5.9, -86.7));
        let (f, t, e0, e1, n) = at(&STD, 1.0);
        near(f, (-31.9, 62.0));
        near(t, (-34.0, -63.5));
        near(e0, (-26.8, 48.5));
        near(e1, (-48.7, -61.3));
        near(n, (-76.1, -6.4));
        let (f, _, _, _, n) = at(&LOW, 1.0);
        near(f, (-51.3, 125.4));
        near(n, (-122.8, -15.6));
        let (f, t, ..) = at(&GIANT, 0.0);
        near(f, (1.8, 120.0));
        near(t, (2.0, -126.0));
    }

    #[test]
    fn a_bow_is_laid_from_its_frog_to_its_tip() {
        for left in [false, true] {
            for i in 0..8 {
                let way = f64::from(i) * PI / 4.0 + 0.1;
                let b = Bow::laid(&STD, (100.0, 100.0), way, left);
                let e = b.ends(b.bend());
                assert!(turn(angle(e[0].p, e[1].p), way).abs() < 0.05, "way {way} left {left}");
                // the hair's side
                let hair = angle(e[0].p, e[0].tie);
                assert_eq!(turn(way, hair) < 0.0, left, "way {way} left {left}");
            }
        }
    }

    /// Every sprite is as large as it says, uses only letters of the palette, and its anchor is in it.
    #[test]
    fn the_sprites_are_whole() {
        let b = book();
        assert!(b.all.len() >= 40, "{}", b.all.len());
        for (name, s) in &b.all {
            assert_eq!(s.px.len(), s.w * s.h, "{name}");
            assert!(s.anchor.0 < s.w as f64 + 1.0 && s.anchor.1 < s.h as f64 + 1.0, "{name}");
            for l in &s.px {
                assert!(*l == b'.' || b.ink.contains_key(l), "{name}: {}", *l as char);
            }
        }
    }
}
