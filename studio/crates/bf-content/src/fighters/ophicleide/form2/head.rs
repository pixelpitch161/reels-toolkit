//! The snake's head: five views (from the side, three quarters towards us, straight at us, three quarters away, straight away),
//! three jaws, four lids, and every face it makes. Also the head squashed flat in the ropes and the small heads of Medusa's hair.
//!
//! Everything is given in the head's own pixels: (0, 0) is the neck joint, x forward, y down, for a head that faces RIGHT. A
//! [`Pose`] says which view is used and how it is mirrored and turned, so that the head can point anywhere.
//!
//! Drawing order: the mouth's lining, [whatever is in the jaws], the jaw, stuffed cheeks, the tongue of an open mouth, the skull,
//! the tongue of a shut one, fangs, eyes, brows, lips. A bite is drawn as [`head_back`], the enemy, [`head_front`].

use std::f64::consts::{PI, TAU};

use bf_core::dmath as dm;

use super::body::{Node, Skin, hole, husk, slices};
use super::canvas::{
    AMBER, AMBER_HI, CREAM, Canvas, EMERALD, EMERALD_HI, FANG, GUM, HUSK, K as EDGE, MOUTH, PUPIL, Pt, Rgb, THROAT,
    TONGUE, WHITE, whole,
};

/// From where we see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum View {
    #[default]
    Side,
    /// Three quarters towards us.
    Toward,
    /// Straight at us.
    Front,
    /// Three quarters away from us.
    Away,
    /// Straight away from us.
    Back,
}

/// How far its mouth is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Jaw {
    #[default]
    Shut,
    Open,
    Gaping,
}

/// The mouth's shape while the jaw is shut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Lips {
    #[default]
    Line,
    Smile,
    Whistle,
    /// Stuffed.
    Cheeks,
}

/// A view, and how it is mirrored and turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) struct Pose {
    pub view: View,
    /// Left and right swapped.
    pub mirror: bool,
    /// On its back.
    pub upside_down: bool,
    /// A quarter turn clockwise: the side view looks straight down (mirrored: straight up).
    pub turn: bool,
}

/// The angles (0 right, a quarter turn down the screen) of the eight sectors, and how much a pose keeps beyond its own.
const SECTOR: f64 = PI / 4.0;
const KEEP: f64 = 0.14;

impl Pose {
    const fn of(view: View, mirror: bool) -> Pose {
        Pose {
            view,
            mirror,
            upside_down: false,
            turn: false,
        }
    }
    pub const RIGHT: Pose = Pose::of(View::Side, false);
    pub const LEFT: Pose = Pose::of(View::Side, true);
    /// From the side, looking straight down: over the cup, over something on the floor.
    pub const DOWN: Pose = Pose {
        turn: true,
        ..Pose::RIGHT
    };
    /// From the side, looking straight up.
    #[cfg(test)]
    pub const UP: Pose = Pose {
        turn: true,
        ..Pose::LEFT
    };
    /// Straight at us.
    pub const AT_US: Pose = Pose::of(View::Front, false);

    /// The pose for a head that points in the direction `angle` on the screen: 0 right, a quarter turn (pi / 2) down.
    pub fn facing(angle: f64) -> Pose {
        match (angle / SECTOR).round().rem_euclid(8.0) as i32 {
            0 => Pose::RIGHT,
            1 => Pose::of(View::Toward, false),
            2 => Pose::AT_US,
            3 => Pose::of(View::Toward, true),
            4 => Pose::LEFT,
            5 => Pose::of(View::Away, true),
            6 => Pose::of(View::Back, false),
            _ => Pose::of(View::Away, false),
        }
    }

    /// The pose for a head that points along (`dx`, `dy`).
    pub fn along(dx: f64, dy: f64) -> Pose {
        Pose::facing(dm::atan2(dy, dx))
    }

    /// The same as [`Pose::facing`], but this one is kept while `angle` is only a little outside its sector, so that a head near
    /// the border of two views does not flicker.
    pub fn kept(self, angle: f64) -> Pose {
        let (x, y) = self.sector();
        let off = (angle - dm::atan2(y, x) + PI).rem_euclid(TAU) - PI;
        if off.abs() < 0.5 * SECTOR + KEEP {
            self
        } else {
            Pose::facing(angle)
        }
    }

    /// The middle of the directions it stands for.
    fn sector(self) -> (f64, f64) {
        let d = dm::cos(SECTOR);
        self.unit(match self.view {
            View::Side => (1.0, 0.0),
            View::Toward => (d, d),
            View::Front => (0.0, 1.0),
            View::Away => (d, -d),
            View::Back => (0.0, -1.0),
        })
    }

    /// A direction of the head as one of the screen.
    fn unit(self, (a, b): (f64, f64)) -> (f64, f64) {
        let a = if self.mirror { -a } else { a };
        let b = if self.upside_down { -b } else { b };
        if !self.turn { (a, b) } else { (-b, a) }
    }

    /// A point of the head as one of the screen, seen from the neck joint.
    pub fn place(self, (a, b): Pt) -> Pt {
        let a = if self.mirror { -a } else { a };
        let b = if self.upside_down { -b } else { b };
        if self.turn { (-b, a) } else { (a, b) }
    }

    /// The mouth, seen from the neck joint: between the tips of the teeth, or where the lips part. A stalk hangs here, a thing is
    /// held here.
    pub fn mouth(self, jaw: Jaw) -> Pt {
        self.place(match (self.view, jaw) {
            (View::Side, Jaw::Shut) => (38, 1),
            (View::Side, Jaw::Open) => (31, 11),
            (View::Side, Jaw::Gaping) => (26, 20),
            (View::Toward, Jaw::Shut) => (30, 21),
            (View::Toward, Jaw::Open) => (25, 29),
            (View::Toward, Jaw::Gaping) => (25, 36),
            (View::Front, Jaw::Shut) => (0, 28),
            (View::Front, Jaw::Open) => (0, 35),
            (View::Front, Jaw::Gaping) => (0, 42),
            (View::Away, Jaw::Shut) => (33, -27),
            (View::Away, Jaw::Open) => (36, -17),
            (View::Away, Jaw::Gaping) => (40, -14),
            (View::Back, Jaw::Shut) => (0, -37),
            (View::Back, Jaw::Open) => (0, -40),
            (View::Back, Jaw::Gaping) => (0, -46),
        })
    }

    /// The direction the open mouth bites in.
    pub fn bite_way(self, jaw: Jaw) -> (f64, f64) {
        self.unit(match (self.view, jaw) {
            (View::Side, Jaw::Shut) => (1.0, 0.0),
            (View::Side, Jaw::Open) => (0.924, 0.383),
            (View::Side, Jaw::Gaping) => (0.819, 0.574),
            (View::Toward, _) => (0.6, 0.8),
            (View::Front, _) => (0.0, 1.0),
            (View::Away, _) => (0.766, -0.643),
            (View::Back, _) => (0.0, -1.0),
        })
    }

    /// Where the middle of a ball of radius `r` (as drawn, with its ring) is when the jaws hold it by its rim, seen from the neck
    /// joint.
    pub fn grip(self, jaw: Jaw, r: f64) -> Pt {
        let ((x, y), (a, b)) = (self.mouth(jaw), self.bite_way(jaw));
        // from behind, the skull would hide too much of what it holds
        let r = r + match self.view {
            View::Back => 5.0,
            View::Away => -1.0,
            _ => -3.0,
        };
        (x + whole(a * r), y + whole(b * r))
    }

    /// The direction from the neck joint back into the neck: the last nodes of the body's path lie at the joint plus this times 10
    /// and 30 px.
    pub fn neck(self) -> (f64, f64) {
        self.unit(match self.view {
            View::Side => (-0.998, 0.06),
            View::Toward => (-0.79, -0.61),
            View::Front => (-0.28, -0.96),
            View::Away => (-0.74, 0.67),
            View::Back => (0.0, 1.0),
        })
    }
}

/// Everything about one head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Head {
    pub pose: Pose,
    pub jaw: Jaw,
    /// 0 wide open, 1 normal, 2 half shut (guilty), 3 shut.
    pub lid: u8,
    /// How far the pupils are off the middle of the eyes, in pixels of the screen (2 to each side); (0, 0) looks at us.
    pub pupil: Pt,
    /// The pupils are dots.
    pub terror: bool,
    pub lips: Lips,
    /// Angry.
    pub brow: bool,
    pub tongue: bool,
    /// `Cream`: belly up (with a pose that is `upside_down`).
    pub skin: Skin,
}

impl Default for Head {
    fn default() -> Self {
        Head {
            pose: Pose::RIGHT,
            jaw: Jaw::Shut,
            lid: 1,
            pupil: (1, 0),
            terror: false,
            lips: Lips::Line,
            brow: false,
            tongue: false,
            skin: Skin::Brass,
        }
    }
}

impl Head {
    /// On its back, playing dead: tongue out, eyes shut (`lid` 3) or one open.
    pub fn dead(lid: u8) -> Head {
        Head {
            pose: Pose {
                upside_down: true,
                ..Pose::RIGHT
            },
            lid,
            pupil: (0, 0),
            tongue: true,
            skin: Skin::Cream,
            ..Head::default()
        }
    }
}

/// The colours of the tables: a step of the skin, or a fixed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    B(u8),
    /// The outline.
    K,
    /// The mouth, the throat, the gum, a fang.
    M,
    T,
    G,
    W,
    /// The green of the eyes; the far eye (skin while shut) and its slit.
    E,
    F,
    P,
}

/// One stroke of a table. Points are x, y, x, y ...
#[derive(Clone, Copy, Debug)]
enum Op {
    /// A polygon with an outline.
    Mass(Ink, &'static [i8]),
    Fill(Ink, &'static [i8]),
    Line(Ink, &'static [i8]),
    Disc(Ink, i32, Pt),
    /// The round key cup on the hinge of the jaw.
    KeyCup(Pt),
}

/// A view: `back`, `jaw`, `fangs` and `tongue` for a shut, open and gaping mouth.
struct Table {
    back: [&'static [Op]; 3],
    jaw: [&'static [Op]; 3],
    skull: &'static [Op],
    fangs: [&'static [Op]; 3],
    /// Middle and radius.
    eyes: &'static [(Pt, i32)],
    brow: &'static [Op],
    /// Root to fork, one tip, the fork again, the other tip.
    tongue: [&'static [i8]; 3],
    line: &'static [i8],
    smile: &'static [i8],
    whistle: Pt,
    cheeks: &'static [i8],
}

impl View {
    fn table(self) -> &'static Table {
        match self {
            View::Side => &tables::SIDE,
            View::Toward => &tables::TOWARD,
            View::Front => &tables::FRONT,
            View::Away => &tables::AWAY,
            View::Back => &tables::BACK,
        }
    }
}

/// How a head's own pixels come onto the screen.
struct Hand<'a> {
    c: &'a mut Canvas,
    at: Pt,
    h: &'a Head,
}

impl Hand<'_> {
    fn q(&self, p: Pt) -> Pt {
        let (a, b) = self.h.pose.place(p);
        (self.at.0 + a, self.at.1 + b)
    }

    fn points(&self, p: &[i8]) -> Vec<Pt> {
        p.as_chunks::<2>()
            .0
            .iter()
            .map(|q| self.q((i32::from(q[0]), i32::from(q[1]))))
            .collect()
    }

    /// The colour, or nothing where a head on its back shows none.
    fn ink(&self, k: Ink) -> Option<Rgb> {
        let (skin, ramp) = (self.h.skin, self.h.skin.ramp());
        let pale = matches!(skin, Skin::Stone | Skin::Husk);
        Some(match k {
            Ink::F | Ink::P if skin == Skin::Cream => return None,
            Ink::B(n) if skin == Skin::Cream => match n {
                4 => CREAM[5],
                2 => CREAM[6],
                3 => ramp[4],
                5 => ramp[2],
                _ => ramp[3],
            },
            Ink::B(n) => ramp[usize::from(n)],
            Ink::K => skin.edge(),
            Ink::M => {
                if pale {
                    ramp[2]
                } else {
                    MOUTH
                }
            }
            Ink::T => {
                if pale {
                    ramp[1]
                } else {
                    THROAT
                }
            }
            Ink::G => {
                if pale {
                    ramp[4]
                } else {
                    GUM
                }
            }
            Ink::W => {
                if pale {
                    ramp[6]
                } else {
                    FANG
                }
            }
            Ink::F if self.h.lid == 3 || pale => ramp[5],
            Ink::E | Ink::F => {
                if pale {
                    ramp[5]
                } else {
                    iris(skin).0
                }
            }
            Ink::P => skin.edge(),
        })
    }

    fn ops(&mut self, ops: &[Op]) {
        for o in ops {
            match *o {
                Op::Mass(k, p) => {
                    if let (Some(k), Some(e)) = (self.ink(k), self.ink(Ink::K)) {
                        self.c.mass(&self.points(p), k, e);
                    }
                }
                Op::Fill(k, p) => {
                    if let Some(k) = self.ink(k) {
                        self.c.poly(&self.points(p), k);
                    }
                }
                Op::Line(k, p) => {
                    if let Some(k) = self.ink(k) {
                        self.c.path(&self.points(p), k, 1);
                    }
                }
                Op::Disc(k, r, p) => {
                    if let Some(k) = self.ink(k) {
                        let (x, y) = self.q(p);
                        self.c.disc(x, y, r, k);
                    }
                }
                Op::KeyCup(p) => {
                    let (x, y) = self.q(p);
                    for (k, r, d) in [(Ink::K, 5, 0), (Ink::B(5), 4, 0), (Ink::B(3), 2, 1)] {
                        if let Some(k) = self.ink(k) {
                            self.c.disc(x, y + d, r, k);
                        }
                    }
                    if let Some(k) = self.ink(Ink::B(7)) {
                        self.c.px(x - 1, y - 2, k);
                    }
                }
            }
        }
    }

    fn cheeks(&mut self, t: &Table) {
        for e in t.cheeks.as_chunks::<2>().0.iter() {
            let (x, y) = self.q((i32::from(e[0]), i32::from(e[1])));
            for (k, r, d) in [
                (Ink::K, 11, 0),
                (Ink::B(4), 10, 0),
                (Ink::B(5), 6, 2),
                (Ink::B(7), 1, 4),
            ] {
                if let Some(k) = self.ink(k) {
                    self.c.disc(x - d, y - d, r, k);
                }
            }
        }
    }

    fn lips(&mut self, t: &Table) {
        let edge = self.h.skin.edge();
        if t.line.is_empty() {
            return;
        }
        match self.h.lips {
            Lips::Line => self.c.path(&self.points(t.line), edge, 1),
            Lips::Smile => self.c.path(&self.points(t.smile), edge, 1),
            Lips::Cheeks => self.c.path(&self.points(&t.line[t.line.len() - 6..]), edge, 1),
            Lips::Whistle => {
                let (x, y) = self.q(t.whistle);
                self.c.disc(x, y, 4, edge);
                self.c.disc(x, y, 2, THROAT);
            }
        }
    }
}

/// A whole head, its neck joint at `at`.
pub(super) fn head(c: &mut Canvas, at: Pt, h: &Head) {
    if h.skin == Skin::Husk {
        return empty_head(c, at, h);
    }
    head_back(c, at, h);
    head_front(c, at, h);
}

/// Only the lining of the open mouth: what goes behind the thing in the jaws.
pub(super) fn head_back(c: &mut Canvas, at: Pt, h: &Head) {
    let t = h.pose.view.table();
    Hand { c, at, h }.ops(t.back[h.jaw as usize]);
}

/// Everything but the lining: what goes before the thing in the jaws.
pub(super) fn head_front(c: &mut Canvas, at: Pt, h: &Head) {
    let (t, jaw) = (h.pose.view.table(), h.jaw as usize);
    let mut d = Hand { c, at, h };
    d.ops(t.jaw[jaw]);
    if h.lips == Lips::Cheeks {
        d.cheeks(t);
    }
    if h.tongue && jaw > 0 {
        let p = d.points(t.tongue[jaw]);
        draw_tongue(d.c, &p);
    }
    d.ops(t.skull);
    if h.tongue && jaw == 0 {
        let p = d.points(t.tongue[0]);
        draw_tongue(d.c, &p);
    }
    d.ops(t.fangs[jaw]);
    for &(e, r) in t.eyes {
        let at = d.q(e);
        eye(d.c, at, r, h);
    }
    if h.brow {
        d.ops(t.brow);
    }
    if jaw == 0 {
        d.lips(t);
    }
}

/// The empty skin's head, still solid: holes for eyes.
fn empty_head(c: &mut Canvas, at: Pt, h: &Head) {
    head_back(c, at, h);
    head_front(c, at, h);
    for &(e, r) in h.pose.view.table().eyes {
        let (x, y) = h.pose.place(e);
        hole(c, at.0 + x, at.1 + y, r - 1);
    }
}

/// The whole empty skin, see-through, on a canvas of its own: the body along `p` with holes for `n` keys, the head's `pose`.
pub(super) fn empty_skin(p: &[Node], n: usize, pose: Pose) -> Canvas {
    let mut c = husk(p, n);
    let h = Head {
        pose,
        skin: Skin::Husk,
        lid: 0,
        ..Head::default()
    };
    empty_head(&mut c, slices(p).head().0, &h);
    c.thin(|q| if q == HUSK[0] { 215 } else { 175 });
    c
}

/// The iris and its light.
fn iris(skin: Skin) -> (Rgb, Rgb) {
    match skin {
        Skin::Stone | Skin::Husk => (skin.ramp()[6], skin.ramp()[7]),
        Skin::Blue => (AMBER, AMBER_HI),
        _ => (EMERALD, EMERALD_HI),
    }
}

/// Root, middle ..., fork, one tip, the fork again, the other tip.
fn draw_tongue(c: &mut Canvas, p: &[Pt]) {
    c.path(p, EDGE, 4);
    c.path(p, TONGUE, 2);
}

/// How many rows of the eye each lid covers from above.
const LID_COVER: [i32; 4] = [0, 3, 6, 11];

/// One eye of radius `r`, its middle at `at`.
fn eye(c: &mut Canvas, at: Pt, r: i32, h: &Head) {
    let ((x, y), ramp, turn) = (at, h.skin.ramp(), h.pose.turn);
    let (green, light) = iris(h.skin);
    c.disc(x, y, r + 1, ramp[0]);
    c.disc(x, y, r, green);
    c.disc(x - 1, y - 1, r - 2, light);
    let (a, b) = (x + h.pupil.0, y + h.pupil.1);
    if h.terror {
        c.rect(a, b - 1, a + 1, b, PUPIL);
    } else if turn {
        c.rect(a - r + 1, b, a + r - 1, b + 1, PUPIL);
    } else {
        c.rect(a, b - r + 1, a + 1, b + r - 1, PUPIL);
    }
    c.rect(x - 3, y - 3, x - 2, y - 2, WHITE);
    let lid = usize::from(h.lid.min(3));
    let n = LID_COVER[lid] - i32::from(r < 5 && lid > 0);
    // the lid comes down from the forehead's side
    let forehead = if h.pose.upside_down { -1 } else { 1 };
    let beak = if h.pose.mirror { -1 } else { 1 };
    let turned = |i: i32, j: i32| if turn { (x - j, y + i * beak) } else { (x + i, y + j) };
    let skin = if h.skin == Skin::Cream { CREAM[3] } else { ramp[5] };
    let (whole, eye) = (f64::from((r + 1) * (r + 1)) + 0.4, f64::from(r * r) + 0.4);
    if n > 0 {
        for j in 0..=n {
            for i in -r - 1..=r + 1 {
                let d = f64::from(i * i + (j - r - 1) * (j - r - 1));
                if d <= whole {
                    let (p, q) = turned(i, (j - r - 1) * forehead);
                    c.px(p, q, if j == n || d > eye { ramp[0] } else { skin });
                }
            }
        }
    }
    if lid == 3 {
        // shut: a drooping dark line, a lash at each end
        let lash = [(-r, 0), (-r + 2, 3), (0, 4), (r - 2, 3), (r, 0)].map(|(i, j)| turned(i, j));
        c.path(&lash, ramp[0], 2);
    }
}

fn shifted(at: Pt, fx: i32, p: &[i8]) -> Vec<Pt> {
    p.as_chunks::<2>()
        .0
        .iter()
        .map(|q| (at.0 + i32::from(q[0]) * fx, at.1 + i32::from(q[1])))
        .collect()
}

/// Squashed flat into the ropes, its middle at `at`: 51 x 24 px, the eyes crossed, the lips wavy.
pub(super) fn flat_head(c: &mut Canvas, at: Pt, skin: Skin) {
    let ((x, y), ramp) = (at, skin.ramp());
    c.mass(&shifted(at, 1, &tables::FLAT_SKULL), ramp[4], ramp[0]);
    c.poly(&shifted(at, 1, &tables::FLAT_LIGHT), ramp[5]);
    c.poly(&shifted(at, 1, &tables::FLAT_DARK), ramp[3]);
    c.line((x - 13, y - 10), (x - 3, y - 11), ramp[7], 1);
    let (green, light) = iris(skin);
    for s in [-1, 1] {
        c.disc(x + s * 9, y - 3, 7, ramp[0]);
        c.disc(x + s * 9, y - 3, 6, green);
        c.disc(x + s * 9 - 1, y - 4, 4, light);
        c.rect(x + s * 5 - 1, y - 6, x + s * 5, y, PUPIL);
    }
    c.path(&shifted(at, 1, &tables::FLAT_LIPS), ramp[0], 1);
    for a in [-2, 2] {
        c.rect(x + a, y + 1, x + a, y + 2, ramp[0]);
    }
}

/// One of the small heads of Medusa's hair, seen from the front, 27 x 32 px.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Small {
    /// Hissing.
    pub open: bool,
    /// 0 to 2: open eyes, angry unless `mild`; 3: shut.
    pub lid: u8,
    pub pupil: Pt,
    pub tongue: bool,
    pub mirror: bool,
    pub skin: Skin,
    /// No frown: the one that got away.
    pub mild: bool,
    /// Cream throat towards us.
    pub belly_up: bool,
}

impl Default for Small {
    fn default() -> Self {
        Small {
            open: false,
            lid: 0,
            pupil: (0, 0),
            tongue: true,
            mirror: false,
            skin: Skin::Blue,
            mild: false,
            belly_up: false,
        }
    }
}

/// Draws a small head, its neck joint at `at`.
pub(super) fn small_head(c: &mut Canvas, at: Pt, h: &Small) {
    let ((x, y), ramp, fx) = (at, h.skin.ramp(), if h.mirror { -1 } else { 1 });
    let q = |p: &[i8]| shifted(at, fx, p);
    let alive = h.skin != Skin::Stone;
    let [light, dark, snout, skull] = if h.belly_up {
        [CREAM[6], CREAM[3], CREAM[5], CREAM[4]]
    } else {
        [ramp[5], ramp[3], ramp[4], ramp[4]]
    };
    if h.open {
        c.mass(&q(&tables::SMALL_JAW), skull, ramp[0]);
        c.poly(&q(&tables::SMALL_MOUTH), if alive { MOUTH } else { ramp[2] });
        c.poly(&q(&tables::SMALL_THROAT), if alive { THROAT } else { ramp[1] });
    } else if h.tongue {
        draw_tongue(c, &q(&[0, 24, 0, 31, -3, 36, 0, 31, 3, 36]));
    }
    c.mass(&q(&tables::SMALL_SKULL), skull, ramp[0]);
    c.poly(&q(&tables::SMALL_LIGHT), light);
    c.poly(&q(&tables::SMALL_DARK), dark);
    c.poly(&q(&tables::SMALL_SNOUT), snout);
    if h.belly_up {
        for b in [12, 17] {
            c.line((x - 4, y + b), (x + 4, y + b), CREAM[2], 1);
        }
    } else {
        c.path(&q(&[-2, 10, -3, 18]), ramp[6], 1);
    }
    for s in [-1, 1] {
        if h.open {
            let fang = if alive { FANG } else { ramp[6] };
            c.mass(&q(&[s * 3, 20, s * 6, 18, s * 5, 29]), fang, ramp[0]);
        }
    }
    for s in [-1, 1] {
        small_eye(c, at, s, h);
        c.px(x + s * 3, y + 20, ramp[0]);
    }
}

fn small_eye(c: &mut Canvas, at: Pt, s: i32, h: &Small) {
    let (ramp, fx) = (h.skin.ramp(), if h.mirror { -1 } else { 1 });
    let alive = h.skin != Skin::Stone;
    let (x, y) = (at.0 + s * 8 * fx, at.1 + 6);
    c.disc(x, y, 5, ramp[0]);
    if h.lid == 3 {
        c.disc(x, y, 4, if h.belly_up { CREAM[3] } else { ramp[5] });
        c.path(
            &[(x - 4, y + 1), (x - 1, y + 3), (x + 1, y + 3), (x + 4, y + 1)],
            ramp[0],
            1,
        );
        return;
    }
    c.disc(x, y, 4, if alive { iris(h.skin).0 } else { ramp[6] });
    let (a, b) = (x + h.pupil.0, y + h.pupil.1);
    c.rect(
        a.min(x + 2),
        (b - 3).max(y - 4),
        (a + 1).min(x + 3),
        (b + 3).min(y + 4),
        if alive { [10, 10, 10] } else { ramp[1] },
    );
    if h.mild {
        // a round eye without a frown, its lid as far down as it is told
        for j in 0..=[0, 1, 3, 9][usize::from(h.lid)] {
            for i in (-4..=4i32).filter(|i| h.lid > 0 && i * i + (j - 4) * (j - 4) <= 16) {
                c.px(x + i, y + j - 4, ramp[5]);
            }
        }
        if h.lid > 0 {
            let j = [0, 1, 3, 9][usize::from(h.lid)] - 3;
            c.line((x - 4, y + j), (x + 4, y + j), ramp[0], 1);
        }
    } else {
        let s = s as i8;
        c.path(&shifted(at, fx, &[s * 13, 0, s * 3, 5]), ramp[0], 2);
    }
}

/// The pictures as numbers. Drawn by hand; change them together with the mouth's places above.
#[rustfmt::skip]
mod tables {
    use super::Ink::{B, E, F, G, K, M, P, T, W};
    use super::Op::{Disc, Fill, KeyCup, Line, Mass};
    use super::Table;

    /// From the side, facing right.
    pub(super) const SIDE: Table = Table {
        back: [
            &[],
            &[
                Mass(M, &[2, 2, 16, 0, 36, -2, 36, 2, 27, 26, 20, 20, 12, 13, 2, 8]),
                Fill(T, &[3, 3, 16, 2, 22, 3, 18, 14, 12, 11, 4, 8]),
            ],
            &[
                Mass(M, &[2, 3, 16, 0, 36, -2, 37, 2, 31, 22, 17, 46, 9, 32, 5, 18]),
                Fill(T, &[4, 4, 18, 3, 22, 8, 17, 26, 11, 28, 6, 14]),
            ],
        ],
        jaw: [
            &[
                Mass(B(4), &[-6, 4, 8, 5, 24, 3, 38, 1, 38, 5, 30, 9, 14, 12, -2, 13, -8, 9]),
                Fill(B(2), &[0, 12, 14, 9, 30, 7, 30, 9, 14, 12]),
            ],
            &[
                Mass(B(4), &[-6, 6, 4, 7, 12, 12, 20, 20, 27, 27, 27, 31, 21, 32, 10, 28, 0, 20, -7, 12]),
                Fill(B(2), &[-5, 10, 2, 17, 11, 25, 21, 30, 26, 30, 21, 32, 10, 28, 0, 20]),
                Line(G, &[5, 9, 13, 14, 20, 21, 26, 27]), Mass(W, &[21, 21, 24, 24, 24, 17]),
            ],
            &[
                Mass(B(4), &[-8, 6, 2, 8, 6, 18, 10, 32, 17, 46, 16, 50, 9, 51, -1, 44, -8, 30, -11, 14]),
                Fill(B(2), &[-9, 12, -5, 26, 2, 40, 11, 48, 9, 51, -1, 44, -8, 30]),
                Line(G, &[3, 10, 7, 19, 11, 32, 17, 44]), Mass(W, &[12, 37, 15, 42, 18, 34]),
            ],
        ],
        skull: &[
            Mass(F, &[18, -20, 22, -21, 26, -18, 26, -14, 18, -14]), Line(P, &[23, -19, 23, -16]),
            Mass(B(4), &[-8, -7, -3, -13, 5, -17, 13, -18, 22, -16, 31, -12, 38, -7, 40, -3, 37, 0, 24, 1, 14, 3, 6, 8,
                -2, 11, -8, 9]),
            Fill(B(5), &[-4, -11, 5, -16, 13, -17, 22, -15, 31, -11, 36, -7, 28, -8, 18, -11, 8, -12, -3, -7]),
            Line(B(7), &[4, -15, 13, -16, 20, -14]), Line(B(6), &[28, -11, 33, -8]),
            Fill(B(3), &[-7, 4, 4, 2, 14, -1, 26, -2, 38, -3, 36, 0, 24, 1, 14, 3, 6, 8, -2, 11, -7, 8]),
            Fill(K, &[34, -6, 35, -6, 35, -5, 34, -5]), Fill(B(4), &[-11, -6, -8, -6, -8, 6, -11, 6]),
            Fill(B(5), &[-11, -7, -7, -9, -7, -5, -11, -4]), KeyCup((-1, 0)),
        ],
        fangs: [
            &[], &[Mass(W, &[31, -1, 35, -1, 33, 4, 31, 10, 30, 4]), Mass(W, &[23, 0, 27, 0, 25, 4, 23, 8, 22, 4])],
            &[Mass(W, &[31, -1, 35, -1, 34, 6, 31, 14, 30, 6]), Mass(W, &[23, 0, 27, 0, 26, 5, 23, 11, 22, 5])],
        ],
        eyes: &[((15, -7), 5)],
        brow: &[Fill(K, &[6, -14, 12, -14, 23, -8, 23, -6, 17, -8, 9, -11]), Line(B(6), &[8, -14, 13, -14, 22, -9])],
        tongue: [
            &[37, 4, 44, 6, 49, 3, 44, 6, 49, 10], &[12, 8, 22, 9, 32, 8, 41, 11, 47, 8, 41, 11, 47, 15],
            &[10, 20, 22, 24, 32, 22, 42, 26, 48, 22, 42, 26, 47, 31],
        ],
        line: &[4, 7, 8, 6, 14, 2, 24, 0, 37, -1], smile: &[0, 0, 2, 5, 8, 7, 16, 3, 26, 1, 36, 0, 39, -4],
        whistle: (38, 1), cheeks: &[10, 9],
    };
    /// Three quarters towards us, the snout to the lower right.
    pub(super) const TOWARD: Table = Table {
        back: [
            &[],
            &[
                Mass(M, &[2, 14, 14, 20, 26, 22, 35, 17, 33, 34, 28, 40, 18, 36, 8, 28]),
                Fill(T, &[8, 18, 18, 22, 28, 23, 28, 31, 20, 31, 12, 26]),
            ],
            &[
                Mass(M, &[0, 13, 14, 20, 26, 22, 36, 16, 36, 38, 30, 52, 18, 52, 8, 40]),
                Fill(T, &[8, 18, 18, 22, 30, 23, 30, 38, 22, 42, 13, 35]),
            ],
        ],
        jaw: [
            &[
                Mass(B(4), &[-3, 12, 6, 18, 16, 21, 26, 22, 34, 19, 33, 24, 26, 28, 16, 27, 6, 24, -2, 18]),
                Fill(B(2), &[0, 18, 8, 22, 18, 25, 31, 24, 26, 28, 16, 27, 6, 24]),
            ],
            &[
                Mass(B(4), &[-4, 11, 3, 18, 9, 28, 18, 35, 28, 38, 34, 33, 35, 38, 29, 45, 18, 44, 6, 36, -3, 24]),
                Fill(B(2), &[-2, 20, 6, 32, 17, 40, 29, 42, 29, 45, 18, 44, 6, 36]),
                Line(G, &[4, 19, 10, 28, 18, 34, 28, 37]), Mass(W, &[27, 37, 31, 36, 30, 30]),
            ],
            &[
                Mass(B(4), &[-5, 11, 2, 18, 8, 38, 17, 50, 29, 51, 36, 43, 38, 49, 31, 58, 17, 58, 4, 46, -5, 28]),
                Fill(B(2), &[-3, 26, 5, 43, 17, 54, 31, 55, 31, 58, 17, 58, 4, 46]),
                Line(G, &[3, 20, 9, 38, 18, 49, 28, 50]), Mass(W, &[29, 50, 33, 47, 32, 41]),
            ],
        ],
        skull: &[
            Mass(B(4), &[-8, -8, 0, -14, 11, -15, 20, -11, 28, -2, 34, 8, 36, 16, 33, 21, 26, 23, 16, 22, 6, 19, -3, 13,
                -9, 4]),
            Fill(B(5), &[-5, -9, 1, -13, 11, -14, 19, -10, 26, -2, 31, 7, 24, 6, 16, 0, 6, -5, -4, -4]),
            Line(B(7), &[1, -12, 10, -13, 17, -10]), Line(B(6), &[25, 2, 30, 8]),
            Fill(B(3), &[-8, 4, 0, 9, 8, 14, 18, 17, 28, 18, 35, 15, 33, 21, 26, 23, 16, 22, 6, 19, -3, 13]),
            Fill(K, &[28, 13, 29, 13, 29, 14, 28, 14]), Fill(K, &[33, 11, 34, 11, 34, 12, 33, 12]), KeyCup((-1, 6)),
        ],
        fangs: [
            &[],
            &[Mass(W, &[16, 22, 20, 23, 19, 28, 17, 34, 15, 28]), Mass(W, &[29, 22, 33, 20, 33, 26, 31, 32, 29, 27])],
            &[Mass(W, &[16, 22, 20, 23, 19, 30, 17, 38, 15, 30]), Mass(W, &[29, 22, 33, 20, 33, 28, 31, 36, 29, 29])],
        ],
        eyes: &[((24, 0), 4), ((11, 4), 5)],
        brow: &[
            Fill(K, &[3, -3, 8, -4, 18, 3, 19, 6, 14, 3, 7, -1]), Fill(K, &[21, -1, 28, -6, 30, -5, 27, -2, 22, 2]),
        ],
        tongue: [
            &[33, 22, 36, 28, 34, 33, 36, 28, 40, 32], &[22, 30, 28, 38, 32, 47, 29, 53, 32, 47, 38, 51],
            &[22, 42, 28, 52, 32, 62, 29, 68, 32, 62, 38, 66],
        ],
        line: &[1, 14, 8, 18, 17, 20, 27, 21, 34, 17], smile: &[-3, 8, 1, 14, 9, 19, 18, 20, 27, 20, 34, 15, 35, 11],
        whistle: (31, 20), cheeks: &[7, 18, 27, 20],
    };
    /// Straight at us, the snout down.
    pub(super) const FRONT: Table = Table {
        back: [
            &[],
            &[
                Mass(M, &[-12, 22, 0, 28, 12, 22, 12, 34, 7, 42, -7, 42, -12, 34]),
                Fill(T, &[-8, 27, 0, 30, 8, 27, 8, 34, 4, 37, -4, 37, -8, 34]),
            ],
            &[
                Mass(M, &[-15, 20, 0, 28, 15, 20, 16, 42, 9, 56, -9, 56, -16, 42]),
                Fill(T, &[-10, 27, 0, 30, 10, 27, 11, 42, 6, 48, -6, 48, -11, 42]),
            ],
        ],
        jaw: [
            &[
                Mass(B(4), &[-12, 22, -7, 28, 0, 30, 7, 28, 12, 22, 10, 30, 5, 35, -5, 35, -10, 30]),
                Fill(B(2), &[-8, 31, 0, 33, 8, 31, 5, 35, -5, 35]),
            ],
            &[
                Mass(B(4), &[-15, 17, -12, 33, -7, 40, 7, 40, 12, 33, 15, 17, 16, 32, 10, 45, 4, 48, -4, 48, -10, 45,
                    -16, 32]),
                Fill(B(2), &[-12, 38, -6, 44, 6, 44, 12, 38, 10, 45, 4, 48, -4, 48, -10, 45]),
                Line(G, &[-12, 32, -7, 39, 7, 39, 12, 32]), Mass(W, &[-8, 40, -5, 40, -7, 35]),
                Mass(W, &[5, 40, 8, 40, 7, 35]),
            ],
            &[
                Mass(B(4), &[-17, 16, -15, 42, -9, 54, 9, 54, 15, 42, 17, 16, 20, 40, 13, 58, 5, 62, -5, 62, -13, 58,
                    -20, 40]),
                Fill(B(2), &[-15, 48, -8, 58, 8, 58, 15, 48, 13, 58, 5, 62, -5, 62, -13, 58]),
                Line(G, &[-15, 40, -9, 53, 9, 53, 15, 40]), Mass(W, &[-10, 54, -7, 54, -9, 48]),
                Mass(W, &[7, 54, 10, 54, 9, 48]),
            ],
        ],
        skull: &[
            Mass(B(4), &[-8, -7, -15, -1, -18, 7, -17, 15, -12, 22, -8, 27, 0, 29, 8, 27, 12, 22, 17, 15, 18, 7, 15, -1,
                8, -7]),
            Fill(B(5), &[-7, -6, -14, 0, -16, 7, -10, 4, -4, 8, 0, 16, 4, 8, 4, -6]),
            Fill(B(3), &[5, -6, 14, 0, 17, 7, 16, 15, 11, 22, 7, 26, 1, 28, 4, 18, 10, 12, 12, 4]),
            Fill(B(4), &[-4, 10, 4, 10, 6, 22, 0, 26, -6, 22]), Line(B(6), &[-3, 12, -4, 20]),
            Line(B(7), &[-12, -1, -6, -5, 0, -6]), Fill(K, &[-4, 22, -3, 22, -3, 23, -4, 23]),
            Fill(K, &[3, 22, 4, 22, 4, 23, 3, 23]),
        ],
        fangs: [
            &[], &[Mass(W, &[-9, 26, -5, 27, -6, 32, -8, 37, -9, 31]), Mass(W, &[5, 27, 9, 26, 9, 31, 8, 37, 6, 32])],
            &[Mass(W, &[-10, 25, -6, 27, -7, 34, -9, 41, -10, 33]), Mass(W, &[6, 27, 10, 25, 10, 33, 9, 41, 7, 34])],
        ],
        eyes: &[((-10, 8), 5), ((10, 8), 5)],
        brow: &[
            Fill(K, &[-17, -1, -13, -2, -4, 5, -4, 8, -8, 5, -15, 2]),
            Fill(K, &[17, -1, 13, -2, 4, 5, 4, 8, 8, 5, 15, 2]),
        ],
        tongue: [
            &[0, 30, 0, 39, -4, 44, 0, 39, 4, 44], &[0, 36, 0, 50, -5, 56, 0, 50, 5, 56],
            &[0, 46, 0, 64, -5, 70, 0, 64, 5, 70],
        ],
        line: &[-13, 20, -7, 26, 0, 28, 7, 26, 13, 20],
        smile: &[-17, 12, -14, 19, -7, 26, 0, 28, 7, 26, 14, 19, 17, 12], whistle: (0, 28), cheeks: &[-14, 20, 14, 20],
    };
    /// Three quarters away from us, the snout to the upper right.
    pub(super) const AWAY: Table = Table {
        back: [
            &[],
            &[
                Mass(M, &[14, -2, 26, -10, 34, -24, 44, -22, 42, -10, 32, 0, 22, 4]),
                Fill(T, &[18, -2, 28, -9, 33, -17, 36, -12, 28, -2]),
            ],
            &[
                Mass(M, &[12, 0, 26, -10, 34, -26, 52, -20, 50, -4, 38, 8, 22, 10]),
                Fill(T, &[17, 0, 28, -9, 34, -18, 40, -10, 30, 3]),
            ],
        ],
        jaw: [
            &[],
            &[
                Mass(B(3), &[10, 6, 22, 4, 33, -3, 41, -14, 43, -22, 48, -20, 47, -9, 38, 4, 24, 12, 12, 12]),
                Line(G, &[22, 3, 32, -4, 40, -14]),
            ],
            &[
                Mass(B(3), &[8, 8, 22, 10, 38, 5, 48, -7, 51, -20, 57, -17, 56, -2, 43, 13, 24, 19, 10, 15]),
                Line(G, &[22, 9, 37, 4, 47, -8]),
            ],
        ],
        skull: &[
            Mass(B(4), &[-8, 8, -9, -1, -4, -12, 5, -20, 16, -26, 27, -29, 33, -27, 34, -21, 30, -11, 22, 0, 12, 8, 2,
                12]),
            Fill(B(5), &[-7, -1, -3, -11, 5, -19, 16, -25, 27, -28, 30, -26, 20, -20, 10, -12, 2, -2, -4, 3]),
            Line(B(7), &[-2, -11, 5, -18, 15, -24]),
            Fill(B(3), &[2, 8, 12, 3, 22, -6, 30, -18, 33, -22, 30, -11, 22, 0, 12, 8, 2, 12]),
            Line(B(2), &[6, -4, 16, -14, 25, -22]), KeyCup((1, 3)), Disc(K, 4, (5, -21)), Disc(B(5), 3, (5, -21)),
            Disc(K, 4, (25, -3)), Disc(B(4), 3, (25, -3)), Fill(E, &[8, -24, 9, -24, 9, -22, 8, -22]),
            Fill(E, &[28, -7, 28, -6, 27, -6, 27, -7]),
        ],
        fangs: [
            &[], &[Mass(W, &[31, -24, 35, -23, 38, -18, 34, -19])], &[Mass(W, &[31, -24, 35, -23, 41, -16, 35, -18])],
        ],
        eyes: &[], brow: &[],
        tongue: [
            &[33, -27, 38, -32, 37, -37, 38, -32, 43, -34], &[36, -16, 46, -24, 47, -30, 46, -24, 53, -25],
            &[40, -12, 54, -22, 55, -28, 54, -22, 61, -23],
        ],
        line: &[], smile: &[], whistle: (0, 0), cheeks: &[],
    };
    /// Straight away from us, the snout up.
    pub(super) const BACK: Table = Table {
        back: [
            &[],
            &[
                Mass(M, &[-15, -18, -13, -37, -7, -43, 7, -43, 13, -37, 15, -18]),
                Fill(T, &[-10, -20, -8, -34, 8, -34, 10, -20]),
            ],
            &[
                Mass(M, &[-18, -16, -17, -42, -9, -52, 9, -52, 17, -42, 18, -16]),
                Fill(T, &[-12, -20, -10, -42, 10, -42, 12, -20]),
            ],
        ],
        jaw: [
            &[],
            &[
                Mass(B(3), &[-12, -6, -19, -20, -17, -39, -9, -48, 9, -48, 17, -39, 19, -20, 12, -6, 15, -20, 13, -37,
                    7, -43, -7, -43, -13, -37, -15, -20]),
                Line(G, &[-14, -22, -12, -36, -7, -41, 7, -41, 12, -36, 14, -22]),
            ],
            &[
                Mass(B(3), &[-12, -4, -23, -18, -21, -45, -11, -58, 11, -58, 21, -45, 23, -18, 12, -4, 18, -18, 17, -43,
                    9, -52, -9, -52, -17, -43, -18, -18]),
                Line(G, &[-17, -20, -16, -42, -9, -50, 9, -50, 16, -42, 17, -20]),
            ],
        ],
        skull: &[
            Mass(B(4), &[-8, 6, -14, -2, -17, -11, -15, -20, -9, -29, -4, -36, 4, -36, 9, -29, 15, -20, 17, -11, 14, -2,
                8, 6]),
            Fill(B(5), &[-12, -2, -15, -11, -13, -19, -8, -27, -3, -34, 0, -34, -2, -20, -5, -5]),
            Fill(B(3), &[3, -34, 8, -28, 13, -19, 15, -11, 12, -2, 7, 5, 1, 5, 6, -8, 5, -22]),
            Line(B(7), &[-13, -12, -11, -19, -7, -26]), Line(B(6), &[0, -32, 0, -20]), Line(B(2), &[1, -31, 1, -12]),
            Disc(K, 4, (-15, -17)), Disc(B(5), 3, (-15, -17)), Disc(K, 4, (15, -17)), Disc(B(4), 3, (15, -17)),
            Fill(E, &[-18, -20, -16, -21, -17, -20]), Fill(E, &[18, -20, 16, -21, 17, -20]), KeyCup((-9, -1)),
            KeyCup((9, -1)),
        ],
        fangs: [
            &[], &[Mass(W, &[-9, -31, -5, -35, -8, -41]), Mass(W, &[9, -31, 5, -35, 8, -41])],
            &[Mass(W, &[-9, -31, -5, -35, -9, -46]), Mass(W, &[9, -31, 5, -35, 9, -46])],
        ],
        eyes: &[], brow: &[],
        tongue: [
            &[0, -37, 0, -45, -4, -50, 0, -45, 4, -50], &[0, -37, 0, -54, -5, -60, 0, -54, 5, -60],
            &[0, -37, 0, -64, -5, -70, 0, -64, 5, -70],
        ],
        line: &[], smile: &[], whistle: (0, 0), cheeks: &[],
    };

    pub(super) const FLAT_SKULL: [i8; 24] = [-25, 2, -23, -6, -15, -11, -4, -12, 4, -12, 15, -11, 23, -6, 25, 2, 22, 8,
        12, 11, -12, 11, -22, 8];
    pub(super) const FLAT_LIGHT: [i8; 12] = [-22, -5, -14, -10, 4, -11, 8, -7, -8, -6, -20, 0];
    pub(super) const FLAT_DARK: [i8; 12] = [-22, 5, 0, 7, 23, 2, 21, 7, 12, 10, -12, 10];
    pub(super) const FLAT_LIPS: [i8; 14] = [-19, 4, -13, 7, -7, 4, 0, 7, 7, 4, 13, 7, 19, 4];

    pub(super) const SMALL_SKULL: [i8; 22] = [-7, -6, -12, 1, -13, 8, -10, 15, -6, 22, 0, 25, 6, 22, 10, 15, 13, 8, 12,
        1, 7, -6];
    pub(super) const SMALL_LIGHT: [i8; 14] = [-5, -5, -10, 2, -10, 8, -5, 7, 0, 10, 3, 4, 3, -5];
    pub(super) const SMALL_DARK: [i8; 14] = [4, -5, 11, 2, 12, 8, 9, 15, 5, 22, 1, 24, 3, 14];
    pub(super) const SMALL_SNOUT: [i8; 10] = [-3, 8, 3, 8, 4, 20, 0, 22, -4, 20];
    pub(super) const SMALL_JAW: [i8; 14] = [-7, 14, -8, 24, -5, 32, 0, 35, 5, 32, 8, 24, 7, 14];
    pub(super) const SMALL_MOUTH: [i8; 14] = [-5, 16, -6, 24, -3, 30, 0, 32, 3, 30, 6, 24, 5, 16];
    pub(super) const SMALL_THROAT: [i8; 8] = [-4, 18, 4, 18, 3, 25, -3, 25];
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use super::*;

    #[test]
    fn a_heads_mouth_lies_in_its_mouth() {
        for i in 0..8 {
            let pose = Pose::facing(f64::from(i) * SECTOR);
            for jaw in [Jaw::Open, Jaw::Gaping] {
                let h = Head {
                    pose,
                    jaw,
                    ..Head::default()
                };
                let mut c = Canvas::new(-90, -90, 181, 181);
                head_back(&mut c, (0, 0), &h);
                let (x, y) = pose.mouth(jaw);
                assert!(c.amount(x, y) > 0, "{pose:?} {jaw:?}");
            }
        }
    }

    #[test]
    fn a_pose_stays_until_the_angle_is_well_outside() {
        assert_eq!(Pose::facing(FRAC_PI_2), Pose::AT_US);
        assert_eq!(Pose::RIGHT.kept(0.45), Pose::RIGHT);
        assert_ne!(Pose::RIGHT.kept(0.6), Pose::RIGHT);
        assert_eq!(Pose::LEFT.kept(-PI + 0.1), Pose::LEFT);
        assert_eq!(Pose::UP.place((38, 0)), (0, -38));
    }
}
