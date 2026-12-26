//! BASS TROMBONE's show ([`Show`]): its four attacks as Bar Fight's page draws them. In the opera the Stone Guest comes
//! in to the sound of trombones, and that is who comes here: a hooded figure of marble on a low plinth, calm, polite and
//! very heavy. Nobody ever sees him move: whenever the ball looks away or shuts its eyes he stands somewhere else.
//!
//! - Don't look now. (steps, plain hit): three endings, each about who is looking. **Behind you**: grandmother's footsteps. As
//!   long as your eyes are open he is stone; whenever you blink he is somewhere else. The plinth is empty; you look, and look;
//!   you blink: BONK. You blink: he is back on it, and admires the lamp; you blink: he is nearer, on one corner; you blink: he
//!   is beside you, on his head, his plinth on top. You do not dare to blink any more. **Do not blink**: eye to eye. Yours go
//!   red, and water; you blink: BONK. You stare again; and this time a lid of stone grinds down. **Caught**: you turn round too
//!   early. There he is, on one corner of his plinth; a pigeon sits down on him, and he falls on you like a tree, still in his
//!   pose. The pigeon walks up him, and on to your head.
//! - LV2 CONDOLENCES. (trap): the bell tolls and a stone wreath drops round you. Three small mourners come, each lays down a
//!   lily. You hop: you are still here! They bow the deeper. Then the slab comes, with your instrument on it.
//! - LV3 PIGEONS. (fan): they have been sitting on him. Now they sit on you, whump, flat; and one lays an egg. Out of it looks
//!   a chick; and sits down on you too.
//! - LOW SO SORRY. (wave): a marble giant rises behind you, sees you, and is well brought up: he bows. His forehead comes down
//!   on all of you. He is appalled, and apologises: with a bow. He comes up without his nose; you have it.

use bf_barfight::kit::Level;
use bf_core::dmath::{acos, atan2};
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, bump, cos, curve, dist, ei, eio, eo, fade, lerp, polar, pop, ring, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, DUST, Fx, HIGH, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Stand, Strike, Tool,
    WHITE, Wants, Wear, Worn, hex, jolt, mix, up,
};

use super::parts::Eyes;

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(dont_look_now).camera(Wants::Foes(1.6), -4.0, -0.5).hit(STONE),
    lv2: Act::new(condolences).marks(flowers).hit(CLONK).cold().keeps(souvenirs),
    lv3: Act::new(pigeons).marks(strutted).hit(WHUMP).cold().keeps(souvenirs),
    low: Act::new(so_sorry).marks(face_down).hit(BOOM).cold(),
    wears: Some(buried),
};

/// How marble hits: a small star, for his forehead is what one is to see; the ball's own start is the show's, for its eyes
/// go with it.
const STONE: Hit = Hit {
    star: 0.75,
    dust: 0.8,
    jolt: 0.0,
    ..Hit::FULL
};

/// A ring of stone clonks down round the ball.
const CLONK: Hit = Hit {
    star: 0.0,
    light: 0.6,
    dust: 1.2,
    jolt: 0.0,
    ..Hit::FULL
};
/// A fat pigeon sits down on it.
const WHUMP: Hit = Hit {
    star: 0.0,
    light: 0.4,
    dust: 0.8,
    jolt: 0.0,
    ..Hit::FULL
};
/// A forehead as big as a house.
const BOOM: Hit = Hit {
    star: 0.9,
    dust: 1.3,
    jolt: 0.0,
    ..Hit::FULL
};

// ---- the Stone Guest

/// His marble, its shaded side and its deepest folds; the dark in his hood, and what looks out of it.
const MARBLE: Col = hex(0xe6f0f0);
const SHADE: Col = hex(0x9db2c8);
const DEEP: Col = hex(0x48607c);
const HOLLOW: Col = hex(0x232c40);
const SLIT: Col = hex(0xfff3c4);

/// How he stands. His own points are balls at `k` 1: x the way he faces, y up from the middle of his hem.
#[derive(Clone, Copy)]
struct Guest {
    foot: P,
    /// How high he is over the page: behind the balls or before them.
    h: f64,
    k: f64,
    /// Which way he faces: 1 to the right, -1 to the left.
    face: f64,
    /// How far he is tipped over, stiff, the way he faces (radians), round the corner of his plinth at this x.
    lean: f64,
    corner: f64,
    /// How far he is bent forward from the waist, seen from the side (radians).
    bow: f64,
    /// Where he looks, -1 to 1 ahead and up, and how far the slits in his hood are open: 1 as always.
    look: P,
    open: f64,
    /// How far the slits are two round eyes that stare, 0 to 1; and how far the lid of stone over the near one is down.
    stares: f64,
    winks: f64,
    /// Whether he stands on his plinth, or only on the slab he is hewn with.
    plinth: bool,
}

/// Where he bends, and over how long a stretch; the middle of his hood.
const WAIST: f64 = 1.1;
const BENDS: f64 = 1.2;
const HOOD: f64 = 3.05;
/// How high his plinth is, and half as wide.
const PLINTH: (f64, f64) = (0.72, 1.62);
/// How big he is as he comes for a ball.
const TALL: f64 = 0.9;

impl Guest {
    /// Upright on his plinth.
    fn at(foot: P, face: f64) -> Guest {
        Guest {
            foot,
            h: MID - 0.1,
            k: TALL,
            face,
            lean: 0.0,
            corner: 0.0,
            bow: 0.0,
            look: (0.0, 0.0),
            open: 1.0,
            stares: 0.0,
            winks: 0.0,
            plinth: true,
        }
    }

    /// Upside down on his hood, which stands on the page at `at`, his plinth on top; `k` big.
    fn head_over(at: P, face: f64, k: f64) -> Guest {
        let tall = k * (HOOD + 1.05 + 2.0 * PLINTH.0);
        Guest {
            k,
            lean: PI,
            ..Guest::at((at.0, at.1 - tall), face)
        }
    }

    /// Where his point (`x`, `y`) is when he is bent.
    fn bent(&self, (x, y): P) -> P {
        if y <= WAIST {
            return (x, y);
        }
        if self.bow == 0.0 {
            return (x, y);
        }
        const N: i32 = 8;
        let turned = |y: f64| self.bow * seg(y, WAIST, WAIST + BENDS);
        let step = (y - WAIST) / f64::from(N);
        let (mut sx, mut sy) = (0.0, WAIST);
        for i in 0..N {
            let a = turned(WAIST + step * (f64::from(i) + 0.5));
            sx += step * sin(a);
            sy += step * cos(a);
        }
        let a = turned(y);
        (sx + x * cos(a), sy - x * sin(a))
    }

    /// His page: tipped round the corner he stands on.
    fn place(&self) -> Place {
        let roll = self.lean * self.face;
        let low = if self.plinth { PLINTH.0 } else { 0.0 };
        let (c, s) = (cos(roll), sin(roll));
        // (the corner stays where it is)
        let (px, py) = (self.corner * self.face * self.k, low * self.k);
        let at = (
            self.foot.0 + px - (px * c - py * s),
            self.foot.1 + py - (px * s + py * c),
        );
        Place::facing(up(at, self.h), roll).scaled(self.face * self.k, self.k)
    }

    /// The page point of his own point `p`.
    fn point(&self, p: P) -> P {
        self.place().point(self.bent(p))
    }

    /// The top of his hood, where a pigeon sits, a little to the back.
    fn crown(&self) -> P {
        self.point((-0.05, HOOD + 1.0))
    }

    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let mut t = Tool::new(self.place());
        if self.plinth {
            plinth(&mut t);
        } else {
            t.bar(-1.52, -0.34, 1.52, 0.06, mix(MARBLE, SHADE, 0.35));
        }
        self.cloak(&mut t);
        self.hood(&mut t);
        fx.tool(t);
    }

    /// His cloak, from its hem to under the hood.
    fn cloak(&self, t: &mut Tool) {
        let bend = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| self.bent(p)).collect() };
        // (half as wide as that at each height)
        const SIDE: [P; 11] = [
            (1.36, 0.0),
            (1.28, 0.28),
            (1.08, 0.75),
            (0.96, 1.1),
            (0.92, 1.4),
            (0.93, 1.7),
            (0.95, 1.95),
            (0.9, 2.2),
            (0.74, 2.42),
            (0.6, 2.55),
            (0.5, 2.75),
        ];
        let mut cloak: Vec<P> = SIDE.to_vec();
        cloak.extend(SIDE.iter().rev().map(|p| (-p.0, p.1)));
        t.slab(&bend(&cloak), MARBLE);
        // the side away from the lamp
        let mut shade: Vec<P> = SIDE.iter().map(|p| (-p.0 + 0.05, p.1 + 0.04)).collect();
        shade.extend(SIDE.iter().rev().map(|p| (-0.5 * p.0, p.1 + 0.04)));
        t.slab(&bend(&shade), SHADE).flat();
        // its folds, and an old crack
        let k = self.k;
        for (x0, x1, y1, w) in [
            (-0.02, 0.0, 1.75, 0.085),
            (0.5, 0.38, 1.95, 0.085),
            (0.96, 0.72, 1.3, 0.07),
        ] {
            let pts: Vec<P> = (0..=6)
                .map(|i| f64::from(i) / 6.0)
                .map(|u| (lerp(x0, x1, u), lerp(0.06, y1, u)))
                .collect();
            t.taper(&bend(&pts), w * k, 0.03 * k, DEEP).flat();
        }
        let crack = [(-0.98, 0.0), (-0.72, 0.32), (-0.86, 0.6), (-0.6, 0.95)];
        t.taper(&bend(&crack), 0.06 * k, 0.025 * k, INK).flat();
    }

    /// His hood: a horn's bell, its rolled lip toward us, and in it nothing but the dark and two slits of light.
    fn hood(&self, t: &mut Tool) {
        let k = self.k;
        let to = |(x, y): P| self.bent((x, HOOD + y));
        let shape = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| to(p)).collect() };
        // (the back of it hangs in a fold on his shoulders)
        const BACK: [P; 14] = [
            (0.66, -0.62),
            (0.92, -0.3),
            (0.98, 0.08),
            (0.9, 0.46),
            (0.66, 0.8),
            (0.3, 1.0),
            (-0.1, 1.05),
            (-0.5, 0.94),
            (-0.82, 0.66),
            (-1.0, 0.28),
            (-1.06, -0.15),
            (-1.0, -0.6),
            (-0.7, -0.86),
            (0.0, -0.8),
        ];
        t.slab(&shape(&BACK), MARBLE);
        t.slab(
            &shape(&[
                (-0.5, 0.88),
                (-0.78, 0.62),
                (-0.95, 0.26),
                (-1.0, -0.16),
                (-0.94, -0.56),
                (-0.7, -0.78),
                (-0.5, -0.4),
                (-0.62, 0.1),
                (-0.52, 0.55),
            ]),
            SHADE,
        )
        .flat();
        let turn = self.look.0;
        let c = (0.08 + 0.2 * turn, -0.06 + 0.12 * self.look.1);
        let (rx, ry) = (0.7 - 0.08 * turn.abs(), 0.8);
        t.slab(&shape(&oval(c, rx + 0.09, ry + 0.09)), DEEP).flat();
        t.slab(&shape(&oval(c, rx + 0.02, ry + 0.02)), WHITE).flat();
        t.slab(&shape(&oval((c.0 + 0.02, c.1 - 0.02), rx - 0.14, ry - 0.13)), HOLLOW)
            .flat();
        if self.stares > 0.0 {
            self.stare(t, c, &to);
            return;
        }
        for x in [-0.21, 0.21] {
            let e = (c.0 + x + 0.17 * turn, c.1 + 0.04 + 0.2 * self.look.1);
            let long = 0.09 - 0.02 * turn.abs();
            let r = 0.082 * self.open;
            t.taper(&[to((e.0 - long, e.1)), to((e.0 + long, e.1))], r * k, r * k, SLIT)
                .flat();
        }
    }

    /// Two round eyes of light in his hood, its opening's middle at `c`; they do not blink, being stone: but the near one has
    /// a lid all the same, of marble, and heavy.
    fn stare(&self, t: &mut Tool, c: P, to: &impl Fn(P) -> P) {
        let k = self.k;
        for x in [-0.27, 0.27] {
            // (the near one is a good deal bigger: that is the one with the lid)
            let near = if x > 0.0 { 1.42 } else { 1.0 };
            let e = (c.0 + x * (0.9 + 0.1 * near) + 0.03 * self.look.0, c.1 + 0.02);
            let (rx, ry) = (0.25 * near * self.stares, 0.34 * near * self.stares);
            let shape = |pts: Vec<P>| -> Vec<P> { pts.into_iter().map(to).collect() };
            let pupil = (e.0 + 0.09 * self.look.0, e.1 + 0.12 * self.look.1);
            t.slab(&shape(oval(e, rx, ry)), SLIT)
                .flat()
                .dot(to(pupil), 0.115 * near * k, INK)
                .flat();
            if x > 0.0 && self.winks > 0.0 {
                // (a crescent of the eye stays under it: so one sees that it is a lid)
                let edge = e.1 + ry - 1.62 * ry * self.winks;
                let lid = oval(e, 1.24 * rx, 1.2 * ry).into_iter().map(|p| (p.0, p.1.max(edge)));
                t.slab(&shape(lid.collect()), mix(SHADE, DEEP, 0.12));
                let half = 1.24 * rx;
                t.taper(
                    &shape(vec![(e.0 - half, edge), (e.0, edge - 0.07), (e.0 + half, edge)]),
                    0.09 * k,
                    0.09 * k,
                    mix(MARBLE, SHADE, 0.4),
                );
            }
        }
    }
}

/// His plinth: two low steps of darker stone, its top at y 0.
fn plinth(t: &mut Tool) {
    let (high, half) = PLINTH;
    let low = -high;
    t.bar(-half, low, half, low + 0.36, mix(MARBLE, SHADE, 0.5)).bar(
        -half + 0.2,
        low + 0.36,
        half - 0.2,
        0.0,
        mix(MARBLE, SHADE, 0.25),
    );
}

/// The plinth with nobody on it, tipped by `roll`: a pale round where he stood.
fn bare_plinth(fx: &mut Fx, foot: P, k: f64, roll: f64) {
    let mut t = Tool::new(Place::facing(up(foot, MID - 0.2), roll).scaled(k, k));
    plinth(&mut t);
    t.oval((0.0, 0.02), 1.3, 0.2, DEEP)
        .flat()
        .oval((0.0, 0.03), 1.18, 0.14, WHITE)
        .flat();
    fx.tool(t);
}

/// What of `list`, each from its beat on, holds at the beat `b`: he is there, and then he is there; nobody sees between.
fn cut<T: Copy>(b: f64, list: &[(f64, T)]) -> Option<T> {
    list.iter().rev().find(|(from, _)| b >= *from).map(|&(_, what)| what)
}

// ---- the ball he comes for

/// How its eyes are from a beat on: where they look (to the enemy's side and up), how far open, how big.
#[derive(Clone, Copy)]
struct Gaze(f64, P, f64, f64);

/// The ball that is struck, and what happens to it.
struct Victim<'a> {
    ball: Option<usize>,
    at: P,
    /// How far from its middle what falls on it is held up: its rim's distance, or its dome's.
    rim: f64,
    lid: Col,
    /// All that hits it in this turn.
    blows: Vec<&'a Blow>,
    /// The beat it bursts on, if it does.
    pops: Option<f64>,
}

impl<'a> Victim<'a> {
    /// The one the turn is meant for.
    fn of(s: &'a Strike) -> Victim<'a> {
        let first = s.blows.iter().find(|b| b.slot == 0);
        let at = first.map_or(s.to, |b| b.at);
        let ball = (first.map(|b| b.ball)).or_else(|| s.foes.iter().find(|f| dist(f.at, at) < 0.1).map(|f| f.ball));
        Victim::new(s, ball, at)
    }

    /// The ball `ball` at `at`.
    fn new(s: &'a Strike, ball: Option<usize>, at: P) -> Victim<'a> {
        let blows: Vec<&Blow> = s.blows.iter().filter(|b| Some(b.ball) == ball).collect();
        let glass = blows.first().map_or(hex(0xd8d0c0), |b| b.glass);
        Victim {
            ball,
            at,
            rim: if blows.first().is_some_and(|b| b.shielded) {
                1.8
            } else {
                1.0
            },
            lid: mix(glass, INK, 0.42),
            pops: blows.iter().find(|b| b.popped).map(|b| 0.5 * b.slot as f64),
            blows,
        }
    }

    /// Whether it is there at the beat `b`.
    fn stands(&self, b: f64) -> bool {
        self.ball.is_some() && self.pops.is_none_or(|p| b < p)
    }

    /// Poses it, with what the blows do to it, and draws its eyes where that puts them.
    fn plays(&self, fx: &mut Fx, s: &Strike, pose: Pose, eyes: Option<Eyes>) {
        let Some(ball) = self.ball.filter(|_| self.stands(s.b)) else {
            return;
        };
        fx.pose(ball, pose);
        let (mut at, mut h) = ((self.at.0 + pose.off.0, self.at.1 + pose.off.1), MID + 0.3 + pose.lift);
        let (mut size, mut roll) = (pose.size, pose.roll);
        for b in self.blows.iter().filter(|b| b.landed() && !b.shielded) {
            let hit = jolt(b, 1.0);
            // (what the rules add to a turn the page does itself)
            if b.kind == HitKind::Own {
                fx.pose(ball, hit);
            }
            at = (at.0 + hit.off.0, at.1 + hit.off.1);
            (h, size, roll) = (h + hit.lift, size * hit.size, roll + hit.roll);
        }
        if let Some(eyes) = eyes {
            eyes.draw(fx, up(at, h), size, roll.to_radians());
        }
    }

    /// Its eyes at the beat `b`, as `list` has them; `d` 1 where the enemy's side lies on the left of it.
    fn eyes(&self, s: &Strike, list: &[Gaze]) -> Eyes {
        let i = list.iter().rposition(|g| s.b >= g.0).unwrap_or(0);
        let now = list[i];
        let was = if i > 0 { list[i - 1] } else { now };
        // (they shut at once, and turn quickly)
        let u = if now.2 == 0.0 {
            1.0
        } else {
            eo(seg(s.b, now.0, now.0 + 0.16))
        };
        Eyes {
            look: (-s.dir() * lerp(was.1.0, now.1.0, u), lerp(was.1.1, now.1.1, u)),
            open: lerp(was.2, now.2, u),
            wide: lerp(was.3, now.3, u),
            lid: self.lid,
        }
    }
}

/// Dust as stone is set down on the page, `age` seconds ago.
fn dusty(fx: &mut Fx, at: P, r: f64, age: f64, seed: u64) {
    if age >= 0.0 {
        fx.dust(at, r, seg(age, 0.0, 0.5), seed);
    }
}

// ---- Don't look now.

fn dont_look_now(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let v = Victim::of(s);
    match s.nth % 3 {
        0 => behind_you(fx, s, &v),
        1 => do_not_blink(fx, s, &v),
        _ => caught(fx, s, &v),
    }
}

/// Where his plinth stands to begin with, where it is when he is caught on his way, and where he ends, on his hood; and how
/// big he is there: he comes nearer.
const FAR: (P, f64) = ((3.5, 1.5), 0.7);
const MIDWAY: (P, f64) = ((3.3, 1.75), 0.82);
const BESIDE: (P, f64) = ((2.05, 1.75), 0.8);

/// How much lower than elsewhere he has to keep at a ball in the page's upper row, 0 to 1: the bars lie over what is
/// higher up.
fn low_roof(c: P) -> f64 {
    1.0 - seg(c.1, 4.6, 6.4)
}

/// The lids of the one he comes for: shut from the one beat to the other. In each of them he is somewhere else: behind it;
/// back on his plinth; on his way; beside it.
const BLINKED: [(f64, f64); 5] = [(-3.25, -3.02), (-0.25, 0.0), (0.0, 0.7), (1.23, 1.46), (1.98, 2.21)];

/// The first time: grandmother's footsteps. As long as you look he is stone; you blink, and he is gone from his plinth. You
/// look, and look; you blink: BONK. And three times more: he stands there; he is on his way; he is beside you, and has got it
/// upside down. You had better not blink any more.
fn behind_you(fx: &mut Fx, s: &Strike, v: &Victim) {
    let d = s.dir();
    let c = v.at;
    let by = |p: P| (c.0 - d * p.0, c.1 + p.1);
    let gone = v.pops == Some(0.0);
    let away = v.rim - 1.0;
    let low = low_roof(c);
    let far = by((FAR.0.0, FAR.0.1 + 0.6 * low));
    let stands = Guest {
        k: FAR.1,
        ..Guest::at(far, d)
    };
    let behind = Guest {
        plinth: false,
        h: MID + 0.5,
        look: (0.5, -0.4),
        ..Guest::at(by((2.7 + away, 1.35 + 0.3 * low - away)), d)
    };
    let bows = Guest {
        bow: 1.5,
        look: (0.5, -0.2),
        ..behind
    };
    // on his hood, his face at the page's lower edge: beside you, or where you were
    let (on_head, k) = if gone {
        ((0.0, 2.1 + 0.6 * low), 0.76)
    } else {
        (
            (BESIDE.0.0 + 0.8 * away, BESIDE.0.1 + 1.35 * low),
            BESIDE.1 - 0.12 * low,
        )
    };
    let turned = Guest {
        look: (0.0, 0.5),
        ..Guest::head_over(by(on_head), d, k)
    };
    let mut poses = vec![
        (-4.0, Some(stands)),
        (-3.12, None),
        (-0.12, Some(behind)),
        (-0.03, Some(bows)),
    ];
    let mut set_down = vec![(-4.0, far)];
    if gone {
        poses.push((0.95, Some(turned)));
        set_down.push((0.95, by((0.0, on_head.1 - 0.1))));
    } else {
        // (it is a fine lamp)
        let lamp = Guest {
            look: (0.6, 1.0),
            bow: -0.4,
            face: -d,
            ..stands
        };
        let steps = Guest {
            k: MIDWAY.1,
            lean: 0.4,
            corner: PLINTH.1,
            look: (0.4, 0.0),
            open: 1.7,
            ..Guest::at(by((MIDWAY.0.0 + 0.5 * away, MIDWAY.0.1 + 0.6 * low)), d)
        };
        poses.extend([(0.62, Some(lamp)), (1.37, Some(steps)), (2.12, Some(turned))]);
        set_down.extend([
            (0.62, far),
            (1.37, (steps.foot.0 + 1.0 * d, steps.foot.1)),
            (2.12, by((on_head.0, on_head.1 - 0.1))),
        ]);
    }
    let here = cut(s.b, &poses).flatten();
    if here.is_none_or(|g| !g.plinth) {
        bare_plinth(fx, far, FAR.1, 0.0);
    }
    if let Some(g) = here {
        g.draw(fx);
    }
    for (b, p) in set_down {
        dusty(fx, (p.0, p.1 + 0.4), 1.3, s.since(b), s.seed + 1);
    }
    // something heavy has come down beside you; and nobody is there
    dusty(fx, by((2.3 + away, 1.2)), 1.1, s.since(-1.0), s.seed + 5);
    let lands = if gone { 1.4 } else { 3.0 };
    if s.b >= lands - 0.5 && s.b >= if gone { 0.95 } else { 2.12 } {
        // it does not mind which end of him is up
        let on = turned.point((0.0, -PLINTH.0));
        let u = s.on(lands - 0.5, lands);
        let from = (on.0 - 5.0 * d, on.1 + 0.6);
        let line = curve(from, (on.0 - 1.8 * d, on.1 - 1.7), on, 12);
        let mut p = Pigeon::at(up(along_path(&line, eo(u)).0, MID + 0.9), d);
        p.k = 0.8;
        p.wings = (u < 1.0).then_some(sin(38.0 * s.t));
        p.flat = 0.5 * fade(s.since(lands), 0.3) * f64::from(u >= 1.0);
        p.sits = s.on(lands + 0.1, lands + 0.3);
        p.draw(fx);
    }
    // its eyes are on him, or on where he was; and he is never there but after its lids were shut
    let looks = [
        Gaze(-4.0, (1.0, -0.1), 1.0, 1.0),
        Gaze(-3.0, (1.0, -0.2), 1.0, 1.4),
        Gaze(-2.0, (-1.0, 0.0), 1.0, 1.3),
        Gaze(-1.5, (1.0, 0.3), 1.0, 1.3),
        Gaze(-0.95, (1.0, -0.2), 1.0, 1.5),
        Gaze(0.7, (1.0, 0.0), 1.0, 1.5),
        Gaze(1.46, (1.0, 0.25), 1.0, 1.6),
        Gaze(2.21, (1.0, -0.4), 1.0, 1.7),
        Gaze(3.0, (0.9, 0.8), 1.0, 1.6),
        Gaze(3.3, (1.0, -0.2), 1.0, 1.95),
    ];
    let mut eyes = v.eyes(s, &looks);
    if BLINKED.iter().any(|&(shut, open)| (shut..open).contains(&s.b)) {
        (eyes.open, eyes.wide) = (0.0, 1.35);
    }
    // his forehead lies on it till he is gone; and it starts whenever it finds him, away from him
    let under = s.on(0.0, 0.05) * (1.0 - eo(s.on(0.62, 0.75)));
    let starts: f64 = [(-0.95, 0.5), (0.75, 0.7), (1.5, 0.85), (2.25, 1.0)]
        .iter()
        .map(|&(b, by)| by * bump(s.on(b, b + 0.3)))
        .sum();
    let dares = s.on(3.3, 3.5);
    let pose = Pose {
        off: (
            d * (0.3 * starts + 0.12 * under) + 0.045 * dares * sin(70.0 * s.t),
            0.16 * under - 0.3 * starts,
        ),
        squash: -0.16 * under,
        way: PI / 2.0,
        ..Pose::REST
    };
    v.plays(fx, s, pose, Some(eyes));
    if v.stands(s.b) && dares > 0.0 {
        let at = up((c.0 + pose.off.0, c.1 + pose.off.1), MID + 0.35);
        sore(fx, at, eyes.wide, 0.0, 1.5 * pop(s.on(3.3, 3.5)), s.seed);
    }
}

/// What staring does to the eyes of a ball at `at`, `wide` as they are: they go `red` (0 to 1), and `wet`.
fn sore(fx: &mut Fx, at: P3, wide: f64, red: f64, wet: f64, seed: u64) {
    if red <= 0.0 && wet <= 0.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let c = (side * 0.36 * wide.max(1.0), 0.12);
        let veins: &[f64] = if red > 0.0 { &[0.7, 2.4, 4.1, 5.6] } else { &[] };
        for (j, an) in veins.iter().enumerate() {
            let a = an + 0.3 * rnd2(seed, (10 * i + j) as u64);
            let rim = |a: f64, r: f64| (c.0 + 0.27 * wide * r * cos(a), c.1 + 0.31 * wide * r * sin(a));
            t.taper(
                &[rim(a, 0.98), rim(a + 0.16, 0.82), rim(a - 0.1, 0.64)],
                0.042 * red,
                0.02 * red,
                hex(0xe8304a),
            )
            .flat();
        }
        if wet > 0.0 {
            let y = c.1 - 0.33 * wide;
            let x = c.0 + 0.12 * side;
            t.slab(
                &[
                    (x, y + 0.3 * wet),
                    (x + 0.2 * wet, y - 0.12 * wet),
                    (x, y - 0.32 * wet),
                    (x - 0.2 * wet, y - 0.12 * wet),
                ],
                hex(0x7cc4ff),
            )
            .dot((x, y - 0.14 * wet), 0.21 * wet, hex(0x7cc4ff))
            .dot((x - 0.07 * wet, y - 0.08 * wet), 0.07 * wet, WHITE)
            .flat();
        }
    }
    fx.tool(t);
}

/// When it is he who blinks, whether anybody is left to see it or not; and when his lid begins to come down: it is heavy,
/// and sticks on its way.
const BLINKS: f64 = 3.0;
const GRINDS: f64 = 2.42;

/// The second time: eye to eye. You blink, and that was that; so you stare again; and this time it is he.
fn do_not_blink(fx: &mut Fx, s: &Strike, v: &Victim) {
    let d = s.dir();
    let c = v.at;
    let away = v.rim - 1.0;
    let foot = (c.0 - d * (2.95 + away), c.1 + 1.75);
    let stares = Guest {
        bow: 0.62,
        look: (1.0, -0.1),
        h: MID + 0.4,
        stares: 1.0,
        winks: 0.34 * eo(s.on(GRINDS, GRINDS + 0.1))
            + 0.22 * eo(s.on(2.7, 2.78))
            + 0.44 * ei(s.on(BLINKS - 0.1, BLINKS)),
        ..Guest::at(foot, d)
    };
    let bonks = Guest {
        bow: 1.5,
        stares: 0.0,
        ..stares
    };
    let back = if v.pops.is_some() { 0.5 } else { 0.7 };
    if let Some(g) = cut(s.b, &[(-9.0, stares), (0.0, bonks), (back, stares)]) {
        g.draw(fx);
        dusty(fx, (foot.0, foot.1 + 0.55), 1.6, s.since(-4.0), s.seed + 1);
        if s.b >= BLINKS {
            // a lid of stone, and it has not been used for some time
            let eye = g.point((0.6, HOOD - 0.1));
            let age = s.since(BLINKS);
            fx.chips(
                up((eye.0, eye.1 + 0.4), MID + 0.9),
                Some(PI / 2.0),
                age,
                0.6,
                5,
                4.0,
                MARBLE,
                s.seed + 3,
            );
            for (i, x) in [-0.45, 0.05, 0.5].into_iter().enumerate() {
                let u = seg(age, 0.03 * i as f64, 0.75);
                if u > 0.0 && u < 1.0 {
                    let at = (eye.0 + 1.5 * x * eo(u), eye.1 + 0.35 + (0.9 - x.abs()) * u);
                    fx.puff(up(at, MID + 0.9), 0.42, hex(0xf2ead8), u, s.seed + 4 + i as u64);
                }
            }
        }
    }
    // the eyes of one that burst hang there, and go on staring
    let hang = v.pops.map(|p| (s.b - p, f64::max(1.6, p + 0.75) - p));
    if let Some((b, shuts)) = hang.filter(|&(b, shuts)| (0.12..shuts + 0.27).contains(&b)) {
        let k = 1.0 - ei(seg(b, shuts + 0.15, shuts + 0.27));
        let eyes = Eyes {
            look: (-d, 0.0),
            open: 1.0 - f64::from(b > shuts),
            wide: 1.45 * k,
            lid: v.lid,
        };
        let at = up((c.0 - 0.25 * d, c.1 + 0.15 + 0.04 * sin(5.0 * s.t)), MID + 0.6);
        eyes.draw(fx, at, 1.0, 0.0);
        if b < shuts {
            sore(fx, at, 1.45, 1.0, 0.0, s.seed);
        }
    }
    let list = [
        Gaze(-4.0, (1.0, 0.0), 1.0, 1.0),
        Gaze(-3.0, (1.0, 0.0), 1.0, 1.3),
        Gaze(-2.0, (1.0, 0.0), 1.0, 1.55),
        Gaze(-1.0, (1.0, 0.0), 1.0, 1.8),
        Gaze(-0.5, (0.0, 0.0), 0.0, 1.0),
        Gaze(0.9, (1.0, 0.9), 0.55, 1.0),
        Gaze(1.5, (1.0, 0.5), 0.35, 1.0),
        Gaze(2.0, (1.0, 0.0), 1.0, 1.6),
        Gaze(2.5, (1.0, 0.0), 1.0, 1.85),
        // (did you see that?)
        Gaze(3.4, (0.0, 0.0), 0.62, 1.15),
    ];
    let eyes = v.eyes(s, &list);
    // it leans in, and trembles; is flat; comes up from the page for another go; and hops
    let strains = [(-1.0, -0.5), (2.45, 3.0)].iter().any(|&(a, b)| (a..b).contains(&s.b));
    let lean = eo(s.on(-4.0, -3.7)) * (1.0 - s.on(-0.5, -0.4)) + eo(s.on(2.0, 2.2)) * (1.0 - s.on(3.2, 3.4));
    let flat = eo(s.on(0.0, 0.1)) * (1.0 - pop(s.on(1.95, 2.2)));
    let shake = if strains { 0.045 * sin(70.0 * s.t) } else { 0.0 };
    let hop = bump(s.on(3.4, 3.62)) + 0.6 * bump(s.on(3.62, 3.8));
    let pose = Pose {
        off: (d * (0.35 * flat - 0.12 * lean) + shake, 0.3 * flat - 0.35 * hop),
        squash: -0.2 * flat,
        way: PI / 2.0,
        roll: d * 14.0 * flat,
        ..Pose::REST
    };
    v.plays(fx, s, pose, Some(eyes));
    if v.stands(s.b) && eyes.open > 0.9 {
        let red = (s.on(-2.0, -1.8).min(1.0 - s.on(-0.5, -0.45))).max(s.on(2.0, 2.15) * (1.0 - s.on(3.3, 3.4)));
        let wet = if s.b < 0.0 {
            pop(s.on(-1.0, -0.75))
        } else {
            pop(s.on(2.45, 2.65)) * (1.0 - s.on(3.3, 3.4))
        };
        let at = up((c.0 + pose.off.0, c.1 + pose.off.1), MID + 0.35);
        sore(fx, at, eyes.wide, red, wet, s.seed);
    }
    if v.ball.is_some() && v.stands(-0.5) {
        // what the blink squeezes out
        fx.splash(
            up((c.0, c.1 + 0.4), MID + 0.5),
            None,
            s.since(-0.5),
            0.5,
            6,
            5.0,
            hex(0x7cc4ff),
            s.seed + 7,
        );
    }
}

/// How far he is tipped as he is caught on one corner of his plinth, and as he lies on the bare page.
const TIPPED: f64 = 0.32;
const LYING: f64 = 1.52;

/// The third time you turn round too early. There he is, on one corner of his plinth; and he holds.
fn caught(fx: &mut Fx, s: &Strike, v: &Victim) {
    let d = s.dir();
    let c = v.at;
    // the corner he tips over, and how far, for his head to come down on yours
    let below = 0.75 + 0.95 * low_roof(c);
    let rest = (-0.5, -1.15 - 0.85 * (v.rim - 1.0));
    let (arm, own) = {
        let (x, y) = (PLINTH.1 * TALL, (HOOD + PLINTH.0) * TALL);
        ((x * x + y * y).sqrt(), atan2(x, y))
    };
    let high = (below - rest.1) / arm;
    let tips = own + acos(high);
    let corner = rest.0 - arm * (1.0 - high * high).max(0.0).sqrt();
    let flat = v.pops.map_or(0.0, |p| ei(s.on(p + 0.2, p + 0.45)));
    let at = |x: f64, lean: f64| Guest {
        lean,
        corner: PLINTH.1 * lean.signum(),
        h: MID + 0.5,
        ..Guest::at(
            (
                c.0 + d * (corner - PLINTH.1 * TALL - x),
                c.1 + below - PLINTH.0 * TALL + 1.3 * low_roof(c) * flat,
            ),
            d,
        )
    };
    let falls = ei(s.on(-0.45, 0.0));
    let creak = s.on(-1.0, -0.9);
    let wobble = 0.035 * ring(s.since(-2.0), 4.0, 0.5) + 0.05 * ring(s.since(-1.0), 5.0, 0.6);
    let tip = lerp(TIPPED + 0.09 * creak + wobble, tips, falls) + (LYING - tips) * flat
        - 0.05 * bump(s.on(0.5, 0.7)) * (1.0 - flat);
    // as long as nobody looks he comes on: corner, corner
    let g = cut(
        s.b,
        &[
            (-9.0, at(2.44, 0.0)),
            (-3.6, at(1.64, 0.2)),
            (-3.3, at(0.84, -0.2)),
            (-3.02, at(0.0, tip)),
        ],
    )
    .unwrap_or(at(0.0, tip));
    g.draw(fx);
    // the pigeon: down on his hood; off as he falls; down on his plinth, up him, and on to your head
    let hood = g.crown();
    let h = MID + 0.9;
    let mut p = Pigeon::at(up(hood, h), d);
    let flap = sin(38.0 * s.t);
    if s.b < -2.6 {
        // (nobody yet)
    } else if s.b < -2.0 {
        let u = s.on(-2.6, -2.0);
        let line = curve((c.0 - 1.5 * d, c.1 - 6.5), (hood.0 + 0.5 * d, hood.1 - 2.5), hood, 12);
        p.at = up(along_path(&line, u).0, h);
        p.face = -d;
        p.wings = Some(flap);
        p.draw(fx);
    } else if s.b < -0.35 {
        p.face = -d;
        p.sits = 0.35 * bump(s.on(-2.0, -1.7));
        p.nod = (0.12 * ring(s.since(-1.0), 3.0, 0.6), 0.0);
        p.draw(fx);
    } else if s.b < 0.3 || s.b >= 0.55 {
        // the back of him, from the plinth to the hood, as he lies
        let ridge = [(-1.6, -0.3), (-1.12, 0.55), (-0.96, 1.4), (-0.96, 2.2), (-1.08, 2.95)];
        let walk: Vec<P> = ridge.iter().map(|&q| g.point(q)).collect();
        let far = (c.0 - 6.5 * d, c.1 - 2.6);
        if s.b < 0.3 {
            let up_there = (hood.0 - 3.0 * d, hood.1 - 4.5);
            p.at = up(along(hood, up_there, eo(s.on(-0.35, 0.3))), h + 1.5);
            p.wings = Some(flap);
        } else if s.b < 1.0 {
            let u = s.on(0.55, 1.0);
            let line = curve(far, (walk[0].0 - 0.6 * d, walk[0].1 - 1.8), walk[0], 12);
            p.at = up(along_path(&line, eo(u)).0, h);
            p.wings = Some(flap);
        } else if v.pops.is_some() {
            // nobody under him: it sits down on him, in the middle
            let u = s.on(1.0, 1.4);
            p.at = up(along_path(&walk, 0.5 * u).0, h);
            p.nod = (0.14 * sin(3.0 * TAU * u), 0.0);
            p.sits = s.on(1.45, 1.6);
            p.fluff = 0.8 * pop(s.on(1.6, 1.8));
        } else {
            // (two steps and a stop on every half beat; and the last step is a hop)
            let u: f64 = [1.0, 1.5, 2.0, 2.5]
                .iter()
                .map(|&b| 0.25 * eio(s.on(b, b + 0.35)))
                .sum();
            let hop = s.on(2.8, 3.0);
            let on = (c.0 + 0.82 * d, c.1 - 0.42 - 0.85 * (v.rim - 1.0));
            let q = along(along_path(&walk, u).0, on, hop);
            p.at = up((q.0, q.1 - 0.5 * bump(hop)), h);
            let steps = 8.0 * TAU * u;
            p.nod = (0.14 * sin(steps), 0.0);
            p.roll = 0.06 * sin(0.5 * steps);
            p.wings = (hop > 0.0 && hop < 1.0).then_some(flap);
            // (and round it turns, to look him in the face)
            p.face = d * cos(PI * eio(s.on(3.15, 3.35)));
            p.k = lerp(1.0, 0.88, hop);
            p.sits = s.on(3.4, 3.55);
            p.fluff = 0.4 * pop(s.on(3.45, 3.6));
            p.flat = 0.4 * fade(s.since(3.0), 0.3) * f64::from(hop >= 1.0);
        }
        p.draw(fx);
    }
    let eyes = v.eyes(
        s,
        &[
            Gaze(-4.0, (-1.0, 0.4), 1.0, 1.0),
            Gaze(-3.02, (1.0, 0.3), 1.0, 1.25),
            Gaze(-1.95, (0.9, 0.8), 1.0, 1.1),
            Gaze(-1.0, (0.9, 0.7), 1.0, 1.45),
            Gaze(0.0, (0.0, 0.0), 0.0, 1.0),
            Gaze(0.7, (0.4, 1.0), 0.8, 1.0),
            Gaze(1.05, (1.0, 0.7), 0.8, 1.0),
            Gaze(2.0, (0.8, 1.0), 0.7, 1.0),
            Gaze(3.0, (-0.5, 1.0), 0.85, 1.1),
            Gaze(3.5, (0.0, 0.0), 0.5, 1.0),
        ],
    );
    let under = s.on(0.0, 0.05);
    let whirl = eio(s.on(-3.15, -2.95));
    let perched = 0.08 * fade(s.since(3.0), 0.4);
    v.plays(
        fx,
        s,
        Pose {
            off: (0.0, 0.2 * under + perched),
            squash: -0.16 * under - perched,
            way: PI / 2.0,
            roll: -20.0 * d * bump(whirl),
            ..Pose::REST
        },
        Some(eyes),
    );
    let base = (c.0 + d * (corner - 0.8), c.1 + below + 0.1);
    dusty(fx, base, 1.5, s.since(0.0), s.seed + 1);
}

// ---- the pigeons

/// A fat pigeon seen from the side.
#[derive(Clone, Copy)]
struct Pigeon {
    /// Its feet.
    at: P3,
    k: f64,
    /// Which way it looks: 1 to the right; between that and -1 it is turning round.
    face: f64,
    roll: f64,
    /// How far it has sat down, 0 to 1; how much it has fluffed itself up.
    sits: f64,
    fluff: f64,
    /// How high its wings are, -1 to 1; none while they are folded.
    wings: Option<f64>,
    /// How far its head is put forward and up.
    nod: P,
    /// Whether its eye is shut.
    shut: bool,
    /// How flat it has been pressed as it came down.
    flat: f64,
}

/// Its feathers, the darker ones and the bars on its wing, its neck in two colours, its beak, its feet and its eye.
const DOVE: Col = hex(0xc3cde2);
const DOVE_LO: Col = hex(0x8793b8);
const BAR: Col = hex(0x3c4468);
const NECK: Col = hex(0x2fa890);
const NECK_LO: Col = hex(0xa65cc0);
const BEAK: Col = hex(0x3a3348);
const FEET: Col = hex(0xff7a90);
const EYE: Col = hex(0xff9a2a);

impl Pigeon {
    fn at(at: P3, face: f64) -> Pigeon {
        Pigeon {
            at,
            k: 1.0,
            face,
            roll: 0.0,
            sits: 0.0,
            fluff: 0.0,
            wings: None,
            nod: (0.0, 0.0),
            shut: false,
            flat: 0.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        let k = self.k;
        if k < 0.05 {
            return;
        }
        let f = if self.face.abs() < 0.15 { 0.15 } else { self.face };
        let mut t = Tool::new(
            Place::facing(self.at, self.roll).scaled(k * f * (1.0 + 0.3 * self.flat), k * (1.0 - 0.4 * self.flat)),
        );
        let legs = 0.3 * (1.0 - self.sits);
        let fat = 1.0 + 0.22 * self.fluff;
        let y = legs + 0.6 * fat;
        let pt = |x: f64, up_: f64| (x * fat, y + up_ * fat);
        if self.sits < 0.9 {
            for x in [-0.14, 0.2] {
                t.rod((x, y - 0.2), (x + 0.02, 0.06), 0.07 * k, FEET).taper(
                    &[(x - 0.12, 0.05), (x + 0.26, 0.04)],
                    0.07 * k,
                    0.06 * k,
                    FEET,
                );
            }
        }
        // the far wing, the tail
        if let Some(a) = self.wings {
            t.slab(
                &[
                    pt(0.35, 0.25),
                    pt(0.25, 0.3 + 1.15 * a),
                    pt(-0.35, 0.35 + 1.4 * a),
                    pt(-0.45, 0.1),
                ],
                DOVE_LO,
            );
        }
        t.slab(
            &[pt(-0.5, 0.12), pt(-1.32, -0.1), pt(-1.3, -0.4), pt(-0.4, -0.42)],
            DOVE_LO,
        )
        .oval((0.0, y), 0.84 * fat, 0.62 * fat, DOVE)
        .oval(pt(0.38, 0.02), 0.5 * fat, 0.54 * fat, DOVE);
        // its short thick neck, its small head
        let head = {
            let p = pt(0.66, 0.84);
            (p.0 + self.nod.0, p.1 + self.nod.1)
        };
        let half = |a: P, u: f64| along(a, head, u);
        t.taper(
            &[pt(0.42, 0.18), half(pt(0.5, 0.4), 0.4), head],
            0.42 * k,
            0.29 * k,
            NECK,
        )
        .taper(
            &[pt(0.42, 0.16), half(pt(0.48, 0.34), 0.12)],
            0.4 * k,
            0.38 * k,
            NECK_LO,
        )
        .flat()
        .slab(
            &[
                (head.0 + 0.16, head.1 + 0.14),
                (head.0 + 0.64, head.1 - 0.1),
                (head.0 + 0.16, head.1 - 0.16),
            ],
            BEAK,
        )
        .dot(head, 0.31 * k, DOVE)
        .dot((head.0 + 0.25, head.1 + 0.04), 0.09 * k, WHITE)
        .flat();
        if self.shut {
            t.rod(
                (head.0 - 0.08, head.1 + 0.05),
                (head.0 + 0.16, head.1 + 0.05),
                0.04 * k,
                BAR,
            )
            .flat();
        } else {
            t.dot((head.0 + 0.05, head.1 + 0.07), 0.15 * k, EYE)
                .flat()
                .dot((head.0 + 0.07, head.1 + 0.07), 0.07 * k, INK)
                .flat();
        }
        // the near wing: folded, two bars on it, or beating
        if let Some(a) = self.wings {
            t.slab(
                &[
                    pt(0.35, 0.18),
                    pt(0.12, 0.3 + 1.05 * a),
                    pt(-0.4, 0.3 + 1.5 * a),
                    pt(-0.95, 0.15 + 1.25 * a),
                    pt(-0.6, -0.12),
                ],
                DOVE,
            )
            .taper(
                &[pt(0.0, 0.2 + 0.7 * a), pt(-0.7, 0.05 + 0.8 * a)],
                0.09 * k,
                0.06 * k,
                BAR,
            )
            .flat();
        } else {
            t.slab(
                &[
                    pt(0.28, 0.2),
                    pt(-0.12, 0.34),
                    pt(-1.02, -0.02),
                    pt(-0.62, -0.28),
                    pt(0.05, -0.28),
                ],
                mix(DOVE, DOVE_LO, 0.4),
            );
            for x in [-0.2, -0.54] {
                t.taper(&[pt(x, 0.16), pt(x - 0.14, -0.18)], 0.08 * k, 0.07 * k, BAR)
                    .flat();
            }
        }
        fx.tool(t);
    }
}

/// Wings beating at the time `t`.
fn beats(t: f64) -> Option<f64> {
    Some(sin(38.0 * t))
}

// ---- CONDOLENCES.

const LEAF: Col = hex(0xb7c8d6);
const LEAF_LO: Col = hex(0x7f98ae);
const RIBBON: Col = hex(0x4b3a78);
const STEM: Col = hex(0x3f9a5a);
const HEART: Col = hex(0xffc62e);

/// How far the middle of the wreath lies from the ball's.
const WREATH: f64 = 1.9;

/// How many leaves it has, in two rows, one turned out and one turned in, each leaf on the one before; and a leaf's edge.
const LEAVES: i32 = 22;
const BLADE: [P; 6] = [
    (-0.5, 0.0),
    (-0.18, 0.3),
    (0.2, 0.28),
    (0.7, 0.0),
    (0.2, -0.28),
    (-0.18, -0.3),
];

/// Points of the wreath's leaf `i`, each so far along it and to its side.
fn leaf(i: i32, pts: &[P]) -> Vec<P> {
    let out = if i % 2 == 0 { 1.0 } else { -1.0 };
    let a = f64::from(i) * TAU / f64::from(LEAVES) + 0.2;
    let mid = polar((0.0, 0.0), a, WREATH + 0.24 * out);
    let (c, s) = (cos(a + PI / 2.0 - 0.55 * out), sin(a + PI / 2.0 - 0.55 * out));
    pts.iter()
        .map(|&(on, side)| (mid.0 + on * c - side * s, mid.1 + on * s + side * c))
        .collect()
}

/// A funeral wreath of stone leaves round `c`, a dark ribbon on it on the side `d`, `k` big and turned by `roll`.
fn wreath(fx: &mut Fx, c: P, h: f64, k: f64, roll: f64, d: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, h), roll - 1.0 * d).scaled(k, k));
    let round: Vec<P> = (0..=28)
        .map(|i| polar((0.0, 0.0), f64::from(i) * TAU / 28.0, WREATH))
        .collect();
    t.taper(&round, 0.42 * k, 0.42 * k, mix(LEAF_LO, DEEP, 0.5));
    for i in 0..LEAVES {
        let col = if i % 2 == 0 { LEAF } else { mix(LEAF, LEAF_LO, 0.6) };
        t.slab(&leaf(i, &BLADE), col)
            .taper(&leaf(i, &[(-0.35, 0.0), (0.45, 0.0)]), 0.045 * k, 0.03 * k, DEEP)
            .flat();
    }
    let y = -WREATH;
    for x in [-1.0, 1.0] {
        t.slab(
            &[
                (0.12 * x, y),
                (0.85 * x, y - 1.2),
                (0.5 * x, y - 1.12),
                (0.24 * x, y - 1.35),
                (-0.12 * x, y - 0.1),
            ],
            RIBBON,
        )
        .slab(
            &[(0.0, y), (0.95 * x, y + 0.45), (1.05 * x, y - 0.4)],
            mix(RIBBON, WHITE, 0.15),
        );
    }
    t.dot((0.0, y), 0.26 * k, mix(RIBBON, WHITE, 0.3));
    fx.tool(t);
}

/// A lily's five petals, from its heart.
fn petals() -> [Vec<P>; 5] {
    [(1.05, 0.72), (-1.05, 0.72), (0.5, 0.85), (-0.5, 0.85), (0.0, 0.92)].map(|(a, l)| {
        let p = |on: f64, side: f64| (on * cos(a) - side * sin(a) - 0.1, on * sin(a) + side * cos(a));
        vec![p(0.0, 0.0), p(0.5 * l, 0.24), p(l, 0.0), p(0.5 * l, -0.24)]
    })
}

/// A white lily, its flower at `at`, its stem away from `way`.
fn lily(fx: &mut Fx, at: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.taper(&[(-1.25, -0.1), (-0.6, 0.05), (0.0, 0.0)], 0.09 * k, 0.09 * k, STEM)
        .slab(&[(-0.95, 0.0), (-0.65, 0.38), (-0.38, 0.4), (-0.6, 0.05)], STEM);
    for petal in petals() {
        t.slab(&petal, WHITE);
    }
    t.dot((0.12, 0.0), 0.15 * k, HEART).flat();
    fx.tool(t);
}

/// How big a mourner is beside the Guest himself.
const SMALL: f64 = 0.48;

/// The places round the wreath where one of them may stand, the best ones first: x to the enemy's side.
const ROUND: [P; 8] = [
    (-1.0, 3.25),
    (-2.8, 3.05),
    (-3.62, 1.1),
    (-3.5, -1.2),
    (1.0, 3.25),
    (2.9, 3.05),
    (3.62, 1.0),
    (3.5, -1.2),
];

/// Where the three of them stand in the end, the first one farthest on: where they hide no ball, and are all on the page.
fn places(s: &Strike, c: P) -> [P; 3] {
    let d = s.dir();
    let all = ROUND.map(|p| (c.0 + d * p.0, c.1 + p.1));
    let clear = |p: &&P| {
        let hides = |b: &Stand| (b.at.0 - p.0).abs() < 2.15 && (-1.7..3.4).contains(&(p.1 - b.at.1));
        !(s.foes.iter().chain(&s.mates)).any(hides)
            && (0.8..s.page.0 - 0.8).contains(&p.0)
            && (2.4..s.page.1 - 0.4).contains(&p.1)
    };
    let mut free: Vec<P> = all.iter().filter(clear).copied().collect();
    // (is there no room, they stand where they can)
    free.extend(all);
    [free[0], free[1], free[2]]
}

/// Where one of them lays his flower: before his feet.
fn laid(d: f64, at: P) -> P {
    (at.0 + 0.95 * d, at.1 - 0.35)
}

/// A small mourner at `foot`, `goes` of his way behind him, bowed by `bow`, his flower with him or not.
fn mourner(fx: &mut Fx, foot: P, face: f64, bow: f64, goes: f64, flower: bool) {
    let g = Guest {
        k: SMALL,
        h: MID + 0.4,
        plinth: false,
        bow,
        look: (0.6, -0.2),
        open: 1.5,
        lean: 0.14 * sin(PI * goes),
        ..Guest::at((foot.0, foot.1 - 0.22 * bump(goes.fract())), face)
    };
    g.draw(fx);
    if flower {
        let at = g.point((0.95, 1.35));
        lily(fx, up(at, MID + 0.5), -PI / 2.0 + 0.35 * face, 0.62);
    }
}

/// Which way the flowers lie.
fn lies(d: f64) -> f64 {
    -PI / 2.0 + 0.4 * d
}

/// The bell tolls, the wreath comes down round you; three small mourners file past. You are still here; they bow.
fn condolences(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let v = Victim::of(s);
    let d = s.dir();
    let c = v.at;
    // the shooter is the bell: three strokes
    let mut swing = 0.0;
    for (i, b) in [-3.0, -2.0, -1.0].into_iter().enumerate() {
        let age = s.since(b);
        swing += if i % 2 == 0 { 24.0 } else { -24.0 } * ring(age, 1.3, 0.8);
        for side in [-1.0, 1.0] {
            for late in [0.0, 0.14] {
                let u = seg(age - late, 0.0, 0.55);
                if u > 0.0 && u < 1.0 {
                    let mid = if side > 0.0 { 0.0 } else { PI };
                    fx.arc3(
                        up(s.me, MID + 1.0),
                        1.4 + 1.9 * eo(u),
                        mid - 0.6,
                        mid + 0.6,
                        0.3 * (1.0 - u) + 0.08,
                        WHITE,
                        1.0 - u * u,
                    );
                }
            }
        }
    }
    fx.pose(
        s.who,
        Pose {
            roll: swing,
            off: (0.012 * swing, 0.0),
            ..Pose::REST
        },
    );
    // the wreath: it comes out of the dark over the page, a good deal bigger, comes down, and bounces once
    let falls = s.on(-1.0, 0.0);
    if falls > 0.0 {
        let hop = bump(s.on(0.25, 0.62));
        let above = 1.0 - ei(falls);
        let k = lerp(1.0, 1.3, above) + 0.14 * hop;
        let h = LOW - 0.1 + 0.55 * HIGH * above + 1.2 * hop;
        let rocks = 0.12 * ring(s.since(0.62), 4.0, 0.6);
        wreath(fx, c, h, k, 0.7 * above - 0.1 * hop + rocks, d);
        fx.paper()
            .ring(c, WREATH, 0.5 * falls, INK, 0.35 * falls * (1.0 - s.on(-0.05, 0.0)));
        // (dust from under it, all round)
        let u = seg(s.since(0.62), 0.0, 0.45);
        for i in 0..11u64 {
            let a = (i as f64 + 0.6 * rnd2(s.seed, 40 + i)) * TAU / 11.0;
            fx.puff(
                up(polar(c, a, WREATH + 0.5 + 0.7 * eo(u)), LOW - 0.2),
                0.36,
                DUST,
                u,
                s.seed + i,
            );
        }
    }
    let burst = v.pops.is_some_and(|p| s.b >= p);
    // one a beat they come, each to his place, lay down a flower, and bow (a good deal quicker where nobody is left)
    let mine = |i: usize| match v.pops {
        Some(p) if p < 0.5 => 0.75 + 0.25 * i as f64,
        _ => 1.0 + i as f64,
    };
    let at = places(s, c);
    for (i, p) in at.iter().enumerate() {
        if s.b >= mine(i) {
            lily(fx, up(laid(d, *p), MID + 0.3), lies(d), 0.72);
        }
    }
    for (i, p) in at.iter().enumerate() {
        let mine = mine(i);
        let u = s.on(mine - 0.9, mine - 0.1);
        if u <= 0.0 {
            continue;
        }
        let from = 5.5 + 0.8 * i as f64;
        let steps = 6.0;
        let foot = (p.0 - d * from * (1.0 - u), p.1);
        let deep = |b: f64| eio(s.on(b, b + 0.15)) * (1.0 - eio(s.on(b + 0.5, b + 0.7)));
        let mut bow = 1.1 * deep(mine - 0.05);
        if !burst {
            // (you hop: and those who are there bow the deeper)
            for b in [1.65, 2.65] {
                if b > mine {
                    bow = f64::max(bow, 1.4 * deep(b));
                }
            }
        }
        // and all together: exactly on time
        let all = if v.pops.is_some_and(|p| p < 0.5) { 1.5 } else { 3.25 };
        bow = f64::max(
            bow,
            1.4 * eio(s.on(all, all + 0.15)) * (1.0 - eio(s.on(all + 0.6, all + 0.75))),
        );
        mourner(fx, foot, d, bow, steps * u, s.b < mine);
    }
    // you: what is this? I am still here! I am still here!
    let hops = [1.4, 2.4].map(|b| (bump(s.on(b, b + 0.22)) + 0.8 * bump(s.on(b + 0.22, b + 0.42)), b));
    let hop = hops[0].0 + hops[1].0;
    let eyes = v.eyes(
        s,
        &[
            Gaze(-4.0, (1.0, 0.2), 1.0, 1.0),
            Gaze(-0.5, (0.0, 1.0), 1.0, 1.3),
            Gaze(0.0, (0.0, 0.0), 0.0, 1.0),
            Gaze(0.5, (0.5, -1.0), 1.0, 1.1),
            Gaze(0.85, (0.8, -1.0), 1.0, 1.1),
            Gaze(1.4, (0.4, -1.0), 1.0, 1.35),
            Gaze(2.0, (0.2, -1.0), 1.0, 1.1),
            Gaze(2.4, (0.0, -1.0), 1.0, 1.35),
            Gaze(3.0, (0.0, -1.0), 0.7, 1.0),
            Gaze(3.35, (0.0, 0.0), 0.5, 1.0),
            Gaze(3.6, (0.0, 1.0), 1.0, 1.35),
        ],
    );
    v.plays(
        fx,
        s,
        Pose {
            lift: 1.6 * hop,
            off: (0.0, -0.55 * hop),
            squash: 0.12 * hop - 0.15 * fade(s.since(0.0), 0.4),
            way: PI / 2.0,
            ..Pose::REST
        },
        Some(eyes),
    );
}

/// The slab: how wide and how high it is, and how it is rounded off.
const SLAB: P = (1.75, 2.35);

/// The slab's marble, the groove round its edge, and its face.
const FACES: [(f64, Col); 3] = [(0.0, hex(0xd7e4e9)), (0.26, DEEP), (0.34, hex(0xc9d7e0))];

/// A slab of marble with the instrument of the ball it is meant for carved in it.
fn slab(fx: &mut Fx, at: P, h: f64, side: usize) {
    let place = Place::facing(up(at, h), 0.0);
    let mut t = Tool::new(place);
    for (less, col) in FACES {
        t.slab(&stone(less), col);
        if less > 0.0 {
            t.flat();
        }
    }
    fx.tool(t);
    if h > MID + 1.5 {
        return;
    }
    fx.instrument(side, up((at.0 - 0.05, at.1 - 0.35), h), 1.6, 0.0);
    // (it is stone too: the marble's own light lies over it)
    let mut t = Tool::new(place);
    t.slab(&stone(0.34), FACES[2].1).flat().glass(0.35);
    fx.tool(t);
}

/// The slab's outline, `less` in from its edge.
fn stone(less: f64) -> Vec<P> {
    let (w, l) = (SLAB.0 - less, SLAB.1 - less);
    let top = (0..=12).map(|i| f64::from(i) * PI / 12.0);
    let mut pts = vec![(-w, -l), (w, -l)];
    pts.extend(top.map(|a| (w * cos(a), l - 1.4 + 1.4 * sin(a))));
    pts
}

/// One half of it as it is broken in two: the right one (`side` 1) or the left one (-1).
fn half(side: f64, less: f64) -> Vec<P> {
    let mut pts: Vec<P> = stone(less).into_iter().filter(|p| p.0 * side > 0.1).collect();
    // (from the top down along the break)
    let mut cut = vec![
        (0.0, SLAB.1 - less),
        (0.3, 0.7),
        (-0.25, -0.3),
        (0.12, -1.2),
        (-0.1, less - SLAB.1),
    ];
    if side < 0.0 {
        pts.rotate_left(1);
        cut.reverse();
    }
    // (its foot's corner comes first on the right half, last on the left one)
    pts.extend(cut);
    pts
}

/// How long the slab falls, in beats; the seconds after it has come down that it breaks, and that its halves are gone.
const DROPS: f64 = 0.4;
const BREAKS: f64 = 0.42;
const SUNK: f64 = 1.1;

/// What the wreath was for: on the last beat a slab falls on it. Then it breaks in two: you are still here.
fn buried(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    let c = (w.at.0, w.at.1 - 0.1);
    match (w.left, w.ended) {
        (Some(left), None) => {
            // (its shadow comes first)
            let dark = 1.0 - left / w.beat;
            if dark > 0.0 {
                let r = 1.0 + 0.9 * dark;
                fx.paper().oval(c, r, 1.25 * r, 0.0, INK, 0.4 * dark);
            }
            let u = 1.0 - left / (DROPS * w.beat);
            if u > 0.0 {
                let still = 1.0 - ei(u);
                slab(fx, (c.0, c.1 - 11.0 * still), MID + 3.0 * still, 1 - w.side);
            }
        }
        (_, Some(age)) if age < BREAKS => {
            slab(fx, (c.0, c.1 + 0.05 * ring(age, 9.0, 0.3)), MID, 1 - w.side);
            dusty(fx, c, 2.8, age, w.seed + 9);
        }
        (_, Some(age)) => {
            let u = seg(age, BREAKS, SUNK);
            let k = 1.0 - ei(seg(u, 0.55, 1.0));
            for side in [-1.0, 1.0] {
                let at = (c.0 + side * 1.9 * eo(u), c.1 + 0.5 * u - 0.5 * bump(u));
                let h = lerp(MID, LOW, seg(u, 0.0, 0.3));
                let mut t = Tool::new(Place::facing(up(at, h), side * 0.5 * eo(u)).scaled(k, k));
                for (less, col) in FACES {
                    t.slab(&half(side, less), col);
                    if less > 0.0 {
                        t.flat();
                    }
                }
                fx.tool(t);
            }
            fx.chips(up(c, MID + 0.5), None, age - BREAKS, 0.6, 9, 6.0, MARBLE, w.seed + 11);
        }
        _ => {}
    }
}

/// What is left of the condolences: the wreath's print in the paper, and three pressed flowers.
fn flowers(fx: &mut Fx, s: &Strike) {
    let k = s.on(4.05, 4.5);
    if k <= 0.0 || s.blows.is_empty() {
        return;
    }
    let c = Victim::of(s).at;
    for i in 0..LEAVES {
        let print: Vec<P> = leaf(i, &BLADE).iter().map(|p| (c.0 + p.0, c.1 - p.1)).collect();
        fx.press(&print, 0.55 * k);
    }
    for p in places(s, c) {
        let place = Place::along(up(laid(s.dir(), p), LOW), lies(s.dir())).scaled(0.72, 0.72);
        let flat = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| place.point(p)).collect() };
        let mut pen = fx.paper();
        let stem = flat(&[(-1.25, -0.1), (-0.6, 0.05), (0.0, 0.0)]);
        pen.stroke(&stem, 0.26, 0.26, INK, 0.8 * k)
            .stroke(&stem, 0.13, 0.13, STEM, k);
        for petal in petals() {
            let (petal, mid) = (flat(&petal), place.point((0.25, 0.0)));
            let edge: Vec<P> = petal.iter().map(|&p| along(mid, p, 1.16)).collect();
            pen.poly(&edge, INK, 0.8 * k).poly(&petal, hex(0xf2ead8), k);
        }
        pen.disc(place.point((0.12, 0.0)), 0.13, HEART, k);
    }
}

/// What a ball keeps of these two: one of the lilies, on the slab's account; and a pigeon's feather.
fn souvenirs(fx: &mut Fx, w: &Kept) {
    if w.gone.is_some() {
        return;
    }
    let from = |level: Level, b: f64, more: f64| {
        (w.had.iter())
            .filter(|h| h.0 == Some(level))
            .map(|h| h.1 - b * w.beat - more)
            .fold(f64::MIN, f64::max)
    };
    // (each on the side away from the enemy, from where he comes; and clear of its eyes, which grow with fright)
    let away = |a: f64| if w.side == 1 { a } else { PI - a };
    let k = pop(seg(from(Level::Lv2, 4.0, SUNK), 0.0, 0.25)) * w.size;
    if k > 0.0 {
        let a = away(-0.85) + w.roll;
        let at = (w.at.0 + 1.55 * w.size * cos(a), w.at.1 + 1.55 * w.size * sin(a));
        lily(fx, up(at, MID + 0.5 + w.lift), a, 0.58 * k);
    }
    let k = pop(seg(from(Level::Lv3, 4.3, 0.0), 0.0, 0.25)) * w.size;
    if k > 0.0 {
        let a = 2.45 + w.roll;
        let at = (w.at.0 + 1.25 * w.size * cos(a), w.at.1 + 1.25 * w.size * sin(a));
        feather(fx, up(at, MID + 0.5 + w.lift), a - 1.35, 0.75 * k);
    }
}

/// A small feather of a pigeon's, from its middle, its tip toward the right: its two sides, a gap in one of them.
const VANE: [P; 13] = [
    (-0.5, 0.02),
    (-0.42, 0.2),
    (-0.1, 0.34),
    (0.3, 0.32),
    (0.68, 0.14),
    (0.86, -0.14),
    (0.6, -0.2),
    (0.44, -0.16),
    (0.36, -0.3),
    (0.14, -0.2),
    (0.06, -0.32),
    (-0.22, -0.24),
    (-0.42, -0.12),
];
const SHAFT: [P; 4] = [(-0.95, -0.12), (-0.5, 0.02), (0.1, 0.08), (0.62, -0.02)];

/// A pigeon's feather, its middle at `at`, its tip pointing at `way`.
fn feather(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.slab(&VANE, DOVE)
        .slab(&[VANE[3], VANE[4], VANE[5], VANE[6], VANE[7], VANE[8]], NECK_LO)
        .flat()
        .taper(&SHAFT, 0.06 * k, 0.03 * k, BAR)
        .flat();
    fx.tool(t);
}

// ---- PIGEONS.

/// Where they sit on him: on his hood, on his shoulders, and more of them on his plinth; and which way each looks.
const PERCH: [(P, f64); 5] = [
    ((-0.05, HOOD + 0.98), 1.0),
    ((1.0, 2.1), 1.0),
    ((-1.05, 2.15), -1.0),
    ((1.5, 0.0), 1.0),
    ((-1.5, 0.0), -1.0),
];
/// Where those may sit down for whom there is no ball: round the first one, on the page.
const NOTES: [P; 9] = [
    (-2.2, 3.1),
    (2.4, 2.9),
    (3.1, -0.9),
    (0.2, 3.9),
    (2.6, 1.0),
    (-2.4, -2.2),
    (0.3, -3.4),
    (4.4, 1.2),
    (-0.6, 2.6),
];

/// The first three of them that nobody else has.
fn free(s: &Strike, c: P, d: f64) -> Vec<P> {
    let mut seats: Vec<P> = Vec::new();
    for q in NOTES.map(|q| (c.0 + d * q.0, c.1 + q.1)) {
        let clear = |p: &P, r: f64| dist(*p, (q.0, q.1 - 0.5)) > r;
        // (nor on the ball itself, nor on the pigeon that sits on it)
        let room = |f: &Stand| clear(&f.at, 1.9) && clear(&(f.at.0, f.at.1 - 1.5), 1.9);
        if s.foes.iter().chain(&s.mates).all(room) && seats.iter().all(|p| clear(p, 1.6)) {
            seats.push(q);
        }
    }
    // (on a full page it is the first ones again: they sit down between the balls)
    seats.extend(NOTES.map(|q| (c.0 + d * q.0, c.1 + q.1)));
    seats.truncate(3);
    seats
}

/// How flat a ball is, so many beats after a pigeon has sat down on it: a pancake at first; then it gets its breath back.
fn flat(after: f64) -> f64 {
    if after < 0.0 {
        0.0
    } else {
        0.44 - 0.32 * pop(seg(after, 0.75, 1.0))
    }
}

/// When the egg comes, when it cracks, when somebody looks out of it, and when that one sits down too.
const LAID: f64 = 2.0;
const CRACKS: f64 = 2.5;
const HATCHES: f64 = 2.95;
const SITS: f64 = 3.5;

/// How a pigeon on a ball's head is at the beat `b`, which came down at `land` and whose ball bursts on the beat `pops`.
fn roosts(p: &mut Pigeon, s: &Strike, d: f64, land: f64, pops: Option<f64>) {
    // it turns round, settles, and is fatter than before
    let after = f64::max(1.0, land + 0.5);
    p.face = d * cos(PI * eio(s.on(after, after + 0.3)));
    p.sits = 1.0;
    p.fluff = 0.9 * pop(s.on(after + 0.3, after + 0.5));
    p.flat = 0.8 * fade(s.since(land), 0.35);
    if let Some(gone) = pops.filter(|g| s.b >= *g) {
        // there is nobody under it any more; and it takes it a while
        let b = s.b - gone;
        p.nod = (0.0, -0.75 * eo(seg(b, 1.05, 1.2)));
        let drop = ei(seg(b, 1.5, 1.72));
        p.at.1 += 1.35 * drop;
        p.wings = (0.0 < drop && drop < 1.0).then_some(1.0);
        if b >= 1.72 {
            p.nod = (0.0, 0.0);
            p.flat = 0.8 * fade(s.since(gone + 1.72), 0.35);
        }
    }
}

/// Where one of them is going to sit down: when it leaves him and when it is there, and on which ball.
struct Seat<'a> {
    from: f64,
    to: f64,
    at: P,
    on: Option<&'a Blow>,
}

/// One for each ball that is struck; and three at the least, the others on the page.
fn seats<'a>(s: &'a Strike, c: P, d: f64) -> Vec<Seat<'a>> {
    let mut all: Vec<Seat> = Vec::new();
    for x in s.shots.iter().filter(|x| !x.from_hit).take(5) {
        let end = x.at(1.0).0;
        let near = |a: &&Blow, b: &&Blow| dist(a.rim, end).total_cmp(&dist(b.rim, end));
        let Some(b) = (s.blows.iter()).filter(|b| b.kind == HitKind::Own).min_by(near) else {
            break;
        };
        if all.iter().all(|a| a.on.is_none_or(|o| o.ball != b.ball)) {
            all.push(Seat {
                from: s.b - x.gone / s.beat,
                to: s.b - x.age / s.beat,
                at: (b.at.0, b.at.1 - if b.shielded { 1.7 } else { 0.86 }),
                on: Some(b),
            });
        }
    }
    for (i, at) in free(s, c, d).into_iter().enumerate().skip(all.len().min(3)) {
        let from = -2.0 + 0.2 * i as f64;
        all.push(Seat {
            from,
            to: from + 1.35,
            at,
            on: None,
        });
    }
    all
}

/// They sit on him; and see others who stand about as still as he does.
fn pigeons(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let v = Victim::of(s);
    let d = s.dir();
    let c = v.at;
    let home = Guest::at((s.me.0 + 3.3 * d, s.me.1 + 1.6 + 1.1 * low_roof(s.me)), d);
    // he looks after them; and is gone as soon as nobody looks at him
    if s.b < -0.3 {
        let look = if s.b < -2.0 { (0.0, 0.0) } else { (0.8, 0.3) };
        Guest { look, ..home }.draw(fx);
    }
    let seats = seats(s, c, d);
    let pops = |b: &Blow| {
        (s.blows.iter())
            .find(|x| x.ball == b.ball && x.popped)
            .map(|x| 0.5 * x.slot as f64)
    };
    // whom the egg is for: the first of them who is still there
    let heir = (seats.iter()).position(|x| x.to < 1.3 && x.on.is_some_and(|b| pops(b).is_none()));
    // (is nobody there any more, it lies on the first one's mat)
    let bare = heir.is_none();
    let heir = heir
        .or_else(|| (seats.iter()).position(|x| x.on.is_some_and(|b| pops(b).is_some_and(|p| p <= 0.5 && x.to <= p))));
    let nestling = heir.and_then(|i| seats[i].on);
    for (i, seat) in seats.into_iter().enumerate() {
        let (spot, face) = PERCH[i.min(PERCH.len() - 1)];
        let perch = home.point(spot);
        let mut p = Pigeon {
            k: if seat.on.is_some() { 0.95 } else { 0.85 },
            ..Pigeon::at(up(perch, MID + 0.6), d * face)
        };
        if s.b < seat.from {
            // they sit; they all look over there; they get up; and off
            p.sits = 1.0 - eo(s.on(-2.5, -2.35));
            p.face = if s.b < -3.0 { d * face } else { d };
            p.nod = (0.1 * s.on(-3.0, -2.9), -0.12 * s.on(-3.0, -2.9));
            p.k *= 0.85;
        } else if s.b < seat.to {
            let u = s.on(seat.from, seat.to);
            let q = along(perch, seat.at, u);
            // (over nobody's face: those on their way to a ball farther down keep below the first one)
            let first = if seat.at.1 > c.1 + 1.0 {
                -1.6
            } else {
                1.2 + 0.35 * i as f64
            };
            let hides = |rise: f64| -> usize {
                (2..=19)
                    .map(|j| f64::from(j) / 20.0)
                    .map(|u| (along(perch, seat.at, u), rise * bump(u)))
                    .map(|(q, up_)| (q.0, q.1 - up_ - 0.9))
                    .map(|p| s.foes.iter().filter(|f| dist(f.at, p) < 1.75).count())
                    .sum()
            };
            let mut rise = first;
            for other in [1.2, 0.5, -0.3, -1.0, 2.2, -1.8, 3.2, -2.6] {
                if hides(other) < hides(rise) {
                    rise = other;
                }
            }
            p.at = up((q.0, q.1 - rise * bump(u)), MID + 1.0 + bump(u));
            p.k *= lerp(0.85, 1.0, u);
            p.wings = beats(s.t + 0.1 * i as f64);
            p.face = d;
            p.sits = 0.6;
        } else if let Some(b) = seat.on {
            p.at = up(seat.at, MID + 0.9);
            let pops = pops(b);
            roosts(&mut p, s, d, seat.to, pops);
            if !b.shielded && pops.is_none_or(|g| s.b < g) {
                p.at.1 += 2.0 * flat(s.b - seat.to);
            }
            dusty(
                fx,
                (seat.at.0, seat.at.1 + 1.2),
                1.5,
                s.since(seat.to),
                s.seed + 30 + i as u64,
            );
            if heir == Some(i) {
                hatches(fx, s, b.at, -d, bare, &mut p);
            }
        } else {
            p.at = up(seat.at, LOW + 0.2);
            p.sits = 1.0;
            p.face = d * face;
            p.flat = 0.8 * fade(s.since(seat.to), 0.35);
            // (it picks something up now and then)
            let picks = bump(s.on(0.5 + i as f64 * 0.5, 0.8 + i as f64 * 0.5));
            p.nod = (0.25 * picks, -0.6 * picks);
        }
        p.draw(fx);
        if let Some(b) = nestling.filter(|_| heir == Some(i)) {
            chick(fx, s, b.at, -d);
        }
    }
    // it does not dare to move: only its eyes do
    let mut seen: Vec<usize> = Vec::new();
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Own) {
        if seen.contains(&b.ball) {
            continue;
        }
        seen.push(b.ball);
        let w = Victim::new(s, Some(b.ball), b.at);
        let land = 0.5 * b.slot as f64;
        let mine = nestling.is_some_and(|n| n.ball == b.ball);
        // (your eyes go along with the egg, and stay with who comes out of it; the others look at you)
        let there = |x: f64, y: f64| if mine { (x, y) } else { (0.0, y.signum()) };
        let list = [
            Gaze(-4.0, (1.0, 0.2), 1.0, 1.0),
            Gaze(-1.5, (1.0, 0.7), 1.0, 1.15),
            Gaze(land, (0.0, 0.0), 0.0, 1.0),
            Gaze(land + 0.45, (0.0, 1.0), 1.0, 1.25),
            Gaze(1.55, (0.0, -0.1), 0.6, 1.1),
            Gaze(1.95, there(0.4, 1.0), 1.0, 1.25),
            Gaze(2.3, there(1.0, -0.6), 1.0, 1.2),
            Gaze(3.0, there(1.0, -0.5), 1.0, 1.4),
            Gaze(3.4, there(0.5, 1.0), 1.0, 1.1),
            Gaze(3.65, (0.0, 0.0), 0.55, 1.0),
        ];
        // (one that is hit late shuts its eyes late)
        let list: Vec<Gaze> = list
            .into_iter()
            .scan(-9.0, |last: &mut f64, g| {
                *last = last.max(g.0);
                Some(Gaze(*last, g.1, g.2, g.3))
            })
            .collect();
        let eyes = w.eyes(s, &list);
        let k = flat(s.b - land) * f64::from(!b.shielded) + 0.05 * f64::from(mine) * fade(s.since(SITS), 0.4);
        w.plays(
            fx,
            s,
            Pose {
                off: (0.0, k),
                squash: -k,
                way: PI / 2.0,
                ..Pose::REST
            },
            Some(eyes),
        );
    }
}

/// The shell of an egg, and what comes out of it: its down, its beak.
const SHELL: Col = hex(0xfffaf0);
const DOWN: Col = hex(0xffe27a);
const DOWN_LO: Col = hex(0xf0b63c);
const BILL: Col = hex(0xff8a2a);

/// How big the egg is, and its broken edge from left to right.
const EGG: P = (0.7, 0.88);
const BROKEN: [P; 7] = [
    (-0.98, 0.1),
    (-0.62, -0.16),
    (-0.3, 0.16),
    (0.0, -0.14),
    (0.3, 0.18),
    (0.62, -0.14),
    (0.98, 0.1),
];

/// One half of the shell, the upper one (`part` 1) or the lower one (-1), about the egg's middle.
fn shell(part: f64) -> Vec<P> {
    let round = (0..=12)
        .map(|i| f64::from(i) * PI / 12.0)
        .map(|a| (EGG.0 * cos(a), part * EGG.1 * sin(a)));
    let edge = BROKEN.iter().map(|p| (0.97 * EGG.0 * p.0, EGG.1 * p.1));
    round.chain(edge).collect()
}

/// Where the egg comes to lie, and what is left of it: beside the foot of the ball at `c`.
fn nest(c: P, d: f64) -> P {
    (c.0 + 1.15 * d, c.1 + 1.0)
}

/// It turns round once more, lays an egg toward the side `d`, and moves up a little for who is in it.
fn hatches(fx: &mut Fx, s: &Strike, c: P, d: f64, bare: bool, p: &mut Pigeon) {
    let strain = bump(s.on(LAID - 0.25, LAID + 0.1));
    p.at.1 -= 0.25 * strain;
    p.shut = strain > 0.2;
    let sees = eio(s.on(HATCHES - 0.1, HATCHES + 0.1));
    if s.b >= 1.6 {
        p.face = d * cos(PI * eio(s.on(1.6, 1.85)));
    }
    if sees >= 0.5 {
        p.face = d;
    }
    p.nod.1 -= 0.35 * sees * (1.0 - s.on(SITS - 0.1, SITS));
    let aside = s.on(SITS - 0.3, SITS - 0.1);
    p.at.0 -= 0.55 * d * eio(aside);
    p.at.1 -= 0.25 * bump(aside) - 0.12 * aside;
    if s.b < LAID {
        return;
    }
    let u = s.on(LAID, CRACKS - 0.05);
    let end = nest(c, d);
    let down = if bare { 1.35 } else { 0.0 };
    let way = [
        (c.0 + 0.45 * d, c.1 - 0.75 + down),
        (c.0 + 0.95 * d, c.1 - 0.2 + 0.8 * down),
        (c.0 + 1.15 * d, c.1 + 0.4 + 0.3 * down),
        end,
    ];
    let (at, _) = along_path(&way, u * (0.4 + 0.6 * u));
    let shakes = 0.1 * sin(60.0 * s.t) * s.on(CRACKS, CRACKS + 0.05) * (1.0 - s.on(HATCHES - 0.05, HATCHES));
    let roll = d * TAU * (u - 1.0) + shakes;
    let mut t = Tool::new(Place::facing(up(at, MID + 1.1), roll));
    let k = pop(seg(u, 0.0, 0.2));
    if s.b < HATCHES {
        let whole = oval((0.0, 0.0), EGG.0 * k, EGG.1 * k);
        t.slab(&whole, SHELL);
        let crack = s.on(CRACKS, CRACKS + 0.12);
        if crack > 0.0 {
            let long = 2 + (5.0 * crack) as usize;
            let edge: Vec<P> = (BROKEN.iter().take(long)).map(|p| (EGG.0 * p.0, EGG.1 * p.1)).collect();
            t.taper(&edge, 0.055, 0.055, INK).flat();
        }
    } else {
        t.slab(&shell(-1.0), SHELL);
    }
    fx.tool(t);
}

/// Who was in it: a chick, a bit of shell on its head. It looks at you; and it knows what one sits on.
fn chick(fx: &mut Fx, s: &Strike, c: P, d: f64) {
    if s.b < HATCHES {
        return;
    }
    let out = pop(s.on(HATCHES, HATCHES + 0.15));
    let hop = s.on(SITS - 0.22, SITS);
    let egg = nest(c, d);
    let on = (c.0 + 1.12 * d, c.1 - 0.42);
    let from = (egg.0, egg.1 + 0.45);
    let q = along(from, on, eio(hop));
    let settles = s.on(SITS + 0.05, SITS + 0.2);
    let press = 0.3 * fade(s.since(SITS), 0.25) * f64::from(hop >= 1.0);
    let mut t = Tool::new(
        Place::facing(up((q.0, q.1 - 0.7 * bump(hop)), MID + 1.2), 0.0).scaled(-d * (1.0 + press), 1.0 - press),
    );
    let y = lerp(-0.7, 0.0, out) + 0.16 * (1.0 - settles);
    if hop > 0.0 {
        for x in [-0.14, 0.14] {
            t.taper(&[(x, y + 0.1), (x, y - 0.12), (x + 0.16, y - 0.14)], 0.055, 0.05, BILL);
        }
    }
    t.slab(
        &[
            (-0.5, y + 0.4),
            (-0.68, y + 0.62),
            (-0.4, y + 0.66),
            (0.1, y + 0.7),
            (0.46, y + 0.4),
            (0.36, y + 0.1),
            (0.0, y),
            (-0.36, y + 0.08),
        ],
        DOWN,
    )
    .dot((0.1, y + 0.9), 0.42, DOWN)
    .slab(&[(-0.3, y + 0.42), (0.1, y + 0.44), (-0.12, y + 0.2)], DOWN_LO)
    .flat()
    .slab(&[(0.44, y + 0.98), (0.8, y + 0.82), (0.42, y + 0.72)], BILL)
    .dot((0.26, y + 0.94), 0.105, INK)
    .flat()
    .dot((0.29, y + 0.98), 0.04, WHITE)
    .flat();
    let cap: Vec<P> = shell(1.0)
        .iter()
        .map(|p| (0.05 + 0.68 * p.0 - 0.12 * p.1, y + 1.14 + 0.6 * p.1 + 0.1 * p.0))
        .collect();
    t.slab(&cap, SHELL);
    if hop <= 0.0 {
        // (it still stands in the other half)
        let cup: Vec<P> = shell(-1.0).iter().map(|p| (p.0, p.1 + 0.45)).collect();
        t.slab(&cup, SHELL);
    }
    fx.tool(t);
}

/// What is left of the pigeons: one has walked off over the paper; a feather; and the shell of the egg.
fn strutted(fx: &mut Fx, s: &Strike) {
    let v = Victim::of(s);
    let (c, d) = (v.at, -s.dir());
    let by = |p: P| (c.0 + d * p.0, c.1 + p.1);
    let way = curve(by((-1.6, 2.2)), by((1.6, 4.4)), by((4.0, 0.6)), 20);
    const STEPS: i32 = 8;
    for i in 0..STEPS {
        let k = s.on(3.9 + 0.12 * f64::from(i), 4.1 + 0.12 * f64::from(i));
        if k <= 0.0 {
            break;
        }
        let u = (f64::from(i) + 0.5) / f64::from(STEPS);
        let (p, a) = along_path(&way, u);
        let side = if i % 2 == 0 { 0.24 } else { -0.24 };
        let foot = (p.0 - side * sin(a), p.1 + side * cos(a));
        let mut pen = fx.paper();
        for (toe, long) in [(-0.7, 0.36), (0.0, 0.44), (0.7, 0.36), (PI, 0.2)] {
            pen.line(foot, polar(foot, a + toe, long), 0.12, BAR, 0.75 * k);
        }
    }
    let k = s.on(4.1, 4.4);
    if k > 0.0 {
        let place = Place::along(up(by((-2.3, 1.6)), LOW), -0.9 * d).scaled(1.25, 1.25);
        let on = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| place.point(p)).collect() };
        let (vane, mid) = (on(&VANE), place.point((0.1, 0.0)));
        let edge: Vec<P> = vane.iter().map(|&p| along(mid, p, 1.2)).collect();
        fx.paper()
            .poly(&edge, INK, 0.7 * k)
            .poly(&vane, DOVE, k)
            .stroke(&on(&SHAFT), 0.13, 0.08, BAR, k);
    }
    let k = s.on(4.0, 4.4);
    if k > 0.0 && v.ball.is_some() && v.pops.is_none() {
        let egg = nest(c, d);
        for part in [-1.0, 1.0] {
            let lies = 0.35 * part * d;
            let at = (egg.0 + if part > 0.0 { 1.35 * d } else { 0.0 }, egg.1 - 0.25 * part);
            let turned = |p: P| {
                (
                    at.0 + p.0 * cos(lies) - p.1 * sin(lies),
                    at.1 - p.0 * sin(lies) - p.1 * cos(lies),
                )
            };
            let half: Vec<P> = shell(part).into_iter().map(turned).collect();
            let mid = turned((0.0, 0.4 * part));
            let edge: Vec<P> = half.iter().map(|&p| along(mid, p, 1.16)).collect();
            fx.paper().poly(&edge, INK, 0.8 * k).poly(&half, SHELL, k);
        }
    }
}

// ---- SO SORRY.

/// How wide and how high his head is, by itself.
const HEAD: P = (3.7, 3.9);

/// The giant: the Guest without his hood, for he is well brought up.
#[derive(Clone, Copy)]
struct Giant {
    /// The middle of his head.
    at: P,
    h: f64,
    k: f64,
    /// How far he is bowed: his head turned towards us and down, radians; 0 upright, at 1.3 one sees his bald crown.
    pitch: f64,
    /// Where his eyes look, how far they are open; how sorry he is.
    look: P,
    open: f64,
    sorry: f64,
    nose: bool,
    /// How far he squints at the place where it was.
    cross: f64,
}

impl Giant {
    /// Where the point of his face lies that is `x` to the right and `y` up as he stands upright, and how much it looks at
    /// us (1 all, 0 seen from the side, below that it is round the other side): his head is a ball that turns.
    fn on(&self, (x, y): P) -> (P, f64) {
        let (u, v) = (x / HEAD.0, y / HEAD.1);
        let z = (1.0 - u * u - v * v).max(0.0).sqrt();
        let (c, s) = (cos(self.pitch), sin(self.pitch));
        let (high, near) = (v * c - z * s, v * s + z * c);
        if near >= 0.0 {
            return ((x, HEAD.1 * high), near);
        }
        // (round the edge: it stays on it)
        let out = (u * u + high * high).sqrt().max(1e-6);
        ((HEAD.0 * u / out, HEAD.1 * high / out), near)
    }

    /// A shape on his face.
    fn worn(&self, pts: &[P]) -> Vec<P> {
        pts.iter().map(|&p| self.on(p).0).collect()
    }

    /// Whether the point `p` of his face is to be seen.
    fn seen(&self, p: P) -> bool {
        self.on(p).1 > 0.12
    }

    /// The top of his bald head, where a pigeon sits.
    fn crown(&self) -> P {
        let place = Place::facing(up(self.at, self.h), 0.0).scaled(self.k, self.k);
        place.point((0.0, 0.97 * HEAD.1 * cos(self.pitch)))
    }

    /// Draws him, the mats of the balls at `mats` before him.
    fn draw(&self, fx: &mut Fx, mats: &[P]) {
        let k = self.k;
        let place = Place::facing(up(self.at, self.h), 0.0).scaled(k, k);
        let (rx, ry) = HEAD;
        // (upright he has a jaw; bowed one sees the round of his skull)
        let low = 1.0 - seg(self.pitch, 0.1, 0.8);
        self.bust(fx, place, low, mats);
        let mut t = Tool::new(place);
        for x in [-1.0, 1.0] {
            let ear = self.on((x * rx * 0.985, -0.1)).0;
            t.oval(
                (ear.0 + 0.12 * x, ear.1),
                0.5,
                0.35 + 0.55 * low,
                mix(MARBLE, SHADE, 0.3),
            );
        }
        let egg = |k: f64, a: f64| {
            let down = low * (-sin(a)).max(0.0);
            (
                k * rx * cos(a) * (1.0 - 0.24 * down),
                k * ry * sin(a) * (1.0 + 0.08 * down),
            )
        };
        let round: Vec<P> = (0..40).map(|i| egg(1.0, f64::from(i) * TAU / 40.0)).collect();
        t.slab(&round, MARBLE);
        // the side away from the lamp
        let edge = (0..=16)
            .map(|i| f64::from(i) / 16.0)
            .map(|u| (u, egg(0.985, PI * (0.6 + 0.85 * u))));
        let back = edge.clone().rev().map(|(u, p)| (p.0 + 1.15 * bump(u), p.1));
        let shade: Vec<P> = edge.map(|(_, p)| p).chain(back).collect();
        t.slab(&shade, SHADE).flat();
        // an old crack over his forehead
        let crack = [(1.25, 1.95), (0.95, 2.5), (1.35, 2.95), (0.85, 3.5)];
        t.taper(&self.worn(&crack), 0.05 * k, 0.12 * k, DEEP).flat();
        for x in [-1.0, 1.0] {
            self.eye(&mut t, x);
        }
        let mouth = (0.0, -2.55);
        if self.seen(mouth) {
            if self.sorry > 0.5 {
                t.slab(&self.worn(&oval(mouth, 0.52, 0.52)), HOLLOW).flat();
            } else {
                t.taper(
                    &self.worn(&[(-0.8, -2.5), (0.0, -2.62), (0.8, -2.5)]),
                    0.1 * k,
                    0.1 * k,
                    DEEP,
                )
                .flat();
            }
        }
        let c = (0.0, -0.95);
        if self.seen(c) {
            if self.nose {
                let (mid, up_) = (self.on(c).0, self.on((0.0, c.1 + 1.0)).0);
                nose(&mut t, mid, (1.0, (up_.1 - mid.1).max(0.1)), k);
            } else {
                // where it broke off: a flat stump, rough at its edge
                let at = |k: f64, up_: f64| -> Vec<P> {
                    let pts: Vec<P> = STUMP.iter().map(|p| (k * p.0, c.1 + k * p.1 + up_)).collect();
                    self.worn(&pts)
                };
                t.slab(&at(1.22, 0.0), DEEP)
                    .flat()
                    .slab(&at(0.95, 0.0), mix(SHADE, WHITE, 0.35))
                    .flat();
                for (x, y, r) in [(-0.3, -0.3, 0.09), (0.28, -0.12, 0.07), (-0.02, 0.22, 0.06)] {
                    t.slab(&self.worn(&oval((x, c.1 + y), r, r)), DEEP).flat();
                }
            }
        }
        fx.tool(t);
    }

    /// One of his eyes (`x` 1 the right one): blank, as a statue's, its pupil drilled, its lid heavy; and its brow, level
    /// or up in the middle.
    fn eye(&self, t: &mut Tool, x: f64) {
        let k = self.k;
        let c = (1.45 * x, 0.3);
        if self.seen(c) {
            let look = (
                lerp(0.3 * self.look.0, -0.52 * x, self.cross),
                lerp(0.22 * self.look.1, -0.24, self.cross),
            );
            t.slab(&self.worn(&oval(c, 0.98, 0.72)), DEEP)
                .flat()
                .slab(&self.worn(&oval(c, 0.86, 0.6)), WHITE)
                .flat()
                .slab(&self.worn(&oval((c.0 + look.0, c.1 + look.1), 0.28, 0.3)), DEEP)
                .flat();
            if self.open < 1.0 {
                let y = c.1 + 0.62 - 1.24 * (1.0 - self.open);
                let lid: Vec<P> = oval(c, 0.98, 0.72).into_iter().map(|p| (p.0, p.1.max(y))).collect();
                t.slab(&self.worn(&lid), mix(MARBLE, SHADE, 0.45)).flat();
                t.taper(
                    &self.worn(&[(c.0 - 0.9, y), (c.0, y), (c.0 + 0.9, y)]),
                    0.07 * k,
                    0.07 * k,
                    DEEP,
                )
                .flat();
            }
        }
        if self.seen((1.5 * x, 1.4)) {
            let (inner, outer) = (0.7 * self.sorry, -0.5 * self.sorry);
            let brow = [(0.55 * x, 1.32 + inner), (1.5 * x, 1.55), (2.5 * x, 1.25 + outer)];
            t.taper(&self.worn(&brow), 0.26 * k, 0.17 * k, SHADE);
        }
    }

    /// His shoulders, cut off below in a round as a bust's are; and as he bows the round of his back, behind his head.
    fn bust(&self, fx: &mut Fx, mut place: Place, low: f64, mats: &[P]) {
        let k = self.k;
        place.at.2 = if low < 0.5 { place.at.2 - 0.05 } else { MID - 0.6 };
        let mut t = Tool::new(place);
        if low < 0.5 {
            let out = 1.0 - 2.0 * low;
            let (y, r) = (1.3 * out, lerp(3.4, 4.35, out));
            t.slab(&oval((0.0, y), r, 3.6), SHADE)
                .slab(&oval((-0.4, y - 0.15), r - 0.5, 3.35), mix(SHADE, DEEP, 0.45))
                .flat();
            fx.tool(t);
            return;
        }
        // (they come out from behind it as he straightens)
        let in_ = 2.0 * (1.0 - low);
        let sh = |p: &P| (p.0 * (1.0 - 0.4 * in_), p.1 + 4.6 * in_);
        const HALF: [P; 10] = [
            (1.6, -2.4),
            (1.75, -3.1),
            (2.7, -3.5),
            (4.0, -3.75),
            (4.95, -4.3),
            (5.35, -5.3),
            (5.2, -6.5),
            (4.2, -7.5),
            (2.4, -8.1),
            (0.0, -8.3),
        ];
        let left = HALF.iter().rev().skip(1).map(|p| (-p.0, p.1));
        let all: Vec<P> = HALF.iter().copied().chain(left).map(|p| sh(&p)).collect();
        const DIM: [P; 8] = [
            (-1.7, -3.2),
            (-2.7, -3.6),
            (-3.95, -3.85),
            (-4.85, -4.36),
            (-5.24, -5.3),
            (-5.1, -6.45),
            (-4.15, -7.4),
            (-3.9, -5.4),
        ];
        // (the mats that lie before him stay as they are: he leaves room for them, and the room is dark, as if in their shadow)
        let on = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| place.point(p)).collect() };
        let all = on(&all);
        fx.paper().poly(&all, mix(DEEP, INK, 0.7), 1.0);
        let mut t = Tool::new(Place::facing(place.at, 0.0));
        // (from the page to the tool, whose y goes up)
        let own = |p: P| (p.0 - place.at.0, place.at.1 - p.1);
        let flat = |t: &mut Tool, pts: &[P], col: Col| {
            for piece in round_mats(pts, mats) {
                let piece: Vec<P> = piece.into_iter().map(own).collect();
                t.slab(&piece, col).flat();
            }
        };
        let line = |t: &mut Tool, pts: &[P], w: (f64, f64), col: Col| {
            for (i, e) in pts.windows(2).enumerate() {
                let n = (dist(e[0], e[1]) / 0.12).ceil().max(1.0);
                for j in 0..n as usize {
                    let (a, b) = (along(e[0], e[1], j as f64 / n), along(e[0], e[1], (j as f64 + 1.0) / n));
                    let u = (i as f64 + (j as f64 + 0.5) / n) / (pts.len() - 1) as f64;
                    let r = lerp(w.0, w.1, u);
                    if !mats.iter().any(|&m| covered(m, a) || covered(m, b)) {
                        t.taper(&[own(a), own(b)], r, r, col).flat();
                    }
                }
            }
        };
        let mut edge = all.clone();
        edge.push(all[0]);
        line(&mut t, &edge, (0.09, 0.09), INK);
        flat(&mut t, &all, MARBLE);
        flat(&mut t, &on(&DIM.iter().map(sh).collect::<Vec<P>>()), SHADE);
        // the folds of what he wears over them
        for x in [-1.0, 1.0] {
            for fold in [
                [(2.75, -3.6), (3.6, -5.2), (3.7, -7.2)],
                [(3.95, -3.85), (4.5, -5.0), (4.45, -6.6)],
            ] {
                let fold: Vec<P> = fold.iter().map(|p| sh(&(x * p.0, p.1))).collect();
                line(&mut t, &on(&fold), (0.09 * k, 0.05 * k), DEEP);
            }
        }
        fx.tool(t);
    }
}

/// The room that the mat of a ball needs, lying as crooked as it likes: to its sides and up from the ball's middle, and down
/// with its gauge.
const ROOM: (f64, f64) = (1.5, 1.95);

/// Whether the page point `p` lies in the room of the mat whose ball is at `m`.
fn covered(m: P, p: P) -> bool {
    (p.0 - m.0).abs() < ROOM.0 && (-ROOM.0..ROOM.1).contains(&(p.1 - m.1))
}

/// What of the shape `pts` lies on the page round the mats of the balls at `mats`, in pieces.
fn round_mats(pts: &[P], mats: &[P]) -> Vec<Vec<P>> {
    // what of it lies where `side` is above 0
    let cut = |pts: &[P], side: &dyn Fn(P) -> f64| -> Vec<P> {
        let mut out = Vec::new();
        for (i, &a) in pts.iter().enumerate() {
            let b = pts[(i + 1) % pts.len()];
            let (u, v) = (side(a), side(b));
            if u >= 0.0 {
                out.push(a);
            }
            if (u >= 0.0) != (v >= 0.0) {
                out.push(along(a, b, u / (u - v)));
            }
        }
        out
    };
    let mut pieces = vec![pts.to_vec()];
    for &m in mats {
        let mut next = Vec::new();
        for piece in pieces {
            let (left, right) = (m.0 - ROOM.0, m.0 + ROOM.0);
            let between = cut(&cut(&piece, &|p| p.0 - left), &|p| right - p.0);
            next.push(cut(&piece, &|p| left - p.0));
            next.push(cut(&piece, &|p| p.0 - right));
            next.push(cut(&between, &|p| m.1 - ROOM.0 - p.1));
            next.push(cut(&between, &|p| p.1 - m.1 - ROOM.1));
        }
        pieces = next.into_iter().filter(|p| p.len() > 2).collect();
    }
    pieces
}

/// An ellipse's points.
fn oval(c: P, rx: f64, ry: f64) -> Vec<P> {
    (0..24)
        .map(|i| f64::from(i) * TAU / 24.0)
        .map(|a| (c.0 + rx * cos(a), c.1 + ry * sin(a)))
        .collect()
}

/// His nose, from its root to its wings.
const NOSE: [P; 9] = [
    (-0.3, 1.0),
    (0.3, 1.0),
    (0.42, -0.1),
    (0.8, -0.5),
    (0.62, -0.95),
    (0.0, -1.1),
    (-0.62, -0.95),
    (-0.8, -0.5),
    (-0.42, -0.1),
];

/// What is left where it was.
const STUMP: [P; 13] = [
    (-0.3, 0.95),
    (-0.05, 0.62),
    (0.2, 0.98),
    (0.34, 0.5),
    (0.2, 0.15),
    (0.62, 0.05),
    (0.72, -0.5),
    (0.36, -0.52),
    (0.15, -0.92),
    (-0.2, -0.6),
    (-0.62, -0.8),
    (-0.68, -0.15),
    (-0.28, 0.2),
];

/// A nose of marble at `c`, `size` wide and high; all of its tool is `k` big.
fn nose(t: &mut Tool, c: P, size: P, k: f64) {
    let at = |p: P| (c.0 + p.0 * size.0, c.1 + p.1 * size.1);
    let pts: Vec<P> = NOSE.iter().map(|&p| at(p)).collect();
    let big: Vec<P> = NOSE.iter().map(|&p| at((1.13 * p.0, 1.07 * p.1))).collect();
    t.slab(&big, DEEP).flat().slab(&pts, MARBLE);
    t.slab(
        &[
            at((-0.3, 0.9)),
            at((-0.08, 0.95)),
            at((-0.12, -0.5)),
            at((-0.6, -0.85)),
            at((-0.75, -0.5)),
            at((-0.4, -0.1)),
        ],
        SHADE,
    )
    .flat();
    for x in [-0.36, 0.36] {
        t.dot(at((x, -0.78)), 0.15 * k * size.1, HOLLOW).flat();
    }
}

/// How big he is upright, and as his head comes down; how far he bows.
const UPRIGHT: f64 = 0.58;
const BOWED: f64 = 1.05;
const DEEPEST: f64 = 1.42;

/// The balls that a bow of his strikes, in turn: the beat, and the ball's blow.
fn struck_by(s: &Strike, second: bool) -> Vec<(f64, &Blow)> {
    (s.blows.iter())
        .filter(|b| b.kind == HitKind::Own && (b.slot >= 4) == second)
        .map(|b| (0.5 * b.slot as f64, b))
        .collect()
}

/// He rises behind you; he sees you; and he is well brought up.
fn so_sorry(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let d = s.dir();
    let one = struck_by(s, false);
    let two = struck_by(s, true);
    let first = one.first().map_or(s.to, |b| b.1.at);
    let mean = one.iter().map(|b| b.1.at.0).sum::<f64>() / (one.len().max(1)) as f64;
    let cx = if one.is_empty() { first.0 } else { mean };
    // where he stands upright: behind the ball at `at`, a little to his own side, where no number is (one that lies too
    // near the page's upper edge has him beside it)
    let stands = |at: P| -> P {
        let near = 1.0 - seg(at.1, 5.6, 7.0);
        (
            lerp(at.0 - 1.1 * d, at.0 - 3.7 * d, near),
            lerp(at.1 - 3.3, f64::max(at.1 - 0.8, 4.4), near),
        )
    };
    // how he bows: over whom, and when his forehead is on each
    let last = |of: &[(f64, &Blow)], or: f64| of.last().map_or(or, |b| b.0);
    let end1 = last(&one, 0.0);
    let end2 = last(&two, end1 + 0.2);
    let edge = |of: &[(f64, &Blow)], from: f64, b: f64| -> P {
        // where the lower edge of his head is as it rolls from the first to the last
        let line: Vec<(f64, P)> = if of.is_empty() {
            vec![(from, first)]
        } else {
            of.iter()
                .map(|&(t, b)| (t, (b.at.0, b.at.1 - if b.shielded { 0.85 } else { 0.0 })))
                .collect()
        };
        let mut at = line[0].1;
        for w in line.windows(2) {
            let u = ei(seg(b, w[0].0 + 0.1, w[1].0));
            at = (lerp(at.0, w[1].1.0, u), lerp(at.1, w[1].1.1, u));
        }
        (lerp(cx, at.0, 0.6), at.1 - 0.62)
    };
    let falls = |from: f64, hit: f64| 0.3 * eio(s.on(from, from + 0.5)) + 0.7 * ei(s.on(hit - 0.4, hit));
    let up1 = eio(s.on(end1 + 0.4, f64::max(1.5, end1 + 0.75)));
    let up2 = eio(s.on(end2 + 0.2, end2 + 0.65));
    let bow1 = falls(-1.05, 0.0) * (1.0 - up1);
    // (nobody left to bow to once more: his nose is off at the first)
    let hit2 = two.first().map_or(end1 + 0.2, |b| b.0);
    // who has his nose in the end; or whose mat it lies on, if nobody is left to have it
    let wears = two.iter().rev().find(|b| !b.1.popped).map(|b| b.1.ball);
    let last_popped = (s.blows.iter()).filter(|b| b.popped).max_by_key(|b| b.slot);
    let lies = last_popped.map_or(first, |b| b.at);
    // (he comes up again behind the one he has struck last; while he is bowed nobody sees where he stands)
    let stand = stands(if s.b < end1 + 0.1 {
        first
    } else if s.b < hit2 {
        one.last().map_or(first, |b| b.1.at)
    } else {
        two.iter().rev().find(|b| !b.1.popped).map_or(lies, |b| b.1.at)
    });
    let again = if two.is_empty() { 0.0 } else { s.on(hit2 - 0.6, hit2) };
    let bow2 = again * again * (1.0 - up2);
    let (bow, over, rising) = if two.is_empty() || s.b < end1 + 1.0 && s.b < hit2 - 0.6 {
        (bow1, edge(&one, 0.0, s.b), up1 > 0.0)
    } else {
        (bow2, edge(&two, 2.5, s.b), up2 > 0.0)
    };
    // (he is as big as that already as he comes down: so much white must not come at once)
    let k = lerp(UPRIGHT, BOWED, if rising { bow } else { eo(bow) });
    // he comes up out of the depth of the page in two heaves
    let rises = 0.45 * pop(s.on(-4.0, -3.7)) + 0.55 * pop(s.on(-3.0, -2.65));
    let g = Giant {
        at: (
            lerp(stand.0, over.0, bow),
            lerp(stand.1 + 3.0 * (1.0 - rises), over.1 - HEAD.1 * BOWED, bow),
        ),
        h: if bow > 0.35 { MID + 1.2 } else { MID + 0.6 },
        k: k * rises,
        pitch: DEEPEST * bow,
        look: if s.b < -2.0 || (3.3..9.0).contains(&s.b) {
            (0.0, -0.2)
        } else {
            (0.0, -1.0)
        },
        open: if s.b < -2.0 {
            0.55
        } else if s.b < -0.8 {
            0.8
        } else if bow > 0.6 {
            0.0
        } else if s.b < 0.0 {
            0.5
        } else {
            1.0
        },
        sorry: if s.b > 0.0 { 1.0 } else { 0.0 },
        nose: s.b < hit2,
        cross: eo(s.on(end2 + 0.65, end2 + 0.75)),
    };
    if g.k > 0.05 {
        let mats: Vec<P> = s.foes.iter().chain(&s.mates).map(|b| b.at).collect();
        g.draw(fx, &mats);
        // the pigeon on his bald head goes along with it all
        let shaken = s.since(0.0).min(if s.b >= hit2 { s.since(hit2) } else { 9.0 });
        let hop = if s.b >= 0.0 { bump(seg(shaken, 0.0, 0.35)) } else { 0.0 };
        let top = g.crown();
        let p = Pigeon {
            k: 1.15 * k / UPRIGHT * rises.min(1.0) * 0.85,
            sits: 1.0 - hop.min(1.0),
            wings: (hop > 0.05).then_some(sin(38.0 * s.t)),
            ..Pigeon::at(up((top.0, top.1 + 0.15 - 0.9 * hop), g.h + 0.15), d)
        };
        p.draw(fx);
    }
    for (i, b) in [-4.0, -3.0].into_iter().enumerate() {
        let age = s.since(b);
        let from = stands(first);
        dusty(fx, (from.0, from.1 + 3.4), 3.4, age, s.seed + 60 + i as u64);
        if age > 0.0 && age < 0.6 {
            fx.ripple(from, 1.0 + 9.0 * age, 1.2, 2.0, 0.22 * (1.0 - age / 0.6));
        }
    }
    // those it is meant for: up they look, every time
    let mut seen: Vec<usize> = Vec::new();
    for &(t, b) in one.iter().chain(&two) {
        if seen.contains(&b.ball) {
            continue;
        }
        seen.push(b.ball);
        let v = Victim::new(s, Some(b.ball), b.at);
        let again = two.iter().find(|x| x.1.ball == b.ball).map_or(2.5, |x| x.0);
        let mine = wears == Some(b.ball) && s.b >= end2;
        let list = [
            Gaze(-4.0, (0.0, 0.5), 1.0, 1.0),
            Gaze(-1.8, (0.0, 1.0), 1.0, 1.2),
            Gaze(-0.6, (0.0, 1.0), 1.0, 1.45),
            Gaze(t, (0.0, 0.0), 0.0, 1.0),
            Gaze(f64::max(t + 0.6, 1.4), (0.0, 1.0), 0.65, 1.0),
            Gaze(2.05, (0.0, 1.0), 1.0, 1.4),
            Gaze(again, (0.0, 0.0), 0.0, 1.0),
            Gaze(3.3, if mine { (0.0, -1.0) } else { (0.0, 0.6) }, 0.75, 1.0),
        ];
        let flat = [t, again].map(|b0| eo(s.on(b0, b0 + 0.05)) * (1.0 - pop(s.on(b0 + 0.6, b0 + 0.9))));
        let under = flat[0].max(flat[1]);
        let cross = mine && s.b > 3.3;
        let mut eyes = v.eyes(s, &list);
        eyes.look.0 = if cross { 0.0 } else { eyes.look.0 };
        v.plays(
            fx,
            s,
            Pose {
                off: (0.0, 0.3 * under),
                squash: -0.26 * under,
                way: PI / 2.0,
                ..Pose::REST
            },
            Some(eyes),
        );
        if mine && v.stands(s.b) {
            // his nose is where he left it (and smells that somebody is missing)
            let missing = s.blows.iter().any(|b| b.popped && s.b >= 0.5 * b.slot as f64);
            let sniff = if missing { sniffs(s, hit2) } else { 0.0 };
            let mut t = Tool::new(Place::facing(
                up((b.at.0, b.at.1 + 0.32 + 0.3 * under), MID + 0.7),
                0.1 * ring(s.since(3.35), 4.0, 0.5),
            ));
            nose(
                &mut t,
                (0.0, 0.0),
                (0.62 * (1.0 - 0.12 * sniff), 0.62 * (1.0 + 0.16 * sniff)),
                1.0,
            );
            fx.tool(t);
        }
    }
    // nobody left to have it: it lies on the mat alone, and sniffs
    if wears.is_none() && s.b >= hit2 {
        let sniffs = sniffs(s, hit2);
        let place = Place::facing(up((lies.0, lies.1 + 0.3 - 0.12 * sniffs), MID), 0.35)
            .scaled(1.0 - 0.12 * sniffs, 1.0 + 0.16 * sniffs);
        let mut t = Tool::new(place);
        let there = last_popped.is_some_and(|b| s.b < 0.5 * b.slot as f64);
        let size = if there { 0.62 } else { 0.95 };
        nose(&mut t, (0.0, 0.0), (size, size), 1.0);
        fx.tool(t);
    }
}

/// How much his nose sniffs, twice and twice again, once it is off at the beat `off`.
fn sniffs(s: &Strike, off: f64) -> f64 {
    [1.5, 1.75, 3.0, 3.25]
        .map(|b| if b > off { bump(s.on(b, b + 0.2)) } else { 0.0 })
        .into_iter()
        .fold(0.0, f64::max)
}

/// What is left of his apology: his face, pressed into the paper where he bowed, and cracks round it.
fn face_down(fx: &mut Fx, s: &Strike) {
    let v = Victim::of(s);
    let k = s.on(3.9, 4.5);
    if k <= 0.0 || v.ball.is_none() {
        return;
    }
    let c = (v.at.0, v.at.1 - 2.6);
    let by = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| (c.0 + 0.85 * p.0, c.1 - 0.85 * p.1)).collect() };
    let head: Vec<P> = oval((0.0, 0.0), HEAD.0, HEAD.1)
        .iter()
        .map(|p| if p.1 < 0.0 { (p.0 * (1.0 + 0.06 * p.1), p.1) } else { *p })
        .collect();
    fx.cracks((c.0, c.1 - 0.6), 5.6, 7, 1.0, 0.7 * k, s.seed + 70);
    fx.press(&by(&head), 0.8 * k);
    for x in [-1.0, 1.0] {
        fx.press(&by(&oval((1.45 * x, 0.3), 0.98, 0.72)), k);
        fx.press(
            &by(&[
                (0.6 * x, 1.95),
                (1.5 * x, 1.75),
                (2.5 * x, 1.1),
                (2.5 * x, 0.95),
                (1.5 * x, 1.35),
                (0.6 * x, 1.55),
            ]),
            k,
        );
    }
    fx.press(&by(&oval((0.0, -2.55), 0.52, 0.52)), k);
    // (his nose had gone by then)
    let stub: Vec<P> = NOSE.iter().map(|p| (0.76 * p.0, -0.95 + 0.76 * p.1)).collect();
    fx.press(&by(&stub), k);
}
