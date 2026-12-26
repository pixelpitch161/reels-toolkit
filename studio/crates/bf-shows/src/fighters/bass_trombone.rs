//! BASS TROMBONE's show ([`Show`]): its four attacks as Bar Fight's page draws them. In the opera the Stone Guest comes
//! in to the sound of trombones, and that is who comes here: a hooded figure of marble on a low plinth, calm, polite and
//! very heavy. Nobody ever sees him move: whenever the ball looks away or shuts its eyes he stands somewhere else.
//!
//! - Don't look now. (steps, plain hit): three endings, each about who is looking. **Behind you**: the plinth is empty; you
//!   look left, you look right, and he stands behind you. He bows: BONK; and he stands on his plinth again and admires the
//!   lamp, plinth and all one ball nearer. **Do not blink**: eye to eye. Yours go red, and water; you blink: BONK. **Caught**:
//!   you turn round too early. There he is, on one corner of his plinth; a pigeon sits down on him, and he falls on you like
//!   a tree, still in his pose.
//! - LV2 CONDOLENCES. (trap): the bell tolls and a stone wreath drops round you. Three small mourners file past, each lays
//!   down a lily. You hop: you are still here! They bow the deeper. Then the slab comes, with your instrument on it.
//! - LV3 PIGEONS. (fan): five of them have been sitting on him. Now they sit on you; and one lays an egg. Nobody sits on him
//!   any more, till one comes home.
//! - LOW SO SORRY. (wave): a marble giant rises behind you, sees you, and is well brought up: he bows. His forehead comes down
//!   on all of you. He is appalled, and apologises: with a bow. He comes up without his nose; you have it.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, bump, cos, curve, dist, ei, eio, eo, fade, lerp, polar, pop, ring, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Stand, Strike, Tool, WHITE,
    Wants, Wear, Worn, blob, hex, jolt, mix, up,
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
    /// Whether he stands on his plinth, and whether he sits on it.
    plinth: bool,
    sits: bool,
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
            plinth: true,
            sits: false,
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
            plinth(&mut t, if self.sits { 0.5 } else { 0.0 });
        }
        if self.sits {
            self.seated(&mut t);
        } else {
            self.cloak(&mut t);
        }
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
        let mid = HOOD - f64::from(self.sits);
        let to = |(x, y): P| self.bent((x, mid + y));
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
        for x in [-0.21, 0.21] {
            let e = (c.0 + x + 0.17 * turn, c.1 + 0.04 + 0.2 * self.look.1);
            let long = 0.09 - 0.02 * turn.abs();
            let r = 0.082 * self.open;
            t.taper(&[to((e.0 - long, e.1)), to((e.0 + long, e.1))], r * k, r * k, SLIT)
                .flat();
        }
    }

    /// The rest of him as he sits, his knees to us.
    fn seated(&self, t: &mut Tool) {
        let k = self.k;
        t.slab(
            &[
                (-0.95, -0.1),
                (-0.98, 0.7),
                (-0.95, 1.05),
                (-0.72, 1.42),
                (0.72, 1.42),
                (0.95, 1.05),
                (0.98, 0.7),
                (0.95, -0.1),
            ],
            MARBLE,
        )
        .slab(
            &[
                (-0.9, 0.0),
                (-0.93, 0.7),
                (-0.9, 1.05),
                (-0.7, 1.35),
                (-0.4, 1.35),
                (-0.5, 0.0),
            ],
            SHADE,
        )
        .flat()
        .slab(
            &[
                (-1.12, -1.2),
                (-1.18, 0.1),
                (-0.9, 0.42),
                (0.9, 0.42),
                (1.18, 0.1),
                (1.12, -1.2),
            ],
            MARBLE,
        )
        .slab(&[(-1.06, -1.12), (-1.1, 0.1), (-0.8, 0.1), (-0.78, -1.12)], SHADE)
        .flat();
        t.taper(
            &[(-1.1, 0.12), (-0.5, 0.04), (0.0, 0.14), (0.5, 0.04), (1.1, 0.12)],
            0.05 * k,
            0.05 * k,
            DEEP,
        )
        .flat();
        for x in [-0.42, 0.0, 0.42] {
            t.taper(&[(x, -1.12), (0.92 * x, -0.1)], 0.075 * k, 0.03 * k, DEEP)
                .flat();
        }
    }
}

/// His plinth: two low steps of darker stone, its top at y 0; `more` higher for one who sits on it.
fn plinth(t: &mut Tool, more: f64) {
    let (high, half) = PLINTH;
    let low = -high - more;
    t.bar(-half, low, half, low + 0.36, mix(MARBLE, SHADE, 0.5)).bar(
        -half + 0.2,
        low + 0.36,
        half - 0.2,
        0.0,
        mix(MARBLE, SHADE, 0.25),
    );
}

/// The plinth with nobody on it: a pale round where he stood, and dust.
fn bare_plinth(fx: &mut Fx, foot: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(foot, MID - 0.2), 0.0).scaled(k, k));
    plinth(&mut t, 0.0);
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

/// Where his plinth stands to begin with, and one ball nearer.
const FAR: P = (4.5, 1.75);
const NEAR: P = (3.05, 1.75);

/// The first time: the plinth is empty; he stands behind you.
fn behind_you(fx: &mut Fx, s: &Strike, v: &Victim) {
    let d = s.dir();
    let c = v.at;
    let by = |p: P| (c.0 - d * p.0, c.1 + p.1);
    let gone = v.pops == Some(0.0);
    let up_by = v.rim - 1.0;
    let stands = Guest::at(by(FAR), d);
    let behind = Guest {
        plinth: false,
        h: MID - 0.3,
        look: (0.25, -0.75),
        ..Guest::at((c.0 - 0.45 * d, c.1 + 0.2 - up_by), d)
    };
    let bows = Guest {
        bow: 2.2,
        h: MID + 0.5,
        look: (0.5, -0.2),
        foot: (c.0 - 2.42 * d, c.1 - 0.42 - up_by),
        ..behind
    };
    let mut poses = vec![
        (-4.0, Some(stands)),
        (-3.0, None),
        (-1.0, Some(behind)),
        (0.0, Some(bows)),
    ];
    if gone {
        // nobody there: he looks for you on your mat; and then he sees us, and is stone
        let peers = Guest {
            foot: (c.0 - 2.1 * d, c.1 + 0.1),
            bow: 1.75,
            look: (0.9, -0.6),
            ..bows
        };
        poses.extend([
            (0.6, Some(peers)),
            (
                0.95,
                Some(Guest {
                    look: (-0.5, -0.9),
                    ..peers
                }),
            ),
            (
                1.25,
                Some(Guest {
                    look: (-0.7, 0.4),
                    open: 2.0,
                    ..peers
                }),
            ),
            (
                1.6,
                Some(Guest {
                    look: (0.0, 0.0),
                    ..behind
                }),
            ),
        ]);
    } else {
        // admiring the lamp; and nearer, still admiring it
        let lamp = Guest {
            look: (0.6, 1.0),
            bow: -0.45,
            face: -d,
            ..stands
        };
        poses.extend([(0.8, Some(lamp)), (2.5, Some(Guest { foot: by(NEAR), ..lamp }))]);
    }
    let here = cut(s.b, &poses).flatten();
    if here.is_none_or(|g| !g.plinth) {
        bare_plinth(fx, by(FAR), TALL);
    }
    let base = |p: P| (by(p).0, by(p).1 + 0.5);
    if !gone && s.b >= 2.5 {
        // somebody has pushed it over the page
        let a = 0.75 * (1.0 - s.on(3.9, 4.4));
        for x in [-0.9, 0.9] {
            let (p, q) = (base(FAR), base(NEAR));
            fx.paper()
                .line((p.0 + x, p.1 + 0.16), (q.0 + x, q.1 + 0.16), 0.13, hex(0x5a3a2a), a);
        }
    }
    if let Some(g) = here {
        g.draw(fx);
    }
    for (b, p) in [(-4.0, FAR), (2.5, NEAR)] {
        if b < 0.0 || !gone {
            dusty(fx, base(p), 1.6, s.since(b), s.seed + 1);
        }
    }
    if !gone {
        // (he whistles to himself)
        for (b, p) in [(1.3, FAR), (3.15, NEAR)] {
            let u = s.on(b, b + 0.9);
            if u > 0.0 && u < 1.0 {
                let at = (by(p).0 - d * (0.7 + 0.9 * u), by(p).1 - 3.3 - 1.0 * eo(u));
                fx.note(
                    up(at, MID + 1.0),
                    0.95 * pop(seg(u, 0.0, 0.25)) * (1.0 - ei(seg(u, 0.7, 1.0))),
                    WHITE,
                    0.25 * sin(6.0 * u),
                );
            }
        }
    }
    let eyes = v.eyes(
        s,
        &[
            Gaze(-4.0, (1.0, 0.1), 1.0, 1.0),
            Gaze(-3.4, (-1.0, 0.3), 1.0, 1.0),
            Gaze(-2.6, (1.0, -0.1), 1.0, 1.25),
            Gaze(-2.0, (-1.0, 0.0), 1.0, 1.25),
            Gaze(-1.5, (1.0, 0.0), 1.0, 1.2),
            Gaze(-1.05, (0.0, 0.0), 0.62, 1.0),
            Gaze(0.0, (0.0, 0.0), 0.0, 1.0),
            Gaze(0.84, (0.0, 1.0), 1.0, 1.3),
            Gaze(1.1, (1.0, 0.25), 1.0, 1.2),
            Gaze(2.0, (0.0, 0.0), 0.6, 1.0),
            Gaze(2.95, (1.0, 0.25), 1.0, 1.35),
        ],
    );
    // his forehead lies on it till he is gone; round it goes, to look; and later it starts
    let whirl = eio(s.on(0.8, 1.1));
    let under = s.on(0.0, 0.05) * (1.0 - eo(s.on(0.78, 0.95)));
    let start = bump(s.on(3.0, 3.25));
    v.plays(
        fx,
        s,
        Pose {
            off: (0.3 * d * start, 0.16 * under - 0.25 * bump(whirl) - 0.15 * start),
            squash: -0.16 * under,
            way: PI / 2.0,
            roll: -360.0 * d * whirl,
            ..Pose::REST
        },
        Some(eyes),
    );
}

/// What staring does to the eyes of a ball at `at`, `wide` as they are: they go `red` (0 to 1), and `wet`.
fn sore(fx: &mut Fx, at: P3, wide: f64, red: f64, wet: f64, seed: u64) {
    if red <= 0.0 && wet <= 0.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let c = (side * 0.36 * wide.max(1.0), 0.12);
        for (j, an) in [0.7, 2.4, 4.1, 5.6].into_iter().enumerate() {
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

/// The second time: eye to eye. It is marble, and it need not blink.
fn do_not_blink(fx: &mut Fx, s: &Strike, v: &Victim) {
    let d = s.dir();
    let c = v.at;
    let away = v.rim - 1.0;
    let foot = (c.0 - d * (2.95 + away), c.1 + 1.75);
    let stares = Guest {
        bow: 0.62,
        look: (1.0, -0.1),
        h: MID + 0.4,
        ..Guest::at(foot, d)
    };
    let mut poses = vec![(-9.0, stares), (0.0, Guest { bow: 1.5, ..stares })];
    if v.pops.is_some() {
        poses.push((0.5, stares));
    } else {
        // he stands where he stood; and at the next blink he has only sat down beside it
        let sits = Guest {
            sits: true,
            look: (0.0, 0.1),
            bow: 0.0,
            foot: (c.0 - 2.85 * d, c.1 + 0.8),
            ..stares
        };
        poses.extend([(0.7, stares), (3.25, sits)]);
    }
    if let Some(g) = cut(s.b, &poses) {
        g.draw(fx);
        let base = (g.foot.0, g.foot.1 + 0.55);
        dusty(fx, base, 1.6, s.since(-4.0), s.seed + 1);
        if v.pops.is_none() {
            dusty(fx, base, 1.4, s.since(3.25), s.seed + 2);
        }
    }
    // the eyes of one that burst hang there, and go on staring
    let hang = v.pops.map(|p| s.b - p).filter(|b| (0.12..1.72).contains(b));
    if let Some(b) = hang {
        let k = 1.0 - ei(seg(b, 1.6, 1.72));
        let eyes = Eyes {
            look: (-d, 0.0),
            open: 1.0 - f64::from(b > 1.45),
            wide: 1.35 * k,
            lid: v.lid,
        };
        let at = up((c.0, c.1 + 0.04 * sin(5.0 * s.t)), MID + 0.6);
        eyes.draw(fx, at, 1.0, 0.0);
        if b < 1.45 {
            sore(fx, at, 1.35, 1.0, 0.0, s.seed);
        }
    }
    let list = [
        Gaze(-4.0, (1.0, 0.0), 1.0, 1.0),
        Gaze(-3.0, (1.0, 0.0), 1.0, 1.3),
        Gaze(-2.0, (1.0, 0.0), 1.0, 1.55),
        Gaze(-1.0, (1.0, 0.0), 1.0, 1.8),
        Gaze(-0.5, (0.0, 0.0), 0.0, 1.0),
        Gaze(0.9, (1.0, 0.9), 0.55, 1.0),
        Gaze(2.0, (1.0, 0.0), 1.0, 1.6),
        Gaze(2.5, (1.0, 0.0), 1.0, 1.85),
        Gaze(3.0, (1.0, 0.0), 0.0, 1.0),
        Gaze(3.45, (1.0, 0.1), 0.62, 1.0),
    ];
    let eyes = v.eyes(s, &list);
    // it leans in, and trembles; is flat; and comes up from the page for another go
    let strains = [(-1.0, -0.5), (2.45, 3.0)].iter().any(|&(a, b)| (a..b).contains(&s.b));
    let lean = eo(s.on(-4.0, -3.7)) * (1.0 - s.on(-0.5, -0.4)) + eo(s.on(2.0, 2.2)) * (1.0 - s.on(3.0, 3.1));
    let flat = eo(s.on(0.0, 0.1)) * (1.0 - pop(s.on(1.95, 2.2)));
    let shake = if strains { 0.045 * sin(70.0 * s.t) } else { 0.0 };
    let pose = Pose {
        off: (d * (0.35 * flat - 0.12 * lean) + shake, 0.3 * flat),
        squash: -0.2 * flat,
        way: PI / 2.0,
        roll: d * 14.0 * flat,
        ..Pose::REST
    };
    v.plays(fx, s, pose, Some(eyes));
    if v.stands(s.b) && eyes.open > 0.9 {
        let red = s.on(-2.0, -1.8).min(1.0 - s.on(-0.5, -0.45)).max(s.on(2.0, 2.15));
        let wet = if s.b < 0.0 {
            pop(s.on(-1.0, -0.75))
        } else {
            pop(s.on(2.45, 2.65))
        };
        let at = up((c.0 + pose.off.0, c.1 + pose.off.1), MID + 0.35);
        sore(fx, at, eyes.wide, red, wet, s.seed);
    }
    if v.ball.is_some() {
        // what the blink squeezes out
        for b in [-0.5, 3.0] {
            if v.stands(b) {
                fx.splash(
                    up((c.0, c.1 + 0.4), MID + 0.5),
                    None,
                    s.since(b),
                    0.5,
                    6,
                    5.0,
                    hex(0x7cc4ff),
                    s.seed + 7,
                );
            }
        }
    }
}

/// How far he is tipped as he is caught on one corner of his plinth, as he lies over a ball, and on the bare page.
const TIPS: [f64; 3] = [0.32, 1.24, 1.52];

/// The third time you turn round too early. There he is, on one corner of his plinth; and he holds.
fn caught(fx: &mut Fx, s: &Strike, v: &Victim) {
    let d = s.dir();
    let c = v.at;
    let at = |x: f64, lean: f64| Guest {
        lean,
        corner: PLINTH.1 * lean.signum(),
        // (behind the others, till he falls)
        h: if s.b < -0.3 { MID - 0.1 } else { MID + 0.5 },
        ..Guest::at((c.0 - d * x, c.1 + 0.1 - 0.5 * (v.rim - 1.0)), d)
    };
    let falls = ei(s.on(-0.45, 0.0));
    let flat = v.pops.map_or(0.0, |p| ei(s.on(p + 0.2, p + 0.45)));
    let creak = s.on(-1.0, -0.9);
    let wobble = 0.035 * ring(s.since(-2.0), 4.0, 0.5) + 0.05 * ring(s.since(-1.0), 5.0, 0.6);
    let tip = lerp(TIPS[0] + 0.09 * creak + wobble, TIPS[1], falls) + (TIPS[2] - TIPS[1]) * flat
        - 0.05 * bump(s.on(0.5, 0.7)) * (1.0 - flat);
    // as long as nobody looks he comes on: corner, corner
    let g = cut(
        s.b,
        &[
            (-9.0, at(6.4, 0.0)),
            (-3.6, at(5.6, 0.2)),
            (-3.3, at(4.8, -0.2)),
            (-3.02, at(3.96, tip)),
        ],
    )
    .unwrap_or(at(3.96, tip));
    g.draw(fx);
    // the pigeon: down on his hood; up as he falls; down on his foot; up him, and down
    let hood = g.crown();
    let far = (c.0 - 1.5 * d, c.1 - 6.5);
    let high = (c.0 - 2.4 * d, c.1 - 3.6);
    let h = MID + 0.9;
    let mut p = Pigeon::at(up(hood, h), d);
    let flap = sin(38.0 * s.t);
    if s.b < -2.6 {
        // (nobody yet)
    } else if s.b < -2.0 {
        let u = s.on(-2.6, -2.0);
        let line = curve(far, (hood.0 + 0.5 * d, hood.1 - 2.5), hood, 12);
        p.at = up(along_path(&line, u).0, h);
        p.face = -d;
        p.wings = Some(flap);
        p.draw(fx);
    } else if s.b < -0.35 {
        p.face = -d;
        p.sits = 0.35 * bump(s.on(-2.0, -1.7));
        p.nod = (0.12 * ring(s.since(-1.0), 3.0, 0.6), 0.0);
        p.draw(fx);
    } else {
        // the back of him, from the plinth to the hood, as he lies; and the way down from there
        let ridge = [
            (-1.6, -0.3),
            (-1.12, 0.55),
            (-0.96, 1.4),
            (-0.96, 2.2),
            (-1.08, 2.95),
            (-0.7, 3.85),
        ];
        let walk: Vec<P> = ridge.iter().map(|&q| g.point(q)).collect();
        let start = walk[0];
        let step = |u: f64| along_path(&walk, u);
        if s.b < 1.5 {
            // up it goes, and it comes down where he ends
            let u = s.on(-0.35, 0.3);
            let w = s.on(0.8, 1.5);
            let up_there = along(hood, high, eo(u));
            let q = along(up_there, start, eio(w));
            p.at = up((q.0, q.1 - 0.5 * bump(w)), h + 1.5);
            p.wings = Some(flap);
        } else if v.pops.is_some() {
            // nobody under him: it sits down on him, in the middle
            let u = s.on(1.5, 1.9);
            let (q, _) = step(0.45 * u);
            p.at = up(q, h);
            p.sits = s.on(1.9, 2.1);
            p.fluff = 0.8 * pop(s.on(2.1, 2.4));
        } else {
            let (q, _) = step(s.on(2.0, 3.0));
            let off_ = s.on(3.0, 3.4);
            let down = (c.0 + 1.75 * d, c.1 + 1.35);
            let q = along(q, down, off_);
            p.at = up((q.0, q.1 - 1.0 * bump(off_)), h);
            let steps = (8.0 * PI * s.on(2.0, 3.0)).min(8.0 * PI);
            p.nod = (0.14 * sin(steps), 0.0);
            p.roll = 0.06 * sin(0.5 * steps);
            p.wings = (off_ > 0.0 && off_ < 1.0).then_some(flap);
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
            Gaze(1.0, (0.5, 1.0), 0.75, 1.0),
            Gaze(1.95, (1.0, 0.8), 0.75, 1.0),
            Gaze(2.5, (0.2, 1.0), 0.75, 1.0),
            Gaze(3.1, (-0.9, 0.2), 0.75, 1.0),
            Gaze(3.4, (-1.0, -0.7), 0.6, 1.0),
        ],
    );
    let under = s.on(0.0, 0.05);
    let whirl = eio(s.on(-3.15, -2.95));
    v.plays(
        fx,
        s,
        Pose {
            off: (0.0, 0.2 * under),
            squash: -0.16 * under,
            way: PI / 2.0,
            roll: -20.0 * d * bump(whirl),
            ..Pose::REST
        },
        Some(eyes),
    );
    let base = (c.0 - 3.6 * d, c.1 + 0.8);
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
const WREATH: f64 = 1.95;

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

/// A funeral wreath of stone leaves round `c`, a dark ribbon on it, `k` big and turned by `roll`.
fn wreath(fx: &mut Fx, c: P, h: f64, k: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, h), roll).scaled(k, k));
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

/// How big a mourner is beside the Guest himself, and in which row they go past.
const SMALL: f64 = 0.5;
const ROW: f64 = 3.0;

/// A small mourner on his way: at `x` balls past the ball at `c`, `b` beats of his way behind him, bowed by `bow`, his
/// flower with him or not.
fn mourner(fx: &mut Fx, s: &Strike, c: P, x: f64, face: f64, bow: f64, goes: f64, flower: bool) {
    let d = s.dir();
    let g = Guest {
        k: SMALL,
        h: LOW + 0.3,
        plinth: false,
        bow,
        look: (0.6, -0.2),
        open: 1.5,
        lean: 0.14 * sin(PI * goes),
        ..Guest::at((c.0 + d * x, c.1 + ROW - 0.22 * bump(goes.fract())), d * face)
    };
    g.draw(fx);
    if flower {
        let at = g.point((0.95, 1.35));
        lily(fx, up(at, LOW + 0.4), -PI / 2.0 + 0.35 * d * face, 0.62);
    }
}

/// Where the flowers are laid, one a mourner.
const FLOWERS: [f64; 3] = [-1.75, 0.0, 1.75];

/// Which way they lie.
fn lies(d: f64) -> f64 {
    -PI / 2.0 + 0.55 * d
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
    // the wreath
    let falls = s.on(-0.75, 0.0);
    if falls > 0.0 {
        let h = LOW - 0.1 + HIGH * (1.0 - ei(falls));
        let rocks = 0.12 * ring(s.since(0.0), 4.0, 0.6);
        wreath(fx, c, h, 1.0 + 0.05 * bump(s.on(0.0, 0.3)), 0.7 * (1.0 - falls) + rocks);
        fx.paper()
            .ring(c, WREATH, 0.5 * falls, INK, 0.35 * falls * (1.0 - s.on(-0.05, 0.0)));
    }
    let burst = v.pops.is_some_and(|p| s.b >= p);
    // the flowers that lie there already
    for (i, x) in FLOWERS.into_iter().enumerate() {
        if s.b >= 1.0 + i as f64 {
            lily(fx, up((c.0 + d * x, c.1 + ROW - 0.75), LOW + 0.1), lies(d), 0.95);
        }
    }
    for i in (0..3usize).rev() {
        let mine = 1.0 + i as f64;
        if s.b < mine - 4.0 {
            continue;
        }
        // in the file, one place on each time one goes; to the flowers; and past
        let file = |n: f64| -(3.9 + 1.3 * n);
        let mut x = file(i as f64);
        let mut goes = 0.0;
        for j in 1..=i {
            let u = s.on(j as f64 - 0.4, j as f64 - 0.05);
            x += 1.3 * u;
            goes += u;
        }
        let stands = FLOWERS[i] - 0.9;
        let comes = s.on(mine - 0.45, mine - 0.05);
        x = lerp(x, stands, comes);
        goes += 2.0 * comes;
        let leaves = if i < 2 { s.on(mine + 0.72, mine + 1.1) } else { 0.0 };
        x = lerp(x, 3.6 + 1.3 * (1.0 - i as f64), leaves);
        goes += 2.0 * leaves;
        let past = leaves >= 1.0;
        // he bows as he lays it down; and deeper, all of them, when you hop
        let mut bow = 1.1 * bump(s.on(mine - 0.05, mine + 0.6));
        let deep = |from: f64| 1.35 * eio(s.on(from, from + 0.15)) * (1.0 - eio(s.on(from + 0.6, from + 0.8)));
        if !burst {
            bow += deep(1.65) + deep(2.65);
        }
        if s.b < 3.0 && i == 2 || s.b < 2.0 && i > 0 {
            // (whose turn it is not yet bows a little less)
            bow *= 0.6;
        }
        // on the last beat: exactly on time
        bow += deep(3.25);
        mourner(
            fx,
            s,
            c,
            x,
            if past { -1.0 } else { 1.0 },
            bow.min(1.5),
            goes,
            s.b < mine,
        );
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
    for x in FLOWERS {
        let place = Place::along(up((c.0 + s.dir() * x, c.1 + ROW - 0.75), LOW), lies(s.dir())).scaled(0.95, 0.95);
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

/// What a ball keeps of these two: one of the lilies, on the slab's account; and what a pigeon leaves behind.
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
    let k = pop(seg(from(Level::Lv2, 4.0, SUNK), 0.0, 0.25)) * w.size;
    if k > 0.0 {
        let a = -0.95 + w.roll;
        let at = (w.at.0 + 1.02 * w.size * cos(a), w.at.1 + 1.02 * w.size * sin(a));
        lily(fx, up(at, MID + 0.5 + w.lift), a, 0.62 * k);
    }
    let k = pop(seg(from(Level::Lv3, 4.3, 0.0), 0.0, 0.25)) * w.size;
    if k > 0.0 {
        let mut t = Tool::new(Place::facing(up(w.at, MID + 0.35 + w.lift), w.roll).scaled(k, k));
        let small = |p: &P| (0.8 * p.0 - 0.1, 0.8 * p.1 + 0.25);
        let left: Vec<P> = LEFT_BEHIND.iter().map(small).collect();
        t.slab(&left, WHITE).slab(&oval((-0.44, 0.9), 0.11, 0.08), BAR).flat();
        fx.tool(t);
    }
}

/// White, and it has run down the glass a little.
const LEFT_BEHIND: [P; 14] = [
    (-0.95, 0.62),
    (-0.75, 0.92),
    (-0.35, 1.1),
    (0.05, 1.0),
    (0.2, 0.75),
    (0.02, 0.56),
    (-0.06, 0.3),
    (-0.2, 0.32),
    (-0.24, 0.52),
    (-0.4, 0.5),
    (-0.44, 0.0),
    (-0.6, 0.0),
    (-0.66, 0.46),
    (-0.86, 0.42),
];

// ---- PIGEONS.

/// Where the five sit on him: on his hood, on his shoulders, on his plinth; and which way each looks.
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

/// The first four of them that nobody else has.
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
    seats.truncate(4);
    seats
}
/// When he is seen beside it all, and when one of them comes home to him.
const COMES: f64 = 2.85;
const HOME: (f64, f64) = (3.05, 3.5);

/// How a pigeon on a ball's head is at the beat `b`, which came down at `land` on `seat` and whose ball bursts on the
/// beat `pops`.
fn roosts(p: &mut Pigeon, s: &Strike, d: f64, land: f64, pops: Option<f64>) {
    // it turns round on the beats, settles, and is fatter each time
    let turned = |b: f64| if land < b - 0.3 { eio(s.on(b, b + 0.3)) } else { 0.0 };
    let turns = turned(1.0) + turned(2.0);
    p.face = d * cos(PI * turns);
    p.sits = 1.0;
    p.fluff = 0.55 * pop(s.on(1.3, 1.5)) + 0.65 * pop(s.on(2.3, 2.5));
    p.flat = 0.8 * fade(s.since(land), 0.35);
    if let Some(gone) = pops.filter(|g| s.b >= *g) {
        // there is nobody under it any more; and it takes it a while
        let b = s.b - gone;
        p.nod = (0.0, -0.75 * eo(seg(b, 1.15, 1.3)));
        let drop = ei(seg(b, 1.6, 1.85));
        p.at.1 += 1.35 * drop;
        p.wings = (0.0 < drop && drop < 1.0).then_some(1.0);
        if b >= 1.85 {
            p.nod = (0.0, 0.0);
            p.flat = 0.8 * fade(s.since(gone + 1.85), 0.35);
        }
    }
}

/// Five pigeons sit on him; and see five others who stand about as still as he does.
fn pigeons(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let v = Victim::of(s);
    let d = s.dir();
    let c = v.at;
    let home = Guest::at((s.me.0 + 3.3 * d, s.me.1 + 1.6), d);
    // he looks after them; and is there, and looks at it all: nobody sits on him any more
    let there = Guest {
        foot: (c.0 - 3.7 * d, c.1 + 1.5),
        look: (0.8, 0.0),
        ..home
    };
    let g = cut(
        s.b,
        &[
            (-9.0, home),
            (
                -2.0,
                Guest {
                    look: (0.8, 0.3),
                    ..home
                },
            ),
            (COMES, there),
            (
                HOME.1,
                Guest {
                    look: (0.0, 0.7),
                    open: 0.55,
                    ..there
                },
            ),
        ],
    )
    .unwrap_or(home);
    g.draw(fx);
    let shots: Vec<_> = s.shots.iter().filter(|x| !x.from_hit).take(5).collect();
    let seats = free(s, c, d);
    for i in 0..5usize {
        let (spot, face) = PERCH[i];
        let perch = home.point(spot);
        let (from, to, seat, on) = match shots.get(i) {
            Some(x) => {
                // the ball it comes down on
                let end = x.at(1.0).0;
                let near = |a: &&Blow, b: &&Blow| dist(a.rim, end).total_cmp(&dist(b.rim, end));
                let ball = (s.blows.iter()).filter(|b| b.kind == HitKind::Own).min_by(near);
                let seat = ball.map_or(end, |b| (b.at.0, b.at.1 - if b.shielded { 1.7 } else { 0.86 }));
                (s.b - x.gone / s.beat, s.b - x.age / s.beat, seat, ball)
            }
            None => {
                let n = i - shots.len();
                let from = -2.0 + 0.12 * n as f64;
                (from, from + 1.35, seats[n % 4], None)
            }
        };
        let mut p = Pigeon {
            k: if on.is_some() { 0.95 } else { 0.85 },
            ..Pigeon::at(up(perch, MID + 0.6), d * face)
        };
        if s.b < from {
            // they sit; they all look over there; they get up; and off
            p.sits = 1.0 - eo(s.on(-2.5, -2.35));
            p.face = if s.b < -3.0 { d * face } else { d };
            p.nod = (0.1 * s.on(-3.0, -2.9), -0.12 * s.on(-3.0, -2.9));
            p.k *= 0.85;
        } else if s.b < to {
            let u = s.on(from, to);
            let q = along(perch, seat, u);
            // (those on their way to a ball farther down keep below the first one)
            let rise = if seat.1 > c.1 + 1.0 {
                -1.6
            } else {
                1.2 + 0.35 * i as f64
            };
            p.at = up((q.0, q.1 - rise * bump(u)), MID + 1.0 + bump(u));
            p.k *= lerp(0.85, 1.0, u);
            p.wings = beats(s.t + 0.1 * i as f64);
            p.face = d;
            p.sits = 0.6;
        } else if let Some(b) = on {
            p.at = up(seat, MID + 0.9);
            let pops = s
                .blows
                .iter()
                .find(|x| x.ball == b.ball && x.popped)
                .map(|x| 0.5 * x.slot as f64);
            roosts(&mut p, s, d, to, pops);
            let sunk = 0.2 * eo(s.on(to, to + 0.05));
            if pops.is_none_or(|g| s.b < g) {
                p.at.1 += sunk;
            }
            dusty(fx, (seat.0, seat.1 + 0.4), 1.0, s.since(to), s.seed + 30 + i as u64);
            if i == 0 && pops.is_none() {
                lays(fx, s, c, d, &mut p);
            }
        } else {
            p.at = up(seat, LOW + 0.2);
            p.sits = 1.0;
            p.face = d * face;
            p.flat = 0.8 * fade(s.since(to), 0.35);
            if i == shots.len() && s.b >= HOME.0 {
                // one is sorry for him
                let u = s.on(HOME.0, HOME.1);
                let hood = there.crown();
                let line = curve(seat, (hood.0 + 1.2 * d, hood.1 - 1.4), hood, 12);
                p.at = up(along_path(&line, eio(u)).0, MID + 1.0);
                p.wings = (u < 1.0).then_some(sin(38.0 * s.t));
                p.sits = f64::from(u >= 1.0);
                p.flat = 0.6 * fade(s.since(HOME.1), 0.3);
                p.face = d;
            }
        }
        p.draw(fx);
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
        let mine = b.slot == 0;
        let down = if mine { (-0.3, -1.0) } else { (0.0, 1.0) };
        let list = [
            Gaze(-4.0, (1.0, 0.2), 1.0, 1.0),
            Gaze(-1.5, (1.0, 0.7), 1.0, 1.15),
            Gaze(land, (0.0, 0.0), 0.0, 1.0),
            Gaze(land + 0.45, (0.0, 1.0), 1.0, 1.35),
            Gaze(1.55, (0.0, -0.1), 1.0, 1.25),
            Gaze(2.05, (0.0, 1.0), 1.0, 1.35),
            Gaze(2.55, down, 1.0, 1.25),
            Gaze(3.1, (0.0, -0.1), 0.6, 1.0),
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
        let under = eo(s.on(land, land + 0.05));
        w.plays(
            fx,
            s,
            Pose {
                off: (0.0, 0.2 * under),
                squash: -0.14 * under,
                way: PI / 2.0,
                ..Pose::REST
            },
            Some(eyes),
        );
    }
}

/// It lays an egg, and the egg rolls down the front of the ball at `c`.
fn lays(fx: &mut Fx, s: &Strike, c: P, d: f64, p: &mut Pigeon) {
    let strain = bump(s.on(2.32, 2.62));
    p.at.1 -= 0.22 * strain;
    p.shut = strain > 0.2;
    let u = s.on(2.5, 3.0);
    if u <= 0.0 {
        return;
    }
    let way = [(0.1, -0.7), (0.42, -0.25), (0.5, 0.35), (0.45, 0.9), (0.6, 1.42)].map(|q| (c.0 - d * q.0, c.1 + q.1));
    let (at, _) = along_path(&way, u * (0.4 + 0.6 * u));
    let rolls = -d * 6.0 * u + 0.25 * ring(s.since(3.0), 2.5, 0.6);
    let mut t = Tool::new(Place::facing(up(at, MID + 1.1), rolls));
    let k = pop(seg(u, 0.0, 0.2));
    t.oval((0.0, 0.0), 0.36 * k, 0.46 * k, hex(0xfffaf0))
        .oval((-0.1, 0.14), 0.1 * k, 0.14 * k, WHITE)
        .flat();
    fx.tool(t);
}

/// What is left of the pigeons: one has walked off over the paper; it did not forget to leave something; and the shell of
/// the egg.
fn strutted(fx: &mut Fx, s: &Strike) {
    let v = Victim::of(s);
    let (c, d) = (v.at, s.dir());
    let by = |p: P| (c.0 + d * p.0, c.1 + p.1);
    let way = curve(by((-0.6, 2.2)), by((2.2, 4.4)), by((4.2, 0.2)), 20);
    const STEPS: i32 = 9;
    for i in 0..STEPS {
        let k = s.on(3.9 + 0.12 * f64::from(i), 4.1 + 0.12 * f64::from(i));
        if k <= 0.0 {
            break;
        }
        let u = (f64::from(i) + 0.5) / f64::from(STEPS);
        let (p, a) = along_path(&way, u);
        let side = if i % 2 == 0 { 0.26 } else { -0.26 };
        let foot = (p.0 - side * sin(a), p.1 + side * cos(a));
        let mut pen = fx.paper();
        for (toe, long) in [(-0.7, 0.5), (0.0, 0.6), (0.7, 0.5), (PI, 0.3)] {
            pen.line(foot, polar(foot, a + toe, long), 0.14, BAR, 0.8 * k);
        }
    }
    let k = pop(s.on(4.1, 4.4));
    if k > 0.0 {
        let at = by((2.9, 3.3));
        let mut pen = fx.paper();
        for (more, col, a) in [(0.1, INK, 0.6), (0.0, WHITE, 1.0)] {
            pen.poly(&blob(at, 0.6 * k + more, 1.8, s.seed + 5), col, a);
            for (x, y, r) in [
                (-0.85, 0.35, 0.16),
                (0.8, 0.45, 0.24),
                (0.55, -0.75, 0.15),
                (1.25, 0.1, 0.11),
            ] {
                pen.disc((at.0 + d * x, at.1 + y), (r + more) * k, col, a);
            }
        }
        pen.oval((at.0 - 0.14, at.1 - 0.1), 0.17 * k, 0.12 * k, 0.5, BAR, 1.0);
    }
    let k = s.on(4.0, 4.4);
    if k > 0.0 && v.ball.is_some() && v.pops.is_none() {
        let egg = by((-0.6, 1.95));
        for side in [-1.0, 1.0] {
            let half = |r: f64| -> Vec<P> {
                let dome = (0..=8)
                    .map(|i| PI + f64::from(i) * PI / 8.0)
                    .map(|a| (r * 0.4 * cos(a), r * 0.42 * sin(a)));
                let zigzag = [(0.2, 0.16), (0.0, -0.04), (-0.2, 0.16)];
                let turned = |p: P| {
                    let (c, s) = (cos(0.9 * side), sin(0.9 * side));
                    (egg.0 + 0.5 * side + p.0 * c - p.1 * s, egg.1 + p.0 * s + p.1 * c)
                };
                dome.chain(zigzag).map(turned).collect()
            };
            fx.paper()
                .poly(&half(1.25), INK, 0.8 * k)
                .poly(&half(1.0), hex(0xfffaf0), k);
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

    fn draw(&self, fx: &mut Fx) {
        let k = self.k;
        let place = Place::facing(up(self.at, self.h), 0.0).scaled(k, k);
        let (rx, ry) = HEAD;
        // (upright he has a jaw; bowed one sees the round of his skull)
        let low = 1.0 - seg(self.pitch, 0.1, 0.8);
        self.bust(fx, place, low);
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
            let shape = |s: f64, dy: f64| -> Vec<P> {
                let pts: Vec<P> = NOSE.iter().map(|p| (s * p.0, c.1 + s * p.1 + dy)).collect();
                self.worn(&pts)
            };
            if self.nose {
                let (mid, up_) = (self.on(c).0, self.on((0.0, c.1 + 1.0)).0);
                nose(&mut t, mid, (1.0, (up_.1 - mid.1).max(0.1)), k);
            } else {
                // where it broke off
                t.slab(&shape(0.76, 0.0), DEEP)
                    .flat()
                    .slab(&shape(0.6, -0.03), WHITE)
                    .flat();
                for x in [-0.2, 0.2] {
                    t.slab(&self.worn(&oval((x, c.1 - 0.36), 0.12, 0.17)), HOLLOW).flat();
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
            t.slab(&self.worn(&oval(c, 0.98, 0.72)), DEEP)
                .flat()
                .slab(&self.worn(&oval(c, 0.86, 0.6)), WHITE)
                .flat()
                .slab(
                    &self.worn(&oval((c.0 + 0.3 * self.look.0, c.1 + 0.22 * self.look.1), 0.28, 0.3)),
                    DEEP,
                )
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

    /// His shoulders in their folds and his hood, thrown back on them: a bust; and as he bows the round of his back, behind
    /// his head.
    fn bust(&self, fx: &mut Fx, mut place: Place, low: f64) {
        let k = self.k;
        place.at.2 -= 0.05;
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
        const LEFT: [P; 5] = [(-3.0, -3.7), (-4.7, -4.6), (-5.2, -6.0), (-3.4, -6.9), (0.0, -7.3)];
        let right = LEFT[..4].iter().rev().map(|p| (-p.0, p.1));
        let all: Vec<P> = LEFT.iter().copied().chain(right).map(|p| sh(&p)).collect();
        const DIM: [P; 6] = [
            (-3.0, -3.8),
            (-4.6, -4.65),
            (-5.08, -5.98),
            (-3.4, -6.75),
            (-2.6, -6.9),
            (-3.3, -5.4),
        ];
        let dim: Vec<P> = DIM.iter().map(sh).collect();
        t.slab(&all, MARBLE).slab(&dim, SHADE).flat();
        for x in [-1.0, 1.0] {
            t.taper(
                &[sh(&(1.25 * x, -5.4)), sh(&(2.0 * x, -6.75))],
                0.12 * k,
                0.08 * k,
                DEEP,
            )
            .flat();
        }
        let collar = [(-2.9, -3.2), (-2.0, -4.2), (0.0, -4.7), (2.0, -4.2), (2.9, -3.2)];
        t.taper(&collar.iter().map(sh).collect::<Vec<P>>(), 0.6 * k, 0.6 * k, MARBLE);
        fx.tool(t);
    }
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
const UPRIGHT: f64 = 0.74;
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
    // (one that lies too near the page's upper edge has him beside it)
    let near = 1.0 - seg(first.1, 5.6, 7.0);
    let stands = (
        cx - 4.4 * d * near,
        lerp(first.1 - 3.45, f64::max(first.1 - 0.8, 3.6), near),
    );
    // how he bows: over whom, and when his forehead is on each
    let last = |of: &[(f64, &Blow)], or: f64| of.last().map_or(or, |b| b.0);
    let (end1, end2) = (last(&one, 0.0), last(&two, 2.5));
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
    let up2 = eio(s.on(end2 + 0.35, f64::max(3.4, end2 + 0.6)));
    let bow1 = falls(-1.05, 0.0) * (1.0 - up1);
    let hit2 = two.first().map_or(2.5, |b| b.0);
    // who has his nose in the end; if nobody is left to have it he stands back from where it lies
    let wears = two.iter().rev().find(|b| !b.1.popped).map(|b| b.1.ball);
    let back = if wears.is_none() && s.b >= hit2 {
        2.2 * (1.0 - near)
    } else {
        0.0
    };
    let again = s.on(hit2 - 0.6, hit2);
    let bow2 = again * again * (1.0 - up2);
    let (bow, over) = if s.b < end1 + 1.0 && s.b < hit2 - 0.6 {
        (bow1, edge(&one, 0.0, s.b))
    } else {
        (bow2, edge(&two, 2.5, s.b))
    };
    let k = lerp(UPRIGHT, BOWED, bow);
    // he comes up out of the depth of the page in two heaves
    let rises = 0.45 * pop(s.on(-4.0, -3.7)) + 0.55 * pop(s.on(-3.0, -2.65));
    let g = Giant {
        at: (
            lerp(stands.0, over.0, bow),
            lerp(stands.1 - back + 3.0 * (1.0 - rises), over.1 - HEAD.1 * BOWED, bow),
        ),
        h: if bow > 0.35 { MID + 1.2 } else { MID - 0.4 },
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
    };
    if g.k > 0.05 {
        g.draw(fx);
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
        dusty(fx, (stands.0, stands.1 + 3.4), 3.4, age, s.seed + 60 + i as u64);
        if age > 0.0 && age < 0.6 {
            fx.ripple(stands, 1.0 + 9.0 * age, 1.2, 2.0, 0.22 * (1.0 - age / 0.6));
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
            // his nose is where he left it
            let mut t = Tool::new(Place::facing(
                up((b.at.0, b.at.1 + 0.32 + 0.3 * under), MID + 0.7),
                0.1 * ring(s.since(3.5), 4.0, 0.5),
            ));
            nose(&mut t, (0.0, 0.0), (0.62, 0.62), 1.0);
            fx.tool(t);
        }
    }
    // nobody left to have it: it lies on the mat alone, and sniffs
    if wears.is_none() && s.b >= hit2 {
        let at = two.last().map_or(first, |b| b.1.at);
        let sniffs = [3.0, 3.25]
            .map(|b| bump(s.on(b, b + 0.2)))
            .into_iter()
            .fold(0.0, f64::max);
        let place = Place::facing(up((at.0, at.1 + 0.3 - 0.12 * sniffs), MID), 0.35)
            .scaled(1.0 - 0.12 * sniffs, 1.0 + 0.16 * sniffs);
        let mut t = Tool::new(place);
        nose(&mut t, (0.0, 0.0), (0.95, 0.95), 1.0);
        fx.tool(t);
    }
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
