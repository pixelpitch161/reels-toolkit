//! TENOR SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is the horn that honks, so it is a
//! goose, as in its Boxing: the glass ball itself is the body, a long white neck comes out of its top and two orange
//! feet slap under it. It takes what does not belong to it and hits you with it.
//!
//! - Ordinary, Finders keepers (straight, split): it gets up from its mat, looks over its shoulder, and has a kitchen knife,
//!   with which it cuts the enemy in slices like an onion (two roll on to his mates, and all are in tears, the goose too); or a
//!   bottle off the bar, which it smashes over his head (he stands there with a head of foam and the hiccups); or a bar stool
//!   (its legs fly on, and he looks out through its seat). And once in a while it pulls the target ring off him with its beak
//!   and hits him with that, or flings it over him: it breaks into its quarters, which fly on into his mates, and the last one
//!   it carries home.
//! - LV2, MY KIDS! (3 shots): three goslings waddle over and cuddle up to the enemy. Their mother counts them, sees it,
//!   and charges with her wings up. The goslings take that for a game and charge too.
//! - LV3, DO NOT FEED (2 shots): a slice of toast flops on the enemy's head. A white neck comes in from outside the
//!   picture, then more, then a whole ring of geese, and all stare at it. Nothing moves. Then all of them at once. A
//!   gosling has the last crumb.
//! - LOW, MINE NOW (crash): a goose too big for the page snaps the enemy up, swallows it, and lays it as a golden egg.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, LOW, MID, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, grow, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(finders).hit(Hit { dust: 0.5, ..Hit::FULL }),
    lv2: Act::new(my_kids).marks(tracks).hit(Hit { dust: 0.5, ..Hit::FULL }),
    lv3: Act::new(do_not_feed).marks(crumbs).hit(Hit { dust: 0.5, ..Hit::FULL }),
    low: Act::new(mine_now).marks(trodden).hit(Hit { dust: 0.5, ..Hit::FULL }),
    wears: None,
};

/// Its feathers, and those in the shade; its beak and feet, their dark; the strap round its neck, its eye.
const FEATHER: Col = hex(0xfffdf6);
const SHADE: Col = hex(0xcfcfe0);
const BEAK: Col = hex(0xff9a2e);
const BEAK_LO: Col = hex(0xe06a1c);
const STRAP: Col = hex(0xb0501c);
const EYE: Col = hex(0x1c1420);

// ---- the goose

/// The goose round its ball, seen from its side: how it holds its head, where its feet are, what its wings do. Points
/// are balls from the ball's middle, x the way it looks, y up.
#[derive(Clone, Copy)]
struct Goose {
    /// Where its ball is on the page, and 1 if it looks to the right, -1 to the left.
    at: P,
    dir: f64,
    /// Its skull's middle, and how far its beak points up (radians).
    head: P,
    tilt: f64,
    /// How far forward its neck leaves the ball: 0 straight up, 1 level.
    lean: f64,
    /// How far its beak and its eye are open, and how angry it looks, 0 to 1.
    open: f64,
    eye: f64,
    mean: f64,
    /// How far neck, tail and feet have come out of the ball, 0 to 1.
    out: f64,
    /// Its run: where in a pair of steps it is (turns), and how much of a run it is, 0 to 1.
    step: f64,
    run: f64,
    /// How far its wings are up, 0 to 1.
    wings: f64,
}

/// It stands and looks ahead.
const UP: Goose = Goose {
    at: (0.0, 0.0),
    dir: 1.0,
    head: (0.62, 2.3),
    tilt: 0.0,
    lean: 0.12,
    open: 0.0,
    eye: 1.0,
    mean: 0.0,
    out: 1.0,
    step: 0.0,
    run: 0.0,
    wings: 0.0,
};
/// It runs, its neck level.
const RUN: Goose = Goose {
    head: (2.05, 1.2),
    lean: 0.85,
    mean: 1.0,
    run: 1.0,
    ..UP
};
/// Its neck bent back over the ball, about to strike.
const COCKED: Goose = Goose {
    head: (-0.65, 2.25),
    tilt: 0.95,
    lean: -0.1,
    mean: 1.0,
    ..UP
};
/// It strikes: over, and down.
const STRIKES: Goose = Goose {
    head: (1.75, 2.0),
    tilt: -1.05,
    lean: 0.0,
    mean: 1.0,
    ..UP
};

/// How big its head is, and where its jaws' hinge is on it.
const HEAD: f64 = 1.08;
const HINGE: P = (0.3, -0.04);
/// How far before its skull's middle the tip of its beak is.
const TIP: P = (1.02, -0.06);
/// How high its neck and head are over the page: over its own ball and the others.
const NECK_H: f64 = MID + 0.3;

impl Goose {
    /// From how it stands to how `to` stands, `u` of the way (which way it looks is not in between: `to`'s).
    fn to(&self, to: &Goose, u: f64) -> Goose {
        let l = |a: f64, b: f64| lerp(a, b, u);
        Goose {
            at: along(self.at, to.at, u),
            dir: to.dir,
            head: along(self.head, to.head, u),
            tilt: l(self.tilt, to.tilt),
            lean: l(self.lean, to.lean),
            open: l(self.open, to.open),
            eye: l(self.eye, to.eye),
            mean: l(self.mean, to.mean),
            out: l(self.out, to.out),
            step: l(self.step, to.step),
            run: l(self.run, to.run),
            wings: l(self.wings, to.wings),
        }
    }

    /// Standing at `at`, looking `dir`.
    fn there(self, at: P, dir: f64) -> Goose {
        Goose { at, dir, ..self }
    }

    /// Its own page, `h` over the real one.
    fn place(&self, h: f64) -> Place {
        Place::facing(up(self.at, h), 0.0).scaled(self.dir, 1.0)
    }

    /// The tip of its beak, from its ball.
    fn tip(&self) -> P {
        let (c, n) = (cos(self.tilt), sin(self.tilt));
        (
            self.head.0 + HEAD * (TIP.0 * c - TIP.1 * n),
            self.head.1 + HEAD * (TIP.0 * n + TIP.1 * c),
        )
    }

    /// The same on the page.
    fn mouth(&self) -> P {
        self.place(NECK_H).point(self.tip())
    }

    /// Itself, its ball where its beak's tip is at the page point `p`.
    fn bites(self, p: P) -> Goose {
        let m = self.mouth();
        Goose {
            at: (self.at.0 + p.0 - m.0, self.at.1 + p.1 - m.1),
            ..self
        }
    }

    /// Itself, its head where its beak's tip is at the page point `p`, its ball where it is.
    fn reaches(self, p: P) -> Goose {
        let m = self.mouth();
        let k = 1.0 / grow(NECK_H);
        Goose {
            head: (self.head.0 + (p.0 - m.0) * self.dir * k, self.head.1 - (p.1 - m.1) * k),
            ..self
        }
    }
}

/// A curve from `a` to `d` that leaves toward `b` and comes in from `c`.
fn bend(a: P, b: P, c: P, d: P) -> Vec<P> {
    (0..=14)
        .map(|i| {
            let u = f64::from(i) / 14.0;
            let (p, q, r) = (along(a, b, u), along(b, c, u), along(c, d, u));
            along(along(p, q, u), along(q, r, u), u)
        })
        .collect()
}

/// Its neck from the ball to the skull, for a head at `head` that points `tilt` up; `lean` as in [`Goose`].
fn neck(from: P, head: P, tilt: f64, lean: f64, k: f64) -> Vec<P> {
    let (c, n) = (cos(tilt), sin(tilt));
    let joint = (head.0 + k * (-0.14 * c + 0.2 * n), head.1 + k * (-0.14 * n - 0.2 * c));
    let long = dist(from, joint).max(0.3);
    let up_ = (sin(lean * PI / 2.0), cos(lean * PI / 2.0));
    let back = (-0.5 * c + 0.86 * n, -0.5 * n - 0.86 * c);
    bend(
        from,
        (from.0 + 0.5 * long * up_.0, from.1 + 0.5 * long * up_.1),
        (joint.0 + 0.42 * long * back.0, joint.1 + 0.42 * long * back.1),
        joint,
    )
}

/// A goose's head on `t`, its skull's middle at `c`, its beak `tilt` up and `open`, its `eye` open and `mean`, `k` big.
fn head(t: &mut Tool, c: P, tilt: f64, k: f64, (open, eye, mean): (f64, f64, f64)) {
    jaw(t, c, tilt, k, open);
    skull(t, c, tilt, k, (open, eye, mean));
}

/// The point (`x`, `y`) of a head at `c`, tilted by `tilt` and `k` big, that turns by `a` about the jaws' hinge.
fn on_head(c: P, tilt: f64, k: f64, (x, y): P, a: f64) -> P {
    let (dx, dy) = (x - HINGE.0, y - HINGE.1);
    let (x, y) = (HINGE.0 + dx * cos(a) - dy * sin(a), HINGE.1 + dx * sin(a) + dy * cos(a));
    (
        c.0 + k * (x * cos(tilt) - y * sin(tilt)),
        c.1 + k * (x * sin(tilt) + y * cos(tilt)),
    )
}

/// How far the upper and the lower half of a beak are turned that is `open`.
fn gape(open: f64) -> (f64, f64) {
    (0.38 * open, -0.62 * open)
}

/// The lower half of its beak, and what one sees of its throat.
fn jaw(t: &mut Tool, c: P, tilt: f64, k: f64, open: f64) {
    let (upper, lower) = gape(open);
    if open > 0.25 {
        let throat = [(0.2, 0.1), (0.62, 0.04), (0.62, -0.1), (0.2, -0.16)];
        t.slab(
            &throat.map(|p| on_head(c, tilt, k, p, 0.5 * (upper + lower))),
            hex(0x7c1f2c),
        )
        .flat();
    }
    let jaw = [(0.2, 0.02), (0.96, -0.08), (0.88, -0.2), (0.62, -0.27), (0.2, -0.3)];
    t.slab(&jaw.map(|p| on_head(c, tilt, k, p, lower)), BEAK_LO);
}

/// The rest of its head: the upper half of its beak, its skull, its eye.
fn skull(t: &mut Tool, c: P, tilt: f64, k: f64, (open, eye, mean): (f64, f64, f64)) {
    let at = |x: f64, y: f64, a: f64| on_head(c, tilt, k, (x, y), a);
    let (upper, _) = gape(open);
    let bill = [
        (0.16, 0.3),
        (0.44, 0.25),
        (0.74, 0.12),
        (1.0, 0.04),
        (1.06, -0.05),
        (1.0, -0.13),
        (0.7, -0.1),
        (0.2, -0.1),
    ];
    t.slab(&bill.map(|(x, y)| at(x, y, upper)), BEAK);
    let round: Vec<P> = (0..20)
        .map(|i| {
            let a = f64::from(i) * TAU / 20.0;
            at(-0.02 + 0.47 * cos(a), 0.02 + 0.42 * sin(a), 0.0)
        })
        .collect();
    t.slab(&round, FEATHER);
    // its nostril, its eye, and the brow that says what it thinks of you
    let dot = |x: f64, y: f64, r: f64, w: f64, a: f64| -> Vec<P> {
        (0..12)
            .map(|i| {
                let v = f64::from(i) * TAU / 12.0;
                at(x + r * cos(v), y + r * w * sin(v), a)
            })
            .collect()
    };
    t.slab(&dot(0.62, 0.1, 0.05, 0.7, upper), hex(0x8a3a10)).flat();
    if eye > 0.15 {
        t.slab(&dot(0.12, 0.08, 0.125, 1.15 * eye, 0.0), EYE).flat();
        if eye > 0.6 {
            t.slab(&dot(0.16, 0.14, 0.045, 1.0, 0.0), WHITE).flat();
        }
    } else {
        t.slab(
            &[
                at(-0.04, 0.09, 0.0),
                at(0.28, 0.09, 0.0),
                at(0.28, 0.02, 0.0),
                at(-0.04, 0.02, 0.0),
            ],
            EYE,
        )
        .flat();
    }
    if mean > 0.3 {
        let drop = 0.13 * mean;
        let brow = [(-0.12, 0.34), (0.3, 0.3 - drop), (0.3, 0.19 - drop), (-0.12, 0.25)];
        t.slab(&brow.map(|(x, y)| at(x, y, 0.0)), EYE).flat();
    }
}

/// A webbed foot on `t`, its ankle at `c`, its toes `tilt` up.
fn foot(t: &mut Tool, c: P, tilt: f64, k: f64) {
    let web = [
        (-0.2, 0.06),
        (0.08, 0.17),
        (0.58, 0.03),
        (0.74, -0.09),
        (0.5, -0.09),
        (0.46, -0.21),
        (0.24, -0.13),
        (0.06, -0.24),
        (-0.14, -0.1),
    ];
    let (ct, st) = (cos(tilt), sin(tilt));
    let pts = web.map(|(x, y): P| (c.0 + k * (x * ct - y * st), c.1 + k * (x * st + y * ct)));
    t.slab(&pts, BEAK);
}

/// One wing on `t`, from its shoulder at `c`: `up_` 0 folded along the back to 1 raised high, `k` big.
fn wing(t: &mut Tool, c: P, up_: f64, k: f64, col: Col) {
    const FEATHERS: u32 = 6;
    for i in 0..FEATHERS {
        let u = f64::from(i) / f64::from(FEATHERS - 1);
        // the first one leads, the last one lies along the back
        let a = lerp(PI * 0.99, PI * 0.56, up_) + (1.0 - u) * 0.12 + u * lerp(0.1, 0.82, up_);
        let long = k * lerp(1.25, 2.3, up_) * (1.0 - 0.32 * u);
        let tip = (c.0 + long * cos(a), c.1 + long * sin(a));
        let mid = (c.0 + 0.5 * long * cos(a + 0.1), c.1 + 0.5 * long * sin(a + 0.1));
        t.taper(
            &[c, mid, tip],
            0.24 * k,
            0.15 * k,
            if i % 2 == 0 { col } else { mix(col, SHADE, 0.35) },
        );
    }
    t.oval((c.0 - 0.1 * k, c.1 + 0.16 * k), 0.42 * k, 0.34 * k, col);
}

/// When the balls of a match's first turn land on their mats: it aims under the fight bill.
const LANDED: f64 = -0.15;

/// Whether this is a match's first turn.
fn opening(s: &Strike) -> bool {
    s.t - s.now < 4.5 * s.beat
}

/// Whether its ball is still on its way from the bill to its mat.
fn not_there_yet(s: &Strike) -> bool {
    opening(s) && s.b < LANDED
}

/// Draws the goose, and has its ball (`s.who`) where it is.
fn goose(fx: &mut Fx, s: &Strike, g: &Goose) {
    if not_there_yet(s) {
        return;
    }
    let home = (g.at.0 - s.me.0, g.at.1 - s.me.1);
    let slap = sin(2.0 * TAU * g.step) * g.run;
    fx.pose(
        s.who,
        Pose {
            off: (home.0, home.1 - 0.1 * slap.abs()),
            roll: 7.0 * sin(TAU * g.step) * g.run * g.dir,
            ..Pose::REST
        },
    );
    if g.out < 0.03 {
        return;
    }
    let k = g.out.min(1.12);
    // behind the ball: the far wing, the tail, the feet
    let mut t = Tool::new(g.place(LOW));
    if g.wings > 0.05 {
        wing(&mut t, (0.45, 0.6), 1.3 * g.wings, 1.05, SHADE);
    }
    t.slab(
        &[
            (-0.55, 0.62),
            (-1.2 * k - 0.1, 0.95 * k),
            (-1.62 * k, 0.98 * k),
            (-1.38 * k, 0.66 * k),
            (-1.72 * k, 0.52 * k),
            (-1.4 * k, 0.32 * k),
            (-1.5 * k, 0.12 * k),
            (-0.7, -0.1),
        ],
        FEATHER,
    );
    for i in 0..2 {
        let turned = TAU * (g.step + 0.5 * f64::from(i));
        let side = if i == 0 { 0.42 } else { -0.38 };
        let x = lerp(side, 0.78 * cos(turned), g.run);
        let y = -1.0 - 0.28 * k + 0.5 * sin(turned).max(0.0) * g.run;
        let tilt = lerp(0.0, -0.75 * sin(turned).max(0.0), g.run);
        t.taper(&[(0.55 * x, -0.7), (x, y)], 0.13, 0.11, BEAK_LO);
        foot(&mut t, (x, y - 0.02), tilt, 0.92 * k);
    }
    fx.tool(t);
    // before it: the near wing, the ruff, the neck and the head
    let mut t = Tool::new(g.place(NECK_H));
    let from = (0.22, 0.62);
    let to = along((0.3, 0.75), g.head, g.out);
    let line = neck(from, to, g.tilt, g.lean, HEAD);
    t.taper(&line, 0.33, 0.235, FEATHER);
    // the strap of the horn round its neck
    let strap = [line[4], along(line[4], line[5], 0.5)];
    t.taper(&strap, 0.35, 0.34, STRAP).flat();
    for (x, y, r) in [
        (-0.16, 0.66, 0.2),
        (0.6, 0.6, 0.2),
        (0.03, 0.5, 0.2),
        (0.38, 0.46, 0.21),
    ] {
        t.oval((x, y), r, 0.9 * r, FEATHER);
    }
    if g.wings > 0.05 {
        wing(&mut t, (-0.05, 0.6), g.wings, 1.06, FEATHER);
    }
    head(&mut t, to, g.tilt, HEAD * (0.5 + 0.5 * g.out), (g.open, g.eye, g.mean));
    fx.tool(t);
}

/// It honks: arcs of sound out of its open beak, `u` through them (0 to 1).
fn honk(fx: &mut Fx, g: &Goose, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let m = g.mouth();
    let way = if g.dir > 0.0 { -g.tilt } else { PI + g.tilt };
    // three of them, one behind the other, the outer ones longer
    for i in 0..3 {
        let n = f64::from(i);
        let v = seg(u, 0.1 * n, 0.55 + 0.15 * n);
        if v <= 0.0 || v >= 1.0 {
            continue;
        }
        fx.arc3(
            up(m, NECK_H),
            0.45 + 0.55 * n + 0.3 * eo(v),
            way - 0.5,
            way + 0.5,
            0.17 * (1.0 - 0.5 * v),
            FEATHER,
            (3.0 * (1.0 - v)).min(1.0),
        );
    }
}

/// The dust its feet slap up on its way from `p` to `q`, run through from `t0` to `t1` seconds after the one.
fn slaps(fx: &mut Fx, s: &Strike, (p, q): (P, P), (t0, t1): (f64, f64)) {
    const STEPS: u32 = 5;
    for i in 0..STEPS {
        let u = (f64::from(i) + 0.3) / f64::from(STEPS);
        let age = s.now - lerp(t0, t1, u);
        if (0.0..0.3).contains(&age) {
            let at = along(p, q, u);
            fx.dust((at.0, at.1 + 1.25), 0.62, age / 0.3, s.seed + 50 + u64::from(i));
        }
    }
}

// ---- Finders keepers: what is round you belongs to it

/// How far out the target ring stands on each beat of the aim, from how far it opens, how thick it is, and half an arc
/// of it: the page's own ring, made solid.
const STEPS: [f64; 3] = [2.6, 2.35, 2.1];
const OPENS: f64 = 3.3;
const THICK: f64 = 0.1;
const ARC: f64 = 0.56;
/// How big and how thick it is once it is in the beak.
const HOOP: (f64, f64) = (1.06, 0.17);

/// One quarter of the ring, `n` of four: an arc and its tick, round the ring's middle.
fn quarter(t: &mut Tool, n: u32, r: f64, thick: f64, col: Col) {
    arc(t, (0.0, 0.0), PI / 4.0 + f64::from(n) * PI / 2.0, r, thick, col);
}

/// An arc of the ring round `o`, its middle at the angle `mid`: metal with a light line along it, as the page draws
/// it, and at its end the tick.
fn arc(t: &mut Tool, o: P, mid: f64, r: f64, thick: f64, col: Col) {
    let along_it = |half: f64| -> Vec<P> {
        (0..=8)
            .map(|i| polar(o, mid - half + half * f64::from(i) / 4.0, r))
            .collect()
    };
    let tick = mid - PI / 4.0;
    t.taper(&along_it(ARC), thick, thick, col).metal();
    t.taper(&along_it(ARC - 0.06), 0.22 * thick, 0.22 * thick, mix(col, WHITE, 0.6))
        .flat();
    t.taper(
        &[polar(o, tick, r + 0.2), polar(o, tick, r - 0.42)],
        1.35 * thick,
        0.35 * thick,
        col,
    )
    .metal();
}

/// It flings the ring: its head comes up and forward, its beak lets go.
const FLINGS: Goose = Goose {
    head: (1.25, 2.35),
    tilt: 0.55,
    open: 0.9,
    lean: 0.2,
    mean: 0.6,
    ..UP
};
/// When it lets go of a ring it flings, in beats.
const LETS_GO: f64 = -0.34;

/// Whether it flings the ring over his head this time, as at the fair, in place of hitting him with it: every second time
/// that it is the ring.
fn flings(s: &Strike) -> bool {
    s.nth % 12 == 11
}

/// The turn, one of three: it has a kitchen knife; it has a bottle off the bar; it has a bar stool, or (every second time) it
/// takes the ring the enemy is aimed at with.
fn finders(fx: &mut Fx, s: &Strike) {
    match s.nth % 6 {
        0 | 3 => with_a_knife(fx, s),
        1 | 4 => with_a_bottle(fx, s),
        2 => with_a_stool(fx, s),
        _ => with_his_ring(fx, s),
    }
}

/// Its head low and far forward, as it brings a blade down.
const CHOPS: Goose = Goose {
    head: (1.55, 1.2),
    tilt: -0.3,
    lean: 0.5,
    mean: 1.0,
    ..UP
};

/// How the goose stands with something in its beak that it has no business to have: out of the ball, a look over its
/// shoulder; then upright and in no hurry all the way over to him; there it stands, and looks at him; and strikes.
fn armed(s: &Strike, d: f64, over: &Goose, low: Goose, rests: &Goose) -> Goose {
    if (-3.0..-1.0).contains(&s.b) && !opening(s) {
        let close = (over.at.0 - 0.45 * d, over.at.1);
        let u = eio(s.on(-3.0, -1.35));
        return Goose {
            head: (0.7, 2.5),
            tilt: 0.05,
            mean: 1.0,
            step: 0.42 * dist(rests.at, close) * u,
            run: 0.7 * s.on(-3.0, -2.85) * (1.0 - s.on(-1.5, -1.35)),
            ..UP
        }
        .there(along(rests.at, close, u), d);
    }
    finder(s, d, rests, over, low, rests, s.me)
}

/// The point (`x`, `y`) of a thing it holds, turned by `a` in its beak: a point of its own page.
fn held(g: &Goose, a: f64, (x, y): P) -> P {
    let m = g.tip();
    (m.0 + x * cos(a) - y * sin(a), m.1 + x * sin(a) + y * cos(a))
}

/// A blade, its edge, its grip.
const BLADE: Col = hex(0xf6f9ff);
const EDGE: Col = hex(0xb4c2dc);
const GRIP: Col = hex(0x4a2c24);

/// A kitchen knife in its beak, as long as itself, that points `a` up, `k` of its size.
fn knife(fx: &mut Fx, g: &Goose, a: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let at = |x: f64, y: f64| held(g, a, (k * x, k * y));
    let mut t = Tool::new(g.place(NECK_H - 0.05));
    t.slab(
        &[
            at(0.62, 0.36),
            at(2.3, 0.35),
            at(3.0, 0.22),
            at(3.5, -0.02),
            at(3.78, -0.3),
            at(3.2, -0.44),
            at(2.2, -0.53),
            at(0.62, -0.53),
        ],
        BLADE,
    );
    t.slab(
        &[
            at(0.66, -0.3),
            at(2.2, -0.3),
            at(3.1, -0.22),
            at(3.7, -0.28),
            at(3.2, -0.4),
            at(2.2, -0.49),
            at(0.66, -0.49),
        ],
        EDGE,
    )
    .flat();
    t.taper(&[at(-0.8, 0.02), at(0.5, 0.0)], 0.25 * k, 0.21 * k, GRIP);
    t.slab(&[at(0.42, 0.32), at(0.7, 0.36), at(0.7, -0.53), at(0.42, -0.3)], EDGE);
    for x in [-0.6, 0.28] {
        t.dot(at(x, 0.01), 0.075 * k, BLADE).flat();
    }
    fx.tool(t);
}

/// A slice of him on `t`, round the middle of its page, `r` big: ring in ring, as of an onion, in his colour.
fn slice(t: &mut Tool, r: f64, glass: Col) {
    let (pale, line) = (mix(glass, WHITE, 0.86), mix(glass, WHITE, 0.22));
    t.dot((0.0, 0.0), r, glass);
    t.dot((0.0, 0.0), 0.87 * r, pale).flat();
    for far in [0.70, 0.46, 0.22] {
        t.dot((0.0, 0.0), far * r, line).flat();
        t.dot((0.0, 0.0), (far - 0.09) * r, pale).flat();
    }
}

/// What an onion does to whoever stands by.
const TEAR: Col = hex(0x9be4ff);

/// Tears out of the eye at `p`, to both sides, from the beat `from` to the beat `to`.
fn weeps(fx: &mut Fx, s: &Strike, p: P3, (from, to): (f64, f64), seed: u64) {
    for i in 0..12u32 {
        let on = from + 0.25 * f64::from(i);
        if on >= to {
            break;
        }
        for side in [-1.0, 1.0] {
            let way = -PI / 2.0 + 0.75 * side;
            fx.splash(
                p,
                Some(way),
                s.since(on),
                0.7,
                3,
                5.5,
                TEAR,
                seed + u64::from(2 * i) + u64::from(side > 0.0),
            );
        }
    }
}

/// It has a knife. Chop: and he is in slices like an onion, two of which roll on to his mates and sit on their rims. The goose
/// is in tears, and so are they. Then he pulls himself together.
fn with_a_knife(fx: &mut Fx, s: &Strike) {
    /// When the slices close up again.
    const JOINS: f64 = 1.95;
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let d = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let hit = s.blows.first();
    let c = hit.map_or(s.aim.unwrap_or(polar(touch, way, 1.0)), |b| b.at);
    fx.no_launch();
    let over = CHOPS.there(s.me, d).bites((c.0 - 2.25 * d, c.1 - 0.15));
    let rests = UP.there((s.me.0, s.me.1 - 0.25), d);
    let g = Goose {
        open: 0.1,
        ..armed(s, d, &over, over, &rests)
    };
    if !opening(s) {
        slaps(fx, s, (s.me, over.at), (-2.9 * s.beat, -1.4 * s.beat));
    }
    slaps(fx, s, (over.at, s.me), (1.6 * s.beat, 3.4 * s.beat));
    // the blade: level, up behind it, down; stuck in the bar, and it rings; up again, and home with it
    let lifted = eio(s.on(-1.0, -0.5)) * (1.0 - ei(s.on(-0.38, 0.0)));
    let shows = eo(s.on(0.55, 0.8)) * (1.0 - eio(s.on(1.35, 1.6)));
    let a = 0.08 + 1.75 * lifted - 0.12 * s.on(-0.38, 0.0) * (1.0 - s.on(0.5, 0.7))
        + 1.15 * shows
        + 0.10 * ring(s.age, 6.0, 0.16)
        + 0.04 * sin(TAU * 1.7 * s.b) * g.run;
    let k = if opening(s) { 1.0 } else { pop(s.on(-3.42, -3.2)) } * (1.0 - ei(s.on(3.45, 3.75)));
    if not_there_yet(s) {
        // (the match begins with it: the knife is there already, stuck in the bar)
        let nobody = UP.there(s.me, d).bites((s.me.0, s.me.1 - 2.9));
        knife(fx, &nobody, -PI / 2.0, 1.0);
    } else {
        knife(fx, &g, a, k);
    }
    goose(
        fx,
        s,
        &Goose {
            eye: g.eye * (1.0 - 0.95 * s.on(0.7, 0.8) * (1.0 - s.on(3.0, 3.1))),
            ..g
        },
    );
    // it flashes: when one first sees it, before it strikes, and once more after
    for (i, on) in [-3.05, -1.2, 0.9].into_iter().enumerate() {
        let age = s.since(on);
        if (0.0..0.45).contains(&age) && !not_there_yet(s) {
            let u = age / 0.45;
            let at = g.place(NECK_H).point(held(&g, a, (lerp(1.0, 3.4, eo(u)), 0.1)));
            glint(fx, up(at, NECK_H + 0.4), 1.25 * bump(u), 0.5 * u + i as f64);
        }
    }
    if let Some(u) = Some(s.on(-0.38, 0.0)).filter(|u| *u > 0.0 && s.b < 0.0) {
        let tip = g.place(NECK_H).point(held(&g, a, (3.2, 0.0)));
        fx.streaks(up(tip, NECK_H), PI / 2.0 - 0.5 * d, 2.8 * u, 1.0, WHITE, 0.8 * u);
    }
    let Some(b) = hit.filter(|b| b.landed() && !b.shielded) else {
        return;
    };
    // juice
    let juice = mix(b.glass, WHITE, 0.35);
    fx.splash(up(c, MID), None, b.age, 0.8, 12, 7.0, juice, s.seed + 4);
    let whole = s.b >= JOINS && !b.popped;
    if whole {
        fx.pose(
            b.ball,
            Pose {
                squash: -0.3 * ring(s.since(JOINS), 2.6, 0.5),
                way: 0.0,
                ..Pose::REST
            },
        );
        fx.dust((c.0, c.1 + 0.5), 1.8, seg(s.since(JOINS), 0.0, 0.4), s.seed + 5);
    } else {
        // four slices of him, fanned out
        if b.now >= 0.05 {
            fx.pose(
                b.ball,
                Pose {
                    size: 0.0,
                    ..Pose::REST
                },
            );
            let falls = eo(s.on(0.02, 0.42)) + 0.08 * ring(s.since(0.42), 2.6, 0.3);
            let closes = if b.popped { 0.0 } else { ei(s.on(JOINS - 0.4, JOINS)) };
            let rolls = if b.popped { ei(s.on(0.95, 1.8)) } else { 0.0 };
            for i in 0..4 {
                let n = f64::from(i) - 1.5;
                let far = n * (0.18 + 0.62 * falls) * (1.0 - closes);
                let r = 0.98 * (1.0 - rolls);
                if r < 0.05 {
                    continue;
                }
                let at = (
                    c.0 + d * far + 5.0 * rolls * n.signum() * (0.6 + 0.3 * n.abs()),
                    c.1 + 0.34 * far.abs() * n.signum() + 0.8 * rolls,
                );
                let turned = 0.22 * n * falls + 4.0 * rolls * n.signum();
                let mut t = Tool::new(Place::facing(up(at, LOW + 0.5 + 0.12 * f64::from(i)), turned));
                slice(&mut t, r, b.glass);
                fx.tool(t);
            }
        }
        fx.pose(
            b.ball,
            Pose {
                white: 0.8 * fade(b.now, 0.1),
                ..Pose::REST
            },
        );
    }
    // two of them roll on, and stay on the rim of a mate
    for q in s.shots.iter().filter(|q| q.from_hit) {
        let (p, w) = q.at(1.0);
        let mate = polar(p, w, 1.0);
        let rim = (mate.0 - 0.80, mate.1 - 0.66);
        let k = 1.0 - ei(s.on(2.5, 2.9));
        if k < 0.05 {
            continue;
        }
        let (at, r, turned, h) = if q.age < 0.0 {
            (q.head, 0.95 - 0.3 * q.u, 1.1 * q.len * q.u, MID + 0.9 * bump(q.u))
        } else {
            let u = seg(q.age, 0.0, 0.16);
            (
                along(p, rim, eo(u)),
                0.65,
                1.1 * q.len + 0.25 * ring(q.age, 2.2, 0.4),
                MID + 0.5,
            )
        };
        let mut t = Tool::new(Place::facing(up(at, h), turned));
        slice(&mut t, r * k, b.glass);
        fx.tool(t);
        fx.splash(up(p, MID), Some(w + PI), q.age, 0.6, 6, 5.0, juice, s.seed + 14);
        if q.age > 0.0 {
            weeps(fx, s, up((mate.0, mate.1 - 0.35), MID + 0.5), (1.0, 2.4), s.seed + 90);
        }
    }
    let eye = on_head(g.head, g.tilt, HEAD, (0.12, 0.08), 0.0);
    weeps(
        fx,
        s,
        up(g.place(NECK_H).point(eye), NECK_H + 0.3),
        (0.8, 3.0),
        s.seed + 60,
    );
}

/// A glint at `at`: four thin rays, `r` long, turned by `a`.
fn glint(fx: &mut Fx, at: P3, r: f64, a: f64) {
    if r < 0.05 {
        return;
    }
    let star: Vec<P> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * TAU / 8.0,
                if i % 2 == 0 { r } else { 0.16 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, 0.3 * a));
    t.slab(&star, WHITE);
    fx.tool(t);
}

/// A bottle, the light on it, its label, the stripe on that, its foil, and what is in it.
const BOTTLE: Col = hex(0x23a05a);
const BOTTLE_HI: Col = hex(0xa6f7bd);
const LABEL: Col = hex(0xfff1cf);
const STRIPE: Col = hex(0xe8442e);
const FOIL: Col = hex(0xffc93c);
const FOAM: Col = hex(0xfffaf0);

/// A bottle in its beak, by the neck, that points `a` up, `k` of its size; or only the neck of it, if it is `broken`.
fn bottle(fx: &mut Fx, g: &Goose, a: f64, k: f64, broken: bool) {
    if k < 0.05 {
        return;
    }
    let at = |x: f64, y: f64| held(g, a, (k * x, k * y));
    let mut t = Tool::new(g.place(NECK_H - 0.05));
    if broken {
        t.slab(
            &[
                at(-0.7, 0.24),
                at(0.72, 0.27),
                at(1.1, 0.46),
                at(1.75, 0.62),
                at(1.32, 0.24),
                at(1.62, 0.02),
                at(1.22, -0.16),
                at(1.9, -0.52),
                at(1.1, -0.46),
                at(0.72, -0.27),
                at(-0.7, -0.24),
            ],
            BOTTLE,
        );
    } else {
        t.slab(
            &[
                at(-0.7, 0.24),
                at(0.72, 0.27),
                at(1.1, 0.42),
                at(1.5, 0.76),
                at(1.75, 0.84),
                at(4.0, 0.84),
                at(4.2, 0.7),
                at(4.2, -0.7),
                at(4.0, -0.84),
                at(1.75, -0.84),
                at(1.5, -0.76),
                at(1.1, -0.42),
                at(0.72, -0.27),
                at(-0.7, -0.24),
            ],
            BOTTLE,
        );
        t.slab(&[at(2.05, 0.8), at(3.5, 0.8), at(3.5, -0.8), at(2.05, -0.8)], LABEL)
            .flat();
        t.slab(&[at(2.3, 0.8), at(2.55, 0.8), at(2.55, -0.8), at(2.3, -0.8)], STRIPE)
            .flat();
        t.oval(at(3.02, 0.0), 0.3 * k, 0.42 * k, FOIL).flat();
        t.taper(&[at(1.8, 0.5), at(3.9, 0.5)], 0.1 * k, 0.1 * k, BOTTLE_HI)
            .flat();
    }
    t.taper(&[at(0.0, 0.1), at(0.8, 0.12)], 0.06 * k, 0.06 * k, BOTTLE_HI)
        .flat();
    t.taper(&[at(-0.72, 0.0), at(-0.3, 0.0)], 0.32 * k, 0.32 * k, FOIL);
    fx.tool(t);
}

/// A piece of the bottle on `t`, round the middle of its page: green, a light edge, and on every second one a bit of the label.
fn shard(t: &mut Tool, n: usize) {
    t.slab(
        &[(-0.75, -0.5), (-0.2, 0.62), (0.3, 0.3), (0.82, 0.55), (0.55, -0.45)],
        BOTTLE,
    );
    if n.is_multiple_of(2) {
        t.slab(&[(-0.52, -0.38), (-0.22, 0.24), (0.3, 0.06), (0.36, -0.34)], LABEL)
            .flat();
        t.slab(&[(-0.2, -0.38), (-0.02, 0.17), (0.12, 0.12), (0.02, -0.38)], STRIPE)
            .flat();
    } else {
        t.taper(&[(-0.5, -0.3), (-0.2, 0.34)], 0.08, 0.05, BOTTLE_HI).flat();
    }
}

/// Something it swings over his head: the goose, how it stands after the blow, which way it looks, where he is; how the thing
/// points in its beak, how much of it is there, and how far down it has come.
struct Swing {
    g: Goose,
    low: Goose,
    d: f64,
    c: P,
    a: f64,
    k: f64,
    down: f64,
}

/// How what it swings points as it hits him.
const SWUNG: f64 = -0.52;

/// It comes over with something in its beak that hits `long` before that, holds it up behind it, and brings it down on him.
fn swings(fx: &mut Fx, s: &Strike, long: f64) -> Option<Swing> {
    let (touch, way) = s.shots.first()?.at(1.0);
    let d = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let c = (s.blows.first()).map_or(s.aim.unwrap_or(polar(touch, way, 1.0)), |b| b.at);
    fx.no_launch();
    let grip = (c.0 - d * (0.15 + long * cos(SWUNG)), c.1 - 1.45 + long * sin(SWUNG));
    let over = STRIKES.there(s.me, d).bites(grip);
    let low = Goose {
        head: (2.0, 1.6),
        tilt: -0.5,
        ..STRIKES
    }
    .there(over.at, d);
    let rests = UP.there((s.me.0, s.me.1 - 0.25), d);
    let g = armed(s, d, &over, low, &rests);
    let g = if s.b < 0.6 { Goose { open: 0.1, ..g } } else { g };
    if !opening(s) {
        slaps(fx, s, (s.me, over.at), (-2.9 * s.beat, -1.4 * s.beat));
    }
    slaps(fx, s, (over.at, s.me), (1.6 * s.beat, 3.4 * s.beat));
    let lifted = eio(s.on(-1.0, -0.5)) * (1.0 - ei(s.on(-0.4, 0.0)));
    let down = s.on(-0.4, 0.0);
    Some(Swing {
        g,
        low,
        d,
        c,
        a: lerp(0.25, SWUNG, ei(down)) + 1.75 * lifted + 0.05 * sin(TAU * 1.7 * s.b) * g.run,
        k: if opening(s) { 1.0 } else { pop(s.on(-3.42, -3.2)) },
        down,
    })
}

/// What is left in its beak after the blow falls out of it as it honks: where that is now, held by a goose that nobody draws,
/// and how it points, and how much of it is still there. `low` is the goose after the blow; it opens its beak on `drops`.
fn falls_out(s: &Strike, low: &Goose, drops: f64) -> (Goose, f64, f64) {
    let u = seg(s.b, drops, drops + 0.45);
    let from = low.mouth();
    let lies = (from.0 + 0.7 * low.dir, low.at.1 + 1.3);
    let hop = 0.5 * bump(seg(s.b, drops + 0.45, drops + 0.75));
    let at = (lerp(from.0, lies.0, u), lerp(from.1, lies.1, u * u) - hop);
    let nobody = Goose {
        head: (0.0, 0.0),
        tilt: 0.0,
        ..UP
    }
    .there(at, low.dir)
    .bites(at);
    (nobody, SWUNG + 5.6 * eo(u), 1.0 - ei(s.on(2.9, 3.3)))
}

/// What has broken on him flies on into his mates, and falls down beside them: `piece` draws the `n`th.
fn pieces_fly(fx: &mut Fx, s: &Strike, piece: impl Fn(&mut Tool, usize)) {
    for (n, q) in s.shots.iter().filter(|q| q.from_hit).enumerate() {
        let seed = s.seed + 20 + n as u64;
        let spin = (9.0 + 5.0 * rnd(seed, 1)) * if n % 2 == 0 { 1.0 } else { -1.0 };
        let (at, h, turned, k) = if q.age < 0.0 {
            (q.head, MID + 0.8 * bump(q.u), spin * s.age, 1.0)
        } else {
            let (p, w) = q.at(1.0);
            let u = seg(q.age, 0.0, 0.5);
            (
                off(p, w, -0.4 - 1.3 * eo(u), rnd2(seed, 3) * 1.2 * u),
                MID * (1.0 - u) + LOW * u + 1.4 * bump(u),
                spin * 0.4 * (0.6 + u),
                1.0 - s.on(2.4, 2.9),
            )
        };
        if k > 0.03 {
            let mut t = Tool::new(Place::facing(up(at, h), turned).scaled(k, k));
            piece(&mut t, n);
            fx.tool(t);
        }
    }
}

/// A bar stool's wood, the light on it, its blue cushion, the light on that, and what is in it.
const TIMBER: Col = hex(0xdca25c);
const TIMBER_HI: Col = hex(0xffe0ac);
const CUSHION: Col = hex(0x2c8fe6);
const CUSHION_HI: Col = hex(0xa8dcff);
const WOOL: Col = hex(0xfffaf0);

/// A bar stool in its beak, by the middle one of its legs, its seat away from it, that points `a` up, `k` of its size; or only
/// that leg, if it is `broken`.
fn stool(fx: &mut Fx, g: &Goose, a: f64, k: f64, broken: bool) {
    if k < 0.05 {
        return;
    }
    let at = |x: f64, y: f64| held(g, a, (k * x, k * y));
    let mut t = Tool::new(g.place(NECK_H - 0.05));
    if broken {
        t.taper(&[at(-0.5, 0.0), at(1.5, 0.0)], 0.17 * k, 0.21 * k, TIMBER);
        t.slab(
            &[
                at(1.35, 0.26),
                at(2.05, 0.12),
                at(1.62, 0.0),
                at(2.2, -0.16),
                at(1.35, -0.26),
            ],
            TIMBER_HI,
        );
        fx.tool(t);
        return;
    }
    // its legs and the rungs between them
    for y in [-1.0, 1.0] {
        t.taper(&[at(-0.35, 1.32 * y), at(2.3, 0.92 * y)], 0.17 * k, 0.17 * k, TIMBER);
    }
    t.taper(&[at(0.75, -1.12), at(0.75, 1.12)], 0.12 * k, 0.12 * k, TIMBER_HI);
    t.taper(&[at(-0.5, 0.0), at(2.3, 0.0)], 0.18 * k, 0.18 * k, TIMBER);
    // its seat: a board and a fat cushion with buttons
    t.slab(&[at(2.1, 1.35), at(2.45, 1.4), at(2.45, -1.4), at(2.1, -1.35)], TIMBER);
    t.slab(
        &[
            at(2.42, 1.42),
            at(2.78, 1.5),
            at(3.06, 1.2),
            at(3.15, 0.0),
            at(3.06, -1.2),
            at(2.78, -1.5),
            at(2.42, -1.42),
        ],
        CUSHION,
    );
    t.taper(
        &[at(2.86, 1.05), at(2.94, 0.0), at(2.86, -1.05)],
        0.07 * k,
        0.07 * k,
        CUSHION_HI,
    )
    .flat();
    for y in [-0.9, -0.3, 0.3, 0.9] {
        t.dot(at(2.56, y), 0.08 * k, FOIL).flat();
    }
    fx.tool(t);
}

/// It has a bar stool, and smashes that over his head: its legs fly on into his mates, and he looks out through its seat, which
/// goes round and round on him.
fn with_a_stool(fx: &mut Fx, s: &Strike) {
    /// When it opens its beak, and drops the leg it has left; and when the seat falls off him.
    const DROPS: f64 = 0.7;
    const OFF: f64 = 2.75;
    let hit = s.blows.first();
    let Some(Swing {
        g,
        low,
        d,
        c,
        a,
        k,
        down,
    }) = swings(fx, s, 2.6)
    else {
        return;
    };
    if s.b < DROPS && !not_there_yet(s) {
        stool(fx, &g, a, k, s.b >= 0.0 && s.age > 0.0);
    }
    goose(fx, s, &g);
    honk(fx, &g, s.on(DROPS, 1.45));
    if s.b >= DROPS {
        let (nobody, a, k) = falls_out(s, &low, DROPS);
        stool(fx, &nobody, a, 0.92 * k, true);
    }
    if down > 0.0 && s.b < 0.0 {
        let m = g.place(NECK_H).point(held(&g, a, (2.8, 0.0)));
        fx.streaks(up(m, NECK_H), PI / 2.0 - 0.7 * d, 3.0 * down, 1.5, WHITE, 0.8 * down);
    }
    let Some(b) = hit.filter(|b| b.landed()) else {
        return;
    };
    // splinters, and the wool out of the cushion
    let top = (c.0 - 0.2 * d, c.1 - 0.9);
    fx.chips(up(top, MID + 0.6), None, b.age, 1.1, 14, 9.0, TIMBER, s.seed + 1);
    fx.chips(up(top, MID + 0.6), None, b.age, 0.9, 8, 7.0, TIMBER_HI, s.seed + 2);
    for i in 0..7u64 {
        let a = TAU * (i as f64 + 0.6 * rnd(s.seed, 40 + i)) / 7.0;
        let u = seg(b.age, 0.0, 0.7 + 0.25 * rnd(s.seed, 50 + i));
        let p = polar(top, a, 0.6 + 2.6 * eo(u));
        fx.puff(up((p.0, p.1 - 0.5 * u), MID + 0.8), 0.55, WOOL, u, s.seed + 60 + i);
    }
    pieces_fly(fx, s, |t, n| {
        t.taper(&[(-1.05, 0.0), (0.85, 0.0)], 0.16, 0.2, TIMBER);
        t.slab(
            &[(0.7, 0.24), (1.35, 0.1), (0.98, -0.02), (1.45, -0.14), (0.7, -0.24)],
            TIMBER_HI,
        );
        if n.is_multiple_of(2) {
            t.taper(&[(-0.2, -0.5), (-0.15, 0.55)], 0.11, 0.11, TIMBER_HI);
        }
    });
    // he shakes his head, and the seat goes round him like a hoop
    let worn = !b.popped && !b.shielded;
    let sways = s.on(0.4, 0.8) * (1.0 - s.on(OFF - 0.2, OFF));
    let turns = TAU * 1.0 * s.b;
    let by = (0.20 * cos(turns) * sways, 0.10 * sin(turns) * sways);
    let sits = eo(seg(b.age, 0.0, 0.08));
    let lies = ei(s.on(OFF, OFF + 0.25));
    let gone = 1.0 - ei(s.on(3.3, 3.7));
    if worn {
        fx.pose(
            b.ball,
            Pose {
                off: by,
                squash: -0.30 * fade(b.now, 0.12) - 0.12 * ring(s.since(OFF + 0.25), 2.6, 0.3),
                way: PI / 2.0,
                roll: 12.0 * sin(turns) * sways,
                white: 0.7 * fade(b.now, 0.12),
                ..Pose::REST
            },
        );
        for i in 0..3u32 {
            let a = TAU * (f64::from(i) / 3.0 + 0.8 * s.b);
            let q = (c.0 + by.0 + 1.15 * cos(a), c.1 - 1.35 + 0.36 * sin(a));
            if sways > 0.3 {
                fx.star(
                    up(q, NECK_H + 0.3),
                    0.32 * sways,
                    FOIL,
                    0.05,
                    s.seed + 30 + u64::from(i),
                );
            }
        }
    }
    let ends = if worn { 0.95 } else { 0.55 };
    let y = lerp(-1.1, lerp(0.22, ends, lies), sits);
    let tilt = 0.20 * sin(turns + 0.8) * sways + 0.07 * d;
    let round = (1.52 * gone, 0.56 * gone);
    if gone > 0.05 && b.age > 0.0 {
        let arc = |from: f64| -> Vec<P> {
            (0..=16)
                .map(|i| from + PI * f64::from(i) / 16.0)
                .map(|a| (round.0 * cos(a), round.1 * sin(a)))
                .collect()
        };
        let middle = (c.0 - 0.5 * by.0, c.1 + y - 0.5 * by.1);
        for (h, from) in [(LOW, 0.0), (if lies > 0.5 { LOW + 0.1 } else { MID + 0.45 }, PI)] {
            let mut t = Tool::new(Place::facing(up(middle, h), tilt));
            t.taper(&arc(from), 0.30 * gone, 0.30 * gone, CUSHION);
            t.taper(&arc(from), 0.07 * gone, 0.07 * gone, CUSHION_HI).flat();
            fx.tool(t);
        }
    }
}

/// It has a bottle off the bar, a full one, and smashes it over his head. The pieces fly on into his mates; he stands there
/// with a head of foam and the hiccups.
fn with_a_bottle(fx: &mut Fx, s: &Strike) {
    /// When it opens its beak, and drops what it has left; and when he hiccups.
    const DROPS: f64 = 0.7;
    const HICCUPS: [f64; 3] = [1.25, 2.0, 2.75];
    let hit = s.blows.first();
    let Some(Swing {
        g,
        low,
        d,
        c,
        a,
        k,
        down,
    }) = swings(fx, s, 2.75)
    else {
        return;
    };
    let broke = s.b >= 0.0 && s.age > 0.0;
    if s.b < DROPS && !not_there_yet(s) {
        bottle(fx, &g, a, k, broke);
    }
    goose(fx, s, &g);
    honk(fx, &g, s.on(DROPS, 1.45));
    if s.b >= DROPS {
        // what is left of it falls out of its beak
        let (nobody, a, k) = falls_out(s, &low, DROPS);
        bottle(fx, &nobody, a, 0.92 * k, true);
    }
    if down > 0.0 && s.b < 0.0 {
        let m = g.place(NECK_H).point(held(&g, a, (3.4, 0.0)));
        fx.streaks(up(m, NECK_H), PI / 2.0 - 0.7 * d, 3.0 * down, 1.2, WHITE, 0.8 * down);
    }
    let Some(b) = hit.filter(|b| b.landed()) else {
        return;
    };
    // glass and foam, all over
    let top = (c.0 - 0.2 * d, c.1 - 0.9);
    fx.chips(up(top, MID + 0.6), None, b.age, 1.1, 16, 9.0, BOTTLE, s.seed + 1);
    fx.chips(up(top, MID + 0.6), None, b.age, 0.9, 7, 7.0, BOTTLE_HI, s.seed + 2);
    fx.crown(up(c, LOW), 3.1, seg(b.age, 0.0, 0.62), FOAM, s.seed + 3);
    fx.splash(up(top, MID + 0.6), None, b.age, 0.9, 16, 7.5, FOAM, s.seed + 5);
    pieces_fly(fx, s, shard);
    if b.popped || b.shielded {
        // nobody under it: the foam lies there, and one bubble comes out of it
        let u = seg(s.b, 0.7, 1.7);
        bubble(fx, (c.0, c.1 - 2.6 * u), 0.55 * pop(seg(u, 0.0, 0.3)), u);
        return;
    }
    // he sways, and hiccups
    let sways = s.on(0.4, 0.9) * (1.0 - s.on(2.9, 3.4));
    let hic: f64 = HICCUPS.iter().map(|on| bump(seg(s.b, *on, on + 0.22))).sum();
    let by = (0.16 * sin(TAU * 0.55 * s.b) * sways, -0.42 * hic);
    let head = 1.0 - eo(seg(b.now, 0.0, 0.06));
    let turned = 15.0 * sin(TAU * 0.55 * s.b) * sways;
    fx.pose(
        b.ball,
        Pose {
            off: by,
            squash: -0.30 * fade(b.now, 0.12) * (1.0 - head) + 0.10 * hic,
            way: PI / 2.0,
            roll: turned,
            white: 0.7 * fade(b.now, 0.12),
            ..Pose::REST
        },
    );
    let c = (c.0 + by.0, c.1 + by.1);
    let k = pop(seg(s.b, 0.12, 0.45)) * (1.0 - ei(s.on(2.9, 3.5)));
    if k > 0.05 {
        let mut t = Tool::new(Place::facing(up(c, MID + 0.45), 0.6 * turned.to_radians()));
        let runs = eo(s.on(0.3, 2.4));
        for (x, y, long) in [(-0.62, 0.42, 0.62), (-0.12, 0.5, 0.36), (0.42, 0.46, 0.86)] {
            t.taper(&[(x, y), (x, y - long * runs * k)], 0.19 * k, 0.15 * k, FOAM);
        }
        for (x, y, r) in [
            (-0.72, 0.56, 0.34),
            (0.72, 0.56, 0.33),
            (-0.32, 0.82, 0.44),
            (0.34, 0.84, 0.42),
            (0.02, 1.12, 0.36),
        ] {
            t.dot((x, y), r * k, FOAM);
        }
        for (x, y, r) in [(-0.36, 0.72, 0.30), (0.32, 0.72, 0.28), (0.0, 0.62, 0.3)] {
            t.dot((x, y), r * k, FOAM).flat();
        }
        fx.tool(t);
    }
    for on in HICCUPS {
        let u = seg(s.b, on + 0.06, on + 0.75);
        bubble(
            fx,
            (c.0 + 0.5 * d + 0.35 * sin(6.0 * u), c.1 - 1.2 - 2.0 * eo(u)),
            0.42 * pop(seg(u, 0.0, 0.3)),
            u,
        );
    }
}

/// A soap bubble at `p`, `r` big, `u` through its life: at the end it bursts.
fn bubble(fx: &mut Fx, p: P, r: f64, u: f64) {
    if u <= 0.0 || u >= 1.0 || r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(p, NECK_H + 0.4), 0.0));
    if u < 0.86 {
        t.dot((0.0, 0.0), r, hex(0xd9f4ff)).glass(0.55);
        t.dot((-0.3 * r, 0.32 * r), 0.24 * r, WHITE).flat();
    } else {
        for i in 0..6 {
            let a = TAU * f64::from(i) / 6.0;
            let from = polar((0.0, 0.0), a, r * (0.9 + 2.0 * (u - 0.86)));
            let to = polar((0.0, 0.0), a, r * (1.3 + 4.0 * (u - 0.86)));
            t.taper(&[from, to], 0.06, 0.04, WHITE);
        }
    }
    fx.tool(t);
}

/// It takes the ring that he is aimed at with, and hits him with it, or flings it over him.
fn with_his_ring(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let d = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    fx.no_ring();
    fx.no_launch();
    let red = s.col;
    // where its beak takes hold of the ring, and where the ring is as it hits
    let grip = polar(c, way + PI, STEPS[2]);
    let hits = polar(touch, way + PI, HOOP.0 + 0.1);
    let near = Goose {
        tilt: -0.1,
        head: (1.95, 0.75),
        ..RUN
    }
    .there(s.me, d)
    .bites(grip);
    let over = STRIKES.there(s.me, d).bites((hits.0, hits.1 - HOOP.0));
    let over = if flings(s) { FLINGS.there(over.at, d) } else { over };
    let rests = UP.there((s.me.0, s.me.1 - 0.25), d);
    let low = if flings(s) {
        over
    } else {
        Goose {
            head: (2.0, 1.5),
            tilt: -0.5,
            ..STRIKES
        }
        .there(over.at, d)
    };
    let g = finder(s, d, &near, &over, low, &rests, grip);
    if !opening(s) {
        slaps(fx, s, (s.me, near.at), (-3.0 * s.beat, -2.1 * s.beat));
    }
    slaps(fx, s, (over.at, s.me), (1.6 * s.beat, 3.4 * s.beat));
    // the ring round the enemy, until it is taken off him
    if s.b < -1.5 || not_there_yet(s) {
        let beat = (s.b + 4.0).floor().clamp(0.0, 2.0) as usize;
        let from = if beat == 0 { OPENS } else { STEPS[beat - 1] };
        let since = s.b + 4.0 - beat as f64;
        let mut r = lerp(from, STEPS[beat], eo(since * s.beat / 0.07));
        let tug = if s.b > -2.0 { 0.2 * eo(s.on(-2.0, -1.5)) } else { 0.0 };
        r -= 0.5 * tug;
        let shaken = if tug > 0.0 { 0.03 * sin(s.t * 90.0) } else { 0.0 };
        let at = polar(c, way + PI, tug);
        let mut t = Tool::new(Place::facing(up(at, MID + 0.1), shaken));
        for n in 0..4 {
            quarter(&mut t, n, r, THICK, red);
        }
        fx.tool(t);
    } else if flings(s) && s.b > LETS_GO && (s.b < 0.0 || s.age <= 0.0) {
        flung(fx, s, polar(over.mouth(), PI / 2.0, HOOP.0), c, red);
    } else if s.b < 0.0 || s.age <= 0.0 {
        hoop(fx, s, &g, c, hits, red);
    } else {
        broken(fx, s, &g, shot, if flings(s) { c } else { hits }, way, red);
    }
    goose(fx, s, &g);
    honk(fx, &g, s.on(0.7, 1.45));
}

/// The ring in its beak: off the enemy, up, back over its own ball, and down on him.
fn hoop(fx: &mut Fx, s: &Strike, g: &Goose, c: P, hits: P, col: Col) {
    let m = g.mouth();
    let off_ = eo(s.on(-1.5, -1.12));
    let (r, thick) = (lerp(STEPS[2] - 0.1, HOOP.0, off_), lerp(THICK, HOOP.1, off_));
    // it hangs from the beak and swings behind it
    let back = eio(s.on(-1.0, -0.42)) * (1.0 - ei(s.on(-0.42, 0.0)));
    let hang = PI / 2.0 + g.dir * (0.35 * sin(TAU * s.on(-1.4, -0.9)) + 1.5 * back);
    let held = polar(m, hang, r);
    let at = if off_ < 1.0 { along(c, held, off_) } else { held };
    let at = if s.b >= -0.02 { hits } else { at };
    let flat = 1.0 - 0.75 * bump(off_);
    let mut t = Tool::new(Place::facing(up(at, NECK_H), 0.5 * off_ * g.dir + 0.8 * back).scaled(1.0, flat));
    for n in 0..4 {
        quarter(&mut t, n, r, thick, col);
    }
    fx.tool(t);
    if s.b > -0.42 {
        let u = s.on(-0.42, 0.0);
        fx.streaks(
            up(at, NECK_H),
            angle((0.0, 0.0), (0.7 * g.dir, 1.0)),
            2.6 * u,
            0.9,
            WHITE,
            0.8 * u,
        );
    }
}

/// The ring as it flies from its beak at `from` over the head of the enemy at `c`, and sits round him.
fn flung(fx: &mut Fx, s: &Strike, from: P, c: P, col: Col) {
    let u = s.on(LETS_GO, -0.02);
    let p = along(from, c, u);
    let at = (p.0, p.1 - 2.4 * bump(u));
    // it turns over once on its way, and comes down flat
    let flat = lerp(1.0, 0.62, u) * (0.25 + 0.75 * cos(PI * u).abs());
    // its far half goes behind him, the near one before him
    for (h, half) in [(if u < 0.75 { NECK_H } else { LOW }, [0, 1]), (NECK_H, [2, 3])] {
        let mut t = Tool::new(Place::facing(up(at, h), 0.0).scaled(1.0, flat));
        for n in half {
            quarter(&mut t, n, 1.12 * HOOP.0, HOOP.1, col);
        }
        fx.tool(t);
    }
}

/// The ring in its four quarters: one goes home in the beak, the others fly on into whoever is near, or fall.
fn broken(fx: &mut Fx, s: &Strike, g: &Goose, shot: &Shot, hits: P, way: f64, col: Col) {
    let mut next = s.shots.iter().filter(|q| q.from_hit);
    let kept = !flings(s);
    for n in 0..if kept { 3u32 } else { 4 } {
        let seed = s.seed + u64::from(n);
        let spin = (8.0 + 6.0 * rnd(seed, 1)) * if n % 2 == 0 { 1.0 } else { -1.0 };
        let (at, h, turned, a) = match next.next() {
            Some(q) if q.age < 0.0 => (q.head, MID + 0.8 * bump(q.u), spin * 2.4 * s.age, 1.0),
            Some(q) => {
                let (p, w) = q.at(1.0);
                let u = seg(q.age, 0.0, 0.5);
                let at = off(p, w, -0.4 - 1.3 * eo(u), rnd2(seed, 3) * 1.2 * u);
                (at, MID + 1.4 * bump(u), spin * (0.6 + u), 1.0 - s.on(2.4, 2.9))
            }
            None => {
                let u = seg(s.age, 0.0, 0.55);
                let an = way + PI + (f64::from(n) - 1.0) * 1.15 + 0.3 * rnd2(seed, 5);
                let at = polar(hits, an, 0.5 + 2.1 * eo(u));
                (at, LOW + 2.4 * bump(u), spin * eo(u), 1.0 - s.on(2.4, 2.9))
            }
        };
        if a > 0.03 {
            let mut t = Tool::new(Place::facing(up(at, h), turned).scaled(a, a));
            piece(&mut t, col);
            fx.tool(t);
        }
    }
    // the last one it keeps, if it still has it
    if kept && g.out > 0.2 && shot.age >= 0.0 {
        let m = g.mouth();
        let way = if g.dir > 0.0 { -g.tilt } else { PI + g.tilt };
        let mut t = Tool::new(Place::along(up(polar(m, way, 0.1), NECK_H), way + 0.5 * PI));
        piece(&mut t, col);
        if s.b < 3.75 {
            fx.tool(t);
        }
    }
}

/// A quarter of the ring by itself, round its own middle.
fn piece(t: &mut Tool, col: Col) {
    arc(t, (-HOOP.0, 0.0), 0.0, 1.1 * HOOP.0, HOOP.1, col);
}

/// How the goose stands through Finders keepers: `near` at the ring, `over` as it strikes, `low` just after, `rests` on its
/// own mat.
fn finder(s: &Strike, d: f64, near: &Goose, over: &Goose, low: Goose, rests: &Goose, grip: P) -> Goose {
    let runs = |from: P, to: P, u: f64, dir: f64| Goose {
        step: 0.42 * dist(from, to) * u,
        ..RUN.there(along(from, to, u), dir)
    };
    if opening(s) && s.b < 0.0 {
        // (no time to sneak up: it is simply there)
        return COCKED.there(s.me, d).to(over, ei(s.on(LANDED, -0.01)));
    }
    if s.b < -3.0 {
        // out of the ball, a look over its shoulder, and up on its feet
        let out = pop(s.on(-4.0, -3.7));
        let looks = s.b > -3.68 && s.b < -3.38;
        let stands = eo(s.on(-3.4, -3.1));
        return Goose {
            out,
            at: along(s.me, rests.at, stands),
            head: (0.62 - 0.1 * stands, 2.3 + 0.25 * stands),
            mean: s.on(-3.35, -3.15),
            ..UP
        }
        .there(along(s.me, rests.at, stands), if looks { -d } else { d });
    }
    if s.b < -2.0 {
        let u = eio(s.on(-3.0, -2.08));
        let g = rests.to(&runs(rests.at, near.at, u, d), eo(s.on(-3.0, -2.8)));
        let g = Goose {
            at: along(rests.at, near.at, u),
            ..g
        };
        let snap = s.on(-2.25, -2.0);
        return Goose {
            open: bump(snap),
            run: 1.0 - snap,
            ..g.to(near, eo(snap))
        };
    }
    if s.b < -1.5 {
        // it pulls, its heels in the paper
        let tug = eo(s.on(-2.0, -1.55));
        let at = (near.at.0 - 0.7 * d * tug, near.at.1 + 0.03 * sin(s.t * 80.0));
        let g = Goose {
            at,
            mean: 1.0,
            eye: 1.0 - 0.6 * tug,
            run: 0.0,
            ..*near
        };
        return g.reaches((grip.0 - 0.2 * d * tug, grip.1));
    }
    let back = (near.at.0 - 0.7 * d, near.at.1);
    let close = (over.at.0 - 0.45 * d, over.at.1);
    let tall = Goose {
        head: (0.7, 2.5),
        tilt: 0.05,
        mean: 0.0,
        ..UP
    };
    if s.b < -1.0 {
        // it has it; and up to him it goes
        let u = eio(s.on(-1.42, -1.0));
        let g = near.there(back, d).to(&tall.there(back, d), pop(s.on(-1.5, -1.2)));
        return Goose {
            at: along(back, close, u),
            step: 1.5 * u,
            run: 0.8 * bump(u).sqrt(),
            ..g
        };
    }
    if s.b < -0.42 {
        return tall.there(close, d).to(&COCKED.there(close, d), eio(s.on(-1.0, -0.5)));
    }
    if s.b < 0.0 || s.age <= 0.0 {
        let ends = if flings(s) { LETS_GO + 0.1 } else { 0.0 };
        return COCKED.there(close, d).to(over, ei(s.on(-0.42, ends)));
    }
    let proud = Goose {
        head: (0.95, 2.35),
        tilt: 0.3,
        open: 1.0,
        mean: 0.6,
        ..UP
    }
    .there(over.at, d);
    if s.b < 0.6 {
        return over.to(&low, eo(s.on(0.0, 0.45)));
    }
    if s.b < 1.5 {
        let g = low.to(&proud, eo(s.on(0.55, 0.8)));
        return Goose {
            open: eo(s.on(0.6, 0.75)) * (1.0 - s.on(1.35, 1.5)),
            ..g
        };
    }
    if s.b < 3.45 {
        let u = eio(s.on(1.55, 3.4));
        let g = proud
            .there(over.at, -d)
            .to(&runs(over.at, rests.at, u, -d), eo(s.on(1.5, 1.75)));
        return Goose {
            at: along(over.at, rests.at, u),
            open: 0.0,
            ..g
        };
    }
    let sits = eio(s.on(3.45, 3.75));
    Goose {
        out: 1.0 - ei(s.on(3.7, 4.0)),
        ..RUN
            .there(rests.at, d)
            .to(&UP.there(along(rests.at, s.me, sits), d), sits)
    }
}

// ---- MY KIDS!: they only wanted to say hello

/// A gosling's down, its folded wing, and the pink of the hearts.
const DOWN: Col = hex(0xffd93b);
const DOWN_LO: Col = hex(0xf0ac1c);
const HEART: Col = hex(0xff6f96);
/// How big a gosling is: about a ball and a half high.
const SMALL: f64 = 0.98;

/// A gosling, seen from its side.
#[derive(Clone, Copy)]
struct Chick {
    /// Where its feet are on the page, how high over it, and which way it looks (1 right, -1 left).
    at: P,
    h: f64,
    dir: f64,
    /// Its waddle: turns of its feet, and how much of a walk it is, 0 to 1.
    step: f64,
    run: f64,
    /// How far its stubs of wings are out, how far it is tipped forward (radians), how far its eye is open.
    wings: f64,
    tip: f64,
    eye: f64,
}

/// Draws a gosling, `k` big.
fn gosling(fx: &mut Fx, c: &Chick, k: f64) {
    if k < 0.05 {
        return;
    }
    let sway = 0.16 * sin(TAU * c.step) * c.run;
    let mut t = Tool::new(Place::facing(up(c.at, c.h), (c.tip + sway) * c.dir).scaled(c.dir * k, k));
    for i in 0..2 {
        let turned = TAU * (c.step + 0.5 * f64::from(i));
        let x = lerp(if i == 0 { 0.16 } else { -0.14 }, 0.3 * cos(turned), c.run);
        let y = 0.08 + 0.2 * sin(turned).max(0.0) * c.run;
        t.taper(&[(0.5 * x, 0.32), (x, y)], 0.07 * k, 0.07 * k, BEAK_LO)
            .oval((x + 0.11, y - 0.03), 0.2, 0.085, BEAK);
    }
    if c.wings > 0.05 {
        let a = lerp(PI, 0.66 * PI, c.wings);
        t.taper(
            &[(-0.1, 0.62), polar((-0.1, 0.62), a, 0.72)],
            0.17 * k,
            0.1 * k,
            DOWN_LO,
        );
    }
    t.slab(&[(-0.34, 0.72), (-0.8, 0.92), (-0.5, 0.42)], DOWN)
        .oval((0.0, 0.52), 0.54, 0.42, DOWN);
    if c.wings > 0.05 {
        let a = lerp(PI, 0.58 * PI, c.wings);
        t.taper(&[(0.02, 0.6), polar((0.02, 0.6), a, 0.86)], 0.2 * k, 0.11 * k, DOWN);
    } else {
        t.oval((-0.12, 0.54), 0.3, 0.2, DOWN_LO);
    }
    t.oval((0.34, 1.06), 0.38, 0.37, DOWN)
        .slab(&[(0.62, 1.18), (1.02, 1.0), (0.62, 0.86)], BEAK);
    if c.eye > 0.3 {
        t.oval((0.46, 1.12), 0.085, 0.1, EYE).flat();
        t.oval((0.49, 1.16), 0.032, 0.032, WHITE).flat();
    } else {
        // shut: it is in love
        t.slab(&[(0.34, 1.1), (0.46, 1.17), (0.58, 1.1), (0.46, 1.12)], EYE)
            .flat();
    }
    fx.tool(t);
}

/// A heart over somebody's head, `r` big.
fn heart(fx: &mut Fx, at: P, h: f64, r: f64, roll: f64) {
    if r < 0.05 {
        return;
    }
    let edge: Vec<P> = (0..24)
        .map(|i| {
            let a = f64::from(i) * TAU / 24.0;
            let x = sin(a);
            let y = 0.81 * cos(a) - 0.31 * cos(2.0 * a) - 0.125 * cos(3.0 * a) - 0.06 * cos(4.0 * a);
            (r * x * x * x, r * y)
        })
        .collect();
    let mut t = Tool::new(Place::facing(up(at, h), roll));
    t.slab(&edge, HEART)
        .oval((-0.42 * r, 0.32 * r), 0.16 * r, 0.12 * r, hex(0xffd2de))
        .flat();
    fx.tool(t);
}

/// White feathers that burst off `c` and rock down to the page, `n` of them, gone by the beat 3.4.
fn feathers(fx: &mut Fx, s: &Strike, c: P, age: f64, n: u64, seed: u64) {
    let left = 1.0 - s.on(2.9, 3.4);
    if age <= 0.0 || left <= 0.0 {
        return;
    }
    for i in 0..n {
        let r = |j: u64| rnd(seed, 10 * i + j);
        let an = TAU * (i as f64 + 0.7 * r(1)) / n as f64;
        let out = (1.3 + 2.0 * r(2)) * eo(seg(age, 0.0, 0.45));
        let fall = seg(age, 0.2, 1.1 + 0.4 * r(3));
        let rock = sin(5.0 * age + TAU * r(4)) * (1.0 - fall);
        let p = polar(c, an, out);
        let at = (p.0 + 0.35 * rock, p.1 + 0.5 * fall);
        let h = lerp(MID + 1.6, 0.15, ei(fall));
        let k = (0.5 + 0.22 * r(5)) * left;
        plume(fx, up(at, h), TAU * r(6) + 0.8 * rock, k);
    }
}

/// One white feather, `k` of a ball and a half long.
fn plume(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.rod((-1.0, -0.1), (-0.5, 0.04), 0.05 * k, SHADE)
        .slab(
            &[
                (-0.72, 0.0),
                (-0.5, 0.24),
                (-0.05, 0.36),
                (0.42, 0.32),
                (0.76, 0.12),
                (0.84, -0.08),
                (0.5, -0.16),
                (0.05, -0.12),
                (-0.4, -0.1),
            ],
            FEATHER,
        )
        .flat()
        .slab(&[(-0.6, 0.0), (0.1, 0.1), (0.6, 0.03), (0.1, 0.0)], SHADE)
        .flat();
    fx.tool(t);
}

/// When their mother starts to count them, when she sees where they are, when she charges, and when all go home, in
/// beats.
const COUNTS: f64 = -1.5;
const SEES: f64 = -1.25;
const CHARGES: f64 = -0.8;
const HOME: f64 = 2.55;

fn my_kids(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let d = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    fx.no_launch();
    let rests = UP.there((s.me.0, s.me.1 - 0.25), d);
    let rams = Goose {
        head: (2.0, 0.95),
        tilt: -0.06,
        open: 0.9,
        wings: 1.0,
        ..RUN
    }
    .there(s.me, d)
    .bites(touch);
    let g = mother(s, d, &rests, &rams);
    // the one on his head is drawn over him, the others before the mother
    for i in 0..3 {
        chick(fx, s, i, c, d);
    }
    if (CHARGES..0.0).contains(&s.b) {
        let u = s.on(CHARGES + 0.2, 0.0);
        fx.streaks(up(g.at, LOW), way, 4.4 * u, 1.5, FEATHER, 0.9 * u);
    }
    goose(fx, s, &g);
    honk(fx, &g, s.on(HOME - 0.55, HOME + 0.1));
    if s.shots[0].age >= 0.0 {
        feathers(fx, s, touch, s.since(0.0), 7, s.seed + 3);
    }
}

/// How their mother stands through it.
fn mother(s: &Strike, d: f64, rests: &Goose, rams: &Goose) -> Goose {
    if s.b < COUNTS {
        // proud, she nods at each that comes out; then she sees to her feathers
        let out = pop(s.on(-4.0, -3.72));
        let nod = bump(s.on(-3.5, -3.2)) + bump(s.on(-3.0, -2.7));
        let stands = eo(s.on(-3.8, -3.5));
        let at = along(s.me, rests.at, stands);
        let g = Goose {
            out,
            head: (0.62 + 0.2 * nod, 2.35 - 0.35 * nod),
            tilt: -0.25 * nod,
            eye: 0.55,
            ..UP
        };
        if s.b < -2.5 {
            return g.there(at, d);
        }
        let turned = eio(s.on(-2.5, -2.25));
        let bob = 0.12 * sin(TAU * s.on(-2.2, -1.5) * 3.0);
        let preens = Goose {
            head: (0.35, 1.95 + bob),
            tilt: -0.7,
            eye: 0.0,
            ..UP
        };
        return if turned < 0.5 {
            g.there(at, d)
        } else {
            preens.there(at, -d)
        };
    }
    let tall = Goose {
        head: (0.45, 3.1),
        tilt: 0.05,
        lean: 0.0,
        open: 0.35,
        ..UP
    }
    .there(rests.at, d);
    if s.b < SEES {
        // not behind her; not there either
        let looks = s.b < -1.38;
        let g = Goose {
            head: (0.6, 1.9),
            tilt: -0.3,
            ..UP
        };
        return g.there(rests.at, if looks { -d } else { d });
    }
    if s.b < CHARGES {
        let up_ = pop(s.on(SEES, SEES + 0.18));
        let low = Goose {
            head: (1.6, 1.35),
            tilt: -0.05,
            lean: 0.6,
            open: 0.8,
            mean: 1.0,
            wings: 1.0,
            ..UP
        }
        .there((rests.at.0 - 0.5 * d, rests.at.1), d);
        let g = Goose { head: (0.6, 1.9), ..UP }.there(rests.at, d).to(&tall, up_);
        return g.to(&low, eio(s.on(SEES + 0.22, CHARGES)));
    }
    let start = Goose { step: 0.0, ..*rams }.there((rests.at.0 - 0.5 * d, rests.at.1), d);
    if s.b < 0.0 || s.age <= 0.0 {
        let u = ei(s.on(CHARGES, 0.0));
        return Goose {
            step: 0.4 * dist(start.at, rams.at) * u,
            run: 1.0,
            ..start.to(rams, u)
        };
    }
    // she has made her point; she steps back, and watches the little ones
    let back = Goose {
        head: (0.8, 2.35),
        tilt: 0.0,
        open: 0.0,
        mean: 0.8,
        ..UP
    }
    .there((rams.at.0 - 0.9 * d, rams.at.1 - 1.5), d);
    if s.b < HOME - 0.55 {
        let u = eio(s.on(0.35, 0.9));
        let hiss = Goose {
            open: 0.9 * (1.0 - s.on(0.3, 0.5)),
            wings: 1.0,
            run: 0.0,
            ..*rams
        };
        let g = hiss.to(&back, u);
        let nod = bump(s.on(1.0, 1.35)) + bump(s.on(2.0, 2.0 + 0.3));
        return Goose {
            head: (g.head.0, g.head.1 - 0.2 * nod),
            ..g
        };
    }
    let calls = Goose {
        head: (0.7, 2.6),
        tilt: 0.45,
        open: 1.0,
        mean: 0.3,
        ..UP
    }
    .there(back.at, d);
    if s.b < HOME {
        return back.to(&calls, eo(s.on(HOME - 0.55, HOME - 0.35)));
    }
    let u = eio(s.on(HOME, 3.65));
    if s.b < 3.65 {
        let g = Goose {
            step: 0.42 * dist(back.at, rests.at) * u,
            mean: 0.0,
            ..RUN
        };
        return g.there(along(back.at, rests.at, u), -d);
    }
    Goose {
        out: 1.0 - ei(s.on(3.72, 4.0)),
        ..UP
    }
    .there(along(rests.at, s.me, s.on(3.65, 3.9)), d)
}

/// The gosling `i` of three: out from behind its mother, to the enemy, and home again after her.
fn chick(fx: &mut Fx, s: &Strike, i: usize, c: P, d: f64) {
    let n = i as f64;
    // where each cuddles up: before him, behind him, and on his head
    let seats = [
        (c.0 - 1.45 * d, c.1 + 1.55),
        (c.0 + 1.75 * d, c.1 + 1.25),
        (c.0 - 0.05 * d, c.1 - 0.82),
    ];
    let looks = [d, -d, d][i];
    let seat = seats[i];
    let left = -4.0 + 0.5 * n;
    let there = left + 1.75 - 0.1 * n;
    if s.b < left {
        return;
    }
    let from = (s.me.0 - 0.4 * d, s.me.1 + 1.2);
    let sits = i == 2;
    let ground = if sits { MID + 0.2 } else { LOW };
    let love = Chick {
        at: seat,
        h: ground,
        dir: looks,
        step: 0.0,
        run: 0.0,
        wings: 0.0,
        tip: 0.0,
        eye: 0.0,
    };
    // out, over, and there it is happy
    if s.b < there {
        let u = eio(s.on(left, there));
        let hop = if sits { bump(s.on(there - 0.45, there)) } else { 0.0 };
        let p = along(from, seat, u);
        let q = Chick {
            at: (p.0, p.1 - 1.1 * hop),
            h: if sits && s.b > there - 0.45 { MID + 0.4 } else { LOW },
            dir: d,
            step: 0.55 * dist(from, seat) * u,
            run: 1.0 - hop,
            wings: hop,
            eye: 1.0,
            ..love
        };
        gosling(fx, &q, SMALL * eo(s.on(left, left + 0.3)).max(0.3));
        return;
    }
    // hearts, one after the other
    for j in 0..2u32 {
        let v = s.on(there + 0.1 + 0.75 * f64::from(j), there + 0.85 + 0.75 * f64::from(j));
        if v > 0.0 && v < 1.0 && s.b < 0.0 {
            let at = (seat.0 + 0.25 * looks + 0.2 * sin(TAU * v), seat.1 - 1.6 - 0.9 * v);
            heart(fx, at, MID + 2.0, 0.42 * bump(0.25 + 0.75 * v), 0.25 * sin(TAU * v));
        }
    }
    let popped = s.blows.first().is_some_and(|b| b.popped);
    let home = HOME + 0.1 + 0.12 * n;
    let sway = 0.1 * sin(PI * s.b + n);
    if s.b >= home {
        // after their mother, in a line; the last one looks back
        let u = eio(s.on(home, 3.95));
        let start = settled(s, i, seat, popped, c);
        let p = along(start, (s.me.0, s.me.1 + 1.0), u);
        let back = sits && s.b < home + 0.35;
        let q = Chick {
            at: p,
            h: LOW,
            dir: if back { d } else { -d },
            step: 0.55 * dist(start, s.me) * u,
            run: 1.0,
            eye: 1.0,
            ..love
        };
        gosling(fx, &q, SMALL * (1.0 - ei(s.on(3.8, 4.05))));
        return;
    }
    if s.b < 0.0 || s.age <= 0.0 {
        // it leans on him; and when the mother comes it looks up
        let sees = s.b > -0.5;
        let q = Chick {
            tip: if sits { sway } else { 0.12 + 0.6 * sway },
            eye: f64::from(u8::from(sees)),
            ..love
        };
        gosling(fx, &q, SMALL);
        return;
    }
    // up in the air with joy, wings out
    let leap = bump(s.on(0.05, 0.62));
    let at = settled(s, i, seat, popped, c);
    let q = Chick {
        at: along(seat, at, s.on(0.05, 0.6)),
        h: ground + 1.6 * leap,
        wings: s.on(0.02, 0.15) * (1.0 - s.on(0.62, 0.8)),
        eye: 1.0,
        dir: if sits { d } else { looks },
        ..love
    };
    let q = Chick {
        at: (q.at.0, q.at.1 - 1.3 * leap),
        ..q
    };
    if !sits && let Some(hit) = s.shots.get(i + 1).map(|q| q.at(1.0)) {
        plays(fx, s, i, hit, q, d);
        return;
    }
    let happy = s.b > 0.8;
    if happy && !popped {
        let v = (1.1 * (s.b - 0.8)).fract();
        heart(
            fx,
            (at.0 + 0.3 * d, at.1 - 1.6 - 0.8 * v),
            MID + 2.0,
            0.36 * bump(0.2 + 0.8 * v),
            0.2 * sin(TAU * v),
        );
    }
    let q = if happy {
        Chick {
            eye: 0.0,
            tip: sway,
            ..q
        }
    } else {
        q
    };
    gosling(fx, &q, SMALL);
}

/// Where the gosling `i` stands once the mother has struck: the one on his head sits down on the mat if he is gone.
fn settled(s: &Strike, i: usize, seat: P, popped: bool, c: P) -> P {
    match i {
        2 if popped => (c.0, c.1 + 0.6),
        2 => seat,
        // where its own little charge ends
        _ => s.shots.get(i + 1).map_or(seat, |q| {
            let (p, w) = q.at(1.0);
            let back = polar(p, w + PI, 1.55);
            (back.0, back.1 + 0.9)
        }),
    }
}

/// It does as its mother did: a run-up, its wings out, its head down, and boop, on the rim at `hit`.
fn plays(fx: &mut Fx, s: &Strike, i: usize, hit: (P, f64), air: Chick, d: f64) {
    let (touch, way) = hit;
    let on = [1.0, 2.0][i];
    // its beak's tip is a ball before its feet and one up
    let lands = (touch.0 - 0.95 * SMALL * d, touch.1 + 0.88 * SMALL);
    let start = polar(lands, way + PI + 0.35 * d, 2.3);
    let q = if s.b < 0.62 {
        air
    } else if s.b < on - 0.32 {
        let u = eio(s.on(0.62, on - 0.36));
        Chick {
            at: along(air.at, start, u),
            h: LOW,
            dir: d,
            step: 0.6 * dist(air.at, start) * u,
            run: 1.0,
            wings: 0.0,
            ..air
        }
    } else if s.b < on {
        let u = ei(s.on(on - 0.32, on));
        Chick {
            at: along(start, lands, u),
            h: LOW,
            dir: d,
            step: 1.3 * u,
            run: 1.0,
            wings: 1.0,
            tip: 0.16,
            ..air
        }
    } else {
        // it bounces off, sits down, and is very pleased with itself
        let u = eo(s.on(on, on + 0.35));
        let rest = settled(s, i, lands, false, touch);
        Chick {
            at: along(lands, rest, u),
            h: LOW + 0.7 * bump(s.on(on, on + 0.35)),
            dir: d,
            run: 0.0,
            wings: 1.0 - 0.6 * bump(2.0 * s.b),
            tip: -0.22 * bump(s.on(on, on + 0.4)),
            ..air
        }
    };
    gosling(fx, &q, SMALL);
}

/// What wet webbed feet leave on the paper.
const MUD: Col = hex(0x4a2412);

/// What it leaves on the page: a mother's tracks, and little ones all round them.
fn tracks(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let from = (s.me.0, s.me.1 + 1.3);
    let to = off((touch.0, touch.1 + 1.3), way, -2.2, 0.0);
    let far = dist(from, to);
    let heading = angle(from, to);
    let mut pen = fx.paper();
    for i in 0..(far / 1.15) as u32 {
        let side = if i % 2 == 0 { 0.42 } else { -0.42 };
        pen.poly(
            &web(off(from, heading, 0.9 + 1.15 * f64::from(i), side), heading, 0.5),
            MUD,
            0.7,
        );
    }
    for (n, side) in [(1u64, 1.25), (2, -1.2), (3, 2.0)] {
        let mut wander = heading;
        let mut at = off(from, heading, 0.4, side);
        for i in 0..(far / 0.55) as u64 {
            wander = lerp(wander, heading, 0.3) + 0.5 * rnd2(s.seed + n, i);
            at = off(at, wander, 0.55, 0.0);
            let foot = off(at, wander, 0.0, if i % 2 == 0 { 0.13 } else { -0.13 });
            pen.poly(&web(foot, wander, 0.25), MUD, 0.7);
        }
    }
}

// ---- DO NOT FEED: one slice of toast

/// The toast's crumb and crust, and how big it is: half its width.
const TOAST: Col = hex(0xf6d48c);
const CRUST: Col = hex(0xb4702a);
const SLICE: f64 = 0.72;
/// When it flies, and when it lies on his head, in beats.
const TOSSED: f64 = -3.0;
const FLOP: f64 = -2.0;
/// How many geese come, how far from him their heads stand, and how far away they are when nobody sees them.
const GEESE: usize = 13;
const RING: (f64, f64) = (3.75, 4.55);
const AWAY: f64 = 15.0;
/// When they are called off, how long one of them takes to be gone, and when all have gone.
const CALLED: f64 = 1.2;
const LEAVING: f64 = 0.38;
const GONE: f64 = 1.95;

/// A slice of toast at `at`, turned by `roll`, `k` big.
fn toast(fx: &mut Fx, at: P, h: f64, roll: f64, k: f64) {
    let edge = |r: f64| -> Vec<P> {
        [
            (-0.86, -0.92),
            (0.86, -0.92),
            (0.92, -0.8),
            (0.88, 0.28),
            (1.04, 0.46),
            (1.0, 0.78),
            (0.72, 0.98),
            (0.36, 1.0),
            (0.0, 0.88),
            (-0.36, 1.0),
            (-0.72, 0.98),
            (-1.0, 0.78),
            (-1.04, 0.46),
            (-0.88, 0.28),
            (-0.92, -0.8),
        ]
        .map(|(x, y): P| (SLICE * (x - r * x.signum()), SLICE * (y - r * (y - 0.02).signum())))
        .to_vec()
    };
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(k, k));
    t.slab(&edge(0.0), CRUST).slab(&edge(0.17), TOAST).flat();
    for (x, y) in [(-0.3, 0.35), (0.25, 0.1), (-0.15, -0.35), (0.4, -0.45), (0.35, 0.55)] {
        t.oval((SLICE * x, SLICE * y), 0.055, 0.045, hex(0xdca955)).flat();
    }
    fx.tool(t);
}

/// One of the geese that come: the way it looks from outside to him, how far from him its head stands, when it comes
/// and when it turns to go (in beats), and its own number.
struct Guest {
    from: f64,
    far: f64,
    comes: f64,
    goes: f64,
    n: u64,
}

/// Where the gosling waits that came with the big ones.
fn waits(c: P, d: f64) -> P {
    polar(c, PI / 2.0 + 0.62 * d, 3.3)
}

/// The geese round `c`: first one, then two, then four, then all; none where its head would lie on another ball or
/// on the gosling.
fn guests(s: &Strike, c: P, d: f64) -> Vec<Guest> {
    const ORDER: [usize; GEESE] = [2, 9, 6, 11, 4, 0, 7, 1, 12, 5, 10, 3, 8];
    let waits = waits(c, d);
    ORDER
        .iter()
        .enumerate()
        .filter_map(|(i, &k)| {
            let seed = s.seed + 100 + k as u64;
            let from = -PI / 2.0 + TAU * (k as f64 + 0.22 * rnd2(seed, 1)) / GEESE as f64;
            let far = if k % 2 == 0 { RING.0 } else { RING.1 };
            let at = polar(c, from, far);
            let free = (s.foes.iter().chain(&s.mates)).all(|b| dist(b.at, c) < 0.5 || dist(b.at, at) > 1.75)
                && dist(at, waits) > 1.5;
            let comes = match i {
                0 => FLOP,
                1 | 2 => -1.5,
                3..=6 => -1.0,
                _ => -0.75 + 0.02 * (i as f64 - 7.0),
            };
            let goes = CALLED + (GONE - CALLED - LEAVING) * i as f64 / (GEESE - 1) as f64;
            free.then_some(Guest {
                from,
                far,
                comes,
                goes,
                n: seed,
            })
        })
        .collect()
}

fn do_not_feed(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let d = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    let top = (c.0, c.1 - 0.62);
    // it takes the toast out, and tosses it over
    let rests = (s.me.0, s.me.1 - 0.25);
    let stands = eo(s.on(-3.9, -3.6));
    let at = along(s.me, rests, stands);
    let calm = Goose { eye: 0.55, ..UP }.there(at, d);
    let throws = Goose {
        head: (1.35, 2.15),
        tilt: 0.1,
        open: 0.8,
        ..UP
    }
    .there(at, d);
    let g = if s.b < TOSSED {
        let g = Goose {
            out: pop(s.on(-4.0, -3.72)),
            ..UP
        }
        .there(at, d);
        g.to(&Goose { mean: 0.0, ..COCKED }.there(at, d), eio(s.on(-3.55, -3.15)))
    } else if s.b < CALLED - 0.35 {
        let g = COCKED.there(at, d).to(&throws, eo(s.on(TOSSED, TOSSED + 0.12)));
        g.to(&calm, eio(s.on(-2.6, -2.2)))
    } else {
        let calls = Goose {
            head: (0.7, 2.6),
            tilt: 0.45,
            open: 1.0,
            ..UP
        }
        .there(at, d);
        let g = calm.to(&calls, eo(s.on(CALLED - 0.35, CALLED - 0.15)));
        let g = g.to(&calm, eio(s.on(1.9, 2.2)));
        Goose {
            out: 1.0 - ei(s.on(3.5, 3.9)),
            ..g
        }
    };
    goose(fx, s, &g);
    honk(fx, &g, s.on(CALLED - 0.25, CALLED + 0.45));
    if s.b < TOSSED {
        let m = g.mouth();
        toast(fx, (m.0, m.1 + 0.3), NECK_H + 0.05, 0.5 * d, eo(s.on(-4.0, -3.7)));
    } else if s.b < FLOP {
        let u = s.on(TOSSED, FLOP);
        let from = throws.mouth();
        let p = along(from, top, u);
        toast(
            fx,
            (p.0, p.1 - 2.2 * bump(u)),
            MID + 0.6 + 3.0 * bump(u),
            d * (0.5 + 2.0 * TAU * u) * (1.0 - u) + 0.14,
            1.0,
        );
    }
    stares(fx, s, c, top, d);
    last_crumb(fx, s, c, d);
}

/// The toast on his head and all that look at it; and what becomes of it.
fn stares(fx: &mut Fx, s: &Strike, c: P, top: P, d: f64) {
    let target = s.blows.first().map(|b| b.ball);
    if (FLOP..0.0).contains(&s.b) || (s.b >= 0.0 && s.age <= 0.0) {
        // it lands with a flop, and he does not dare to move
        let flop = ring(s.since(FLOP), 7.0, 0.35);
        let fear = s.on(-1.2, -0.6);
        toast(
            fx,
            (top.0, top.1 + 0.1 * flop.abs()),
            MID + 0.1,
            0.14 + 0.12 * flop,
            1.0 + 0.1 * flop,
        );
        if let Some(ball) = target {
            fx.pose(
                ball,
                Pose {
                    off: (0.035 * fear * sin(s.t * 75.0), 0.0),
                    squash: -0.2 * fade(s.since(FLOP), 0.25),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        // one crumb
        let fall = s.on(-0.42, -0.2);
        if fall > 0.0 {
            let p = (top.0 + 0.85 * d, top.1 + 0.3 + 1.5 * ei(fall));
            let mut t = Tool::new(Place::facing(up(p, MID), 0.0));
            t.oval((0.0, 0.0), 0.13, 0.11, TOAST);
            fx.tool(t);
        }
    }
    let gone = 1.0 - s.on(3.0, 3.6);
    if s.age > 0.0 && gone > 0.0 {
        // crumbs and pieces of crust, all over the place
        for i in 0..9u64 {
            let r = |j: u64| rnd(s.seed + 40 + i, j);
            let u = seg(s.age, 0.0, 0.45 + 0.3 * r(1));
            let at = polar(c, TAU * (i as f64 + r(2)) / 9.0, 0.9 + (1.2 + 1.8 * r(3)) * eo(u));
            let mut t = Tool::new(Place::facing(
                up(at, LOW * (1.0 - u) + 0.15 + 2.6 * bump(u)),
                9.0 * r(4) * (1.0 - u),
            ));
            let k = gone * (0.14 + 0.1 * r(5));
            t.slab(
                &[(-k, -0.8 * k), (k, -0.6 * k), (0.7 * k, 0.9 * k), (-0.6 * k, 0.7 * k)],
                if i % 3 == 0 { CRUST } else { TOAST },
            );
            fx.tool(t);
        }
        feathers(fx, s, c, s.since(0.05), 7, s.seed + 9);
    }
    for q in guests(s, c, d) {
        guest(fx, s, c, &q);
    }
}

/// One of the geese: in from outside, dead still, and then at him with all the others.
fn guest(fx: &mut Fx, s: &Strike, c: P, q: &Guest) {
    if s.b < q.comes {
        return;
    }
    let come = eo(s.on(q.comes, q.comes + 0.34));
    let r = |j: u64| rnd(q.n, j);
    let leave = ei(s.on(q.goes, q.goes + LEAVING));
    if leave >= 1.0 {
        return;
    }
    let far = lerp(q.far + 3.2, q.far, come);
    // its beak's tip is on him when it bites
    let bites = 1.0 + HEAD * TIP.0;
    let far = if s.b < 0.0 {
        lerp(far, bites, ei(s.on(-0.14, 0.0)))
    } else if s.age <= 0.0 {
        bites
    } else {
        // (each pecks at its own pace)
        let pace = 2.6 + 1.6 * r(2);
        bites + 1.05 * (0.5 - 0.5 * cos(TAU * pace * s.b)) * s.on(0.02, 0.2)
    };
    let far = lerp(far, AWAY, leave);
    let look = if s.b < -0.2 { 0.1 * r(3) } else { 0.0 };
    let sees = s.on(-0.42, -0.36) * (1.0 - s.on(-0.2, -0.14));
    let at = polar(c, q.from, far);
    let way = q.from + PI;
    let blink = (-0.62..-0.5).contains(&s.b) && r(4) < 0.2;
    // the neck, out of the picture, under the balls
    let bow = 0.75 * rnd2(q.n, 5);
    let line: Vec<P> = (0..=12)
        .map(|i| {
            let u = f64::from(i) / 12.0;
            (
                -0.15 - AWAY * u,
                -0.2 - 0.35 * bump((4.0 * u).min(1.0)) + bow * bump((2.2 * u).min(1.0)),
            )
        })
        .collect();
    let mut t = Tool::new(Place::along(up(at, LOW), way));
    t.taper(&line, 0.25, 0.44, FEATHER);
    let open = if s.b < -0.14 {
        0.0
    } else {
        bump(2.0 * s.b + r(6)).max(0.0)
    };
    head(
        &mut t,
        (0.0, 0.0),
        look - 0.16 * sees,
        HEAD,
        (open, if blink { 0.0 } else { 1.0 }, 0.0),
    );
    fx.tool(t);
}

/// What it leaves on the page: crumbs, and round them the tracks of all who came for them.
fn crumbs(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let mut pen = fx.paper();
    for i in 0..22u64 {
        let r = |j: u64| rnd(s.seed + 300 + i, j);
        let (an, far) = (TAU * r(1), 1.45 + 2.4 * r(2) * r(3));
        if i % 2 == 0 {
            pen.poly(
                &web(polar(c, an, far + 1.0), an + PI + 0.7 * rnd2(s.seed + 300 + i, 4), 0.5),
                MUD,
                0.65,
            );
        }
        let at = polar(c, an + 1.0, far);
        let k = 0.09 + 0.1 * r(5);
        pen.disc(at, k + 0.045, CRUST, 0.95).disc(at, k, TOAST, 1.0);
    }
}

/// The gosling that stood there with the big ones: when they have gone it takes the last crumb off him, tock.
fn last_crumb(fx: &mut Fx, s: &Strike, c: P, d: f64) {
    let hit = s.shots.get(1).map_or((polar(c, PI, 1.0), 0.0), |q| q.at(1.0));
    let on = s
        .blows
        .iter()
        .find(|b| b.slot >= 2)
        .map_or(2.0, |b| b.slot as f64 / 2.0);
    let (touch, way) = hit;
    let dir = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let lands = (touch.0 - 0.95 * SMALL * dir, touch.1 + 0.9 * SMALL);
    let waits = waits(c, d);
    let from = polar(c, PI / 2.0 + 0.62 * d, 8.5);
    let q = Chick {
        at: waits,
        h: LOW,
        dir: if waits.0 < c.0 { 1.0 } else { -1.0 },
        step: 0.0,
        run: 0.0,
        wings: 0.0,
        tip: 0.0,
        eye: 1.0,
    };
    let q = if s.b < -0.95 {
        return;
    } else if s.b < 0.0 || s.age <= 0.0 {
        let u = eo(s.on(-0.95, -0.55));
        Chick {
            at: along(from, waits, u),
            step: 0.6 * 5.2 * u,
            run: 1.0 - s.on(-0.6, -0.5),
            ..q
        }
    } else if s.b < CALLED + 0.3 {
        // too big for it; it hops on the spot
        Chick {
            at: (waits.0, waits.1 - 0.5 * bump((3.0 * s.b).fract())),
            wings: 1.0,
            ..q
        }
    } else if s.b < on {
        let u = eio(s.on(CALLED + 0.3, on - 0.12));
        Chick {
            at: along(waits, lands, u),
            dir,
            step: 0.6 * dist(waits, lands) * u,
            run: 1.0 - s.on(on - 0.14, on - 0.1),
            tip: -0.3 * s.on(on - 0.14, on - 0.1) * (1.0 - s.on(on - 0.05, on)),
            ..q
        }
    } else if s.b < on + 0.85 {
        // got it; it swallows, and is happy
        let v = s.on(on, on + 0.2);
        Chick {
            at: (lands.0 - 0.25 * dir * eo(v), lands.1),
            dir,
            tip: -0.35 * bump(s.on(on + 0.1, on + 0.5)),
            eye: 1.0 - s.on(on + 0.4, on + 0.41),
            ..q
        }
    } else {
        let out = (lands.0 - 11.0 * dir, lands.1 + 2.0);
        let u = ei(s.on(on + 0.85, 4.0));
        Chick {
            at: along(lands, out, u),
            dir: -dir,
            step: 0.6 * 11.0 * u,
            run: 1.0,
            ..q
        }
    };
    // what is left of the toast
    if s.age > 0.0 && s.b < on {
        let mut t = Tool::new(Place::facing(up(polar(touch, way, 0.08), MID + 0.05), 0.4));
        t.slab(&[(-0.2, -0.15), (0.19, -0.13), (0.13, 0.17), (-0.13, 0.15)], TOAST);
        fx.tool(t);
    }
    gosling(fx, &q, SMALL * (1.0 - s.on(3.85, 4.05)));
    if s.b > on + 0.35 && s.b < on + 1.1 {
        let v = s.on(on + 0.35, on + 1.1);
        heart(
            fx,
            (lands.0 + 0.2 * dir, lands.1 - 1.7 - 0.8 * v),
            MID + 2.0,
            0.4 * bump(0.25 + 0.75 * v),
            0.2 * sin(TAU * v),
        );
    }
}

// ---- MINE NOW: a goose too big for the page

/// How big it is beside the small one's head.
const HUGE: f64 = 4.3;
/// Where in its beak it holds a ball, and how far open the beak is round one.
const HOLDS: P = (0.8, -0.1);
const ROUND: f64 = 0.92;
/// How high its head is over the page.
const HUGE_H: f64 = MID + 0.7;
/// When the ball is tossed up out of the beak, when it is swallowed, when the head leaves and when its behind comes
/// back in, in beats.
const TOSSES: f64 = 0.55;
const GULP: f64 = 1.0;
const LEAVES: f64 = 1.75;
const BACKS_IN: f64 = 2.0;
/// When the egg is laid, when it cracks and when it opens.
const LAID: f64 = 2.85;
const CRACKS: f64 = 3.2;
const OPENS_UP: f64 = 3.5;
/// How long the egg falls, in seconds.
const FALLS: f64 = 0.11;
/// The egg: half as wide and half as high as it is; its gold.
const EGG: P = (1.32, 1.62);
const GOLD: Col = hex(0xf7a61c);
/// Where its behind stands over the mat of the one it ate, from his middle; and where its two feet are.
const STANDS: P = (-3.75, -1.55);
const FEET: [P; 2] = [(-1.35, -3.35), (0.75, -3.5)];

/// The huge goose: its skull's middle on the page, its beak's tilt and how far open that is, its eye's lid (1 open),
/// where it looks (along its head and up it, -1 to 1), and how angry it is.
#[derive(Clone, Copy)]
struct Huge {
    at: P,
    tilt: f64,
    open: f64,
    lid: f64,
    look: P,
    mean: f64,
}

impl Huge {
    /// From how it is to how `to` is, `u` of the way.
    fn to(&self, to: &Huge, u: f64) -> Huge {
        Huge {
            at: along(self.at, to.at, u),
            tilt: lerp(self.tilt, to.tilt, u),
            open: lerp(self.open, to.open, u),
            lid: lerp(self.lid, to.lid, u),
            look: along(self.look, to.look, u),
            mean: lerp(self.mean, to.mean, u),
        }
    }

    /// Its own page.
    fn place(&self, h: f64, d: f64) -> Place {
        Place::facing(up(self.at, h), 0.0).scaled(d * HUGE, HUGE)
    }

    /// The page point of the point `p` of its head.
    fn point(&self, p: P, d: f64) -> P {
        self.place(MID, d).point(on_head((0.0, 0.0), self.tilt, 1.0, p, 0.0))
    }

    /// Itself, with what it holds in its beak at the page point `p`.
    fn holding(self, p: P, d: f64) -> Huge {
        let q = self.point(HOLDS, d);
        Huge {
            at: (self.at.0 + p.0 - q.0, self.at.1 + p.1 - q.1),
            ..self
        }
    }
}

fn mine_now(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    small_one(fx, s, d);
    let hit = s.blows.first().filter(|b| b.slot == 0 && dist(b.at, c) < 0.5);
    let kept_out = hit.is_some_and(|b| b.shielded);
    let h = huge(s, c, d, kept_out);
    if s.b > -3.15 && s.b < BACKS_IN + 0.3 {
        let (stood, lump) = if kept_out {
            (0.0, 0.0)
        } else {
            (eio(s.on(0.12, 0.8)), s.on(GULP, LEAVES + 0.2))
        };
        neck_of(fx, s, &h, d, stood, lump);
        beak(fx, &h, d);
    }
    let popped = hit.is_some_and(|b| b.popped);
    if let Some(b) = hit.filter(|b| !b.popped && !b.shielded) {
        eaten(fx, s, &h, b.ball, c, d);
    }
    if s.b > 0.0 && s.age > 0.0 {
        feathers(fx, s, along(c, h.at, 0.4), s.since(0.02), 6, s.seed + 21);
    }
    if !kept_out {
        behind(fx, s, c, d);
        egg(fx, s, c, d, popped);
    }
}

/// The small goose that calls the big one, and shows it whom it means.
fn small_one(fx: &mut Fx, s: &Strike, d: f64) {
    let at = along(s.me, (s.me.0, s.me.1 - 0.25), eo(s.on(-3.9, -3.6)));
    let calls = Goose {
        head: (0.5, 2.5),
        tilt: 0.95,
        open: 1.0,
        ..UP
    }
    .there(at, d);
    let shows = Goose {
        head: (1.75, 1.75),
        tilt: -0.02,
        lean: 0.5,
        mean: 1.0,
        ..UP
    }
    .there(at, d);
    let content = Goose { eye: 0.0, ..UP }.there(at, d);
    let g = if s.b < -2.0 {
        let g = Goose {
            out: pop(s.on(-4.0, -3.75)),
            ..UP
        }
        .there(at, d);
        let g = g.to(&calls, eo(s.on(-3.85, -3.65)));
        Goose {
            open: calls.open * (1.0 - s.on(-3.1, -2.95)) * s.on(-3.85, -3.7),
            ..g
        }
    } else if s.b < 0.0 {
        let nod = bump(s.on(-1.85, -1.55)) + bump(s.on(-1.5, -1.2));
        let g = Goose { open: 0.0, ..calls }.to(&shows, eio(s.on(-2.0, -1.85)));
        Goose {
            head: (g.head.0 + 0.4 * nod, g.head.1 - 0.05 * nod),
            ..g
        }
    } else {
        let g = shows.to(&content, eio(s.on(0.8, 1.3)));
        Goose {
            out: 1.0 - ei(s.on(3.5, 3.9)),
            ..g
        }
    };
    goose(fx, s, &g);
    honk(fx, &g, s.on(-3.75, -3.05));
}

/// How the huge goose holds its head through the turn.
fn huge(s: &Strike, c: P, d: f64, kept_out: bool) -> Huge {
    let from = |x: f64, y: f64| (s.me.0 + x * d, s.me.1 + y);
    // it looks in over the small one's head; or under its feet, where that is nearer to the enemy
    let far_off = (c.1 - s.me.1).abs() > 2.0;
    let below = if far_off { c.1 > s.me.1 } else { s.me.1 < 12.0 };
    let (x, y, tilt, eyes) = if below {
        (-1.5, 4.8, 0.14, 0.9)
    } else {
        (-2.4, -5.5, -0.2, -0.9)
    };
    let far = Huge {
        at: from(x - 8.5, y),
        tilt: 0.0,
        open: 0.0,
        lid: 0.75,
        look: (0.5, 0.0),
        mean: 0.0,
    };
    let there = Huge {
        at: from(x, y),
        tilt,
        look: (0.3, eyes),
        ..far
    };
    let sees = Huge {
        look: (0.95, 0.1),
        lid: 1.0,
        mean: 1.0,
        ..there
    };
    let bites = Huge {
        at: c,
        tilt: -0.02,
        open: ROUND,
        lid: 1.0,
        look: (0.9, -0.2),
        mean: 1.0,
    }
    .holding(c, d);
    let ready = Huge {
        at: (bites.at.0 - 2.4 * d, bites.at.1 - 0.7),
        open: 1.6,
        tilt: 0.05,
        ..bites
    };
    if s.b < -1.15 {
        let slides = far.to(&there, eio(s.on(-3.1, -2.1)));
        return slides.to(&sees, eio(s.on(-1.5, -1.25)));
    }
    if s.b < 0.0 || s.age <= 0.0 {
        let g = sees.to(&ready, eio(s.on(-1.15, -0.28)));
        return g.to(&bites, ei(s.on(-0.24, 0.0)));
    }
    if kept_out {
        // that was a dome: it shakes its head, and goes
        let hurt = Huge {
            at: (bites.at.0 - 1.6 * d, bites.at.1 - 1.0),
            open: 0.25,
            lid: 0.1,
            mean: 0.0,
            ..bites
        };
        let shake = 0.22 * ring(s.since(0.5), 5.0, 0.9);
        let g = bites.to(&hurt, eo(s.on(0.0, 0.5)));
        let g = Huge {
            tilt: g.tilt + shake,
            ..g
        };
        let gone = Huge {
            at: (g.at.0 - 12.0 * d, g.at.1 - 1.0),
            ..g
        };
        return g.to(&gone, ei(s.on(1.4, BACKS_IN + 0.1)));
    }
    // up with it, a toss, down it goes; and it stands there, its head high, and feels it go down
    let over = |x: f64, y: f64| (c.0 + x * d, c.1 + y);
    let lifts = Huge {
        at: over(-3.5, -1.3),
        tilt: 0.62,
        open: ROUND,
        ..bites
    };
    let gapes = Huge {
        at: over(-3.3, -1.6),
        tilt: 1.0,
        open: 1.45,
        ..lifts
    };
    let shut = Huge {
        at: over(-2.9, -2.9),
        tilt: 0.75,
        open: 0.0,
        lid: 0.0,
        mean: 0.0,
        ..gapes
    };
    let content = Huge {
        at: over(-2.45, -3.3),
        tilt: 0.16,
        ..shut
    };
    let gone = Huge {
        at: over(-13.0, -1.5),
        ..content
    };
    if s.b < TOSSES {
        return bites.to(&lifts, eio(s.on(0.12, TOSSES - 0.04)));
    }
    if s.b < GULP {
        return lifts.to(&gapes, eo(s.on(TOSSES - 0.04, TOSSES + 0.16)));
    }
    let g = gapes.to(&shut, eo(s.on(GULP, GULP + 0.12)));
    let g = g.to(&content, eio(s.on(GULP + 0.2, GULP + 0.45)));
    g.to(&gone, ei(s.on(LEAVES, BACKS_IN + 0.25)))
}

/// Its beak and its head: the lower half of the beak goes under what it bites, the rest over it.
fn beak(fx: &mut Fx, h: &Huge, d: f64) {
    let (upper, lower) = gape(h.open);
    let o = (0.0, 0.0);
    let mut t = Tool::new(h.place(LOW, d));
    jaw(&mut t, o, h.tilt, 1.0, h.open);
    if h.open > 0.3 {
        // a tongue, and the teeth geese really have
        t.slab(
            &[(0.3, -0.03), (0.6, 0.03), (0.8, -0.03), (0.76, -0.09), (0.3, -0.13)]
                .map(|p| on_head(o, h.tilt, 1.0, p, lower + 0.05)),
            hex(0xff8aa0),
        );
        for i in 0..5 {
            let x = 0.46 + 0.1 * f64::from(i);
            t.slab(
                &[(x, -0.055), (x + 0.045, 0.02), (x + 0.09, -0.065)].map(|p| on_head(o, h.tilt, 1.0, p, lower)),
                WHITE,
            )
            .flat();
        }
    }
    fx.tool(t);
    let mut t = Tool::new(h.place(HUGE_H, d));
    if h.open > 0.3 {
        for i in 0..5 {
            let x = 0.44 + 0.105 * f64::from(i);
            t.slab(
                &[(x, -0.09), (x + 0.05, -0.17), (x + 0.1, -0.09)].map(|p| on_head(o, h.tilt, 1.0, p, upper)),
                WHITE,
            )
            .flat();
        }
    }
    skull(&mut t, o, h.tilt, 1.0, (h.open, 1.0, 0.0));
    // so near one sees more of its eye: a ring, the white, the pupil that goes to and fro, the lid
    let at = |x: f64, y: f64| on_head(o, h.tilt, 1.0, (x, y), 0.0);
    let disc = |x: f64, y: f64, r: f64, w: f64| -> Vec<P> {
        (0..18)
            .map(|i| {
                let a = f64::from(i) * TAU / 18.0;
                at(x + r * cos(a), y + r * w * sin(a))
            })
            .collect()
    };
    t.slab(&disc(0.1, 0.09, 0.175, 1.05), BEAK_LO);
    t.slab(&disc(0.1, 0.09, 0.135, 1.05), hex(0xfff6df)).flat();
    let (px, py) = (0.1 + 0.055 * h.look.0, 0.09 + 0.055 * h.look.1);
    t.slab(&disc(px, py, 0.078, 1.1), EYE).flat();
    t.slab(&disc(px + 0.025, py + 0.035, 0.024, 1.0), WHITE).flat();
    if h.lid < 0.95 {
        let low = lerp(-0.07, 0.26, h.lid);
        let lid: Vec<P> = (0..=9)
            .map(|i| {
                let a = PI * f64::from(i) / 9.0;
                at(0.1 + 0.185 * cos(a), (0.09 + 0.195 * sin(a)).max(low))
            })
            .chain([at(-0.085, low), at(0.285, low)])
            .collect();
        t.slab(&lid, mix(FEATHER, SHADE, 0.6));
        // its edge; shut, it is a smile
        let smile = 0.09 * (1.0 - 3.0 * h.lid).max(0.0);
        let edge: Vec<P> = (0..=8)
            .map(|i| {
                let x = f64::from(i) / 4.0 - 1.0;
                at(0.1 + 0.2 * x, low + 0.02 + smile * x * x)
            })
            .collect();
        t.taper(&edge, 0.13, 0.13, EYE).flat();
    }
    if h.mean > 0.2 {
        let y = lerp(0.36, 0.25, h.mean);
        t.slab(
            &[at(-0.14, 0.35), at(0.32, y - 0.05), at(0.34, y - 0.13), at(-0.14, 0.27)],
            EYE,
        )
        .flat();
    }
    fx.tool(t);
}

/// Its neck, from the skull out of the picture: level behind it, or, once it has `stood` up, down to the page's edge.
/// What it has swallowed goes down it as a lump, `lump` of the way.
fn neck_of(fx: &mut Fx, s: &Strike, h: &Huge, d: f64, stood: f64, lump: f64) {
    let joint = h.point((-0.2, -0.16), d);
    let from = |x: f64, y: f64| (joint.0 + x * d, joint.1 + y);
    let (cx, sx) = (cos(h.tilt), sin(h.tilt));
    let behind = from(-3.6 * (0.62 * cx - 0.55 * sx), 3.6 * (0.72 * cx + 0.3 * sx));
    let line = smoother(&bend(
        joint,
        along(behind, from(-0.9, 3.2), stood),
        along(from(-8.0, 3.2), from(-0.2, 7.0), stood),
        along(from(-17.0, 1.0), from(-7.0, 12.5), stood),
    ));
    let n = line.len() as f64 - 1.0;
    let pts: Vec<(P, f64)> = line
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let u = i as f64 / n;
            let x = (u + 0.06 - 0.66 * lump) / 0.1;
            let bulge = if lump > 0.0 && lump < 1.0 {
                0.85 * (1.0 - x * x).max(0.0).sqrt()
            } else {
                0.0
            };
            (p, 1.02 + 0.4 * u + bulge)
        })
        .collect();
    // (under the balls while it comes, over them once it has bitten)
    let high = if s.b > 0.0 { HUGE_H - 0.1 } else { LOW - 0.05 };
    fx.pipe(high, &pts, FEATHER, 0.0);
    // the shade along its belly
    let shade: Vec<(P, f64)> = pts
        .windows(2)
        .map(|w| {
            let ((p, r), (q, _)) = (w[0], w[1]);
            (off(p, angle(p, q), 0.0, -0.62 * d * r), 0.2 * r)
        })
        .collect();
    fx.band(high, shade, SHADE, 0.0, false, 1.0);
}

/// Three times as many points along `pts`.
fn smoother(pts: &[P]) -> Vec<P> {
    let mut out = Vec::with_capacity(3 * pts.len());
    for w in pts.windows(2) {
        for i in 0..3 {
            out.push(along(w[0], w[1], f64::from(i) / 3.0));
        }
    }
    out.extend(pts.last());
    out
}

/// The ball in its beak, up in the air, and down its neck: away until the egg is there.
fn eaten(fx: &mut Fx, s: &Strike, h: &Huge, ball: usize, c: P, d: f64) {
    if s.b < 0.0 || s.age <= 0.0 || s.since(LAID) > FALLS {
        return;
    }
    let held = h.point(HOLDS, d);
    let throat = h.point((0.12, -0.02), d);
    let (at, lift, size, roll) = if s.b < TOSSES {
        (held, 0.0, 1.0, -18.0 * d * s.on(0.1, TOSSES))
    } else if s.b < GULP {
        let u = s.on(TOSSES, GULP);
        let p = along(held, throat, ei(u));
        (
            (p.0, p.1 - 2.0 * bump(u)),
            1.0 * bump(u),
            1.0 - 0.22 * ei(u),
            -18.0 * d + 500.0 * d * u,
        )
    } else {
        // (nobody sees it: it is on its way down)
        let u = s.on(GULP, GULP + 0.2);
        let p = along(throat, (c.0 - 40.0 * d, c.1), if u < 1.0 { 0.0 } else { 1.0 });
        (p, 0.0, 0.7, 0.0)
    };
    fx.pose(
        ball,
        Pose {
            off: (at.0 - c.0, at.1 - c.1),
            lift,
            size,
            roll,
            ..Pose::REST
        },
    );
}

/// The print of a webbed foot at `c`, its toes toward `way`, `k` big.
fn web(c: P, way: f64, k: f64) -> Vec<P> {
    [
        (-0.62, 0.0),
        (-0.3, 0.2),
        (0.72, 0.68),
        (0.58, 0.28),
        (0.98, 0.0),
        (0.58, -0.28),
        (0.72, -0.68),
        (-0.3, -0.2),
    ]
    .map(|(x, y): P| off(c, way, k * x, k * y))
    .to_vec()
}

/// Its behind, backing in from its own side: it stops over the mat, wiggles, lays, and goes again.
fn behind(fx: &mut Fx, s: &Strike, c: P, d: f64) {
    if s.b < BACKS_IN || s.b > 3.75 {
        return;
    }
    let come = eio(s.on(BACKS_IN, LAID - 0.36));
    let leave = ei(s.on(LAID + 0.12, 3.7));
    let wiggle = sin(TAU * 3.0 * s.on(LAID - 0.36, LAID - 0.03)) * bump(s.on(LAID - 0.4, LAID)).sqrt();
    let press = bump(s.on(LAID - 0.1, LAID + 0.1));
    let steps = 2.0 * (come + leave);
    let moving = f64::from(u8::from(come < 1.0 || leave > 0.0));
    let x = lerp(lerp(STANDS.0 - 8.5, STANDS.0, come), STANDS.0 - 10.0, leave);
    let at = (
        c.0 + d * x,
        c.1 + STANDS.1 + 0.3 * press - 0.12 * moving * sin(TAU * steps).abs(),
    );
    // (it looks away from him: its own right is behind it)
    let place = |h: f64| Place::facing(up(at, h), 0.1 * wiggle * d).scaled(d, 1.0);
    let mut t = Tool::new(place(LOW));
    for (i, (x, y)) in FEET.into_iter().enumerate() {
        let turned = TAU * (steps + 0.5 * i as f64);
        let sole = (
            x + 0.7 * cos(turned) * moving,
            y + 0.3 * press + 0.6 * sin(turned).max(0.0) * moving,
        );
        t.taper(&[(0.7 * x, -1.5), sole], 0.27, 0.24, BEAK_LO);
        // (its toes point the other way)
        let toes = [
            (0.5, 0.2),
            (-0.1, 0.45),
            (-1.35, 0.12),
            (-1.75, -0.2),
            (-1.15, -0.2),
            (-1.05, -0.5),
            (-0.55, -0.3),
            (-0.1, -0.6),
            (0.4, -0.2),
        ];
        t.slab(&toes.map(|(x, y): P| (sole.0 + x, sole.1 + y)), BEAK);
    }
    fx.tool(t);
    let mut t = Tool::new(place(HUGE_H));
    t.taper(
        &bend((-1.5, 0.3), (-3.6, 1.0), (-3.4, 4.0), (-4.6, 11.0)),
        1.25,
        0.95,
        FEATHER,
    );
    // its tail stands up as a fan while it lays
    for i in 0..5 {
        let u = f64::from(i) / 4.0;
        let a = lerp(1.5, 0.42, u) + 0.28 * wiggle;
        let long = 1.95 - 0.5 * (2.0 * u - 1.0).abs();
        let root = (1.35 + 0.7 * u, 1.25 - 0.55 * u);
        let tip = (root.0 + long * cos(a), root.1 + long * sin(a));
        t.taper(
            &[root, along(root, tip, 0.6), tip],
            0.52,
            0.22,
            if i % 2 == 0 { FEATHER } else { mix(FEATHER, SHADE, 0.55) },
        );
    }
    t.oval((0.0, 0.0), 2.75 + 0.12 * press, 2.05 - 0.16 * press, FEATHER);
    // the wing folded over its back, and the fluff it sits on
    t.taper(
        &[(-2.1, 0.75), (-0.7, 0.95), (0.95, 0.5)],
        0.72,
        0.2,
        mix(FEATHER, SHADE, 0.45),
    );
    t.oval((1.55, -0.95), 0.95, 0.8, FEATHER);
    fx.tool(t);
}

/// What it leaves on the page: the prints of its two feet, pressed into the paper, and bits of golden shell.
fn trodden(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let deep = s.on(LAID - 0.4, LAID);
    if deep > 0.0 {
        for (x, y) in FEET {
            let at = (c.0 + d * (STANDS.0 + x - 0.6), c.1 + STANDS.1 - y + 0.1);
            fx.press(&web(at, if d > 0.0 { PI + 0.12 } else { -0.12 }, 1.35), deep);
        }
    }
    if s.b > 3.9 {
        let mut pen = fx.paper();
        for i in 0..7u64 {
            let r = |j: u64| rnd(s.seed + 70 + i, j);
            let at = polar(c, TAU * (i as f64 + r(1)) / 7.0, 1.7 + 0.9 * r(2));
            let k = 0.16 + 0.14 * r(3);
            let bit: Vec<P> = (0..4)
                .map(|j| polar(at, TAU * (f64::from(j) + 0.6 * r(4 + j as u64)) / 4.0, k))
                .collect();
            pen.poly(&bit, mix(GOLD, WHITE, 0.25), 1.0);
        }
    }
}

/// The golden egg on the mat, and who comes out of it.
fn egg(fx: &mut Fx, s: &Strike, c: P, d: f64, popped: bool) {
    let age = s.since(LAID);
    if age < 0.0 {
        return;
    }
    let left = 1.0 - ei(s.on(4.0, 4.3));
    let sits = (c.0, c.1 + 0.1);
    let fall = seg(age, 0.0, FALLS);
    let drop = 1.3 * (1.0 - ei(fall));
    let squash = 0.16 * ring(age - FALLS, 5.0, 0.4);
    let at = (sits.0 - 1.3 * d * (1.0 - fall), sits.1 - drop);
    let rock = 0.13 * sin(26.0 * s.since(CRACKS - 0.1)) * bump(s.on(CRACKS - 0.1, OPENS_UP));
    let shape = |top: bool, half: bool| -> Vec<P> {
        let zag = |x: f64| {
            0.05 + if ((x + 9.0) * 3.4).floor().rem_euclid(2.0) < 0.5 {
                0.16
            } else {
                -0.12
            }
        };
        let mut pts: Vec<P> = (0..32)
            .map(|i| {
                let a = f64::from(i) * TAU / 32.0;
                let y = sin(a);
                (EGG.0 * cos(a) * (1.0 - 0.13 * y), EGG.1 * y)
            })
            .collect();
        if half {
            pts.retain(|p| if top { p.1 > 0.12 } else { p.1 < 0.0 });
            pts.sort_by(|p, q| {
                let side = |r: &P| (angle((0.0, 0.05), *r) + if top { 0.0 } else { TAU }).rem_euclid(TAU);
                side(p).total_cmp(&side(q))
            });
            let edge: Vec<P> = (0..=9)
                .map(|i| {
                    let x = lerp(-1.24, 1.24, f64::from(i) / 9.0);
                    (if top { x } else { -x }, zag(if top { x } else { -x }))
                })
                .collect();
            pts.extend(edge);
        }
        pts
    };
    let shiny = |t: &mut Tool, top: bool| {
        if top {
            t.oval((-0.5, 0.8), 0.22, 0.34, hex(0xfff3bd)).flat();
        }
    };
    let whole = s.b < OPENS_UP;
    if popped && s.b >= OPENS_UP - 0.05 {
        // nobody is left: somebody new
        let out = pop(s.on(OPENS_UP - 0.05, OPENS_UP + 0.2));
        let q = Chick {
            at: (c.0, c.1 + 1.0 - 0.7 * out),
            h: LOW,
            dir: if s.b < OPENS_UP + 0.3 { d } else { -d },
            step: 0.0,
            run: 0.0,
            wings: bump(s.on(OPENS_UP, OPENS_UP + 0.4)),
            tip: 0.0,
            eye: 1.0,
        };
        gosling(fx, &q, 1.1 * left);
    }
    if whole {
        let mut t = Tool::new(Place::facing(up(at, MID + 0.4 + drop), rock).scaled(1.0 + squash, 1.0 - squash));
        t.slab(&shape(true, false), GOLD).metal();
        shiny(&mut t, true);
        fx.tool(t);
        // the crack runs round it
        let u = s.on(CRACKS, OPENS_UP - 0.06);
        if u > 0.0 {
            let place = Place::facing(up(at, MID + 0.4), rock);
            let line: Vec<(P, f64)> = (0..=9)
                .map(|i| f64::from(i) / 9.0)
                .filter(|&v| v <= u)
                .map(|v| {
                    let x = lerp(-1.2, 1.2, v);
                    (
                        place.point((
                            x,
                            0.05 + if ((x + 9.0) * 3.4).floor().rem_euclid(2.0) < 0.5 {
                                0.16
                            } else {
                                -0.12
                            },
                        )),
                        0.055,
                    )
                })
                .collect();
            fx.band(MID + 0.45, line, EYE, 0.0, false, 1.0);
        }
        if age > FALLS {
            fx.dust((c.0, c.1 + 0.9), 1.9, seg(age - FALLS, 0.0, 0.35), s.seed + 61);
        }
        return;
    }
    // it opens: the lid flies off, the rest is a cup for a moment
    let v = s.on(OPENS_UP, 4.05);
    let lid = (c.0 + 2.5 * d * eo(v), c.1 - 0.6 - 2.6 * bump(0.12 + 0.8 * v) + 1.6 * v);
    let mut t = Tool::new(Place::facing(up(lid, MID + 1.6 * bump(v)), 2.6 * d * v).scaled(left, left));
    t.slab(&shape(true, true), GOLD).metal();
    shiny(&mut t, true);
    fx.tool(t);
    let sink = eio(s.on(3.8, 4.25));
    let mut t = Tool::new(
        Place::facing(up((sits.0, sits.1 + 0.4 * sink), MID + 0.4), 0.0).scaled(left, left * (1.0 - 0.35 * sink)),
    );
    t.slab(&shape(false, true), GOLD).metal();
    fx.tool(t);
}
