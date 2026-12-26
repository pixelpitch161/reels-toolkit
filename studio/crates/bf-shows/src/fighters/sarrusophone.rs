//! SARRUSOPHONE's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is as loud and as extinct as a
//! T. rex, so it is one: all bones, jointed, and one sees whatever is inside.
//!
//! - **Chomp**: it eats the printed notes on its way, and you, and nothing stays down: rib, rib, rib, and out at the
//!   bottom. Another time it sneezes itself to pieces and puts itself together wrong; and another time a dachshund, longer
//!   than a dog should be, is off with its shin bone.
//! - **TINY ARMS**: the greatest head there ever was, and two arms like spoons. Pit, pat.
//! - **DINO NUGGET**: you are stamped out, breaded and dipped, and it cannot eat you: you have its shape.
//! - **NOT THIS TIME**: this time it bats the burning rock out of the park, and the fossil in the crater is you.

use super::parts::{CREAM, Eyes, STEEL, STEEL_LO};
use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, HitKind, INK, Kept, LOW, MID, Place, Pose, SMOKE, Show, Strike, Tool, WHITE, Wants,
    blob, hex, land, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(chomp).hit(Hit::NONE).cold().keeps(souvenir),
    lv2: Act::new(tiny_arms)
        .marks(footprint)
        .hit(Hit::NONE)
        .cold()
        .keeps(souvenir),
    lv3: Act::new(dino_nugget)
        .marks(grease)
        .hit(Hit::NONE)
        .cold()
        .keeps(souvenir),
    low: Act::new(not_this_time)
        .marks(crater)
        .hit(Hit::NONE)
        .camera(Wants::Shooter((1.2, -1.2), 4.2), -4.0, -1.0)
        .keeps(souvenir),
    wears: None,
};

// ---- a page of one's own

/// A small page of its own that lies on the real one: `x` runs to the front of whoever stands on it, `y` up. A part of a
/// thing has a page of its own on that of the whole, so what moves the whole moves the part, and what is drawn for the
/// one side is right for the other.
#[derive(Clone, Copy, Debug)]
struct Sheet {
    o: P,
    x: P,
    y: P,
}

impl Sheet {
    /// Its corner at the page point `o`, its front to the right (`dir` 1) or the left (-1), one of its balls `k` of the
    /// page's, tilted by `roll` (radians: up with its front).
    fn new(o: P, dir: f64, k: f64, roll: f64) -> Sheet {
        let (c, s) = (cos(roll), sin(roll));
        Sheet {
            o,
            x: (k * dir * c, -k * s),
            y: (-k * dir * s, -k * c),
        }
    }

    /// The page point of its own point `p`.
    fn at(&self, p: P) -> P {
        (
            self.o.0 + self.x.0 * p.0 + self.y.0 * p.1,
            self.o.1 + self.x.1 * p.0 + self.y.1 * p.1,
        )
    }

    /// A page on it: its corner at `o`, tilted by `a`.
    fn on(&self, o: P, a: f64) -> Sheet {
        let (c, s) = (cos(a), sin(a));
        Sheet {
            o: self.at(o),
            x: (self.x.0 * c + self.y.0 * s, self.x.1 * c + self.y.1 * s),
            y: (self.y.0 * c - self.x.0 * s, self.y.1 * c - self.x.1 * s),
        }
    }

    /// How big one of its balls is on the page.
    fn k(&self) -> f64 {
        dist((0.0, 0.0), self.x)
    }
}

/// A shape on the page.
#[derive(Clone, Debug)]
enum Shape {
    Plate(Vec<P>),
    Rod(Vec<P>, f64, f64),
    Dot(P, f64),
}

/// Whatever is built of shapes, piece by piece, each piece in its own line of ink: a skeleton, a dog. Under all of it
/// lies the same once more, a little bigger and dark, so that it stands out on any page.
struct Heap {
    pieces: Vec<Vec<(Shape, Col, bool)>>,
    /// What is only dark: the hollow between the ribs, the inside of a mouth.
    hollow: Vec<Shape>,
}

impl Heap {
    fn new() -> Heap {
        Heap {
            pieces: Vec::new(),
            hollow: Vec::new(),
        }
    }

    /// From here on a new piece.
    fn piece(&mut self) -> &mut Heap {
        self.pieces.push(Vec::new());
        self
    }

    fn put(&mut self, shape: Shape, col: Col, flat: bool) -> &mut Heap {
        if let Some(b) = self.pieces.last_mut() {
            b.push((shape, col, flat));
        }
        self
    }

    fn plate(&mut self, s: &Sheet, pts: &[P], col: Col) -> &mut Heap {
        self.put(Shape::Plate(pts.iter().map(|&p| s.at(p)).collect()), col, false)
    }

    /// A plate in one flat tone: a hole, a patch.
    fn paint(&mut self, s: &Sheet, pts: &[P], col: Col) -> &mut Heap {
        self.put(Shape::Plate(pts.iter().map(|&p| s.at(p)).collect()), col, true)
    }

    fn rod(&mut self, s: &Sheet, pts: &[P], r0: f64, r1: f64, col: Col) -> &mut Heap {
        let k = s.k();
        self.put(
            Shape::Rod(pts.iter().map(|&p| s.at(p)).collect(), r0 * k, r1 * k),
            col,
            false,
        )
    }

    fn dot(&mut self, s: &Sheet, c: P, r: f64, col: Col) -> &mut Heap {
        self.put(Shape::Dot(s.at(c), r * s.k()), col, false)
    }

    fn spot(&mut self, s: &Sheet, c: P, r: f64, col: Col) -> &mut Heap {
        self.put(Shape::Dot(s.at(c), r * s.k()), col, true)
    }

    /// Draws it at the height `h`, `rim` balls of `back` round it, its hollows at `low`.
    fn draw(&self, fx: &mut Fx, low: f64, h: f64, rim: f64, back: Col) {
        let mut hollow = Tool::new(Place::page(low));
        for shape in &self.hollow {
            under(&mut hollow, shape, rim, back);
        }
        fx.tool(hollow);
        let mut rims = Tool::new(Place::page(h));
        for (shape, ..) in self.pieces.iter().flatten() {
            under(&mut rims, shape, rim, back);
        }
        fx.tool(rims);
        for piece in &self.pieces {
            let mut t = Tool::new(Place::page(h));
            for (shape, col, flat) in piece {
                match shape {
                    Shape::Plate(pts) => t.slab(pts, *col),
                    Shape::Rod(pts, r0, r1) => t.taper(pts, *r0, *r1, *col),
                    Shape::Dot(c, r) => t.dot(*c, *r, *col),
                };
                if *flat {
                    t.flat();
                }
            }
            fx.tool(t);
        }
    }
}

/// The shape `shape` in the flat colour `back`, `rim` bigger all round.
fn under(t: &mut Tool, shape: &Shape, rim: f64, back: Col) {
    match shape {
        Shape::Plate(pts) => {
            let mut edge = pts.clone();
            edge.extend(pts.first());
            t.slab(pts, back).flat().taper(&edge, rim, rim, back).flat();
        }
        Shape::Rod(pts, r0, r1) => {
            t.taper(pts, r0 + rim, r1 + rim, back).flat();
        }
        Shape::Dot(c, r) => {
            t.dot(*c, r + rim, back).flat();
        }
    }
}

/// The point `u` of the way from `p` to `q` on a curve that leaves by `a` and comes in by `b`.
fn cubic(p: P, a: P, b: P, q: P, u: f64) -> P {
    let (l, m, n) = (along(p, a, u), along(a, b, u), along(b, q, u));
    along(along(l, m, u), along(m, n, u), u)
}

// ---- the T. rex

/// Bone, the bones on its far side, and the dark green between them.
const BONE: Col = hex(0xfff0d2);
const BONE_LO: Col = hex(0xd0ae78);
const GREEN: Col = hex(0x243c04);

/// The big pieces it falls into, and comes together from again.
const SKULL: usize = 0;
const NECK: usize = 1;
const TRUNK: usize = 2;
const TAIL: usize = 3;
const LEGS: [usize; 2] = [4, 5];

/// A museum's T. rex, all bones, seen from the side. Angles in radians, up with its front; its own points in balls at
/// `k` 1, its feet at 0. It is 7.5 balls long and 6 high.
#[derive(Clone, Copy, Debug)]
struct Rex {
    /// The page point between its feet, the way it looks (1 or -1), how big it is, how far all of it leans back.
    at: P,
    dir: f64,
    k: f64,
    roll: f64,
    /// Its hips over its feet.
    hip: P,
    /// Its back, its neck and its skull: the angle each runs at, and how long the neck is.
    lean: f64,
    neck: f64,
    long: f64,
    head: f64,
    /// How far its jaw hangs open: 0 shut, 1 wide.
    jaw: f64,
    /// Its eye is a black hole with a spark in it: where that looks, how big it is, how far the lid is down, and how far
    /// that slants (1 angry, -1 sorry).
    look: P,
    spark: f64,
    lid: f64,
    slant: f64,
    /// Its tail: how far it is raised at its root, and how it bends on (up).
    tail: f64,
    curl: f64,
    /// Where on the page its tail is to end, if that matters, and the way it comes there (radians, on the page).
    tail_to: Option<(P, f64)>,
    /// Its skull looks the other way, back along itself.
    about: bool,
    /// Its feet, the far one and the near one.
    feet: [P; 2],
    /// How far its arms are raised, the far one and the near one, and whether they are on.
    arms: [f64; 2],
    armed: [bool; 2],
    /// Whether it still has the shin of its near leg.
    shin: bool,
    /// How far each rib is bent out.
    ribs: [f64; 4],
    /// Its big pieces that are not where they belong: where the joint of each is, and its angle.
    apart: [Option<(P, f64)>; 6],
}

/// Where its shoulders are along its back.
const BACK: f64 = 2.35;

impl Rex {
    fn at(at: P, dir: f64, k: f64) -> Rex {
        Rex {
            at,
            dir,
            k,
            roll: 0.0,
            hip: (0.0, 2.25),
            lean: 0.62,
            neck: 1.55,
            long: 1.35,
            head: 0.0,
            jaw: 0.35,
            look: (0.0, 0.0),
            spark: 1.0,
            lid: 0.0,
            slant: 0.0,
            tail: 0.0,
            curl: 0.1,
            tail_to: None,
            about: false,
            feet: [(0.8, 0.0), (-0.45, 0.0)],
            arms: [0.0, 0.0],
            armed: [true; 2],
            shin: true,
            ribs: [0.0; 4],
            apart: [None; 6],
        }
    }

    /// Between this and `o`.
    fn to(&self, o: &Rex, u: f64) -> Rex {
        let l = |a: f64, b: f64| lerp(a, b, u);
        Rex {
            at: along(self.at, o.at, u),
            dir: if u < 0.5 { self.dir } else { o.dir },
            k: l(self.k, o.k),
            roll: l(self.roll, o.roll),
            hip: along(self.hip, o.hip, u),
            lean: l(self.lean, o.lean),
            neck: l(self.neck, o.neck),
            long: l(self.long, o.long),
            head: l(self.head, o.head),
            jaw: l(self.jaw, o.jaw),
            look: along(self.look, o.look, u),
            spark: l(self.spark, o.spark),
            lid: l(self.lid, o.lid),
            slant: l(self.slant, o.slant),
            tail: l(self.tail, o.tail),
            curl: l(self.curl, o.curl),
            tail_to: o.tail_to,
            about: o.about,
            feet: [0, 1].map(|i| along(self.feet[i], o.feet[i], u)),
            arms: [0, 1].map(|i| l(self.arms[i], o.arms[i])),
            armed: o.armed,
            shin: o.shin,
            ribs: std::array::from_fn(|i| l(self.ribs[i], o.ribs[i])),
            apart: o.apart,
        }
    }

    /// Where the joint of each of its big pieces is and its angle, when it is whole.
    fn joints(&self) -> [(P, f64); 6] {
        let root = Sheet::new(self.at, self.dir, self.k, self.roll);
        let body = root.on(self.hip, self.lean);
        let nape = body.at((BACK, 0.0));
        let skull = root.on(self.hip, 0.0).at(self.crown());
        [
            (skull, self.roll + self.head),
            (nape, self.roll),
            (body.o, self.roll + self.lean),
            (body.o, self.roll + self.lean),
            (body.o, self.roll),
            (body.o, self.roll),
        ]
    }

    /// Where its skull sits, from its hips.
    fn crown(&self) -> P {
        polar(polar((0.0, 0.0), self.lean, BACK), self.neck, self.long)
    }

    /// The page of its piece `i`, where that is now.
    fn sheet(&self, i: usize) -> Sheet {
        let (o, a) = self.apart[i].unwrap_or(self.joints()[i]);
        let dir = if i == SKULL && self.about { -self.dir } else { self.dir };
        Sheet::new(o, dir, self.k, a)
    }

    /// The page of its arm `i`, the shoulder at its corner.
    fn arm(&self, i: usize) -> Sheet {
        self.sheet(TRUNK)
            .on([(2.42, -0.75), (2.2, -1.1)][i], -0.75 + self.arms[i])
    }

    /// The middle of its open mouth, on the page.
    fn mouth(&self) -> P {
        self.sheet(SKULL).at(polar((0.0, -0.05), -0.31 * self.jaw, 2.5))
    }

    /// The same, `what` of it at the page point `to`.
    fn with(mut self, what: impl Fn(&Rex) -> P, to: P) -> Rex {
        let p = what(&self);
        self.at = (self.at.0 + to.0 - p.0, self.at.1 + to.1 - p.1);
        self
    }

    /// Its feet as it walks: `gone` balls of its own size on its way, `big` steps, `u` how much of a walk it is.
    fn walk(&mut self, gone: f64, big: f64, u: f64) {
        for i in 0..2 {
            let p = (gone / (2.0 * big) + 0.5 * i as f64).rem_euclid(1.0);
            let foot = if p < 0.5 {
                (big * (0.5 - 2.0 * p), 0.0)
            } else {
                let v = 2.0 * p - 1.0;
                (big * (v - 0.5), 0.55 * bump(v))
            };
            self.feet[i] = along(self.feet[i], (foot.0 + 0.15, foot.1), u);
        }
    }

    /// The line of its tail, on the page.
    fn tail_line(&self) -> Vec<P> {
        let hips = self.sheet(TAIL);
        if let Some((to, way)) = self.tail_to {
            let far = 0.62 * dist(hips.o, to);
            let out = hips.at(polar((0.0, 0.0), PI - 0.35 - self.tail, far / self.k));
            let back = polar(to, way + PI, far);
            return (0..=7)
                .map(|i| cubic(hips.o, out, back, to, f64::from(i) / 7.0))
                .collect();
        }
        let mut a = PI - 0.5 - self.tail;
        let mut p = (-0.05, 0.0);
        let mut line = vec![hips.at(p)];
        for i in 0..7 {
            p = polar(p, a, lerp(0.52, 0.42, f64::from(i) / 6.0));
            line.push(hips.at(p));
            a -= self.curl;
        }
        line
    }

    /// Draws it: what lies behind whatever is between its ribs or its teeth at the height `low`, the rest at `high`.
    fn draw(&self, fx: &mut Fx, low: f64, high: f64) {
        if self.k < 0.05 {
            return;
        }
        let s: [Sheet; 6] = std::array::from_fn(|i| self.sheet(i));
        let from = |i: usize| (self.feet[i].0 - self.hip.0, self.feet[i].1 - self.hip.1);
        let mut far = Heap::new();
        leg(&mut far, &s[LEGS[0]], from(0), true, BONE_LO);
        if self.armed[0] {
            little_arm(&mut far, &self.arm(0), BONE_LO);
        }
        tail(&mut far, self);
        spine(&mut far, &s[TRUNK]);
        far.draw(fx, low, low, 0.12 * self.k, GREEN);
        let mut cage = Heap::new();
        ribs(&mut cage, &s[TRUNK], &self.ribs);
        cage.draw(fx, low, low, 0.1 * self.k, GREEN);
        if low < high {
            // (what is in there lies on the tips of its ribs, or one would see little of it)
            let mut tips = Heap::new();
            for (i, &bent) in self.ribs.iter().enumerate() {
                tips.piece().rod(&s[TRUNK], &rib(i, bent)[7..], 0.13, 0.12, BONE);
            }
            tips.draw(fx, low, high, 0.04 * self.k, GREEN);
        }
        let mut near = Heap::new();
        leg(&mut near, &s[LEGS[1]], from(1), self.shin, BONE);
        if self.armed[1] {
            little_arm(&mut near, &self.arm(1), BONE);
        }
        neck(&mut near, &s[NECK], self);
        near.draw(fx, low, high, 0.12 * self.k, GREEN);
        let mut skull = Heap::new();
        head(&mut skull, &s[SKULL], self);
        skull.draw(fx, low, high, 0.12 * self.k, GREEN);
    }
}

/// Its back: five lumps with a spur each.
fn spine(t: &mut Heap, body: &Sheet) {
    for i in 0..5 {
        let x = 0.25 + 0.48 * f64::from(i);
        t.piece().rod(body, &[(x, 0.2), (x - 0.16, 0.52)], 0.13, 0.1, BONE).dot(
            body,
            (x, 0.05 + 0.1 * sin(PI * x / BACK)),
            0.27,
            BONE,
        );
    }
}

/// The line of the rib `i`, bent out by `bent`.
fn rib(i: usize, bent: f64) -> Vec<P> {
    let x = 0.4 + 0.62 * i as f64;
    let l = [1.4, 1.85, 1.95, 1.6][i];
    let out = 0.45 * bent;
    smooth(
        &[
            (x, -0.05),
            (x + 0.3 + 0.5 * out, -0.35 * l),
            (x + 0.24 + out, -0.75 * l),
            (x - 0.2 + 0.6 * out, -l),
        ],
        4,
    )
}

fn ribs(t: &mut Heap, body: &Sheet, bent: &[f64; 4]) {
    let ribs: Vec<Vec<P>> = (0..4).map(|i| rib(i, bent[i])).collect();
    let mut hollow: Vec<P> = ribs.iter().map(|r| r[r.len() - 1]).collect();
    hollow.extend([(BACK + 0.2, -0.75), (BACK, 0.0), (0.0, 0.0)]);
    t.hollow
        .push(Shape::Plate(hollow.iter().map(|&p| body.at(p)).collect()));
    for r in &ribs {
        t.piece().rod(body, r, 0.145, 0.12, BONE);
    }
}

/// Its tail: seven lumps, each smaller than the one before.
fn tail(t: &mut Heap, rex: &Rex) {
    let page = Sheet::new((0.0, 0.0), 1.0, 1.0, 0.0);
    for (i, w) in rex.tail_line().windows(2).enumerate() {
        let r = lerp(0.29, 0.1, i as f64 / 6.0) * rex.k;
        let line = [along(w[0], w[1], 0.35), w[1]].map(|p| (p.0, -p.1));
        t.piece().rod(&page, &line, r, 0.85 * r, BONE);
    }
}

/// A leg from the hips to its foot, `foot` from there: the thigh; the shin, the long bone of the foot and three toes,
/// if it still has them.
fn leg(t: &mut Heap, hip: &Sheet, foot: P, whole: bool, col: Col) {
    let ankle = (foot.0 - 0.42, foot.1 + 0.62);
    // the knee: before the line from the hip to the ankle, both bones as long
    let d = dist((0.0, 0.0), ankle);
    let bend = (0.98 * 0.98 - 0.25 * d * d).max(0.02).sqrt();
    let knee = off(along((0.0, 0.0), ankle, 0.5), angle((0.0, 0.0), ankle), 0.0, bend);
    if whole {
        toes(t, hip, foot, col);
        t.piece()
            .rod(hip, &[knee, ankle], 0.2, 0.15, col)
            .dot(hip, ankle, 0.21, col);
    }
    t.piece()
        .rod(hip, &[(0.0, 0.0), knee], 0.32, 0.22, col)
        .dot(hip, knee, 0.27, col)
        .dot(hip, (0.0, 0.0), 0.42, col);
}

/// The end of a leg, on the ground at `foot` of the page `s`: the long bone of the foot and three toes.
fn toes(t: &mut Heap, s: &Sheet, foot: P, col: Col) {
    t.piece().rod(
        s,
        &[(foot.0 - 0.36, foot.1 + 0.55), (foot.0, foot.1 + 0.16)],
        0.17,
        0.16,
        col,
    );
    t.piece();
    for x in [-0.22, 0.24, 0.68] {
        t.rod(
            s,
            &[(foot.0 + 0.1 * x, foot.1 + 0.18), (foot.0 + x, foot.1 + 0.1)],
            0.16,
            0.1,
            col,
        );
    }
}

/// An arm no longer than a spoon, two claws at its end: its shoulder at the corner of the page `s`, and it reaches to the
/// front.
fn little_arm(t: &mut Heap, s: &Sheet, col: Col) {
    t.piece()
        .rod(s, &[(0.0, 0.0), (0.42, -0.16)], 0.14, 0.12, col)
        .rod(s, &[(0.42, -0.16), (0.84, 0.1)], 0.12, 0.1, col)
        .rod(s, &[(0.8, 0.1), (1.14, -0.06)], 0.09, 0.055, col)
        .rod(s, &[(0.8, 0.1), (1.08, 0.32)], 0.09, 0.055, col);
}

/// Its neck: three lumps in the bend of an S.
fn neck(t: &mut Heap, nape: &Sheet, rex: &Rex) {
    let end = polar((0.0, 0.0), rex.neck, rex.long);
    let (a, b) = (
        polar((0.0, 0.0), rex.lean + 0.25, 0.55 * rex.long),
        polar(end, rex.head + PI, 0.55 * rex.long),
    );
    let at = |u: f64| cubic((0.0, 0.0), a, b, end, u);
    for i in 0..3 {
        let u = 0.13 + 0.28 * f64::from(i);
        t.piece().rod(nape, &[at(u), at(u + 0.15)], 0.28, 0.26, BONE);
    }
}

/// Its skull: the jaw with its teeth, the teeth above, and the great box over them with its holes.
fn head(t: &mut Heap, s: &Sheet, rex: &Rex) {
    let jaw = s.on((0.35, -0.1), -0.62 * rex.jaw);
    t.hollow.push(Shape::Plate(vec![
        s.at((0.4, 0.0)),
        s.at((2.6, 0.2)),
        jaw.at((2.25, -0.3)),
        jaw.at((0.3, -0.3)),
    ]));
    t.piece();
    for i in 0..4 {
        let x = 0.98 + 0.4 * f64::from(i);
        t.plate(&jaw, &[(x - 0.16, -0.26), (x + 0.16, -0.26), (x + 0.03, 0.14)], WHITE);
    }
    t.piece().plate(
        &jaw,
        &[
            (-0.12, 0.15),
            (0.3, -0.05),
            (0.7, -0.2),
            (2.4, -0.16),
            (2.54, -0.35),
            (2.25, -0.64),
            (0.9, -0.74),
            (0.2, -0.6),
            (-0.15, -0.25),
        ],
        BONE,
    );
    t.piece();
    for i in 0..5 {
        let x = 0.95 + 0.42 * f64::from(i);
        let l = [0.36, 0.48, 0.52, 0.48, 0.36][i as usize];
        t.plate(s, &[(x - 0.19, 0.08), (x + 0.19, 0.08), (x - 0.02, -l)], WHITE);
    }
    const EYE: P = (0.78, 0.76);
    t.piece()
        .plate(s, &SKULL_LINE, BONE)
        .paint(s, &[(1.38, 0.35), (1.64, 0.78), (2.02, 0.68), (2.0, 0.38)], INK)
        .spot(s, (2.55, 0.62), 0.1, INK)
        .spot(s, EYE, 0.39, INK);
    if rex.spark > 0.05 && rex.lid < 0.85 {
        t.spot(
            s,
            (EYE.0 + 0.17 * rex.look.0, EYE.1 + 0.17 * rex.look.1),
            0.14 * rex.spark,
            WHITE,
        );
    }
    if rex.lid > 0.03 {
        // the brow comes down over the hole, slanting
        let y = EYE.1 + 0.42 - 0.8 * rex.lid;
        let tilt = 0.3 * rex.slant;
        let (p, q) = ((EYE.0 - 0.43, y + tilt), (EYE.0 + 0.43, y - tilt));
        t.paint(
            s,
            &[p, q, (EYE.0 + 0.4, EYE.1 + 0.42), (EYE.0 - 0.4, EYE.1 + 0.42)],
            BONE,
        )
        .put(
            Shape::Rod(vec![s.at(p), s.at(q)], 0.07 * s.k(), 0.07 * s.k()),
            INK,
            true,
        );
    }
}

/// One of the poses it goes through: from which beat to which it comes to it.
struct Key(f64, f64, Rex);

/// How it stands at the beat `b`: each of `keys` in its time, on from the one before.
fn acts(first: Rex, keys: &[Key], b: f64) -> Rex {
    let mut r = first;
    for Key(from, to, pose) in keys {
        if b >= *from {
            r = r.to(pose, eio(seg(b, *from, *to)));
        }
    }
    r
}

/// A jaw that claps shut on every beat of `beats`: how far it is open.
fn claps(b: f64, beats: &[f64]) -> f64 {
    beats
        .iter()
        .map(|&at| eio(seg(b, at - 0.45, at - 0.12)) * (1.0 - ei(seg(b, at - 0.12, at))))
        .fold(0.0, f64::max)
}

/// The outline of its skull without the jaw, on the skull's own page.
const SKULL_LINE: [P; 14] = [
    (-0.1, 0.1),
    (-0.22, 0.75),
    (0.05, 1.22),
    (0.5, 1.44),
    (1.05, 1.44),
    (1.35, 1.2),
    (2.1, 1.1),
    (2.62, 0.92),
    (2.9, 0.55),
    (2.92, 0.12),
    (2.7, -0.02),
    (0.75, 0.02),
    (0.45, -0.22),
    (0.12, -0.25),
];

// ---- whoever is struck

/// The ball that is struck first: where it is, and when it bursts, if it does.
#[derive(Clone, Copy)]
struct You {
    ball: Option<usize>,
    c: P,
    glass: Col,
    /// The beat it is gone from.
    gone: f64,
    /// A dome is over it.
    domed: bool,
}

impl You {
    fn of(s: &Strike) -> You {
        let Some(b) = s.blows.iter().find(|b| b.slot == 0 && own(b)).or(s.blows.first()) else {
            let c = s.shots.first().map_or(s.to, |shot| shot.at(1.0).0);
            return You {
                ball: None,
                c,
                glass: s.col,
                gone: 0.0,
                domed: false,
            };
        };
        let mine = s.blows.iter().filter(|o| o.ball == b.ball);
        You {
            ball: Some(b.ball),
            c: b.at,
            glass: b.glass,
            gone: (mine.filter(|o| o.popped))
                .map(|o| 0.5 * o.slot as f64)
                .fold(f64::INFINITY, f64::min),
            domed: b.shielded,
        }
    }

    /// Whether it is there at the beat `b` for a show to play with.
    fn plays(&self, b: f64) -> bool {
        self.ball.is_some() && !self.domed && b < self.gone - 0.02
    }

    /// It stands at the page point `at`, `size` big, squashed by `flat` from above and rolled by `roll` (radians); with
    /// `eyes`, if it has some just now.
    fn act(&self, fx: &mut Fx, at: P, size: f64, flat: f64, roll: f64, eyes: Option<Eyes>) {
        self.pressed(fx, at, size, (flat, PI / 2.0), roll, eyes);
    }

    /// The same, pressed by `flat` along the way `way`.
    fn pressed(&self, fx: &mut Fx, at: P, size: f64, (flat, way): (f64, f64), roll: f64, eyes: Option<Eyes>) {
        let Some(ball) = self.ball else { return };
        fx.pose(
            ball,
            Pose {
                off: (at.0 - self.c.0, at.1 - self.c.1),
                size,
                squash: -flat,
                way,
                roll: roll.to_degrees(),
                ..Pose::REST
            },
        );
        if let Some(eyes) = eyes {
            let down = 0.4 * flat * size * sin(way).abs();
            eyes.draw(fx, up((at.0, at.1 + down), MID + 0.3), size, roll);
        }
    }

    /// Its eyes, looking to `look`.
    fn eyes(&self, look: P) -> Eyes {
        Eyes::to(look, mix(self.glass, INK, 0.45))
    }
}

/// Whether the show has struck the blow `b` itself (and not a chord's note, or what flies on from a burst ball).
fn own(b: &Blow) -> bool {
    !matches!(b.kind, HitKind::Chord(_) | HitKind::FlyOn(_) | HitKind::ThrownBack)
}

/// The shared hit of the blow `b`, `hit` strong, on a ball that the show has at `at`, struck toward `way`.
fn struck_from(fx: &mut Fx, s: &Strike, b: &Blow, hit: &Hit, at: P, way: f64) {
    let mut moved = *b;
    moved.at = at;
    moved.rim = polar(at, way + PI, 1.0);
    moved.way = way;
    land(fx, s, &moved, hit);
}

/// The shared hit of each of its own blows, `hit` strong, on the ball where the show has it: `at` says where.
fn strikes(fx: &mut Fx, s: &Strike, hit: &Hit, at: impl Fn(&Blow) -> P) {
    for b in s.blows.iter().filter(|b| own(b)) {
        let to = at(b);
        let by = (to.0 - b.at.0, to.1 - b.at.1);
        let mut moved = *b;
        moved.at = to;
        moved.rim = (b.rim.0 + by.0, b.rim.1 + by.1);
        land(fx, s, &moved, hit);
    }
}

// ---- Chomp

fn chomp(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    no_arm(fx, s, -3.6);
    if !s.nth.is_multiple_of(3) && s.b > -1.6 {
        // (it stands so near that the ring would lie across its face)
        fx.no_ring();
    }
    let you = You::of(s);
    match s.nth % 3 {
        0 => straight_through(fx, s, &you),
        1 => put_together(fx, s, &you),
        _ => the_dog(fx, s, &you),
    }
}

/// How big it is as it gets up, and as it bites.
const SMALL: f64 = 0.85;

/// It gets up out of the page round the shooter, and stamps on each of `beats`.
fn gets_up(fx: &mut Fx, s: &Strike, beats: &[f64]) -> Rex {
    let u = pop(s.on(-4.0, -3.65));
    let k = SMALL * u;
    let mut r = Rex::at((s.me.0 - 1.0 * k * s.dir(), s.me.1 + 2.3 * k), s.dir(), k);
    r.jaw = 0.15 + 0.85 * claps(s.b, beats);
    r.head = 0.25 * claps(s.b, beats);
    r.look = (0.7, -0.2);
    r.tail = 0.12 * sin(2.6 * s.b);
    for (i, &b) in beats.iter().enumerate() {
        let lifts = bump(s.on(b - 0.5, b));
        r.feet[(i + 1) % 2].1 += 0.7 * lifts;
        r.hip.1 += 0.12 * lifts - 0.16 * fade(s.since(b), 0.25);
        let foot = Sheet::new(r.at, r.dir, r.k, 0.0).at((r.feet[(i + 1) % 2].0, 0.0));
        fx.dust(foot, 1.3, seg(s.since(b), 0.0, 0.4), s.seed + 10 + i as u64);
        fx.ripple(foot, 9.0 * s.since(b).max(0.0), 1.2, 2.0, 0.2 * fade(s.since(b), 0.35));
    }
    // the shooter stamps along inside it
    let stamp = beats.iter().map(|&b| fade(s.since(b), 0.25)).fold(0.0, f64::max);
    fx.pose(
        s.who,
        Pose {
            squash: -0.16 * stamp,
            way: PI / 2.0,
            size: 1.0 + 0.1 * stamp,
            ..Pose::REST
        },
    );
    r
}

/// Printed notes that it has eaten on its way fall out again under its ribs, each at its beat, and lie there.
fn undigested(fx: &mut Fx, s: &Strike, rex: impl Fn(f64) -> Rex, beats: &[f64]) {
    for (i, &b) in beats.iter().enumerate() {
        let u = s.on(b, b + 0.42);
        let left = 1.0 - s.on(0.8, 1.2);
        if u <= 0.0 || left <= 0.0 {
            continue;
        }
        let was = rex(b);
        let from = was.sheet(TRUNK).at((0.8, -0.9));
        let to = (from.0 + 0.5 * s.dir(), was.at.1 + 0.1);
        let p = (
            lerp(from.0, to.0, u),
            lerp(from.1, to.1, u * u) - 0.35 * bump(s.on(b + 0.42, b + 0.7)),
        );
        fx.note(
            up(p, LOW),
            0.85 * left,
            INK,
            0.3 + 1.6 * u * rnd2(s.seed, 70 + i as u64),
        );
    }
}

/// The first ending: gulp, and down you go through it, rib, rib, rib, and out at the bottom. Nothing keeps anything down
/// in there.
fn straight_through(fx: &mut Fx, s: &Strike, you: &You) {
    let (c, dir) = (you.c, s.dir());
    let up_ = gets_up(fx, s, &[-4.0, -3.0, -2.0]);
    // the bite: low and long, its mouth on the ball
    let bite = |jaw: f64| {
        let mut r = Rex::at(c, dir, 1.0);
        r.hip.1 = 2.05;
        r.lean = 0.04;
        r.neck = 0.3;
        r.head = -0.05;
        r.tail = -0.35;
        r.jaw = jaw;
        r.feet = [(1.2, 0.0), (-1.1, 0.0)];
        r.look = (0.9, -0.4);
        r
    };
    let held = bite(1.3).with(Rex::mouth, c);
    // it runs, faster and faster
    let runs = |b: f64| {
        let u = seg(b, -2.0, 0.0);
        let g = 0.3 * u + 0.7 * u * u * u;
        let mut r = up_.to(&held, g);
        r.lean = lerp(up_.lean, held.lean, eio(seg(u, 0.0, 0.5)));
        r.neck = lerp(up_.neck, held.neck, eio(seg(u, 0.0, 0.6)));
        let gone = dist(up_.at, held.at) * g;
        r.walk(
            gone,
            1.7,
            bump(seg(u, 0.0, 0.25)).max(f64::from(u > 0.12)) * (1.0 - seg(u, 0.9, 1.0)),
        );
        r.hip.1 -= 0.12 * sin(2.0 * PI * gone / 1.7).abs();
        r.jaw = if u < 0.72 {
            0.2 + 0.8 * claps(b, &[-1.5, -1.0, -0.62])
        } else {
            lerp(0.2, 1.75, eo(seg(u, 0.72, 0.9))) - 0.45 * ei(seg(u, 0.9, 1.0))
        };
        r
    };
    undigested(fx, s, runs, &[-1.4, -0.9, -0.5]);
    let mut rex = if s.b < -2.0 { up_ } else { runs(s.b) };
    // after it: gulp, head back; proud, its feet before the mat and its belly over it; and what was that
    let mut proud = Rex::at((c.0 - 2.05 * dir, c.1 + 1.15), dir, 0.86);
    proud.hip.1 = 2.6;
    proud.lean = 0.42;
    proud.neck = 1.45;
    proud.long = 1.1;
    proud.head = 0.45;
    proud.jaw = 0.0;
    proud.lid = 1.0;
    proud.tail = 0.3;
    proud.feet = [(0.55, 0.0), (-0.95, 0.0)];
    let gulp = Rex {
        head: 0.85,
        jaw: 0.35,
        lid: 0.0,
        ..proud
    };
    let puzzled = Rex {
        head: -0.3,
        lid: 0.0,
        look: (0.1, -1.0),
        jaw: 0.1,
        lean: 0.62,
        ..proud
    };
    // (it steps over you, and looks back between its own legs)
    let looks = Rex {
        at: (c.0 + 1.4 * dir, c.1 + 1.3),
        lean: -0.05,
        neck: -0.62,
        long: 1.95,
        head: -2.9,
        jaw: 0.3,
        look: (1.0, 0.2),
        tail: 0.5,
        curl: -0.05,
        spark: 1.3,
        feet: [(1.5, 0.0), (0.4, 0.0)],
        ..puzzled
    };
    let popped = !you.plays(0.0);
    if s.b >= 0.0 {
        let keys = if popped {
            // it chews on nothing, and wonders
            // (its head low: the picture is a close one then)
            let chew = Rex {
                lean: 0.3,
                neck: 0.75,
                long: 0.95,
                head: 0.12,
                lid: 0.0,
                look: (0.2, 0.0),
                ..proud
            };
            vec![Key(0.3, 0.95, chew), Key(2.0, 2.4, puzzled), Key(2.9, 3.35, looks)]
        } else {
            vec![
                Key(0.3, 0.75, gulp),
                Key(0.8, 1.0, proud),
                Key(2.3, 2.55, puzzled),
                Key(3.0, 3.4, looks),
            ]
        };
        rex = acts(held, &keys, s.b);
        // (it steps up over it, one foot after the other)
        let u = s.on(0.3, 0.75);
        rex.feet[1].1 += 0.8 * bump(seg(u, 0.0, 0.6));
        rex.feet[0].1 += 0.8 * bump(seg(u, 0.45, 1.0));
        // (and later over you)
        let u = s.on(if popped { 2.9 } else { 3.0 }, if popped { 3.35 } else { 3.4 });
        rex.feet[0].1 += 1.3 * bump(seg(u, 0.0, 0.7));
        rex.feet[1].1 += 1.3 * bump(seg(u, 0.3, 1.0));
        if popped {
            rex.jaw = 0.7 * claps(s.b, &[0.75, 1.0, 1.25, 1.5, 1.75]) + 0.15 * s.on(2.0, 2.3);
        }
    }
    // down it goes: a while on each rib, and each gives under it
    let nest = |i: usize| [(1.95, -0.8), (1.4, -1.0), (0.85, -1.15)][i];
    let hits = [1.0, 1.5, 2.0];
    if !popped && s.b >= 0.0 {
        for (i, &b) in hits.iter().enumerate() {
            let near = [3, 2, 1][i];
            let gives = s.on(b - 0.08, b) * (1.0 - s.on(b + 0.3, b + 0.45)) + 0.45 * ring(s.since(b), 7.0, 0.3);
            rex.ribs[near] += 1.5 * gives;
            rex.ribs[near - 1] += 0.5 * gives;
            // (all of it jolts)
            rex.hip.1 -= 0.14 * fade(s.since(b), 0.2);
            rex.head += 0.1 * fade(s.since(b), 0.2);
        }
        // (you look out between two of them)
        let parts = eio(s.on(2.2, 2.4)) * (1.0 - s.on(2.9, 3.0));
        rex.ribs[1] -= 1.1 * parts;
        rex.ribs[2] += 1.5 * parts;
    }
    let trunk = rex.sheet(TRUNK);
    if you.plays(s.b) && s.b >= 0.0 {
        let (mut at, mut size, mut roll) = (c, 1.0, 0.0);
        if s.b < 0.62 {
            at = rex.mouth();
            size = lerp(1.0, 0.8, s.on(0.3, 0.62));
        } else if s.b < 3.0 {
            size = 0.76;
            let throat = rex.sheet(SKULL).at((0.3, -0.2));
            let mouth = rex.mouth();
            let mut stops = vec![(0.62, mouth), (0.8, throat)];
            stops.extend((0..3).map(|i| (hits[i], trunk.at(nest(i)))));
            stops.push((2.68, trunk.at(nest(2))));
            let i = stops.iter().rposition(|p| s.b >= p.0).unwrap_or(0);
            let (b0, p) = stops[i];
            let (b1, q) = stops.get(i + 1).copied().unwrap_or((3.0, c));
            // (it drops, and rests)
            let from = if (2..5).contains(&i) { b1 - 0.2 } else { b0 };
            let u = seg(s.b, from, b1);
            at = along(p, q, u * u);
            at.1 -= 0.35 * bump(u) * f64::from((2..5).contains(&i));
            size = lerp(size, 1.0, seg(s.b, 2.75, 3.0));
            roll = 0.35 * dir * ring(s.since(b0), 2.5, 0.35) * f64::from(i >= 2);
            if i >= 2 {
                at.1 -= 0.14 * bump(seg(s.since(b0), 0.0, 0.14));
            }
        }
        // what a ball looks like that is on its way through somebody
        let eyes = if s.b < 0.85 {
            None
        } else {
            let mut e = you.eyes((0.0, 0.0));
            let thump = hits.iter().map(|&b| fade(s.since(b), 0.2)).fold(0.0, f64::max);
            if s.b < 3.0 {
                e.look = if s.b < 2.2 { (0.3 * dir, 0.9) } else { (0.0, 0.0) };
                e.open = 1.0 - (1.6 * thump).min(1.0);
                e.wide = 1.25;
            } else if s.b < 3.2 {
                e.open = s.on(3.05, 3.2);
            } else {
                e.look = (0.9 * dir, 0.1);
            }
            Some(e)
        };
        let flat = 0.2
            * hits
                .iter()
                .chain(&[3.0])
                .map(|&b| fade(s.since(b), 0.22))
                .fold(0.0, f64::max);
        you.act(fx, at, size, flat, roll, eyes);
    }
    rex.draw(fx, LOW, MID + 1.0);
    if popped {
        // the crumbs fall through
        for i in 0..9u64 {
            let b0 = 1.0 + 0.1 * i as f64;
            let u = s.on(b0, b0 + 0.75);
            if u <= 0.0 {
                continue;
            }
            let from = trunk.at((1.9 - 0.14 * i as f64, -0.5));
            let to = (c.0 + 1.1 * rnd2(s.seed, 30 + i), c.1 + 0.5 + 0.5 * rnd2(s.seed, 40 + i));
            let p = (lerp(from.0, to.0, u), lerp(from.1, to.1, u * u));
            let mut t = Tool::new(Place::facing(up(p, MID + 0.5), 5.0 * u + i as f64));
            t.slab(
                &[(-0.26, -0.16), (0.24, -0.2), (0.2, 0.18), (-0.1, 0.28)],
                mix(you.glass, WHITE, 0.25),
            );
            fx.tool(t);
        }
    }
    for b in s.blows.iter().filter(|b| own(b)) {
        // (out at the bottom it only comes down on its mat: tok)
        let falls = b.slot >= 6 && Some(b.ball) == you.ball;
        if falls {
            struck_from(
                fx,
                s,
                b,
                &Hit {
                    star: 0.0,
                    light: 0.3,
                    ..Hit::FULL
                },
                b.at,
                PI / 2.0,
            );
        } else {
            land(fx, s, b, &Hit::FULL);
        }
    }
}

/// Where each of its pieces flies when it sneezes itself to bits, round a ball at the corner of the page `s` (as on
/// [`Rex::apart`]): a ring of bones, the ball free in its middle.
fn ring_of(s: &Sheet, i: usize) -> (P, f64) {
    let (p, a) = [
        ((-3.7, 1.75), 0.35),
        ((0.7, 2.35), -1.35),
        ((-4.1, -0.5), -0.1),
        ((2.5, 1.5), 2.35),
        ((2.3, -2.35), -1.5),
        ((-0.5, -2.85), -1.6),
    ][i];
    (s.at(p), a)
}

/// The second ending: it sneezes, and flies to bits all round you; and as it puts itself together again, clack, clack,
/// clack, it takes the wrong thing for its head, and has its own at the other end.
fn put_together(fx: &mut Fx, s: &Strike, you: &You) {
    let (c, dir) = (you.c, s.dir());
    let burst = !you.plays(0.0);
    let page = Sheet::new(c, dir, 1.0, 0.0);
    let ahead = |a: f64| if dir > 0.0 { -a } else { PI + a };
    let up_ = gets_up(fx, s, &[-4.0, -3.0]);
    // it walks up to you, and there is all that museum dust in its nose
    let near = Rex {
        lean: 0.6,
        neck: 1.2,
        long: 1.1,
        head: -0.25,
        jaw: 0.1,
        look: (0.8, -0.5),
        tail: -0.25,
        curl: 0.2,
        ..Rex::at(page.at((-4.0, -2.0)), dir, SNEEZER)
    };
    let walks = |b: f64| {
        let u = seg(b, -3.0, -2.0);
        let mut r = up_.to(&near, eio(u));
        r.walk(dist(up_.at, near.at) * eio(u), 1.6, bump(u).min(0.5) * 2.0);
        r
    };
    let itches = Rex {
        head: -0.05,
        neck: 1.35,
        lid: 0.45,
        slant: -1.0,
        jaw: 0.25,
        ..near
    };
    // the breath before: its head right back, its eyes shut
    let breath = Rex {
        lean: 0.8,
        neck: 1.95,
        head: 0.95,
        jaw: 0.9,
        lid: 1.0,
        slant: -1.0,
        tail: -0.45,
        arms: [0.5, 0.6],
        ..near
    };
    let achoo = Rex {
        lean: 0.05,
        neck: 0.0,
        long: 1.35,
        head: -0.22,
        jaw: 0.75,
        lid: 1.0,
        slant: 1.0,
        tail: 0.7,
        ..near
    }
    .with(|r| r.sheet(SKULL).at((2.95, 0.3)), page.at((-1.25, 0.35)));
    let mut rex = acts(
        if s.b < -2.0 { walks(s.b) } else { near },
        &[
            Key(-1.95, -1.7, itches),
            Key(-1.55, -1.05, breath),
            Key(-0.2, 0.0, achoo),
        ],
        s.b,
    );
    if s.b < -0.2 {
        // aah, aah: it swells, and quivers
        let full = s.on(-1.2, -1.0);
        rex.head += 0.03 * full * sin(60.0 * s.t);
        for (i, r) in rex.ribs.iter_mut().enumerate() {
            *r = 0.5 * full * (1.0 + 0.1 * i as f64);
        }
        let nose = rex.sheet(SKULL).at((3.0, 0.62));
        let draws = s.on(-1.6, -1.45) * (1.0 - s.on(-0.9, -0.7));
        for i in 0..4 {
            let u = (s.b * 2.0 + 0.27 * f64::from(i)).rem_euclid(1.0);
            let far = |u: f64| {
                let a = ahead(0.55 - 0.45 * f64::from(i) + 0.5 * u);
                polar(nose, a, 0.35 + 2.0 * (1.0 - u))
            };
            let pts: Vec<(P, f64)> = (0..=4)
                .map(|j| {
                    (
                        far((u + 0.07 * f64::from(j)).min(1.0)),
                        0.1 * draws * bump(f64::from(j) / 4.0 * 0.9 + 0.05) * bump(u),
                    )
                })
                .collect();
            if draws > 0.0 {
                fx.band(MID + 2.0, pts, WHITE, 0.0, true, 1.0);
            }
        }
    }
    // where the ball sits as its head, and where its own is then, on the end of its tail
    // (with you gone all of it stands nearer to your place)
    let head_at = page.at(if burst { (0.75, 0.95) } else { (0.0, 1.25) });
    let tail_end = page.at(if burst { (-2.75, 1.85) } else { (-3.7, 1.75) });
    let mut wrong = Rex {
        lean: 0.3,
        neck: 1.05,
        long: 0.85,
        feet: [(1.0, 0.0), (-0.55, 0.0)],
        hip: (0.0, 2.1),
        arms: [0.25, 0.1],
        spark: 1.15,
        jaw: 0.12,
        ..Rex::at(page.at((if burst { -1.6 } else { -2.35 }, -2.5)), dir, SNEEZER)
    };
    let clacks = if burst { [0.7, 1.0, 1.0] } else { [1.0, 1.5, 2.0] };
    let bites = if burst || !you.plays(0.5) { 9.0 } else { 3.0 };
    let mut ball_at = c;
    if s.b >= 0.0 {
        let whole = achoo.joints();
        let mut r = Rex {
            lid: 1.0 - s.on(0.6, 0.75),
            jaw: lerp(0.75, 0.12, s.on(0.3, 0.6)),
            ..wrong
        };
        // (a nod of all of it at every clack, and it breathes)
        for &b in &clacks {
            wrong.hip.1 -= 0.16 * fade(s.since(b), 0.22);
        }
        r.hip = wrong.hip;
        let joints = r.joints();
        let order = [2, 1, 0, 2, 0, 0];
        for i in 0..6 {
            let at = clacks[order[i]];
            let out = 0.1 + 0.9 * eo(s.on(0.0, 0.45));
            let (p, a) = whole[i];
            let (q, end) = ring_of(&page, i);
            let spins = [0.0, 3.0, 0.0, -2.0, 4.0, -4.0][i] * bump(out);
            let hop = 0.8 * bump(s.on(0.0, 0.45));
            let m = along(p, q, out);
            let lies = ((m.0, m.1 - hop), lerp(a, end, out) + spins);
            // (it twitches before it jumps)
            let u = s.on(at - 0.3, at);
            let (to, rest) = if i == SKULL { (tail_end, 0.1) } else { joints[i] };
            if u < 1.0 || i == SKULL {
                let m = along(lies.0, to, eio(u));
                r.apart[i] = Some(((m.0, m.1 - 1.4 * bump(u)), lerp(lies.1, rest, eio(u))));
            }
        }
        if s.b >= clacks[2] - 0.12 {
            // its tail comes round behind it with that skull on its end
            let lunge = ei(s.on(bites - 0.22, bites))
                - 0.35 * eio(s.on(bites - 0.55, bites - 0.25)) * (1.0 - s.on(bites - 0.22, bites));
            let off_ = s.on(bites + 0.12, bites + 0.45);
            let sways = 0.12 * sin(2.6 * (s.b - 2.0)) * s.on(2.1, 2.4) * (1.0 - s.on(bites - 0.5, bites - 0.3));
            let tilt = 0.1 - 0.22 * eio(s.on(2.2, 2.4)) * (1.0 - s.on(bites - 0.5, bites - 0.25)) + 0.12 * eio(off_);
            r.jaw = 0.12 + 1.15 * eio(s.on(bites - 0.55, bites - 0.2)) - 0.22 * s.on(bites - 0.06, bites);
            if !you.plays(s.b) && s.b > bites {
                // (it was more brittle than it looked)
                r.jaw = 0.45 * claps(s.b, &[3.4, 3.8]);
            }
            let teeth = polar((0.0, 0.0), tilt - 0.31 * 1.05, 2.6 * SNEEZER);
            let at_ball = page.at((0.0 - teeth.0, 1.25 - teeth.1));
            let mut to = along(tail_end, at_ball, lunge);
            // (and off it carries you, as a dog does a ball)
            let wags = 0.1 * sin(TAU * s.b) * s.on(bites + 0.5, bites + 0.7);
            to = (to.0 - (0.95 * eio(off_) + wags) * dir, to.1 + sways - 0.3 * bump(off_));
            r.apart[SKULL] = Some((to, tilt));
            r.tail_to = Some((to, ahead(tilt + 0.25)));
            r.look = along((0.9, -0.3), (0.0, 0.0), eio(s.on(bites + 0.25, bites + 0.4)));
            r.lid = 0.0;
        }
        let on = s.on(clacks[1] - 0.3, clacks[1]);
        ball_at = along(c, head_at, eio(on));
        ball_at.1 -= 0.9 * bump(on);
        if s.b >= bites {
            // it has you
            let m = r.mouth();
            ball_at = along(ball_at, m, s.on(bites, bites + 0.12));
        }
        rex = r;
        // (every piece throws up a little dust where it comes down)
        for i in 0..6 {
            let p = ring_of(&page, i).0;
            fx.dust(
                (p.0, p.1 + 0.3),
                0.9,
                seg(s.since(0.45), 0.0, 0.35),
                s.seed + 40 + i as u64,
            );
        }
        for (i, &b) in clacks.iter().enumerate() {
            fx.dust(
                page.at((-2.2, -2.6)),
                1.6,
                seg(s.since(b), 0.0, 0.4),
                s.seed + 50 + i as u64,
            );
        }
    }
    let low = if s.b < 0.0 { MID } else { LOW };
    rex.draw(fx, low, MID + 1.0);
    sneeze(fx, s, page.at((-1.1, 0.45)), ahead(-0.08));
    if you.plays(s.b) && s.b > -2.0 {
        let mut eyes = you.eyes((-0.9 * dir, -0.8));
        let (mut flat, mut way, mut at) = (0.0, PI / 2.0, ball_at);
        let mut roll = 0.0;
        if s.b < -0.05 {
            // it does not like the look of this
            let leans = eio(s.on(-1.4, -1.0));
            eyes.wide = 1.0 + 0.3 * leans;
            at.0 += 0.15 * dir * leans;
            roll = 0.12 * dir * leans;
        } else if s.b < clacks[1] {
            // blown as flat as a plate against the wind; then it shakes it off
            let blown = 1.0 - eio(s.on(0.55, 0.85));
            flat = 0.42 * blown;
            way = 0.0;
            at.0 += 0.55 * dir * blown;
            eyes.open = 1.0 - bump(s.on(0.72, 0.9));
            eyes.wide = lerp(1.0, 1.3, blown);
            eyes.look = if s.b < 0.8 { (0.0, 0.0) } else { (-0.9 * dir, 0.5) };
        } else if s.b < bites {
            eyes.wide = 1.3;
            eyes.look = if s.b < 2.0 {
                (0.0, 0.9)
            } else if s.b < 2.3 {
                (0.0, 0.0)
            } else {
                (-dir, -0.1)
            };
            eyes.open = 1.0 - bump(s.on(2.5, 2.65));
            flat = 0.2 * fade(s.since(clacks[1]), 0.25) + 0.12 * fade(s.since(clacks[2]), 0.2);
        } else {
            let bitten = fade(s.since(bites), 0.35);
            way = 0.0;
            flat = 0.2 * bitten;
            eyes.wide = 1.0 + 0.3 * bitten;
            eyes.look = (0.0, 0.0);
            eyes.open = 1.0 - 0.45 * s.on(3.3, 3.45);
            roll = -0.12 * dir * s.on(3.1, 3.4);
        }
        you.pressed(fx, at, 1.0, (flat, way), roll, Some(eyes));
    } else if burst && !you.domed && s.b > 1.15 {
        // the ball is gone: it takes the mat
        let u = eio(s.on(1.2, 1.5));
        let at = along(c, head_at, u);
        card(
            fx,
            up((at.0, at.1 - 0.8 * bump(u)), MID + 1.6),
            0.08 * dir + 0.12 * ring(s.since(1.5), 3.0, 0.5),
            lerp(1.0, 0.72, u),
            you.glass,
        );
        if let Some(ball) = you.ball {
            fx.no_mat(ball);
        }
    }
    for b in s.blows.iter().filter(|b| own(b)) {
        if b.slot >= 6 && Some(b.ball) == you.ball && !burst {
            struck_from(
                fx,
                s,
                b,
                &Hit {
                    star: 0.55,
                    ..Hit::FULL
                },
                head_at,
                ahead(-0.2),
            );
        } else {
            struck_from(
                fx,
                s,
                b,
                &Hit { star: 0.0, ..Hit::FULL }.in_col(WHITE),
                b.at,
                ahead(0.0),
            );
        }
    }
}

/// How big it is as it sneezes, and as it stands there afterwards.
const SNEEZER: f64 = 0.82;

/// ... tchoo: a big white cloud out of its nose at `nose`, blown toward `way`, that parts round whoever is in it.
fn sneeze(fx: &mut Fx, s: &Strike, nose: P, way: f64) {
    if s.b < -0.06 || s.b > 1.1 {
        return;
    }
    let out = 0.62 + 0.38 * eo(s.on(-0.06, 0.4));
    let goes = s.on(0.35, 1.1);
    fx.streaks(
        up(off(nose, way, 1.2, 0.0), LOW),
        way,
        4.2,
        2.2,
        WHITE,
        1.0 - s.on(0.1, 0.6),
    );
    // (a thin jet as far as the ball, and beyond it a great cloud)
    const PUFFS: [(f64, f64, f64); 13] = [
        (0.0, 0.0, 0.34),
        (0.45, -0.18, 0.4),
        (0.5, 0.28, 0.4),
        (1.1, -0.62, 0.5),
        (1.1, 0.6, 0.5),
        (1.9, -1.15, 0.62),
        (1.9, 1.05, 0.62),
        (2.8, -1.4, 0.85),
        (2.8, 1.3, 0.85),
        (3.9, -1.25, 0.95),
        (3.9, 1.15, 0.95),
        (4.6, 0.0, 1.05),
        (3.2, 0.0, 1.3),
    ];
    let mut t = Tool::new(Place::page(LOW + 0.5));
    for (i, (x, y, r)) in PUFFS.into_iter().enumerate() {
        // (gone from the nose first)
        let r = r
            * (1.0 - ei(seg(goes, 0.09 * (4.6 - x), 0.6 + 0.09 * (4.6 - x))))
            * (0.95 + 0.05 * sin(9.0 * s.now + 2.0 * i as f64));
        let p = off(nose, way, x * out + 1.3 * eo(goes), y * (0.6 + 0.4 * out + 0.3 * goes));
        if r > 0.04 {
            t.dot(p, r, WHITE);
        }
    }
    fx.tool(t);
}

/// A ball's mat by itself: a card in the frame of its side's colour, `k` times its size, turned by `roll`.
fn card(fx: &mut Fx, at: (f64, f64, f64), roll: f64, k: f64, col: Col) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.bar(-1.45, -1.7, 1.45, -1.4, mix(col, INK, 0.45))
        .flat()
        .bar(-1.45, -1.45, 1.45, 1.45, mix(col, INK, 0.1))
        .flat()
        .bar(-1.15, -1.15, 1.15, 1.15, mix(CREAM, INK, 0.14))
        .flat();
    fx.tool(t);
}

/// The dachshund: its coat, its tan muzzle and paws, its ears, its collar.
const COAT: Col = hex(0xc4602a);
const TAN: Col = hex(0xf7c987);
const EAR: Col = hex(0x7a3216);
const COLLAR: Col = hex(0xe3263a);

/// A dachshund from the side, longer than a dog should be: a sausage on four stumps, with a long nose and ears that hang.
#[derive(Clone, Copy)]
struct Dog {
    /// The page point under its chest, the way it looks, and how big it is.
    at: P,
    dir: f64,
    k: f64,
    /// How long its back is.
    long: f64,
    /// How far it has trotted, in balls; how far it wags; how low its nose is; how far it sits.
    gone: f64,
    wag: f64,
    nose: f64,
    sits: f64,
    /// It has a shin bone across its mouth.
    bone: bool,
    /// Its eye is shut with pleasure.
    glad: bool,
}

impl Dog {
    fn draw(&self, fx: &mut Fx, h: f64) {
        let s = Sheet::new(self.at, self.dir, self.k, 0.0);
        let mut t = Heap::new();
        let hop = 0.06 * sin(TAU * self.gone / 1.1).abs();
        let chest = (0.0, 0.78 + hop);
        let rump = (-self.long, 0.78 + 0.08 * sin(TAU * self.gone / 1.1) - 0.3 * self.sits);
        // the legs of the far side, and those of the near one
        let legs = |t: &mut Heap, late: f64, col: Col, paw: Col| {
            for (i, x) in [0.0, -self.long].into_iter().enumerate() {
                let p = TAU * (self.gone / 1.1 + late + 0.5 * i as f64);
                let foot = (
                    x + 0.05 + 0.3 * sin(p) + 0.45 * self.sits * i as f64,
                    0.12 + 0.2 * cos(p).max(0.0) * f64::from(self.gone > 0.0),
                );
                let top = if i == 0 { chest } else { rump };
                t.piece().rod(&s, &[(x, top.1 - 0.15), foot], 0.2, 0.15, col).rod(
                    &s,
                    &[foot, (foot.0 + 0.18, foot.1 - 0.02)],
                    0.14,
                    0.12,
                    paw,
                );
            }
        };
        legs(&mut t, 0.5, EAR, mix(TAN, EAR, 0.45));
        // its tail
        let root = (rump.0 - 0.2, rump.1 + 0.12);
        let tip = 0.35 * self.wag * sin(TAU * 1.6 * self.gone + 26.0 * self.wag);
        t.piece().rod(
            &s,
            &curve(
                root,
                (root.0 - 0.5, root.1 + 0.1),
                (root.0 - 0.75 + tip, root.1 + 0.85),
                6,
            ),
            0.13,
            0.05,
            COAT,
        );
        legs(&mut t, 0.0, COAT, TAN);
        let sag = (along(chest, rump, 0.5).0, lerp(chest.1, rump.1, 0.5) - 0.07);
        t.piece().rod(&s, &curve(chest, sag, rump, 6), 0.42, 0.38, COAT).rod(
            &s,
            &[(chest.0 + 0.1, chest.1 - 0.1), (chest.0 + 0.16, chest.1 + 0.05)],
            0.27,
            0.27,
            TAN,
        );
        // the head: a dome, a long nose, one ear hanging
        let head = s.on(
            (chest.0 + 0.62, chest.1 + 0.62 - 0.55 * self.nose),
            -0.5 * self.nose + 0.05,
        );
        t.piece().rod(
            &s,
            &[(chest.0 + 0.15, chest.1 + 0.12), s_of(chest, self.nose)],
            0.33,
            0.3,
            COAT,
        );
        t.piece().rod(
            &s,
            &[
                (chest.0 + 0.2, chest.1 + 0.36 - 0.2 * self.nose),
                (chest.0 + 0.5, chest.1 + 0.12 - 0.3 * self.nose),
            ],
            0.1,
            0.1,
            COLLAR,
        );
        t.piece()
            .rod(&head, &[(0.1, -0.02), (0.98, -0.14)], 0.3, 0.17, COAT)
            .rod(&head, &[(0.55, -0.18), (1.0, -0.2)], 0.16, 0.13, TAN)
            .dot(&head, (0.0, 0.08), 0.39, COAT)
            .spot(&head, (1.12, -0.05), 0.13, INK);
        if self.glad {
            t.rod(&head, &[(0.18, 0.18), (0.3, 0.27), (0.42, 0.18)], 0.05, 0.05, INK);
        } else {
            t.spot(&head, (0.3, 0.2), 0.13, WHITE)
                .spot(&head, (0.33, 0.19), 0.085, INK);
        }
        let flap = 0.1 * sin(TAU * self.gone / 1.1 + 0.6);
        t.piece().rod(
            &head,
            &[(-0.12, 0.22), (-0.24 - flap, -0.15), (-0.2 - 1.6 * flap, -0.42)],
            0.15,
            0.24,
            EAR,
        );
        if self.bone {
            shin(&mut t, &head.on((0.92, -0.34), 0.05));
        }
        t.draw(fx, h, h, 0.08 * self.k, INK);
    }
}

/// Where a dog's neck ends whose chest is at `chest` and whose nose hangs by `low`.
fn s_of(chest: P, low: f64) -> P {
    (chest.0 + 0.55, chest.1 + 0.5 - 0.5 * low)
}

/// The shin bone by itself, its middle at the corner of the page `s`, lying along it.
fn shin(t: &mut Heap, s: &Sheet) {
    t.piece();
    for x in [-0.8, 0.8] {
        for y in [-0.15, 0.15] {
            t.dot(s, (x, y), 0.2, BONE);
        }
    }
    t.rod(s, &[(-0.75, 0.0), (0.75, 0.0)], 0.15, 0.15, BONE);
}

/// The third ending: it roars, and is a museum's T. rex to the last bone; and a small dog comes by, who has never seen so
/// many bones in one place. It takes only the one.
fn the_dog(fx: &mut Fx, s: &Strike, you: &You) {
    const ROAR: f64 = -3.0;
    let (c, dir) = (you.c, s.dir());
    let burst = !you.plays(0.0);
    let up_ = gets_up(fx, s, &[-4.0]);
    // it stands on the way from the shooter to you, where one looks just then: the middle of it, and its feet
    let from_you = 0.42 * dist(s.me, c);
    let mid = polar(c, angle(c, s.me), from_you.clamp(2.6, 5.0));
    let mid = (c.0 - dir * (dir * (c.0 - mid.0)).max(2.6), mid.1);
    let ground = (mid.0 - 1.4 * dir, mid.1 + 1.9);
    let mut roar = Rex::at(ground, dir, 0.72);
    roar.lean = 0.35;
    roar.neck = 1.1;
    roar.head = -0.22;
    roar.jaw = 1.25;
    roar.lid = 0.3;
    roar.slant = 1.0;
    roar.tail = 0.5;
    roar.curl = 0.18;
    roar.arms = [0.7, 0.7];
    let comes = Rex {
        jaw: 0.5,
        head: 0.1,
        ..roar
    };
    let what = Rex {
        jaw: 0.25,
        head: -0.5,
        neck: 1.25,
        lid: 0.0,
        look: (-0.5, -1.0),
        tail: 0.1,
        arms: [0.0; 2],
        ..roar
    };
    // pop: a jump goes through it
    let robbed = Rex {
        jaw: 0.9,
        head: 0.1,
        neck: 1.6,
        look: (0.0, -0.5),
        spark: 1.5,
        lean: 0.55,
        shin: false,
        feet: [roar.feet[0], (-0.35, 0.4)],
        arms: [1.1, 1.1],
        ..what
    };
    // and it looks round, and down at the gap
    let looks = Rex {
        about: true,
        jaw: 0.6,
        head: -0.5,
        neck: 1.0,
        long: 1.45,
        look: (0.6, -0.8),
        spark: 1.4,
        ..robbed
    };
    let mut fallen = Rex {
        k: 0.82,
        head: 0.05,
        neck: 1.5,
        look: (0.0, 0.0),
        spark: 0.75,
        lean: 0.5,
        feet: [(0.25, 0.0), (0.5, 0.75)],
        ..robbed
    };
    let one_leg = fallen;
    // (it lies across you, its neck over your head: one sees your face between its ribs and its chin)
    fallen.hip.1 = 1.0;
    fallen.lean = 0.08;
    fallen.neck = -0.05;
    fallen.long = 1.5;
    fallen.head = -0.1;
    fallen.jaw = 0.4;
    fallen.tail = 0.3;
    fallen.feet = [(-1.45, 0.5), (-0.3, -0.2)];
    fallen.arms = [2.3, 2.0];
    fallen.spark = 1.3;
    let fallen = fallen.with(|r| r.sheet(TRUNK).at((3.05, 0.0)), (c.0, c.1 - 0.62));
    let leaves = 0.9 * dist(up_.at, roar.at);
    let mut rex = if s.b < ROAR - 0.12 {
        let u = s.on(-3.72, ROAR - 0.12);
        let mut r = up_.to(&comes, eio(u));
        r.walk(leaves * eio(u), 1.8, (4.0 * bump(u)).min(1.0));
        r
    } else {
        acts(
            comes,
            &[
                Key(ROAR - 0.12, ROAR, roar),
                Key(-2.3, -2.0, what),
                Key(SNAP, SNAP + 0.12, robbed),
                Key(-0.78, -0.6, looks),
            ],
            s.b,
        )
    };
    // the roar goes through everything
    let roars = s.on(ROAR, ROAR + 0.1) * (1.0 - s.on(-2.45, -2.25));
    if roars > 0.0 {
        rex.at.0 += 0.05 * roars * sin(90.0 * s.t);
        rex.head += 0.03 * roars * sin(70.0 * s.t);
        let m = rex.mouth();
        for i in 0..3 {
            let u = ((s.b - ROAR) * 2.2 + f64::from(i) / 3.0).rem_euclid(1.0);
            let way = angle(m, (c.0 + 0.5 * dir, c.1));
            fx.arc3(
                up(m, MID + 2.0),
                0.8 + 3.2 * u,
                way - 0.5,
                way + 0.5,
                0.2,
                WHITE,
                roars * (1.0 - u * u),
            );
        }
        if you.plays(s.b) {
            let mut eyes = you.eyes((-0.6 * dir, 0.7));
            eyes.wide = 1.3;
            let p = (c.0 + 0.3 * dir * roars + 0.06 * sin(100.0 * s.t), c.1 + 0.1);
            you.act(fx, p, 1.0, 0.1 * roars, 0.15 * dir * roars, Some(eyes));
        }
    } else if you.plays(s.b) && s.b > ROAR && s.b < -0.05 {
        let mut eyes = you.eyes(polar(
            (0.0, 0.0),
            angle(c, if s.b < SNAP { rex.mouth() } else { ground }),
            0.95,
        ));
        eyes.open = 1.0 - s.on(-0.25, -0.1);
        eyes.wide = lerp(1.2, 1.0, s.on(-2.2, -2.0));
        you.act(fx, c, 1.0, 0.0, 0.0, Some(eyes));
    }
    // it pulls, and the leg goes with it
    let tugs = s.on(-1.38, -1.3) * (1.0 - s.on(SNAP - 0.02, SNAP));
    rex.feet[1].0 += tugs * (0.22 + 0.1 * sin(9.0 * PI * s.b));
    if s.b >= SNAP {
        // it wants to go after that, and there is nothing under it
        let u = s.on(-0.42, 0.0);
        if u > 0.0 {
            rex = looks.to(&fallen, u * u);
            rex.at.1 -= 1.1 * bump(u);
            rex.roll = -0.55 * bump(u * u);
        }
        let stays = 1.0 - s.on(-0.34, -0.2);
        if stays > 0.0 {
            // (its foot has noticed nothing)
            let mut t = Heap::new();
            let foot = Sheet::new(roar.sheet(LEGS[1]).at((0.0, -roar.hip.1)), dir, roar.k * stays, 0.0);
            toes(&mut t, &foot, roar.feet[1], BONE);
            t.dot(&foot, (roar.feet[1].0 - 0.42, 0.62), 0.21, BONE);
            t.draw(fx, LOW, MID + 0.9, 0.12 * foot.k(), GREEN);
        }
    }
    let mut lies = 0.0;
    if s.b >= 0.0 {
        rex = fallen;
        if burst {
            // the dog drags off all the rest of it, tug by tug
            let tugs = 3.0 * s.on(1.5, 3.6);
            let far = 6.0 * (tugs.floor() + eo(tugs - tugs.floor())) / 3.0;
            rex.at.0 += dir * far;
            rex.look = (-0.9 * s.on(1.4, 1.6), 0.4);
        } else {
            lies = 1.0 - s.on(1.05, 1.3);
            rex = after_the_dog(s, c, dir, &fallen, &one_leg);
            // (if that bursts you there is nothing left to stand on)
            if you.gone < 3.2 {
                rex.at.1 += 1.7 * ei(s.on(3.05, 3.3));
            }
        }
        let age = s.since(0.0);
        for (i, x) in [-3.6, 2.9, 0.0].into_iter().enumerate() {
            fx.dust(
                (c.0 + x * dir, c.1 + 1.0),
                1.7,
                seg(age, 0.0, 0.6),
                s.seed + 80 + i as u64,
            );
        }
    }
    let low = if s.b < -0.1 { MID + 0.4 } else { LOW };
    rex.draw(fx, low, MID + 1.0);
    if you.plays(s.b) && s.b >= 0.0 {
        let trodden = s.on(2.93, 3.0);
        let mut e = if s.b < 0.75 {
            you.eyes((0.0, -0.6))
        } else if s.b < 1.6 {
            you.eyes((0.8 * dir, 0.8))
        } else if s.b < 2.9 {
            // (it sees it come, hop by hop)
            you.eyes((-0.9 * dir, -0.3))
        } else {
            you.eyes((0.0, 0.9 - 0.9 * s.on(3.4, 3.5)))
        };
        e.wide = 1.0 + 0.3 * (1.0 - s.on(0.5, 0.9)) + 0.3 * s.on(2.4, 2.6);
        let blinks = bump(s.on(0.62, 0.82)) + bump(s.on(2.05, 2.2));
        e.open = ((1.0 - blinks) * (1.0 - trodden) + 0.55 * s.on(3.25, 3.4)).clamp(0.0, 1.0);
        let flat = 0.22 * lies + 0.34 * trodden * (1.0 - 0.35 * s.on(3.05, 3.4)) + 0.02 * sin(9.0 * s.t) * trodden;
        you.act(fx, (c.0, c.1 + 0.18 * lies + 0.35 * trodden), 1.0, flat, 0.0, Some(e));
    }
    small_dog(fx, s, c, ground, &rex, burst);
    for b in s.blows.iter().filter(|b| own(b)) {
        // (both come down on it from above)
        let star = if b.slot >= 6 { 1.0 } else { 0.5 };
        struck_from(fx, s, b, &Hit { star, ..Hit::FULL }, b.at, PI / 2.0);
    }
}

/// It gets up again on the leg it has, and goes after its shin in hops: the third is on you, and there it stays.
fn after_the_dog(s: &Strike, c: P, dir: f64, fallen: &Rex, one_leg: &Rex) -> Rex {
    let hops = Rex {
        at: (c.0 - 4.0 * dir, c.1 + 2.0),
        k: 0.8,
        lean: 0.25,
        neck: 1.0,
        head: -0.1,
        jaw: 0.5,
        look: (0.9, -0.3),
        spark: 1.1,
        arms: [0.9, 0.7],
        lid: 0.25,
        slant: 1.0,
        feet: [(0.2, 0.0), (0.6, 0.85)],
        ..*one_leg
    };
    let mut r = acts(*fallen, &[Key(1.05, 1.5, hops)], s.b);
    let stops = [
        (1.5, hops.at),
        (2.0, (c.0 - 3.1 * dir, c.1 + 2.0)),
        (2.5, (c.0 - 1.9 * dir, c.1 + 1.7)),
        (3.0, (c.0 - 0.2 * dir, c.1 - 0.55)),
    ];
    for w in stops.windows(2) {
        let ((b0, p), (b1, q)) = (w[0], w[1]);
        if s.b < b0 {
            break;
        }
        let u = s.on(b0 + 0.12, b1);
        r.at = along(p, q, u);
        r.at.1 -= 1.1 * bump(u);
        // (it goes down on its knee before each, and as it lands)
        let press = bump(s.on(b0 - 0.05, b0 + 0.2)) + 0.8 * fade(s.since(b1), 0.25);
        r.hip.1 = 2.25 - 0.55 * press;
        r.feet[1].1 = 0.85 + 0.35 * bump(u);
        r.tail = 0.25 * sin(TAU * u);
        r.arms = [0.9 + 0.9 * bump(u), 0.7 + 0.9 * bump(u)];
    }
    if s.b >= 3.0 {
        // on a round thing, on one leg
        r.hip.1 = 1.9 - 0.3 * fade(s.since(3.0), 0.3);
        r.lean = 0.35;
        r.roll = 0.06 * sin(5.0 * s.now) * (1.0 - s.on(3.4, 3.6));
        r.arms = [1.3, 1.2];
        r.lid = 0.0;
        r.look = (0.9, -0.6);
        r.jaw = 0.35;
        r.head = -0.25;
        r.tail = 0.2;
    }
    r
}

/// When the bone comes out.
const SNAP: f64 = -1.1;

/// What the dog does all this time: in it trots to the feet at `ground`, sniffs, takes hold of the bone and pulls, and is
/// off past you with it; and there it sits.
fn small_dog(fx: &mut Fx, s: &Strike, c: P, ground: P, rex: &Rex, burst: bool) {
    let dir = s.dir();
    let at = |x: f64| (ground.0 + x * dir, ground.1 + 0.35);
    let mut dog = Dog {
        at: at(9.0),
        dir: -dir,
        k: 0.85,
        long: 2.2,
        gone: 0.0,
        wag: 0.4,
        nose: 0.0,
        sits: 0.0,
        bone: false,
        glad: false,
    };
    if s.b < -2.6 {
        return;
    }
    // where it has the shin between its teeth, and where it lands when that gives
    const BITES: f64 = 0.95;
    const LANDS: f64 = 3.4;
    if s.b < SNAP {
        let u = eo(s.on(-2.6, -1.95));
        dog.at = at(lerp(9.0, BITES, u));
        dog.gone = if u < 1.0 { 9.0 * u } else { 0.0 };
        // sniff, sniff; and it has it, and pulls
        let has = s.on(-1.45, -1.35);
        dog.nose = (0.55 + 0.3 * bump(s.on(-1.95, -1.7)) + 0.3 * bump(s.on(-1.7, -1.45))) * (1.0 - has);
        dog.at.0 += dir * s.on(-1.38, -1.3) * (0.16 + 0.07 * sin(9.0 * PI * s.b));
        dog.wag = s.on(-1.95, -1.8);
    } else {
        // plop, out it is; off with it, past you; it looks round there, and sits down
        dog.at = at(lerp(BITES + 0.2, LANDS, eo(s.on(SNAP, SNAP + 0.2))));
        dog.at.1 -= 0.35 * bump(s.on(SNAP, SNAP + 0.2));
        let u = eio(s.on(-0.72, 0.0));
        dog.bone = true;
        if s.b >= -0.72 {
            dog.dir = dir;
            // (it turns round on the spot)
            let from = at(LANDS + 1.9);
            dog.at = along(from, (c.0 + 2.0 * dir, c.1 + 2.55), u);
            dog.gone = if u > 0.0 && u < 1.0 { 7.0 * u } else { 0.0 };
        }
        dog.wag = 0.6;
        if s.b > 0.55 {
            dog.dir = -dir;
            dog.at.0 += 0.45 * dir;
            dog.sits = s.on(0.7, 0.95);
            dog.glad = s.b > 1.6;
            dog.wag = 1.0;
        }
    }
    if burst && s.b > 0.8 {
        // and back it comes, for all the others
        let u = eo(s.on(0.8, 1.4));
        let chin = rex.sheet(SKULL).at((1.9, -0.75));
        dog.sits = 0.0;
        dog.glad = false;
        dog.bone = s.b < 0.85;
        dog.gone = if u < 1.0 {
            4.0 * u
        } else {
            3.0 * s.b * f64::from(s.b > 1.5)
        };
        dog.at = along(dog.at, (chin.0 + 1.35 * dir, chin.1 + 0.95), u);
        dog.nose = 0.25 * u;
        dog.wag = 1.0;
    }
    dog.draw(fx, MID + 1.6);
}

// ---- TINY ARMS

/// A pat, and what it feels like at last.
const PAT: Hit = Hit {
    star: 0.0,
    light: 0.35,
    dust: 0.0,
    jolt: 0.45,
    ..Hit::FULL
};
const SPARK: Col = hex(0xffd83a);
/// How big the giant is, and when its little arm lies on you.
const GIANT: f64 = 1.22;
const TOCK: f64 = 3.0;
/// Its little arms: pinker than all its other bones, for they are what one is to look at.
const ARM: Col = hex(0xffc4a2);
const ARM_LO: Col = hex(0xe09a78);

/// The page of the giant's arm `i`, the shoulder at its corner: before the chest, over the bare page. It is stretched by
/// `out` (0 to 1) as far as it goes.
fn reach(rex: &Rex, i: usize, out: f64) -> Sheet {
    let o = rex.sheet(TRUNK).at([(2.2, -1.75), (2.75, -1.45)][i]);
    Sheet::new(
        (o.0 + 0.42 * out * rex.dir, o.1),
        rex.dir,
        rex.k * (1.0 + 0.14 * out),
        rex.arms[i],
    )
}

/// Draws a little arm on the page `s` in a thick line of ink, so that nobody takes it for a rib.
fn spoon(fx: &mut Fx, s: &Sheet, col: Col, h: f64) {
    let mut t = Heap::new();
    little_arm(&mut t, s, col);
    t.draw(fx, h, h, 0.13, INK);
}

/// Pit, pat, pit, pat: how far its arm `i` is stretched out at the beat `b`, if it pats till `until`.
fn pats(b: f64, i: usize, until: f64) -> f64 {
    if b >= until {
        return 0.0;
    }
    let mine = [0.5, 0.0][i];
    [mine, mine + 1.0]
        .into_iter()
        .map(|at| ei(seg(b, at - 0.2, at)) * (1.0 - eio(seg(b, at + 0.14, at + 0.42))))
        .fold(0.0, f64::max)
}

/// The page shakes with its steps, the light goes, a head as big as a sofa comes in over you; and all it has to hit you
/// with is that.
fn tiny_arms(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    no_arm(fx, s, -1.6);
    let you = You::of(s);
    let (c, dir) = (you.c, s.dir());
    let burst = you.gone < 2.9;
    // three steps, each nearer and each heavier
    for (i, b) in [-4.0, -3.0, -2.0].into_iter().enumerate() {
        let k = 0.5 + 0.25 * i as f64;
        let from = (c.0 + (9.0 - 2.0 * i as f64) * dir, c.1 + 1.5);
        let age = s.since(b);
        fx.ripple(from, 22.0 * age.max(0.0), 2.4, 3.0, 0.4 * k * fade(age, 0.6));
        fx.dust(
            (c.0 + (6.2 - 1.2 * i as f64) * dir, c.1 + 2.4),
            1.6 * k,
            seg(age, 0.0, 0.5),
            s.seed + i as u64,
        );
        for f in s.foes.iter().chain(&s.mates) {
            let late = age - dist(f.at, from) / 26.0;
            fx.pose(
                f.ball,
                Pose {
                    lift: 1.1 * k * bump(seg(late, 0.0, 0.24)),
                    ..Pose::REST
                },
            );
        }
    }
    // its shadow is there before it
    let dark = eio(s.on(-2.0, -1.4)) * (1.0 - s.on(-1.1, -0.7));
    if dark > 0.0 {
        let shade = Sheet::new(
            (c.0 + lerp(6.5, 2.6, s.on(-2.0, -1.1)) * dir, c.1 - 1.4),
            -dir,
            1.9,
            -0.1,
        );
        fx.paper()
            .poly(&SKULL_LINE.map(|p| shade.at(p)), INK, 0.55 * dark)
            .poly(
                &[(0.2, 0.0), (2.5, -0.1), (2.3, -0.8), (0.6, -0.8)].map(|p| shade.at(p)),
                INK,
                0.55 * dark,
            );
    }
    if s.b > -2.0 {
        let rex = giant(s, &you, burst);
        let bare = Rex {
            armed: [false; 2],
            ..rex
        };
        bare.draw(fx, MID + 1.2, MID + 1.2);
        let until = if burst { you.gone + 0.3 } else { 2.0 };
        for i in (0..2).filter(|&i| rex.armed[i]) {
            spoon(fx, &reach(&rex, i, pats(s.b, i, until)), [ARM_LO, ARM][i], MID + 1.4);
        }
        let head = rex.sheet(SKULL);
        if s.b < 0.0 {
            fx.lit(
                up(head.at((1.5, -1.0)), 3.0),
                hex(0xd8ffb0),
                0.5 * s.on(-1.4, -0.9),
                3.0,
            );
        }
        off_it_comes(fx, s, &you, &rex, burst);
    }
    looks_on(fx, s, &you);
    // pit: three little sparks where it touches
    for b in s
        .blows
        .iter()
        .filter(|b| own(b) && b.slot < 6 && b.ball == you.ball.unwrap_or(usize::MAX))
    {
        let u = seg(b.now, 0.0, 0.26);
        if b.landed() && u < 1.0 {
            let y = if b.slot % 2 == 0 { -0.2 } else { 0.5 };
            let mut t = Tool::new(Place::page(MID + 2.4));
            for a in [-1.15, -0.35, 0.45] {
                let a = if dir > 0.0 { a - 0.6 } else { PI - a + 0.6 };
                let at = polar((c.0 + 0.85 * dir, c.1 + y), a, 0.4 + 0.35 * u);
                t.taper(&[at, polar(at, a, 0.45 * (1.0 - u) + 0.05)], 0.1, 0.05, SPARK)
                    .flat();
            }
            fx.tool(t);
        }
    }
    strikes(fx, s, &PAT, |b| if b.slot >= 6 { (1e4, 1e4) } else { b.at });
    for b in s.blows.iter().filter(|b| own(b) && b.slot >= 6) {
        // (it comes down on your head)
        struck_from(
            fx,
            s,
            b,
            &Hit {
                star: 0.8,
                dust: 0.5,
                ..Hit::FULL
            },
            b.at,
            PI / 2.0,
        );
    }
}

/// The giant over you: how it stands at this moment.
fn giant(s: &Strike, you: &You, burst: bool) -> Rex {
    let (c, dir) = (you.c, s.dir());
    let mut over = Rex::at(c, -dir, GIANT);
    over.lean = 1.12;
    over.neck = 1.75;
    over.long = 0.95;
    over.head = -0.08;
    over.jaw = 0.12;
    over.look = (0.3, -0.9);
    over.lid = 0.35;
    over.slant = 1.0;
    over.arms = [0.0, 0.12];
    let over = over.with(|r| reach(r, 1, 0.0).o, (c.0 + 3.0 * dir, c.1 - 0.25));
    // (it is a long way for such arms: its chest comes after them, its head stays behind)
    let strains = Rex {
        at: (over.at.0 - 0.12 * dir, over.at.1 - 0.1),
        lean: 1.0,
        neck: 2.1,
        head: 0.12,
        jaw: 0.3,
        lid: 0.55,
        look: (0.6, -0.9),
        ..over
    };
    let out = Rex {
        at: (over.at.0 + 7.0 * dir, over.at.1 - 0.6),
        jaw: 0.6,
        ..over
    };
    let roars = Rex {
        jaw: 0.75,
        head: 0.1,
        at: (over.at.0 + 0.3 * dir, over.at.1 - 0.4),
        ..over
    };
    // (no spark of it is angry any more: it looks at its arms, and pulls itself together)
    let doubts = Rex {
        lid: 0.0,
        slant: 0.0,
        look: (-0.7, -0.9),
        spark: 1.15,
        head: -0.24,
        jaw: 0.2,
        ..over
    };
    let winds = Rex {
        at: (over.at.0 + 0.9 * dir, over.at.1 - 0.15),
        lean: 1.3,
        lid: 0.4,
        slant: 1.0,
        look: (0.6, -0.7),
        jaw: 0.6,
        head: 0.12,
        arms: [0.4, 2.2],
        ..over
    };
    let swings = Rex {
        at: (over.at.0 - 0.1 * dir, over.at.1 + 0.1),
        lean: 0.95,
        jaw: 0.3,
        head: -0.1,
        arms: [0.4, -0.3],
        ..winds
    };
    let other = Rex {
        look: (-0.8, -0.9),
        lid: 0.12,
        slant: -1.0,
        spark: 1.25,
        head: -0.22,
        jaw: 0.32,
        arms: [0.7, 0.0],
        at: (over.at.0 + 0.35 * dir, over.at.1 - 0.1),
        ..over
    };
    let mut r = if burst {
        // nobody there any more: it pats on, and its arm drops off
        let g = you.gone;
        acts(
            out,
            &[
                Key(-1.8, -1.0, roars),
                Key(-0.95, -0.55, over),
                Key(
                    g + 0.35,
                    g + 0.6,
                    Rex {
                        arms: [0.3, 0.4],
                        ..doubts
                    },
                ),
                Key(
                    g + 1.5,
                    g + 1.8,
                    Rex {
                        look: (0.0, 0.0),
                        ..other
                    },
                ),
            ],
            s.b,
        )
    } else {
        acts(
            out,
            &[
                Key(-1.8, -1.0, roars),
                Key(-0.95, -0.55, over),
                Key(0.3, 0.9, strains),
                Key(2.05, 2.3, doubts),
                Key(2.55, 2.84, winds),
                Key(2.86, TOCK, swings),
                Key(3.2, 3.45, other),
            ],
            s.b,
        )
    };
    // it goes into every pat with all it has
    let until = if burst { you.gone + 0.3 } else { 2.0 };
    for i in 0..2 {
        let out = pats(s.b, i, until);
        r.at.0 -= 0.18 * out * dir;
        r.head += 0.05 * out;
        r.arms[i] += 0.35 * (1.0 - out) * bump(s.on(-0.4, 2.0)).min(0.4) / 0.4;
    }
    if !burst {
        let shakes = s.on(0.6, 0.9) * (1.0 - s.on(1.9, 2.0));
        r.at.0 += 0.03 * shakes * sin(75.0 * s.t);
    }
    if !burst && s.b > 3.45 {
        r.arms[0] += 0.18 * sin(TAU * 2.0 * s.b);
    }
    r.armed[1] = if burst { s.b < you.gone + 0.6 } else { s.b < 2.93 };
    r
}

/// The arm by itself, from where it lets go: down on your head it comes, tock, and there it lies; or on the mat, if there
/// is nobody, and there it goes on: pit, pat.
fn off_it_comes(fx: &mut Fx, s: &Strike, you: &You, rex: &Rex, burst: bool) {
    let (c, dir) = (you.c, s.dir());
    let root = reach(rex, 1, 0.0);
    let (from, to) = if burst {
        (you.gone + 0.6, you.gone + 0.95)
    } else {
        (2.93, TOCK)
    };
    if s.b < from {
        return;
    }
    let u = s.on(from, to);
    let alone = burst || you.gone < 3.6 && s.b >= you.gone || you.ball.is_none() || you.domed;
    if !alone && s.b >= TOCK {
        // (from here on the ball has it: `souvenir`)
        return;
    }
    let (head, mat) = ((c.0 + 0.95 * dir, c.1 - 1.0), (c.0 + 0.95 * dir, c.1 + 0.35));
    let from_there = if burst { root.o } else { (c.0 + 2.2 * dir, c.1 - 1.9) };
    let there = if burst || you.ball.is_none() {
        mat
    } else {
        along(head, mat, ei(s.on(you.gone + 0.1, you.gone + 0.35)))
    };
    let at = along(from_there, there, u);
    // (on the eighths, as if there were still somebody)
    let first = if burst { to } else { you.gone.max(TOCK) + 0.3 };
    let first = (2.0 * first).ceil() / 2.0;
    let pats = (0..5)
        .map(|i| first + 0.5 * f64::from(i))
        .map(|b| bump(s.on(b - 0.36, b)) * f64::from(s.b >= first - 0.36))
        .fold(0.0, f64::max);
    let page = Sheet::new(
        (at.0, at.1 - 1.2 * bump(u) * f64::from(burst)),
        -dir,
        GIANT * 0.95,
        lerp(1.4, 0.0, u) + 0.6 * pats,
    );
    spoon(fx, &page, ARM, MID + 1.6);
}

/// How far a ball is off the page while one of these acts has it, in balls: nobody sees that but the arm it has kept.
const HAIR: f64 = 0.003;

/// The balls that this act strikes put away the arm they have kept, from the beat `from` to the hit (from there on
/// [`souvenir`] knows by itself): it would lie across their faces.
fn no_arm(fx: &mut Fx, s: &Strike, from: f64) {
    let u = s.on(from, from + 0.3) * f64::from(s.b < 0.1);
    for (i, b) in s.blows.iter().enumerate() {
        if u > 0.0 && s.blows[..i].iter().all(|o| o.ball != b.ball) {
            fx.pose(
                b.ball,
                Pose {
                    lift: HAIR * u,
                    ..Pose::REST
                },
            );
        }
    }
}

/// What you make of it: frightened to death; then puzzled; and in the end bored.
fn looks_on(fx: &mut Fx, s: &Strike, you: &You) {
    if !you.plays(s.b) || s.b < -1.6 {
        return;
    }
    let dir = s.dir();
    let mut eyes = you.eyes((0.0, 0.0));
    if s.b < -0.15 {
        eyes.look = (0.6 * dir, 1.0);
        eyes.wide = 1.35;
        eyes.open = 1.0;
    } else if s.b < 0.8 {
        // (it has shut them tight)
        eyes.open = s.on(0.6, 0.8);
        eyes.look = (0.8 * dir, 0.8);
    } else if s.b < 2.0 {
        eyes.look = (0.8 * dir, 0.8);
    } else if s.b < 2.3 {
        eyes.look = (0.0, 0.0);
    } else if s.b < TOCK {
        eyes.open = 1.0 - 0.62 * s.on(2.3, 2.4);
        eyes.look = (0.0, -0.1);
    } else {
        eyes.open = s.on(3.15, 3.3);
        eyes.look = along((0.0, 0.0), (0.4 * dir, 1.0), s.on(3.4, 3.5));
        eyes.wide = 1.1;
    }
    let shakes = 0.05 * sin(90.0 * s.t) * s.on(-1.5, -1.2) * (1.0 - s.on(-0.2, 0.0));
    let patted = [0.0, 0.5, 1.0, 1.5]
        .into_iter()
        .map(|b| fade(s.since(b), 0.2))
        .fold(0.0, f64::max);
    let hit = fade(s.since(TOCK), 0.4);
    you.act(
        fx,
        (you.c.0 + shakes, you.c.1),
        1.0,
        0.1 * patted + 0.26 * hit,
        0.0,
        Some(eyes),
    );
}

/// What the ball keeps of it: the arm, across its head; and every other beat that goes on patting it.
fn souvenir(fx: &mut Fx, w: &Kept) {
    let Some(&(_, age)) = w.had.iter().rev().find(|h| h.0 == Some(Level::Lv2)) else {
        return;
    };
    let b = age / w.beat;
    // (nor while an act has the ball small: inside something, or as something else)
    if b < TOCK - 0.001 || w.gone.is_some() || w.size < 0.85 {
        return;
    }
    // (put away while another of these acts has the ball: see `no_arm`; and out again when that is over)
    let before = if w.lift < 1.01 * HAIR { w.lift / HAIR } else { 0.0 };
    let since = w.had.iter().filter(|h| h.0 != Some(Level::Lv2));
    let after = since.map(|h| 1.0 - seg(h.1 / w.beat, 4.1, 4.4)).fold(0.0, f64::max);
    let away = f64::max(before, after);
    if away > 0.95 {
        return;
    }
    let dir = if w.side == 1 { 1.0 } else { -1.0 };
    let k = lerp(GIANT * 0.95, 1.25, s_curve(b)) * (1.0 - away);
    let head = Sheet::new(w.at, 1.0, w.size, -w.roll);
    let pat = bump(seg((b / 2.0).rem_euclid(1.0), 0.82, 1.0)) * f64::from(b > 5.0);
    let bounce = ring(age - TOCK * w.beat, 5.0, 0.35) * f64::from(b < 5.0);
    let root = head.at((0.92 * dir, 0.93));
    let page = Sheet::new(root, -dir, k * w.size, 0.1 - w.roll * -dir + 0.5 * pat + 0.25 * bounce);
    spoon(fx, &page, ARM, MID + 1.4 + w.lift);
}

/// How far the souvenir has shrunk to its size by the beat `b`.
fn s_curve(b: f64) -> f64 {
    eio(seg(b, 3.6, 4.4))
}

/// What it leaves on the page: the print of one great foot; and beside it those of two very small hands.
fn footprint(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let dir = s.dir();
    let u = eo(seg(s.b, 0.2, 0.6));
    if u <= 0.0 {
        return;
    }
    let foot = Sheet::new((c.0 + 3.6 * dir, c.1 + 2.3), -dir, 1.0, 0.15);
    // three toes, all alike
    const TOE: [P; 7] = [
        (-0.8, 0.3),
        (0.5, 0.42),
        (1.4, 0.26),
        (2.1, 0.0),
        (1.4, -0.26),
        (0.5, -0.42),
        (-0.8, -0.3),
    ];
    for a in [-0.75, 0.0, 0.75] {
        let toe = foot.on((0.0, 0.0), a);
        let pts: Vec<P> = TOE.iter().map(|&p| toe.at(p)).collect();
        fx.paper().poly(&pts, hex(0x4a3018), 0.5 * u);
        fx.press(&pts, 0.6 * u);
    }
    for (i, (x, y)) in [(1.95, 0.6), (2.15, -0.35), (1.7, -1.25)].into_iter().enumerate() {
        if s.b < 0.5 * i as f64 {
            break;
        }
        let at = (c.0 + x * dir, c.1 + y);
        for a in [-0.35, 0.35] {
            fx.paper()
                .line(at, (at.0 - 0.42 * dir, at.1 + a), 0.13, hex(0x4a3018), 0.7);
        }
    }
}

// ---- DINO NUGGET

/// The crust: its rim, itself, its lit side; the dip and the herbs in it; the plate's ring.
const CRUST_LO: Col = hex(0x7a3410);
const CRUST: Col = hex(0xd8782a);
const CRUST_HI: Col = hex(0xf7b250);
const DIP: Col = hex(0xf6fbe8);
const HERB: Col = hex(0x4f9a3a);
const BLUE: Col = hex(0x1f4fd8);

/// The outline of a stumpy little T. rex, as nuggets have it, looking to the front: 5.2 balls long, 4 high, the middle of
/// its belly at the corner of its page. Its head has the outline of the great one's skull ([`SKULL_LINE`]), jaw and all.
const NUGGET: [P; 46] = [
    (2.26, 1.88),
    (2.46, 1.62),
    (2.47, 1.3),
    (2.3, 1.18),
    (1.7, 1.13),
    (2.22, 1.0),
    (2.2, 0.82),
    (1.98, 0.7),
    (1.05, 0.66),
    (0.96, 0.42),
    (1.3, 0.38),
    (1.72, 0.5),
    (1.86, 0.2),
    (1.3, -0.08),
    (1.16, -0.6),
    (0.98, -1.05),
    (1.5, -1.36),
    (1.46, -1.78),
    (0.48, -1.78),
    (0.36, -1.24),
    (0.12, -1.1),
    (-0.12, -1.28),
    (-0.02, -1.78),
    (-0.96, -1.78),
    (-1.0, -1.12),
    (-1.5, -0.86),
    (-2.2, -0.78),
    (-2.8, -0.42),
    (-2.74, -0.12),
    (-2.1, -0.2),
    (-1.35, 0.0),
    (-0.85, 0.5),
    (-0.4, 0.9),
    (-0.08, 1.2),
    (0.14, 1.46),
    (0.17, 1.78),
    (0.36, 2.1),
    (0.68, 2.26),
    (1.02, 2.28),
    (1.2, 2.2),
    (1.34, 2.06),
    (1.6, 2.03),
    (1.86, 2.0),
    (2.0, 1.98),
    (2.1, 1.95),
    (2.2, 1.91),
];
/// Where its face is.
const FACE: P = (0.9, 1.6);
/// When it is dipped, when the great mouth is over it, and when that shuts again.
const DUNK: f64 = 1.5;
const GAPES: f64 = 2.5;
const SHUTS: f64 = 3.0;
/// When it nudges you with its nose, and how far you have shrunk back from it by then.
const NUDGE: f64 = 3.5;
const SHY: f64 = 1.05;

/// The outline of the nugget on the page `s`, `by` balls bigger all round.
fn nugget_line(s: &Sheet, by: f64) -> Vec<P> {
    let mut pts = NUGGET.to_vec();
    pts.push(NUGGET[0]);
    let line = smooth(&pts, 3);
    let n = line.len() - 1;
    (0..n)
        .map(|i| {
            let (p, q) = (line[(i + n - 1) % n], line[(i + 1) % n]);
            let a = angle(p, q);
            s.at(off(line[i], a, 0.0, by))
        })
        .collect()
}

/// You as a nugget: the crust in the shape of a T. rex, and you are its belly. `dipped` is how much of its head is white.
fn nugget(fx: &mut Fx, s: &Sheet, k: f64, dipped: f64, eyes: Option<Eyes>, seed: u64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(LOW));
    t.slab(&nugget_line(s, 0.12), CRUST_LO)
        .flat()
        .slab(&nugget_line(s, 0.0), CRUST)
        .slab(&nugget_line(s, -0.2), mix(CRUST, CRUST_HI, 0.55))
        .flat();
    fx.tool(t);
    // the crumbs on it
    let mut t = Tool::new(Place::page(LOW));
    for i in 0..26u64 {
        let p = NUGGET[(i as usize * 11) % NUGGET.len()];
        let q = along((0.0, 0.2), p, 0.62 + 0.24 * rnd(seed, 300 + i));
        let r = 0.07 + 0.07 * rnd(seed, 340 + i);
        t.dot(s.at(q), r * s.k(), if i % 3 == 0 { CRUST_LO } else { CRUST_HI })
            .flat();
    }
    // its nostril, and its mouth, shut on a straight line
    t.dot(s.at((2.2, 1.6)), 0.08 * s.k(), CRUST_LO).flat().taper(
        &[s.at((2.3, 1.12)), s.at((1.7, 1.1)), s.at((1.02, 1.04))],
        0.07 * s.k(),
        0.04 * s.k(),
        CRUST_LO,
    );
    t.flat();
    fx.tool(t);
    if dipped > 0.02 {
        // the top of its head has been in the dip: a smooth white cap
        let cap: Vec<P> = smooth(
            &[
                (1.92, 2.0),
                (1.62, 1.72),
                (1.3, 1.84),
                (0.95, 1.62),
                (0.55, 1.78),
                (0.2, 1.52),
                (0.0, 1.5),
                (-0.02, 1.8),
                (0.2, 2.18),
                (0.6, 2.42),
                (1.06, 2.44),
                (1.36, 2.26),
                (1.75, 2.18),
                (1.92, 2.0),
            ],
            3,
        )
        .into_iter()
        .map(|p| s.at(along(FACE, p, dipped.min(1.0))))
        .collect();
        let mut t = Tool::new(Place::page(MID + 0.4));
        t.slab(&cap, DIP);
        for (x, y) in [(0.16, 1.82), (0.55, 2.2), (1.0, 2.22), (1.6, 1.96)] {
            t.dot(s.at((x, y)), 0.07 * s.k(), HERB).flat();
        }
        fx.tool(t);
    }
    if let Some(eyes) = eyes {
        let face = s.at(FACE);
        let up_ = s.y;
        let roll = angle((0.0, 0.0), up_) + PI / 2.0;
        eyes.draw(fx, up(face, MID + 0.6), 0.8 * s.k(), roll);
    }
}

/// The crumbs that lie on the ball itself, `r` in radius round `at`: a ring of crust, and some on its glass.
fn breaded(fx: &mut Fx, at: P, r: f64, seed: u64) {
    let ring_: Vec<(P, f64)> = (0..=22)
        .map(|i| {
            let a = TAU * f64::from(i) / 22.0;
            let i = i as u64 % 22;
            (
                polar(at, a, r * (1.0 + 0.05 * rnd2(seed, 400 + i))),
                0.13 * r * (1.0 + 0.5 * rnd(seed, 430 + i)),
            )
        })
        .collect();
    fx.band(MID + 0.2, ring_, CRUST, 0.0, false, 1.0);
    let mut t = Tool::new(Place::page(MID + 0.25));
    for i in 0..9u64 {
        let p = polar(
            at,
            TAU * (i as f64 + 0.4 * rnd(seed, 460 + i)) / 9.0,
            r * (0.72 + 0.16 * rnd(seed, 470 + i)),
        );
        t.dot(p, 0.09 * r, if i % 2 == 0 { CRUST_HI } else { CRUST_LO }).flat();
    }
    fx.tool(t);
}

/// The cutter: a band of steel bent into a T. rex, seen from above, `k` big and turned by `roll`.
fn cutter(fx: &mut Fx, at: P, dir: f64, k: f64, roll: f64, h: f64) {
    let s = Sheet::new(at, dir, k, roll);
    let mut line = nugget_line(&s, 0.18);
    line.push(line[0]);
    for (down, w, col, core) in [(0.34, 0.15, STEEL_LO, 0.0), (0.0, 0.17, STEEL, 0.45)] {
        let pts: Vec<(P, f64)> = line.iter().map(|p| ((p.0, p.1 + down * k), w * k)).collect();
        fx.band(h, pts, col, core, true, 1.0);
    }
}

fn plate(fx: &mut Fx, at: P, r: f64) {
    let mut t = Tool::new(Place::page(LOW - 0.2));
    t.oval(at, r, r, hex(0xeef1f8))
        .oval(at, 0.93 * r, 0.93 * r, BLUE)
        .flat()
        .oval(at, 0.86 * r, 0.86 * r, hex(0xdde3ee))
        .flat()
        .oval((at.0, at.1 + 0.02 * r), 0.7 * r, 0.7 * r, hex(0xb9c4d8))
        .flat()
        .oval((at.0, at.1 + 0.04 * r), 0.67 * r, 0.67 * r, hex(0xe4e9f2))
        .flat();
    fx.tool(t);
}

fn bowl(fx: &mut Fx, at: P, r: f64, h: f64, seed: u64) {
    let mut t = Tool::new(Place::page(h));
    t.oval(at, r, r, hex(0x3f74e8))
        .oval(at, 0.78 * r, 0.78 * r, DIP)
        .flat()
        .oval((at.0 - 0.2 * r, at.1 - 0.15 * r), 0.38 * r, 0.26 * r, WHITE)
        .flat();
    for i in 0..7u64 {
        t.dot(
            polar(at, TAU * i as f64 / 7.0 + 0.5, r * (0.3 + 0.35 * rnd(seed, 500 + i))),
            0.08 * r,
            HERB,
        )
        .flat();
    }
    fx.tool(t);
}

/// A sprig of parsley, `k` big.
fn parsley(fx: &mut Fx, at: P, k: f64, roll: f64) {
    let s = Sheet::new(at, 1.0, k, roll);
    let mut t = Tool::new(Place::page(MID + 1.0));
    t.taper(
        &[s.at((0.0, -1.15)), s.at((0.05, 0.2))],
        0.13 * k,
        0.1 * k,
        hex(0x3f8a34),
    );
    for (x, y, r) in [
        (-0.62, 0.1, 0.42),
        (0.64, 0.12, 0.42),
        (-0.4, 0.62, 0.44),
        (0.42, 0.64, 0.44),
        (0.0, 0.95, 0.46),
        (0.0, 0.35, 0.44),
    ] {
        for i in 0..3 {
            let a = TAU * f64::from(i) / 3.0 + x;
            t.dot(s.at(polar((x, y), a, 0.55 * r)), 0.5 * r * k, hex(0x5cc048));
        }
        t.dot(s.at((x, y)), 0.3 * r * k, hex(0x9be070)).flat();
    }
    fx.tool(t);
}

/// It cuts you out, dips you, opens its mouth: and it is one of its own. It cannot do it.
fn dino_nugget(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    no_arm(fx, s, -3.6);
    if s.b > -2.0 {
        // (the cutter shows well enough where it is going)
        fx.no_ring();
    }
    let you = You::of(s);
    let (c, dir) = (you.c, s.dir());
    let face = -dir;
    let seed = s.seed;
    let whole = you.gone > 0.2;
    // the plate slides in under you, and is taken away in the end
    let slid = eo(s.on(-4.0, -3.4));
    let at = (c.0 - 9.0 * dir * (1.0 - slid), c.1);
    let left = 1.0 - ei(s.on(3.95, 4.3));
    plate(fx, at, 3.1 * left);
    if you.plays(s.b) && s.b < 0.0 {
        let hop = bump(s.on(-3.62, -3.3));
        let mut eyes = you.eyes((0.0, 1.0));
        if s.b > -3.0 {
            // (it has seen what is up there)
            eyes.look = (0.5 * sin(TAU * s.b / 2.0), 0.9);
            eyes.wide = lerp(1.0, 1.35, s.on(-1.5, -1.0));
        }
        you.act(
            fx,
            (c.0, c.1 - 0.9 * hop),
            1.0 + 0.1 * hop,
            0.14 * fade(s.since(-3.3), 0.25),
            0.0,
            Some(eyes),
        );
    }
    let dish = (c.0 + 2.75 * face, c.1 + 1.25);
    // (it has gone again before anybody comes to eat)
    let come = eo(s.on(0.55, 0.95)) * (1.0 - ei(s.on(2.0, 2.35)));
    let bowl_at = (dish.0 + 5.0 * face * (1.0 - come), dish.1);
    let dunked = eio(s.on(1.12, 1.42)) * (1.0 - eio(s.on(1.78, 2.1)));
    if s.b >= 0.0 && s.b < you.gone - 0.02 && you.ball.is_some() {
        // cut out; then head first into the dip, and up again
        let hop = bump(s.on(1.05, 1.42)) + 0.6 * bump(s.on(1.75, 2.1));
        // (it shrinks back from the great mouth; and is nudged)
        let back = SHY * eio(s.on(2.0, 2.35));
        let nudged = bump(s.on(NUDGE - 0.12, NUDGE + 0.3));
        let page = Sheet::new(
            (
                c.0 + (0.75 * dunked - back - 0.2 * nudged) * face,
                c.1 + 0.2 - 0.5 * hop - 0.5 * dunked,
            ),
            face,
            0.95 + 0.06 * fade(s.since(0.0), 0.3),
            -1.2 * dunked + 0.09 * nudged + 0.03 * sin(PI * s.b) * s.on(0.3, 0.6) * (1.0 - s.on(0.9, 1.1)),
        );
        let mut eyes = you.eyes((0.0, 0.0));
        eyes.lid = CRUST;
        if s.b < 0.5 {
            eyes.open = 0.0;
        } else if s.b < 1.4 {
            eyes.look = (0.7 * face, -0.8);
            eyes.open = s.on(0.5, 0.7);
        } else if s.b < 2.1 {
            eyes.open = 0.0;
            eyes.lid = DIP;
        } else {
            eyes.lid = DIP;
            // (up into the mouth; across at that nose, so like its own; and it shuts them, happy)
            eyes.look = along((0.7 * face, -0.8), (0.9 * face, 0.1), s.on(3.05, 3.15));
            eyes.wide = lerp(1.3, 1.0, s.on(3.0, 3.3));
            eyes.open = (1.0 - bump(s.on(3.12, 3.28))) * (1.0 - s.on(NUDGE - 0.08, NUDGE));
        }
        let shows = (s.b < 1.25 || s.b > 1.95).then_some(eyes);
        if you.gone > DUNK && s.b > DUNK - 0.1 {
            fx.crown(
                up(dish, MID + 0.9),
                2.2,
                seg(s.since(DUNK - 0.1), 0.0, 0.32),
                DIP,
                seed + 4,
            );
        }
        nugget(fx, &page, 1.0, s.on(1.45, 1.55), shows, seed);
        let belly = page.at((0.08, -0.22));
        let quakes = 0.06 * sin(80.0 * s.t) * s.on(2.2, 2.4) * (1.0 - s.on(2.9, 3.0));
        you.act(fx, (belly.0 + quakes, belly.1), 0.74, 0.0, 1.2 * dunked * dir, None);
        breaded(fx, (belly.0 + quakes, belly.1), 0.76, seed);
        if you.gone > DUNK - 0.1 {
            bowl(
                fx,
                bowl_at,
                1.35,
                if dunked > 0.5 { MID + 0.8 } else { LOW - 0.1 },
                seed,
            );
        }
        fx.splash(up(dish, MID + 1.0), None, s.since(1.42), 0.6, 14, 6.5, DIP, seed + 3);
    } else if s.b >= 0.0 {
        if s.b < 0.25 {
            // (one sees yet what it was cut into)
            let mut eyes = you.eyes((0.0, 0.0));
            eyes.lid = CRUST;
            eyes.open = 0.0;
            nugget(
                fx,
                &Sheet::new((c.0, c.1 + 0.2), face, 1.0, 0.0),
                1.0,
                0.0,
                Some(eyes),
                seed,
            );
        }
        crumbs(fx, s, &you, dish, come);
    }
    // the cutter: out of the shooter, round, over you; down; and up and away
    if s.b > -3.05 && s.b < 1.0 {
        let u = eio(s.on(-3.0, -1.65));
        let over = (c.0, c.1 - 0.1);
        let falls = ei(s.on(-0.34, 0.0));
        let gone = ei(s.on(0.35, 0.95));
        let mut p = along(s.me, over, u);
        p.1 -= 2.6 * bump(u) + 17.0 * gone;
        p.0 -= 3.0 * dir * gone;
        let k = lerp(0.3, 1.2, u) * lerp(1.0, 1.0 / 1.2, falls) * (1.0 + 0.5 * gone);
        let k = k * pop(s.on(-3.0, -2.8)) * (1.0 - s.on(0.8, 1.0));
        let ways = if u < 1.0 { TAU * (1.0 - u) } else { 0.0 };
        let sways = 0.05 * sin(PI * 2.0 * s.b) * s.on(-1.6, -1.4) * (1.0 - falls);
        cutter(
            fx,
            p,
            face,
            k,
            ways + sways + 0.3 * gone,
            MID + 1.0 + 5.0 * (1.0 - falls) * u,
        );
        fx.chips(up(c, MID + 1.0), None, s.since(0.0), 0.6, 18, 7.5, CRUST_HI, seed + 1);
        fx.chips(up(c, MID + 1.0), None, s.since(0.0), 0.7, 10, 5.0, CRUST, seed + 2);
    }
    if s.b > 0.5 {
        comes_to_eat(fx, s, &you, whole);
    }
    strikes(fx, s, &Hit { star: 0.0, ..Hit::FULL }.in_col(CRUST_HI), |b| b.at);
}

/// What is left of you when you were gone before it was done: crumbs in the shape of nothing.
fn crumbs(fx: &mut Fx, s: &Strike, you: &You, dish: P, come: f64) {
    let c = you.c;
    let left = 1.0 - s.on(3.9, 4.3);
    if you.gone > 1.0 {
        bowl(fx, dish, 1.35 * come, LOW - 0.1, s.seed);
    }
    let out = eo(seg(s.since(you.gone), 0.0, 0.3));
    let mut t = Tool::new(Place::page(LOW + 0.2));
    for i in 0..11u64 {
        let a = TAU * (i as f64 + 0.5 * rnd(s.seed, 520 + i)) / 11.0;
        let far = out * (0.35 + 1.25 * rnd(s.seed, 530 + i));
        let r = (0.16 + 0.24 * rnd(s.seed, 540 + i)) * left;
        let p = (c.0 + far * cos(a), c.1 + 0.8 * far * sin(a) + 0.2);
        let bit: Vec<P> = (0..6)
            .map(|j| {
                polar(
                    p,
                    TAU * f64::from(j) / 6.0 + a,
                    r * (0.75 + 0.5 * rnd(s.seed + i, 550 + j as u64)),
                )
            })
            .collect();
        t.slab(&bit, [CRUST, CRUST_HI, CRUST][i as usize % 3])
            .dot((p.0 - 0.2 * r, p.1 - 0.1 * r), 0.25 * r, CRUST_LO)
            .flat();
    }
    fx.tool(t);
}

/// The T. rex that wanted to eat you: its jaws are wide open over you, and it sees what shape you are. It shuts them; and
/// there they are nose to nose, the one in bone, the other in bread crumbs, and the one the image of the other.
fn comes_to_eat(fx: &mut Fx, s: &Strike, you: &You, whole: bool) {
    let (c, dir) = (you.c, s.dir());
    // where the tip of your nose is by then
    let nose = (c.0 + (SHY - 2.36) * dir, c.1 - 1.18);
    let stands = Rex {
        lean: 0.12,
        neck: 0.55,
        long: 1.1,
        tail: 0.2,
        feet: [(0.9, 0.0), (-0.5, 0.0)],
        arms: [0.35, 0.35],
        ..Rex::at(c, dir, 0.98)
    };
    let gapes = Rex {
        head: 0.34,
        neck: 0.75,
        jaw: 1.75,
        lid: 0.3,
        slant: 1.0,
        look: (0.8, -0.6),
        ..stands
    }
    .with(Rex::mouth, (nose.0 + 0.6 * dir, nose.1 + 0.2));
    let out = Rex {
        at: (gapes.at.0 - 6.0 * dir, gapes.at.1),
        jaw: 0.3,
        head: 0.1,
        ..gapes
    };
    // it stops: the spark gets big, the brow goes up
    let sees = Rex {
        lid: 0.0,
        spark: 1.5,
        look: (0.9, -0.5),
        ..gapes
    };
    let shut = Rex {
        jaw: 0.0,
        head: 0.0,
        neck: 0.5,
        lid: 0.0,
        spark: 1.25,
        look: (0.9, -0.1),
        ..stands
    }
    .with(|r| r.sheet(SKULL).at((2.95, 0.3)), (nose.0 - 0.16 * dir, nose.1));
    let mut rex = if whole && you.gone > 2.0 {
        acts(
            out,
            &[
                Key(1.7, 2.35, gapes),
                Key(GAPES + 0.02, GAPES + 0.14, sees),
                Key(SHUTS - 0.2, SHUTS, shut),
            ],
            s.b,
        )
    } else {
        // nobody to eat: it saw nothing, and it was not there; and then it is ashamed all the same
        let g = you.gone;
        let ashamed = Rex {
            lean: 0.45,
            neck: 1.5,
            long: 1.2,
            jaw: 0.0,
            ..sees
        }
        .with(|r| r.sheet(SKULL).at((0.0, 0.0)), (c.0 - 3.4 * dir, c.1 - 1.0));
        let away = Rex {
            head: 0.6,
            neck: 1.9,
            look: (-0.6, 0.9),
            lid: 0.35,
            slant: -1.0,
            spark: 1.0,
            ..ashamed
        };
        acts(
            out,
            &[
                Key(
                    g + 0.3,
                    g + 0.8,
                    Rex {
                        jaw: 0.5,
                        head: -0.25,
                        ..ashamed
                    },
                ),
                Key(g + 0.95, g + 1.2, away),
            ],
            s.b,
        )
    };
    if whole && s.b > SHUTS {
        // there, there: once, with its nose
        let nudge = bump(s.on(NUDGE - 0.2, NUDGE + 0.3));
        rex.at.0 += (0.36 * nudge + 0.02 * sin(TAU * s.b)) * dir;
        rex.lid = 0.85 * s.on(NUDGE - 0.1, NUDGE);
        rex.slant = 0.0;
        rex.tail += 0.2 * sin(TAU * 1.5 * s.b);
    }
    if whole && you.gone > 2.0 {
        rex.draw(fx, MID + 1.2, MID + 1.2);
        return;
    }
    Rex {
        armed: [true, false],
        ..rex
    }
    .draw(fx, MID + 1.2, MID + 1.2);
    // the arm it does it with: it need not look
    let g = you.gone;
    let u = eio(s.on(g + 1.2, g + 1.5));
    let from = rex.arm(1);
    let rest = Sheet::new(from.o, dir, 1.05, -0.2 - 0.1 * u);
    let mut t = Heap::new();
    little_arm(&mut t, &rest, BONE);
    t.draw(fx, MID + 1.5, MID + 1.5, 0.13, GREEN);
    if s.b > g + 1.0 {
        let hand = rest.at((1.35, 0.0));
        let to = along(hand, (c.0, c.1 + 0.1), u);
        parsley(
            fx,
            to,
            1.05 * pop(s.on(g + 1.0, g + 1.2)) * (1.0 - s.on(3.95, 4.3)),
            0.5 * dir,
        );
    }
}

/// What is left on the page for good: a T. rex of grease, and crumbs.
fn grease(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let u = eo(seg(s.b, 0.4, 1.0));
    let page = Sheet::new((c.0 - 0.25 * s.dir(), c.1 + 0.3), -s.dir(), 1.45, 0.06);
    fx.stain().poly(&nugget_line(&page, 0.1), hex(0xd9a050), 0.75 * u);
    let edge: Vec<P> = nugget_line(&page, 0.1);
    let mut pen = fx.paper();
    for w in edge.windows(2) {
        pen.line(w[0], w[1], 0.1, hex(0x9a5a20), 0.6 * u);
    }
    for i in 0..9u64 {
        let a = TAU * i as f64 / 9.0 + rnd(s.seed, 600 + i);
        let p = polar(c, a, 1.9 + 1.4 * rnd(s.seed, 610 + i));
        pen.disc(p, 0.16, CRUST_LO, 0.9 * u)
            .disc((p.0 - 0.02, p.1 - 0.03), 0.11, CRUST_HI, 0.95 * u);
    }
}

// ---- Not This Time

/// The burning rock and its cracks, its flames from the outside in, and the sandstone it lays bare: its face, its broken
/// edge, and what is engraved in it.
const ROCK: Col = hex(0x4a2a24);
const EMBER: Col = hex(0xff6a1e);
const FLAMES: [Col; 3] = [hex(0xff9a1a), hex(0xffd23a), hex(0xfff2a0)];
const SAND: Col = hex(0xe2b878);
const SAND_LO: Col = hex(0x9a6432);
const CARVED: Col = hex(0x6b3f1e);

/// When its tail meets the rock, and when it is seen what became of you.
const SWING: f64 = -1.0;
const DUG: f64 = 1.5;

/// The end of the dinosaurs is on its way down, and this one has a tail: a home run, on to you. In the crater there is
/// a fossil now, and it is not the T. rex.
fn not_this_time(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    no_arm(fx, s, -3.6);
    let you = You::of(s);
    let (c, dir) = (you.c, s.dir());
    // where the tail meets the rock
    let plate = (s.me.0 + 3.9 * dir, s.me.1 - 0.9);
    // the rock comes down out of the sky, slower and slower: one has time to see it
    let r = lerp(0.5, 1.6, s.on(-4.0, -1.6));
    let sky = (plate.0 + 1.5 * dir, plate.1 - 4.5);
    let comes = |b: f64| {
        along(
            sky,
            plate,
            0.12 + 0.43 * seg(b, -4.0, -2.0) + 0.45 * ei(seg(b, -2.0, SWING)),
        )
    };
    // and flies on: up over everybody, and down on you
    let hit = polar(c, angle((0.0, 0.0), (-0.75 * dir, -1.0)), 2.3);
    let far = dist(plate, hit);
    let flies = |b: f64| {
        let u = seg(b, SWING, 0.0);
        let p = along(plate, hit, u);
        (p.0, p.1 - (0.12 * far + 1.6) * bump(u))
    };
    if s.b < SWING {
        let p = comes(s.b);
        let q = comes(s.b - 0.05);
        let way = if dist(p, q) < 0.001 {
            angle(sky, plate)
        } else {
            angle(q, p)
        };
        rock(fx, s, p, HIGH, r, 0.8 * s.b * dir, way, 2.4);
    } else if s.b < 0.12 {
        let (p, q) = (flies(s.b), flies(s.b - 0.03));
        let u = seg(s.b, SWING, 0.0);
        let way = if s.b <= SWING {
            angle(plate, flies(SWING + 0.05))
        } else {
            angle(q, p)
        };
        let grown = 1.6 + 0.3 * bump(u);
        rock(fx, s, p, HIGH - 2.0 * u, grown, 9.0 * u * dir, way, 2.6);
        fx.streaks(up(p, HIGH - 1.0), way, 5.0 * bump(u), 1.2, CREAM, 0.8);
    }
    let batter = at_bat(s, plate);
    fx.star(up(plate, LOW), 2.6, CREAM, s.since(SWING), s.seed + 1);
    if s.b < 0.75 {
        batter.draw(fx, LOW, MID + 1.0);
        if s.b > -1.85 && batter.k > 0.05 {
            // (the bat is over everything)
            let mut t = Heap::new();
            tail(&mut t, &batter);
            t.draw(fx, MID + 1.0, MID + 1.0, 0.12 * batter.k, GREEN);
        }
    }
    let age = s.since(SWING);
    let hips = batter.sheet(TAIL).o;
    if (0.0..0.35).contains(&age) {
        let long = dist(hips, plate);
        let at = |a: f64| angle((0.0, 0.0), (dir * cos(a), -sin(a)));
        let (a0, a1) = (at(1.5), at(lerp(0.0, -0.75, eo(seg(age, 0.0, 0.2)))));
        // (the short way round, whichever side it is on)
        let a1 = turn(a0, a1, 1.0);
        fx.blade(
            up(hips, MID + 0.8),
            long,
            a0,
            a1,
            0.8,
            CREAM,
            1.0 - seg(age, 0.12, 0.35),
        );
    }
    fx.chips(
        up(plate, HIGH),
        Some(angle(plate, hit)),
        age,
        0.6,
        12,
        9.0,
        EMBER,
        s.seed + 2,
    );
    comes_down(fx, s, &you, hit);
    if s.b > 1.6 {
        cheers(fx, s, &you);
    }
    strikes(
        fx,
        s,
        &Hit {
            star: 0.8,
            dust: 0.0,
            ..Hit::FULL
        }
        .in_col(FLAMES[0]),
        |b| b.at,
    );
}

/// The beast at the shooter: it gapes at the rock, its knees knock; then its eyes get narrow, and it turns its back.
fn at_bat(s: &Strike, plate: P) -> Rex {
    let dir = s.dir();
    let k = 0.8 * pop(s.on(-4.0, -3.7));
    let mut r = Rex::at((s.me.0 - 0.9 * dir, s.me.1 + 1.9), dir, k);
    r.head = 0.3;
    r.jaw = 0.25;
    r.look = (0.9, 0.5);
    let scared = Rex {
        head: 0.42,
        jaw: 1.75,
        spark: 1.6,
        look: (0.8, 0.8),
        tail: -0.25,
        arms: [0.9, 0.9],
        hip: (-0.1, 2.0),
        ..r
    };
    // (its back to the rock, narrow eyes)
    let ready = Rex {
        at: (r.at.0 + 0.6 * dir, r.at.1),
        head: 0.1,
        jaw: 0.0,
        spark: 0.8,
        lid: 0.5,
        slant: 1.0,
        look: (0.9, 0.0),
        hip: (0.1, 1.95),
        lean: 0.75,
        neck: 1.5,
        arms: [0.0, 0.0],
        tail: -0.2,
        curl: -0.02,
        feet: [(1.1, 0.0), (-0.75, 0.0)],
        ..r
    };
    let swung = Rex {
        hip: (0.25, 2.15),
        lean: 0.35,
        head: 0.15,
        neck: 1.2,
        lid: 0.45,
        ..ready
    };
    r = acts(
        r,
        &[
            Key(-3.25, -3.0, scared),
            Key(-2.12, -1.9, Rex { dir, ..ready }),
            Key(SWING - 0.12, SWING, Rex { dir, ..swung }),
        ],
        s.b,
    );
    let knock = s.on(-3.0, -2.9) * (1.0 - s.on(-2.25, -2.1));
    let shakes = sin(34.0 * s.t) * knock;
    r.feet[0].0 -= 0.3 * knock + 0.2 * shakes;
    r.feet[1].0 += 0.45 * knock + 0.2 * shakes;
    r.at.0 += 0.05 * shakes;
    // (it turns through the thin side of itself)
    r.dir = dir * cos(PI * eio(s.on(-2.05, -1.8)));
    if r.dir.abs() < 0.08 {
        r.dir = 0.08 * dir;
    }
    if s.b > -1.8 {
        r.dir = -dir;
        // the tail is the bat: up over its back, a twitch or two; and round
        let hips = r.sheet(TAIL).o;
        let long = 3.35 * r.k;
        let level = angle(hips, plate);
        let up_to = asin_of(-sin(level));
        let wound = 1.2 + 0.13 * sin(TAU * 2.0 * s.b) * s.on(-1.7, -1.6) + 0.3 * s.on(-1.35, SWING - 0.12);
        let mut a = lerp(-0.05, wound, eio(s.on(-1.85, -1.55)));
        let mut hang = 0.55;
        if s.b > SWING - 0.12 {
            let u = ei(s.on(SWING - 0.12, SWING));
            a = lerp(a, up_to, u);
            hang = lerp(0.55, 0.0, u);
        }
        let on = eo(s.on(SWING, SWING + 0.25));
        a -= 0.75 * on - 0.5 * eio(s.on(-0.6, -0.2));
        hang += 0.5 * on;
        let reach = lerp(long, dist(hips, plate), bump(seg(s.b, SWING - 0.12, SWING + 0.12)));
        let to = (hips.0 + reach * dir * cos(a), hips.1 - reach * sin(a));
        let way = angle((0.0, 0.0), (dir * cos(a + hang), -sin(a + hang)));
        r.tail = a + r.lean - 0.35;
        r.tail_to = Some((to, way));
    }
    if s.b > SWING + 0.3 {
        // it looks after it over its shoulder
        r.about = s.b > SWING + 0.4;
        r.head = 0.25;
        r.look = (0.8, 0.6);
        r.lid = 0.3;
    }
    r.k *= 1.0 - ei(s.on(0.35, 0.7));
    r
}

/// The angle whose sine is `y`, near enough for a tail.
fn asin_of(y: f64) -> f64 {
    y + y * y * y / 6.0 + 0.09 * y * y * y * y * y
}

/// The rock, `r` in radius at the page point `at`, rolled by `roll`; it flies toward `way`, and its flames stream out
/// `long` radii behind it.
#[allow(clippy::too_many_arguments)] // a rock's own numbers
fn rock(fx: &mut Fx, s: &Strike, at: P, h: f64, r: f64, roll: f64, way: f64, long: f64) {
    let mut fire = Tool::new(Place::page(h));
    for (i, col) in FLAMES.into_iter().enumerate() {
        let k = [1.22, 0.95, 0.62][i];
        let long = long * [1.0, 0.78, 0.55][i];
        let mut edge: Vec<P> = (0..=8)
            .map(|j| polar(at, way - PI / 2.0 + PI * f64::from(j) / 8.0, k * r))
            .collect();
        // three tongues, each licking at its own pace
        for (j, (y, l)) in [(0.78, 0.6), (0.42, 0.42), (0.1, 1.0), (-0.3, 0.45), (-0.72, 0.72)]
            .into_iter()
            .enumerate()
        {
            let lick = 1.0 + 0.14 * sin(23.0 * s.t + 2.1 * j as f64 + i as f64);
            edge.push(off(at, way, -(0.35 + long * l * lick) * r, y * k * r));
        }
        fire.slab(&edge, col);
        if i > 0 {
            fire.flat();
        }
    }
    fx.tool(fire);
    let mut t = Tool::new(Place::page(h));
    let edge: Vec<P> = (0..11)
        .map(|j| {
            polar(
                at,
                roll + TAU * f64::from(j) / 11.0,
                r * (0.86 + 0.24 * rnd(s.seed, 700 + j as u64)),
            )
        })
        .collect();
    t.slab(&edge, ROCK);
    let p = |x: f64, y: f64| off(at, roll, x * r, y * r);
    for (x, y, k) in [(-0.35, 0.42, 0.2), (0.5, 0.3, 0.14), (0.1, -0.62, 0.16)] {
        t.dot(p(x, y), k * r, mix(ROCK, INK, 0.5)).flat();
    }
    for line in [
        [p(-0.85, -0.1), p(-0.4, -0.2), p(-0.1, 0.1), p(0.3, -0.05)],
        [p(0.3, -0.05), p(0.5, -0.4), p(0.75, -0.42), p(0.8, -0.5)],
        [p(-0.1, 0.1), p(0.05, 0.45), p(0.0, 0.7), p(0.1, 0.85)],
    ] {
        t.taper(&line, 0.1 * r, 0.05 * r, EMBER).flat();
    }
    fx.tool(t);
    fx.lit(up(at, h), FLAMES[0], 0.5, 3.0 * r);
}

/// It comes down on you: fire, smoke; and when that has gone, a slab of slate stands in the hole with you in it.
fn comes_down(fx: &mut Fx, s: &Strike, you: &You, hit: P) {
    let (c, dir, seed) = (you.c, s.dir(), s.seed);
    let age = s.since(0.0);
    if s.b < 0.0 {
        return;
    }
    if s.b > 0.1 {
        let mid = along(hit, c, 0.45);
        fx.boom(
            up(mid, MID + 2.0),
            2.7,
            age - 0.03,
            [EMBER, FLAMES[1], FLAMES[2]],
            seed + 3,
        );
    }
    fx.chips(up(hit, MID + 1.0), None, age, 0.9, 16, 8.0, ROCK, seed + 4);
    fx.chips(up(hit, MID + 1.0), None, age, 0.7, 10, 10.0, FLAMES[0], seed + 5);
    thud(fx, c, 4.0, age, seed + 6);
    fx.ripple(c, 13.0 * age, 1.6, 2.0, 0.4 * fade(age, 0.5));
    if you.domed || you.ball.is_none() {
        return;
    }
    let left = 1.0 - ei(s.on(3.9, 4.25));
    if s.b > 0.45 && left > 0.0 {
        if let Some(ball) = you.ball {
            fx.no_mat(ball);
        }
        let up_ = pop(s.on(0.6, 0.8));
        let gone = you.gone < 0.5;
        // (with nobody in it, it falls on its face; and there you are from behind)
        let over = if gone { s.on(DUG - 0.25, DUG) } else { 0.0 };
        slab_of(fx, s, you, c, up_ * left, ei(over), dir);
        if gone {
            let since = s.since(DUG);
            fx.dust((c.0, c.1 + 1.0), 3.4, seg(since, 0.0, 0.45), seed + 8);
        }
    }
    // the smoke stands over it for a beat, and is gone
    for i in 0..9u64 {
        // (sooner gone where there is something to see sooner)
        let quick = if you.gone < 0.5 { 0.42 } else { 1.0 };
        let b0 = 0.3 + 0.07 * quick * i as f64;
        let u = s.on(b0, b0 + 1.15 * quick);
        if u <= 0.0 {
            continue;
        }
        let a = TAU * i as f64 / 9.0 + rnd(seed, 710 + i);
        let far = if you.gone < 0.5 { 1.9 } else { 0.5 };
        let p = polar(c, a, far + 1.6 * rnd(seed, 720 + i) + 1.0 * u);
        fx.puff(
            up((p.0, p.1 - 1.2 * u), MID + 2.0),
            1.25 + 0.5 * rnd(seed, 730 + i),
            if i % 3 == 0 { mix(SMOKE, INK, 0.35) } else { SMOKE },
            u,
            seed + 740 + i,
        );
    }
}

/// The slab of sandstone round the page point `at`, `k` big, with your fossil in it; `over` (0 to 1) is how far it has
/// gone over on its face.
fn slab_of(fx: &mut Fx, s: &Strike, you: &You, at: P, k: f64, over: f64, dir: f64) {
    if k < 0.03 {
        return;
    }
    let back = over > 0.5;
    let v = cos(PI * over).abs().max(0.04);
    let at = (
        at.0,
        at.1 - 1.3 * bump(over) + 0.06 * ring(s.since(DUG), 9.0, 0.3) * f64::from(back),
    );
    let p = |x: f64, y: f64| (at.0 + k * dir * x, at.1 - k * v * y);
    // broken out of the ground, not cut: no two of its edges are alike
    const EDGE: [P; 19] = [
        (-1.45, -1.75),
        (-1.95, -1.2),
        (-1.7, -0.55),
        (-2.1, 0.1),
        (-1.75, 0.75),
        (-1.95, 1.35),
        (-1.2, 1.75),
        (-0.7, 1.6),
        (0.0, 2.05),
        (0.75, 1.75),
        (1.5, 2.0),
        (2.3, 1.55),
        (3.15, 1.7),
        (3.2, 0.95),
        (3.7, 0.35),
        (3.3, -0.35),
        (3.55, -1.15),
        (2.6, -1.8),
        (0.6, -2.05),
    ];
    let line = |by: f64| -> Vec<P> { EDGE.iter().map(|&(x, y)| p(0.8 + by * (x - 0.8), by * y)).collect() };
    let mut t = Tool::new(Place::page(LOW));
    let thick: Vec<P> = line(1.0).iter().map(|q| (q.0, q.1 + 0.42 * k)).collect();
    t.slab(&thick, SAND_LO);
    t.slab(&line(1.0), mix(SAND, WHITE, 0.45))
        .flat()
        .slab(&line(0.93), SAND)
        .flat();
    // its grain: a chip out of it here and there
    for (x, y, r) in [
        (-1.35, 1.2, 0.13),
        (3.0, -1.0, 0.15),
        (2.7, 1.25, 0.1),
        (-1.3, -1.15, 0.1),
        (0.9, -1.65, 0.11),
    ] {
        t.oval(p(x, y), r * k, 0.7 * r * k * v, SAND_LO).flat();
    }
    let head = p(0.0, 0.0);
    // the rest of you: a spine, ribs up and down, and a fin at the end; from behind it only stands out a little
    let (col, side) = if back {
        (mix(SAND, WHITE, 0.45), -1.0)
    } else {
        (BONE, 1.0)
    };
    let q = |x: f64, y: f64| p(0.8 + side * (x - 0.8), y);
    let mut bones: Vec<(Vec<P>, f64, f64)> = vec![(vec![(0.9, 0.0), (1.8, 0.08), (2.7, 0.0)], 0.17, 0.13)];
    for (x, l) in [(1.36, 1.05), (1.82, 0.85), (2.26, 0.58)] {
        for y in [-1.0, 1.0] {
            bones.push((
                vec![(x - 0.05, 0.05), (x + 0.08, 0.6 * y * l), (x + 0.26, y * l)],
                0.14,
                0.11,
            ));
        }
    }
    bones.push((vec![(3.05, 0.62), (2.68, 0.0), (3.05, -0.62)], 0.16, 0.16));
    // (all of it sunk in the stone: a dark rim, then the bone)
    for (rim, col) in [(0.1, CARVED), (0.0, col)] {
        for (pts, r0, r1) in &bones {
            let pts: Vec<P> = pts.iter().map(|&(x, y)| q(x, y)).collect();
            t.taper(&pts, (r0 + rim) * k, (r1 + rim) * k, col).flat();
        }
        t.oval(q(0.0, 0.0), (1.08 + rim) * k, (1.08 + rim) * k * v, col).flat();
    }
    if !back {
        // where you are, or were: a round hollow
        t.oval(head, 0.98 * k, 0.98 * k * v, CARVED).flat();
        if you.gone < 0.5 {
            t.oval(
                (head.0, head.1 + 0.14 * k),
                0.8 * k,
                0.76 * k * v,
                mix(CARVED, SAND, 0.3),
            )
            .flat();
            for x in [-0.36, 0.36] {
                t.oval((head.0 + x * k, head.1 - 0.12 * k), 0.26 * k, 0.3 * k * v, BONE)
                    .flat();
            }
        }
    }
    fx.tool(t);
    if you.plays(s.b) {
        // (alive all the same: it blinks, it sees who is standing there, and it has nothing to say to that)
        let look = if s.b < 2.35 {
            (0.0, 0.0)
        } else if s.b < 3.35 {
            (-0.95 * dir, -0.2)
        } else {
            (0.0, 0.0)
        };
        let mut eyes = you.eyes(look);
        eyes.open = s.on(DUG + 0.35, DUG + 0.5) * (1.0 - bump(s.on(2.2, 2.4))) * (1.0 - 0.5 * s.on(3.35, 3.5));
        eyes.wide = 1.15;
        you.act(fx, head, 0.92 * k.max(0.3), 0.0, 0.0, Some(eyes));
    }
}

/// It has come to look at the hole: this time it was somebody else. Up go its arms, both of them, as far as they go.
fn cheers(fx: &mut Fx, s: &Strike, you: &You) {
    let (c, dir) = (you.c, s.dir());
    // (with nobody left to look at, it is it that must be seen: nearer, all of its laugh in the picture, and half a beat
    // sooner, before the camera goes on)
    let (stand, k, b) = if you.gone < 0.5 {
        ((c.0 - 3.2 * dir, c.1 + 3.0), 0.7, s.b + 0.5)
    } else {
        ((c.0 - 5.0 * dir, c.1 + 2.5), 0.85, s.b)
    };
    let u = eo(seg(b, 2.15, 2.75));
    let mut r = Rex::at(
        (stand.0 - 5.0 * dir * (1.0 - u), stand.1),
        dir,
        k * pop(seg(b, 2.1, 2.3)),
    );
    r.lean = 0.7;
    r.neck = 1.4;
    r.head = -0.3;
    r.jaw = 0.1;
    r.look = (0.8, -0.6);
    r.walk(5.5 * u, 1.5, 1.0 - seg(b, 2.55, 2.75));
    // (its head right back, its eyes shut, its jaws wide: haha)
    let glad = Rex {
        lean: 0.85,
        neck: 2.0,
        long: 1.15,
        head: 1.0,
        jaw: 1.25,
        lid: 0.75,
        slant: -1.2,
        hip: (0.0, 2.2),
        arms: [0.95, 1.35],
        tail: 0.3,
        ..r
    };
    r = acts(r, &[Key(2.8, 3.0, glad)], b);
    // it shakes with it: shoulders, jaw and arms, four times a beat
    let laughs = seg(b, 2.98, 3.05) * (1.0 - s.on(3.85, 4.05));
    let ha = bump((4.0 * (s.b - 3.0)).rem_euclid(1.0));
    r.hip.1 += 0.3 * laughs * ha;
    r.lean += 0.07 * laughs * ha;
    r.head -= 0.14 * laughs * ha;
    r.jaw -= 0.55 * laughs * ha;
    for (i, a) in r.arms.iter_mut().enumerate() {
        *a += (0.35 + 0.1 * i as f64) * laughs * ha;
    }
    for (i, bent) in r.ribs.iter_mut().enumerate() {
        *bent = 0.5 * laughs * ha * (1.0 - 0.1 * i as f64);
    }
    r.k *= 1.0 - ei(s.on(3.95, 4.25));
    // (before all of it: these arms are easily missed)
    Rex { armed: [false; 2], ..r }.draw(fx, LOW, MID + 1.0);
    if r.k > 0.05 {
        let mut t = Heap::new();
        for (i, col) in [(0, BONE_LO), (1, BONE)] {
            little_arm(&mut t, &r.arm(i), col);
        }
        t.draw(fx, MID + 1.0, MID + 1.0, 0.13 * r.k, GREEN);
    }
}

/// What is left for good: a hole blown in the page.
fn crater(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let u = eo(s.on(0.15, 0.4));
    if u <= 0.0 {
        return;
    }
    fx.scorch(c, 4.6 * u, 0.7, s.seed + 20);
    fx.cracks(c, 5.0, 9, u, 0.9, s.seed + 21);
    let mid = (c.0 + 0.7 * s.dir(), c.1 + 0.1);
    fx.hole(&blob(mid, 3.5 * u, 0.5, s.seed + 22), s.seed + 22);
}
