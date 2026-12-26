//! The cow. There is one, black and white, with a bell, and she chews. Drawn from shapes with a [`Pen`], so that she can
//! stand, walk, graze, hang in the light, lie on her back and slide. [`Costume`] is what comes out of the hatch in
//! HOLY COW: the same cow, big, round the enemy's own ball.

use bf_core::dmath::PI;
use bf_picture::camera::V3;

use super::kit::{INK, P2, Pen, Sheet};

const WHITE: V3 = [248.0, 246.0, 240.0];
const SHADE: V3 = [206.0, 202.0, 216.0];
const BLACK: V3 = [40.0, 36.0, 48.0];
const SHEEN: V3 = [74.0, 70.0, 88.0];
const PINK: V3 = [244.0, 166.0, 172.0];
const ROSE: V3 = [204.0, 112.0, 126.0];
const HORN: V3 = [234.0, 212.0, 158.0];
const HOOF: V3 = [52.0, 40.0, 44.0];
const BRASS: [V3; 3] = [[130.0, 86.0, 24.0], [236.0, 184.0, 62.0], [255.0, 232.0, 140.0]];
const STRAP: V3 = [176.0, 44.0, 48.0];
const MOUTH: V3 = [96.0, 30.0, 46.0];
const STRAW: V3 = [236.0, 190.0, 80.0];

/// How she stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pose {
    Stand,
    /// Her head at the floor.
    Graze,
    /// A step, the other step.
    Walk(bool),
    /// Her legs anywhere: she hangs, or lies on her back.
    Up(bool),
}

/// The cow at a place.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cow {
    /// Between her feet, on the picture.
    pub(super) feet: P2,
    pub(super) pose: Pose,
    /// Whether she looks to the left.
    pub(super) left: bool,
    /// Turned round her middle (half a turn: on her back).
    pub(super) turn: f64,
    /// Across and up.
    pub(super) size: P2,
    /// Her mouth: 0 shut, 1 chewing to a side, 2 a wide moo.
    pub(super) mouth: u8,
    /// How far her bell swings, -1 to 1.
    pub(super) bell: f64,
    /// Her eyes wide open.
    pub(super) wide: bool,
}

impl Cow {
    pub(super) fn new(feet: P2) -> Cow {
        Cow {
            feet,
            pose: Pose::Stand,
            left: false,
            turn: 0.0,
            size: (1.0, 1.0),
            mouth: 0,
            bell: 0.0,
            wide: false,
        }
    }

    /// The middle of her body on the picture.
    pub(super) fn middle(&self) -> P2 {
        (self.feet.0, self.feet.1 - 21.0 * self.size.1)
    }

    /// Draws her, with her ink.
    pub(super) fn draw(&self, out: &mut Sheet) {
        let mut sh = Sheet::new();
        let kx = if self.left { -self.size.0 } else { self.size.0 };
        // (the drawing's own middle: between her legs, half up her body)
        const MX: f64 = 21.0;
        const MY: f64 = 21.0;
        let turn = if self.left { -self.turn } else { self.turn };
        let mut pen = Pen::new(&mut sh, self.middle(), turn, (kx, self.size.1));
        let g = |x: f64, y: f64| (x - MX, y - MY);
        // hips, knees and feet: the far pair first
        let legs: [([P2; 3], bool); 4] = match self.pose {
            Pose::Walk(false) => [
                ([(10.0, 22.0), (13.0, 30.0), (16.0, 36.0)], true),
                ([(34.0, 22.0), (31.0, 30.0), (28.0, 36.0)], true),
                ([(5.0, 22.0), (2.0, 31.0), (-1.0, 39.0)], false),
                ([(29.0, 22.0), (33.0, 31.0), (37.0, 39.0)], false),
            ],
            Pose::Walk(true) => [
                ([(10.0, 22.0), (7.0, 30.0), (4.0, 36.0)], true),
                ([(34.0, 22.0), (37.0, 30.0), (40.0, 36.0)], true),
                ([(5.0, 22.0), (9.0, 31.0), (12.0, 39.0)], false),
                ([(29.0, 22.0), (26.0, 31.0), (23.0, 39.0)], false),
            ],
            Pose::Up(false) => [
                ([(10.0, 20.0), (6.0, 28.0), (3.0, 34.0)], true),
                ([(34.0, 20.0), (38.0, 28.0), (42.0, 33.0)], true),
                ([(5.0, 20.0), (0.0, 28.0), (-4.0, 33.0)], false),
                ([(29.0, 20.0), (33.0, 29.0), (35.0, 36.0)], false),
            ],
            Pose::Up(true) => [
                ([(10.0, 20.0), (12.0, 29.0), (9.0, 36.0)], true),
                ([(34.0, 20.0), (33.0, 29.0), (37.0, 35.0)], true),
                ([(5.0, 20.0), (4.0, 30.0), (0.0, 37.0)], false),
                ([(29.0, 20.0), (27.0, 30.0), (30.0, 38.0)], false),
            ],
            Pose::Stand | Pose::Graze => [
                ([(10.0, 22.0), (10.0, 30.0), (10.0, 37.0)], true),
                ([(34.0, 22.0), (34.0, 30.0), (34.0, 37.0)], true),
                ([(5.0, 22.0), (5.0, 31.0), (5.0, 40.0)], false),
                ([(29.0, 22.0), (29.0, 31.0), (29.0, 40.0)], false),
            ],
        };
        for (q, far) in legs {
            leg(&mut pen, q.map(|p| g(p.0, p.1)), 5.0, if far { SHADE } else { WHITE });
        }
        let mut oval = |x0: f64, y0: f64, x1: f64, y1: f64, c: V3| {
            let (a, b) = (g(x0, y0), g(x1, y1));
            pen.oval(a.0, a.1, b.0, b.1, c);
        };
        oval(-7.0, 23.0, -1.0, 32.0, BLACK);
        let (a, b) = (g(0.0, 4.0), g(39.0, 27.0));
        pen.line(&[g(1.0, 9.0), g(-5.0, 15.0), g(-4.0, 25.0)], 2.2, WHITE);
        pen.round(a.0, a.1, b.0, b.1, 9.0, WHITE);
        let (a, b) = (g(5.0, 23.5), g(34.0, 27.0));
        pen.rect(a.0, a.1, b.0, b.1, SHADE);
        let mut oval = |x0: f64, y0: f64, x1: f64, y1: f64, c: V3| {
            let (a, b) = (g(x0, y0), g(x1, y1));
            pen.oval(a.0, a.1, b.0, b.1, c);
        };
        oval(4.0, 3.5, 17.0, 15.0, BLACK);
        oval(5.5, 5.0, 10.0, 8.0, SHEEN);
        oval(20.0, 12.0, 33.0, 26.0, BLACK);
        oval(26.0, 4.0, 33.0, 9.0, BLACK);
        oval(14.0, 23.0, 24.0, 31.0, PINK);
        oval(16.0, 29.0, 18.4, 32.4, ROSE);
        oval(20.0, 29.0, 22.4, 32.4, ROSE);
        // her head
        let (hx, hy) = match self.pose {
            Pose::Graze => (38.0, 14.0),
            _ => (34.0, -7.0),
        };
        let mut head = Head {
            pen: &mut pen,
            x: hx - MX,
            y: hy - MY,
        };
        head.draw(self.mouth, self.wide, self.pose == Pose::Graze);
        // the bell, under her chin
        let (bx, by) = if self.pose == Pose::Graze {
            (hx - 4.0 - MX, hy + 7.0 - MY)
        } else {
            (hx + 1.0 - MX, hy + 19.0 - MY)
        };
        let sway = self.bell * 3.0;
        pen.line(&[(bx - 4.0, by - 5.0), (bx + sway * 0.4, by)], 2.4, STRAP);
        pen.poly(
            &[
                (bx - 3.0 + sway * 0.4, by - 1.0),
                (bx + 3.0 + sway * 0.4, by - 1.0),
                (bx + 5.2 + sway, by + 7.0),
                (bx - 5.2 + sway, by + 7.0),
            ],
            BRASS[1],
        );
        pen.rect(bx - 2.4 + sway * 0.6, by, bx - 1.0 + sway * 0.8, by + 6.0, BRASS[2]);
        pen.rect(
            bx - 1.0 + sway * 1.6,
            by + 7.0,
            bx + 1.4 + sway * 1.6,
            by + 9.0,
            BRASS[0],
        );
        sh.outline(1, INK);
        out.put(&sh);
    }
}

fn leg(pen: &mut Pen, q: [P2; 3], w: f64, col: V3) {
    pen.line(&q, w, col);
    let f = q[2];
    pen.rect(f.0 - w / 2.0, f.1 - 2.0, f.0 + w / 2.0 + 0.6, f.1 + w * 0.5, HOOF);
}

/// The small cow's head, its upper left corner at `x`, `y`.
struct Head<'a, 'b> {
    pen: &'a mut Pen<'b>,
    x: f64,
    y: f64,
}

impl Head<'_, '_> {
    fn oval(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: V3) {
        self.pen.oval(self.x + x0, self.y + y0, self.x + x1, self.y + y1, c);
    }

    fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: V3) {
        self.pen.rect(self.x + x0, self.y + y0, self.x + x1, self.y + y1, c);
    }

    fn draw(&mut self, mouth: u8, wide: bool, straw: bool) {
        let (x, y) = (self.x, self.y);
        self.oval(-6.0, 2.0, 2.0, 8.0, BLACK);
        self.oval(13.0, 2.0, 21.0, 8.0, SHADE);
        self.pen.line(&[(x + 3.0, y + 1.5), (x + 1.0, y - 4.5)], 2.4, HORN);
        self.pen.line(&[(x + 12.0, y + 1.5), (x + 14.0, y - 4.5)], 2.4, HORN);
        self.pen.round(x, y, x + 15.0, y + 15.0, 5.0, WHITE);
        self.pen.round(x, y + 0.5, x + 6.0, y + 9.0, 3.0, BLACK);
        let chew = if mouth == 1 { 1.6 } else { 0.0 };
        if mouth == 2 {
            self.oval(2.0, 13.0, 14.0, 25.0, PINK);
            self.oval(4.0, 16.0, 12.0, 24.0, MOUTH);
        }
        self.oval(-1.0 + chew, 9.5, 17.0 + chew, 20.0, PINK);
        if mouth == 2 {
            self.oval(4.0, 17.0, 12.0, 24.0, MOUTH);
        } else if mouth == 1 {
            self.rect(4.0 + chew, 17.0, 13.0 + chew, 18.2, ROSE);
        }
        self.rect(4.0 + chew, 13.0, 6.0 + chew, 15.2, ROSE);
        self.rect(10.6 + chew, 13.0, 12.6 + chew, 15.2, ROSE);
        let r = if wide { 3.4 } else { 2.4 };
        for ex in [4.6, 11.2] {
            self.oval(ex - r, 6.4 - r, ex + r, 6.4 + r, [255.0; 3]);
            self.oval(ex - 1.3, 5.3, ex + 1.5, 8.1, INK);
        }
        if straw {
            self.pen.line(&[(x + 14.0, y + 18.0), (x + 20.0, y + 15.0)], 2.0, STRAW);
        }
    }
}

/// How HOLY COW's cow runs: her four legs in turn, and standing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gait {
    Stand,
    /// Stretched, front feet down, bunched, hind feet push.
    Run(u8),
}

/// The cow that comes out of the hatch: the enemy's ball is her belly.
#[derive(Clone, Copy, Debug)]
pub(super) struct Costume {
    /// The ball's middle, and its radius with its ring.
    pub(super) c: P2,
    pub(super) size: f64,
    pub(super) left: bool,
    pub(super) gait: Gait,
    pub(super) bell: f64,
    /// Her mouth open.
    pub(super) moo: bool,
    /// Her eyes small: before she knows what has happened.
    pub(super) calm: bool,
    /// Squashed up and down.
    pub(super) flat: f64,
}

impl Costume {
    fn pen<'a>(&self, sh: &'a mut Sheet) -> Pen<'a> {
        let k = if self.left { -self.size } else { self.size };
        Pen::new(sh, self.c, 0.0, (k / self.flat.max(0.3).sqrt(), self.size * self.flat))
    }

    /// What is behind the ball: legs, tail, body.
    pub(super) fn back(&self, out: &mut Sheet) {
        let mut sh = Sheet::new();
        let mut pen = self.pen(&mut sh);
        type Legs = [([P2; 3], bool); 4];
        let legs: Legs = match self.gait {
            Gait::Stand => [
                ([(-26.0, 16.0), (-26.0, 30.0), (-26.0, 42.0)], true),
                ([(30.0, 16.0), (30.0, 30.0), (30.0, 42.0)], true),
                ([(-36.0, 16.0), (-36.0, 32.0), (-36.0, 46.0)], false),
                ([(20.0, 16.0), (20.0, 32.0), (20.0, 46.0)], false),
            ],
            Gait::Run(0) => [
                ([(-26.0, 14.0), (-44.0, 24.0), (-60.0, 30.0)], true),
                ([(30.0, 14.0), (48.0, 22.0), (64.0, 24.0)], true),
                ([(-34.0, 14.0), (-54.0, 28.0), (-70.0, 38.0)], false),
                ([(22.0, 14.0), (42.0, 28.0), (60.0, 36.0)], false),
            ],
            Gait::Run(1) => [
                ([(-26.0, 16.0), (-20.0, 32.0), (-32.0, 42.0)], true),
                ([(30.0, 16.0), (42.0, 30.0), (44.0, 44.0)], true),
                ([(-34.0, 16.0), (-26.0, 34.0), (-40.0, 46.0)], false),
                ([(22.0, 16.0), (34.0, 32.0), (34.0, 48.0)], false),
            ],
            Gait::Run(2) => [
                ([(-26.0, 16.0), (-8.0, 28.0), (-2.0, 42.0)], true),
                ([(30.0, 16.0), (16.0, 28.0), (6.0, 38.0)], true),
                ([(-34.0, 16.0), (-14.0, 30.0), (-10.0, 46.0)], false),
                ([(22.0, 16.0), (6.0, 30.0), (-4.0, 40.0)], false),
            ],
            Gait::Run(_) => [
                ([(-26.0, 16.0), (-24.0, 32.0), (-14.0, 42.0)], true),
                ([(30.0, 14.0), (44.0, 20.0), (38.0, 34.0)], true),
                ([(-34.0, 16.0), (-34.0, 32.0), (-24.0, 46.0)], false),
                ([(22.0, 14.0), (38.0, 22.0), (30.0, 38.0)], false),
            ],
        };
        for (q, far) in legs {
            leg(&mut pen, q, 9.0, if far { SHADE } else { WHITE });
        }
        let tail: [P2; 3] = if self.gait == Gait::Stand {
            [(-44.0, -12.0), (-55.0, -4.0), (-54.0, 14.0)]
        } else {
            [(-44.0, -14.0), (-56.0, -22.0), (-68.0, -16.0)]
        };
        pen.line(&tail, 4.0, WHITE);
        let e = tail[2];
        pen.oval(e.0 - 8.0, e.1 - 5.0, e.0 + 4.0, e.1 + 7.0, BLACK);
        pen.round(-48.0, -31.0, 46.0, 31.0, 24.0, WHITE);
        pen.slice(-46.0, -26.0, 44.0, 31.0, 0.52, PI - 0.52, SHADE);
        pen.oval(-49.0, -32.0, -22.0, -6.0, BLACK);
        pen.oval(-45.0, -29.0, -36.0, -22.0, SHEEN);
        pen.oval(-46.0, 6.0, -28.0, 28.0, BLACK);
        pen.oval(28.0, 6.0, 47.0, 28.0, BLACK);
        pen.oval(10.0, -34.0, 32.0, -20.0, BLACK);
        pen.oval(-14.0, 24.0, 10.0, 40.0, PINK);
        for q in [-9.0, -1.0, 5.0] {
            pen.rect(q - 1.2, 38.0, q + 1.2, 43.0, ROSE);
        }
        sh.outline(1, INK);
        out.put(&sh);
    }

    /// What is before the ball: her neck, her head, her bell.
    pub(super) fn front(&self, out: &mut Sheet) {
        let mut sh = Sheet::new();
        let mut pen = self.pen(&mut sh);
        let x = 58.0;
        let y = match self.gait {
            Gait::Run(0) => -34.0,
            Gait::Run(2) => -26.0,
            _ => -30.0,
        };
        let p = |a: f64, b: f64| (x + a, y + b);
        pen.poly(&[p(-22.0, 2.0), p(-4.0, 20.0), p(-22.0, 34.0), p(-34.0, 16.0)], WHITE);
        pen.oval(x - 30.0, y - 9.0, x - 12.0, y + 3.0, BLACK);
        pen.oval(x + 12.0, y - 9.0, x + 30.0, y + 3.0, SHADE);
        pen.oval(x + 15.0, y - 6.0, x + 25.0, y + 1.0, PINK);
        for q in [-1.0, 1.0] {
            pen.line(&[p(q * 9.0, -13.0), p(q * 15.0, -20.0), p(q * 13.0, -29.0)], 5.0, HORN);
        }
        pen.round(x - 16.0, y - 17.0, x + 16.0, y + 17.0, 9.0, WHITE);
        pen.round(x - 16.0, y - 16.0, x - 1.0, y + 4.0, 6.0, BLACK);
        if self.moo {
            pen.oval(x - 11.0, y + 14.0, x + 11.0, y + 36.0, PINK);
            pen.oval(x - 7.5, y + 16.0, x + 7.5, y + 33.0, MOUTH);
        }
        pen.oval(x - 18.0, y + 5.0, x + 18.0, y + 25.0, PINK);
        if self.moo {
            pen.oval(x - 7.5, y + 19.0, x + 7.5, y + 33.0, MOUTH);
        }
        pen.oval(x - 10.0, y + 10.0, x - 5.0, y + 16.0, ROSE);
        pen.oval(x + 5.0, y + 10.0, x + 10.0, y + 16.0, ROSE);
        let r = if self.calm { 4.4 } else { 6.4 };
        for q in [-7.0, 7.0] {
            pen.oval(x + q - r - 1.0, y - 7.0 - r, x + q + r + 1.0, y - 5.0 + r, INK);
            pen.oval(x + q - r, y - 6.0 - r, x + q + r, y - 6.0 + r, [255.0; 3]);
            pen.oval(x + q - 1.6, y - 7.6, x + q + 1.8, y - 4.2, INK);
        }
        // the bell
        let (bx, by) = p(-14.0 + self.bell * 5.0, 30.0);
        pen.line(&[p(-26.0, 22.0), (bx, by), p(4.0, 26.0)], 4.0, STRAP);
        pen.poly(
            &[
                (bx - 7.0, by),
                (bx + 7.0, by),
                (bx + 11.0, by + 15.0),
                (bx - 11.0, by + 15.0),
            ],
            BRASS[1],
        );
        pen.line(&[(bx - 5.0, by + 2.0), (bx - 8.0, by + 13.0)], 2.0, BRASS[2]);
        let c = bx + self.bell * 3.0;
        pen.oval(c - 3.0, by + 13.0, c + 3.0, by + 19.0, BRASS[0]);
        sh.outline(1, INK);
        out.put(&sh);
    }

    /// One half of the empty costume (it opens with a zip along the belly): `front` the end with the head.
    pub(super) fn half(out: &mut Sheet, c: P2, size: f64, turn: f64, front: bool, left: bool) {
        let mut sh = Sheet::new();
        let k = if left { -size } else { size };
        let mut pen = Pen::new(&mut sh, c, turn, (k, size));
        const ZIP: V3 = [190.0, 196.0, 214.0];
        const LINING: V3 = [104.0, 150.0, 214.0];
        // cloth: flat, empty, its legs like sleeves
        let dir = if front { 1.0 } else { -1.0 };
        let q = |x: f64, y: f64| (x * dir, y);
        pen.poly(
            &[
                q(-20.0, -22.0),
                q(14.0, -26.0),
                q(24.0, -10.0),
                q(20.0, 16.0),
                q(-20.0, 22.0),
                q(-12.0, 2.0),
            ],
            WHITE,
        );
        pen.poly(
            &[
                q(-20.0, -22.0),
                q(-6.0, -20.0),
                q(-2.0, 2.0),
                q(-8.0, 20.0),
                q(-20.0, 22.0),
                q(-12.0, 2.0),
            ],
            LINING,
        );
        pen.line(&[q(6.0, 16.0), q(2.0, 28.0), q(8.0, 38.0)], 8.0, WHITE);
        pen.line(&[q(17.0, 13.0), q(24.0, 26.0), q(20.0, 36.0)], 8.0, SHADE);
        for f in [q(8.0, 38.0), q(20.0, 36.0)] {
            pen.rect(f.0 - 4.0, f.1 - 1.0, f.0 + 4.0, f.1 + 4.0, HOOF);
        }
        let s = q(8.0, -10.0);
        pen.oval(s.0 - 9.0, s.1 - 8.0, s.0 + 9.0, s.1 + 9.0, BLACK);
        // the zip's teeth
        for i in 0..6 {
            let u = f64::from(i) / 5.0;
            let e = q(-20.0 + 8.0 * (1.0 - (2.0 * u - 1.0).abs()), -22.0 + 44.0 * u);
            pen.rect(e.0 - 2.0, e.1 - 1.6, e.0 + 2.0, e.1 + 1.6, ZIP);
        }
        if front {
            // a hood with the face printed on it, hanging
            let h = (30.0, 2.0);
            pen.oval(h.0 - 13.0, h.1 - 11.0, h.0 + 13.0, h.1 + 15.0, WHITE);
            pen.oval(h.0 - 13.0, h.1 - 10.0, h.0, h.1 + 3.0, BLACK);
            pen.oval(h.0 - 12.0, h.1 + 5.0, h.0 + 12.0, h.1 + 17.0, PINK);
            for e in [-5.0, 5.0] {
                pen.line(
                    &[(h.0 + e - 2.5, h.1 - 2.0), (h.0 + e + 2.5, h.1 + 2.5)],
                    1.8,
                    if e < 0.0 { WHITE } else { INK },
                );
                pen.line(
                    &[(h.0 + e + 2.5, h.1 - 2.0), (h.0 + e - 2.5, h.1 + 2.5)],
                    1.8,
                    if e < 0.0 { WHITE } else { INK },
                );
            }
        } else {
            pen.line(&[q(20.0, -12.0), q(32.0, -6.0), q(34.0, 6.0)], 3.4, WHITE);
            let e = q(34.0, 8.0);
            pen.oval(e.0 - 4.0, e.1 - 4.0, e.0 + 4.0, e.1 + 6.0, BLACK);
        }
        sh.outline(1, INK);
        out.put(&sh);
    }
}
