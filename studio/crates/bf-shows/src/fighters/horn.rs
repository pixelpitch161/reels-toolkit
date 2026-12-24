//! HORN's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! What is drawn, all of it in its Boxing fire (four flat colours, twelve drawings a second):
//!
//! - Ordinary, Flamethrower (straight, area): it will not light, and then it does. (1) It swallows a chilli pepper, and
//!   whom it hits stands there black with soot, a little flame on its head. (2) A match; but beside the enemy a fire
//!   extinguisher has been waiting for just that, and drives the fire back with a mountain of foam. (3) A click and a
//!   cough; and the enemy lies on a grate, among sausages, and is turned with a spatula.
//! - LV2, STOPPED HORN (shield): an oven mitt pulled over the bell and blown up like a balloon until it goes off as a
//!   rocket and leaves its print steaming on the glass, while every ball of its side sits in a mitt of its own.
//! - LV3, HORN RIP (2 shots): a firework rocket out of an empty bottle that takes the enemy up on its nose and bursts in
//!   every colour, and the ball comes down on the stick as a lollipop.
//! - LOW, FLASHOVER (wave): the staff lines as the rings of a gas hob, then a wall of fire: what is left of the enemy's
//!   half is toast, and a pat of butter melts on every ball that still stands there.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SILVER, Shot, Show, Strike, Tool, WHITE, Wants, Wear,
    Worn, hex, jagged, jolt, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(flamethrower).hit(BURNT),
    lv2: Act::new(stopped_horn).marks(branded).hit(SLAP),
    lv3: Act::new(horn_rip)
        .marks(printed)
        .camera(Wants::Shooter((1.6, 1.4), 3.4), -4.0, -1.0)
        .hit(BANG)
        .cold(),
    low: Act::new(flashover).marks(toast).hit(BURNT),
    wears: Some(mitts),
};

/// The fire is its own star: only its light, a few chips, the ball's jolt.
const BURNT: Hit = Hit {
    light: 0.8,
    chips: 0.5,
    dust: 0.0,
    ..Hit::SOFT.in_col(ORANGE)
};

/// A slap: no fire here, a pale star as big as the mitt.
const SLAP: Hit = Hit {
    star: 1.2,
    light: 0.8,
    chips: 0.5,
    dust: 0.8,
    ..Hit::FULL.in_col(CUFF)
};

/// The firework is its own light: the ball's jolt, a pale ring, a little dust.
const BANG: Hit = Hit {
    light: 0.6,
    chips: 0.5,
    dust: 0.6,
    ..Hit::SOFT.in_col(hex(0xcfeaff))
};

/// Its comic fire, from its edge to its heart.
const FIRE: [Col; 4] = [hex(0xd8281c), hex(0xff7a1e), hex(0xffd23c), hex(0xfffbe6)];
/// The pilot light's blue one.
const GAS: [Col; 3] = [hex(0x2450d0), hex(0x4fa8ff), hex(0xeafaff)];
const ORANGE: Col = FIRE[1];
/// The horn's copper, and as it glows.
const COPPER: Col = hex(0xc87040);
const COPPER_HI: Col = hex(0xf4b488);
const COPPER_LO: Col = hex(0x8a4420);
const GLOWS: Col = hex(0xff6a1c);
const SOOT: Col = hex(0x2a1e1a);
/// Its smoke, violet grey as in Boxing.
const REEK: Col = hex(0x8c7a94);
const CHILLI: Col = hex(0xe03a24);
const LEAF: Col = hex(0x3f8a35);
const WOOD: Col = hex(0xe8c088);
/// The oven mitts' cloth, its seams, and their cuffs.
const MITT: Col = hex(0x1d9296);
const SEAM: Col = hex(0x0f5b63);
const CUFF: Col = hex(0xf8ecd2);
const HEM: Col = hex(0xf08a3c);
/// What is burnt in the middle of a hole.
const CHAR: Col = hex(0x4a2c1e);
/// Toast, and what goes on it.
const TOAST: Col = hex(0xd49a55);
const CRUST: Col = hex(0xa8672f);
const BUTTER: Col = hex(0xffd94a);
const BUTTER_LO: Col = hex(0xe0a01e);

// ---- The fire all four are made of

/// The fire's own clock: it is redrawn twelve times a second, like a drawn film.
pub(super) fn drawing(t: f64) -> u64 {
    (t * 12.0).floor().max(0.0) as u64
}

/// A burst of fire round `at`, its longest tongues `r` out, each blown its own way: its layers in `cols`.
pub(super) fn blaze(fx: &mut Fx, at: P3, r: f64, cols: &[Col], seed: u64, t: f64) {
    if r < 0.25 || !fx.seen((at.0, at.1), r) {
        return;
    }
    const LONG: [f64; 11] = [1.0, 0.64, 0.88, 0.58, 0.95, 0.7, 0.82, 0.6, 1.02, 0.66, 0.78];
    const N: u64 = LONG.len() as u64;
    let wide = TAU / N as f64;
    let new = drawing(t);
    let mut tool = Tool::new(Place::page(at.2));
    let c = (at.0, at.1);
    let turned = |i: u64| (i as f64 + 0.32 * rnd2(seed, 20 + i % N)) * wide + rnd(seed, 1) * TAU;
    for (j, col) in cols.iter().enumerate() {
        let k = [1.0, 0.80, 0.62, 0.45][j.min(3)];
        let root = |i: u64| {
            let long = 0.5 * (LONG[(i % N) as usize] + LONG[((i + N - 1) % N) as usize]);
            polar(
                c,
                0.5 * (turned(i) + turned(i + N - 1) - TAU),
                (0.30 + 0.34 * long) * r * k,
            )
        };
        let mut pts: Vec<P> = Vec::new();
        for i in 0..N {
            let a = turned(i) + 0.07 * rnd2(seed + new, 40 + i);
            let bend = 0.24 * rnd2(seed, 60 + i) + 0.10 * rnd2(seed + new, 80 + i);
            let long = r * k * LONG[i as usize] * (0.86 + 0.24 * rnd(seed + new, i));
            let tip = polar(c, a + bend, long);
            let hip = |side: f64| polar(c, a + side * 0.46 * wide - 0.3 * bend, 0.80 * long);
            pts.extend(curve(root(i), hip(-1.0), tip, 5));
            pts.extend(curve(tip, hip(1.0), root(i + 1), 5));
        }
        tool.slab(&pts, *col).flat();
    }
    // two or three drops of it flying off its longest tongues
    for i in [0u64, 4, 8] {
        let u = (t * 2.3 + rnd(seed, 90 + i)).fract();
        let far = r * (1.0 + 0.45 * u);
        let (p, q) = (polar(c, turned(i), far), polar(c, turned(i), far - 0.4));
        let fat = 0.2 * (1.0 - u);
        tool.taper(&[q, p], 0.04, fat, cols[0])
            .flat()
            .taper(&[q, p], 0.02, 0.55 * fat, cols[1])
            .flat();
    }
    fx.tool(tool);
}

/// Whether the ball `ball` has been popped by now in this turn: what a show put on it goes with it.
pub(super) fn is_gone(s: &Strike, ball: usize) -> bool {
    s.blows.iter().any(|b| b.ball == ball && b.popped && b.landed())
}

/// The light of a big blow at `at`, `age` seconds after it: up within six frames, not at once, for in the dark of a low
/// special that would be a flash of the whole picture; gone in under half a second.
pub(super) fn flare(fx: &mut Fx, at: P3, col: Col, k: f64, r: f64, age: f64) {
    let left = 1.0 - seg(age, 0.0, 0.45);
    if age >= 0.0 {
        fx.lit(
            up((at.0, at.1), at.2.max(1.4)),
            col,
            k * seg(age, -0.01, 0.10) * left * left,
            r,
        );
    }
}

/// A lump of smoke as a comic draws it, `r` out at its fullest: it swells, then shrinks away as `u` goes from 0 to 1.
pub(super) fn smoke(fx: &mut Fx, at: P3, r: f64, col: Col, u: f64, seed: u64) {
    let r = r * (0.5 + 0.5 * eo(1.8 * u)) * (1.0 - ei(seg(u, 0.4, 1.0)));
    if !(0.0..1.0).contains(&u) || r < 0.08 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.5 * u));
    for (k, by, col) in [
        (1.0, 0.0, mix(col, INK, 0.35)),
        (0.8, 0.13, col),
        (0.45, 0.3, mix(col, WHITE, 0.3)),
    ] {
        for i in 0..6u64 {
            let an = i as f64 * TAU / 6.0 + rnd(seed, i);
            let out = r * (0.42 + 0.22 * rnd(seed, 10 + i));
            let c = polar((-0.5 * by * r, by * r), an, k * out);
            t.dot(c, k * r * (0.42 + 0.16 * rnd(seed, 20 + i)), col).flat();
        }
    }
    fx.tool(t);
}

/// A jet of fire out of `p` toward `way`: what of it burns now, `from` to `to` balls on, `wide` its half width at the bell
/// and at `long` balls on, tongues licking forward along both its sides.
struct Jet {
    p: P,
    way: f64,
    from: f64,
    to: f64,
    long: f64,
    wide: (f64, f64),
    /// Its layers, from its edge to its heart: fire, or foam.
    cols: [Col; 4],
}

impl Jet {
    fn draw(&self, fx: &mut Fx, h: f64, seed: u64, t: f64) {
        const GAP: f64 = 1.3;
        let (from, to) = (self.from, self.to);
        if to - from < 0.3 {
            return;
        }
        let new = drawing(t);
        // (its tongues run on with it, each keeping its own shape)
        let flow = new as f64 * 0.47;
        let width = |s: f64| {
            let cut = if from > 0.05 {
                0.25 + 0.75 * eo(seg(s, from, from + 2.0))
            } else {
                1.0
            };
            lerp(self.wide.0, self.wide.1, eo(s / self.long.max(1.0))) * cut
        };
        let round = width(to).min(0.6 * (to - from));
        let neck = to - round;
        let at = |s: f64, y: f64| off(self.p, self.way, s, y);
        let mut tool = Tool::new(Place::page(h));
        for (j, col) in self.cols.iter().enumerate() {
            let k = [1.0, 0.74, 0.50, 0.26][j];
            let back = [0.0, 0.18, 0.45, 0.9][j];
            if neck - back <= from {
                continue;
            }
            let side = |up: f64| -> Vec<P> {
                let mut pts = vec![at(from, up * k * width(from))];
                let first = ((from - flow) / GAP).ceil() as i64;
                let last = ((neck - back - flow) / GAP).floor() as i64;
                for i in first..=last {
                    let id = (i.rem_euclid(97)) as u64 + if up > 0.0 { 500 } else { 0 };
                    let s = flow + GAP * (i as f64 + 0.3 * rnd2(seed, id));
                    let (w, a) = (
                        k * width(s),
                        k * (0.22 + 0.5 * rnd(seed, 200 + id)) * (0.75 + 0.5 * rnd(seed + new, id)),
                    );
                    let fits = |s: f64| s.clamp(from, neck - back);
                    pts.push(at(fits(s - 0.55 * GAP), up * w));
                    pts.push(at(fits(s - 0.12 * GAP), up * (w + 0.62 * a)));
                    pts.push(at(fits(s + 0.62 * GAP), up * (w + a)));
                    pts.push(at(fits(s + 0.30 * GAP), up * (w + 0.12 * a)));
                }
                pts
            };
            let mut pts = side(1.0);
            // its front: five tongues fanned out
            let c = neck - back;
            for i in 0..5u64 {
                let an = 1.35 - 0.675 * i as f64;
                let long = k * round * [1.05, 1.35, 1.6, 1.3, 1.1][i as usize] * (0.85 + 0.3 * rnd(seed + new, 70 + i));
                let p = |an: f64, r: f64| at(c + r * cos(an), r * sin(an));
                pts.push(p(an + 0.3, 0.92 * k * round));
                pts.push(p(an - 0.02, long));
                pts.push(p(an - 0.24, 0.88 * k * round));
            }
            pts.extend(side(-1.0).into_iter().rev());
            tool.slab(&pts, *col).flat();
        }
        // drops of it torn off, flying on ahead and beside it
        for i in 0..6u64 {
            let own = rnd(seed, 300 + i) + t * 1.9;
            let (n, u) = (own.floor() as u64, own.fract());
            let s = lerp(from + 0.4 * (to - from), to + 0.6, u);
            let y = rnd2(seed + n, 310 + i);
            let y = y.signum() * (width(s.min(to)) + 0.35 + 0.5 * y.abs() * u);
            let r = 0.17 * (1.0 - 0.6 * u);
            let (p, q) = (at(s, y), at(s - 0.35, y));
            tool.taper(&[q, p], 0.05, r, self.cols[0])
                .flat()
                .taper(&[q, p], 0.02, 0.6 * r, self.cols[1])
                .flat();
        }
        fx.tool(tool);
    }
}

/// One flame of the tool's own page standing on `c`, `k` high, its tip blown aside by `lean`, its layers in `cols`.
pub(super) fn lick(tool: &mut Tool, c: P, k: f64, lean: f64, cols: &[Col]) {
    for (j, col) in cols.iter().enumerate() {
        let q = k * [1.0, 0.70, 0.42, 0.25][j.min(3)];
        let p = |x: f64, y: f64| (c.0 + q * x, c.1 + q * y);
        let l = lean * [1.0, 0.8, 0.6, 0.5][j.min(3)];
        let mut pts = curve(p(-0.02, -0.18), p(-0.46, -0.16), p(-0.34, 0.24), 3);
        pts.extend(curve(p(-0.34, 0.24), p(-0.16 + 0.2 * l, 0.62), p(l, 1.0), 4));
        pts.extend(curve(p(l, 1.0), p(0.12 + 0.4 * l, 0.55), p(0.32, 0.22), 4));
        pts.extend(curve(p(0.32, 0.22), p(0.44, -0.16), p(-0.02, -0.18), 3));
        tool.slab(&pts, *col).flat();
    }
}

/// How a flame leans in its drawing of the moment `t`.
pub(super) fn lean(seed: u64, t: f64) -> f64 {
    0.26 * rnd2(seed + drawing(t), 9)
}

// ---- Flamethrower: it will not light, and then it does

/// When it lets go, how long its jet burns: beats from the one.
const ROARS: (f64, f64) = (-1.0, 0.95);

/// What it is lit with this time.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Spark {
    /// Its own lighter: click, click, a cough of soot.
    Lighter,
    /// A match, struck on the page.
    Match,
    /// A chilli pepper, swallowed whole.
    Chilli,
}

fn flamethrower(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let spark = [Spark::Chilli, Spark::Match, Spark::Lighter][s.nth % 3];
    let mouth = horn(fx, s, spark);
    match spark {
        Spark::Lighter => {}
        Spark::Match => matchstick(fx, s, mouth),
        Spark::Chilli => chilli(fx, s, mouth),
    }
    let (touch, way) = shot.at(1.0);
    let c = off(touch, way, 0.95, 0.0);
    let far = dist(s.me, touch);
    let near = dist(s.me, mouth) - 0.35;
    let (begins, ends) = ROARS;
    // who stands in it: beside one an extinguisher waits already; another lies on a grate with the sausages
    let meant = s.blows.iter().find(|b| b.slot == 0 && !b.shielded);
    let foams = spark == Spark::Match && meant.is_some();
    let grills = spark == Spark::Lighter && meant.is_some();
    if let Some(b) = meant.filter(|_| grills) {
        grate(fx, s, b.at);
    }
    // the jet: across the page within a beat, then cut off at the bell, its tail running after it
    let out = s.on(begins, 0.0);
    // (foam drives it back to where it came from)
    let back = if foams { eo(s.on(FOAMS.0 + 0.05, 1.3)) } else { 0.0 };
    if out > 0.0 && s.b < ends + 1.5 {
        let long = far - near;
        let cut = ei(s.on(ends, ends + 0.9));
        let jet = Jet {
            p: polar(s.me, way, near),
            way,
            from: long * cut,
            to: (long * lerp(0.26, 1.0, lerp(out, out * out, 0.7)) + if s.age >= 0.0 { 0.7 } else { 0.0 })
                * (1.0 - back),
            long,
            wide: (0.42, 1.05),
            cols: FIRE,
        };
        lane(fx, s, jet.p, way, jet.to.min(long));
        jet.draw(fx, LOW, s.seed, s.t);
        let head = off(jet.p, way, jet.to, 0.0);
        fx.pool(head, 3.0, ORANGE, 0.8 * (1.0 - cut));
        fx.lit(up(head, 2.2), ORANGE, 1.1 * (1.0 - cut), 3.4);
        // lumps of smoke where it has just gone out
        for i in 0..4u64 {
            let u = s.on(ends + 0.16 * i as f64, ends + 0.95 + 0.16 * i as f64);
            let at = off(jet.p, way, long * (0.12 + 0.2 * i as f64), 0.5 * rnd2(s.seed, 95 + i));
            if u > 0.0 && !foams && dist(at, c) > 2.4 {
                smoke(fx, up((at.0, at.1 - 1.3 * u), MID + 0.2), 0.62, REEK, u, s.seed + i);
            }
        }
        if back > 0.0 {
            let foam = Jet {
                p: c,
                way: way + PI,
                from: 1.0 + (long - 1.0) * ei(s.on(FOAMS.1 - 0.2, FOAMS.1 + 0.6)),
                to: 1.0 + long * back,
                long,
                wide: (0.9, 0.95),
                cols: [hex(0x8fc4ea), hex(0xcdeaff), LATHER, WHITE],
            };
            foam.draw(fx, LOW + 0.05, s.seed + 3, s.t);
        }
    } else if s.b >= ends {
        lane(fx, s, polar(s.me, way, near), way, far - near);
    }
    if shot.age >= 0.0 {
        let k = if shot.on == On::Ball { 1.0 } else { 0.72 };
        let r = 1.3 * s.reach.max(1.9) * k;
        if grills {
            // (a flare as the fat catches; then it burns as a good fire should, under the grate)
            let flares = 1.0 - eio(s.on(0.0, 0.85));
            blaze(fx, up(c, LOW - 0.15), 0.98 * r * flares, &FIRE, s.seed + 11, s.t);
            let grows = 0.6 + 0.4 * seg(s.age, 0.0, 0.25);
            fx.lit(up(c, 2.4), ORANGE, 1.2 * grows * (1.0 - s.on(1.8, 2.8)), r);
        } else {
            engulf(fx, s, c, r, shot, if foams { FOAMS.0 } else { 1.0 });
        }
    }
    if let Some(b) = meant.filter(|b| foams && !b.landed()) {
        put_out(fx, s, b);
    }
    for b in s.blows.iter().filter(|b| b.slot > 0) {
        catches(fx, s, c, b);
    }
    let first = s
        .blows
        .iter()
        .find(|b| b.slot == 0 && b.landed() && !b.shielded)
        .map(|b| b.ball);
    for b in s.blows.iter().filter(|b| b.landed()) {
        // (the ball that was struck first has an ending of its own, whatever else burns it after that)
        if b.slot > 0 && Some(b.ball) == first {
            continue;
        }
        match spark {
            Spark::Match if b.slot == 0 => put_out(fx, s, b),
            Spark::Lighter if b.slot == 0 => well_done(fx, s, b),
            _ => sooty(fx, s, b),
        }
    }
}

/// How the fire gets from the ball at `from` to one that stands near it: a little flame hops over, lands on its head as the
/// blow does, and there is a second, smaller fire.
fn catches(fx: &mut Fx, s: &Strike, from: P, b: &Blow) {
    /// How long before the blow the flame jumps, beats.
    const HOPS: f64 = 0.6;
    let lands = 0.5 * b.slot as f64;
    let u = s.on(lands - HOPS, lands);
    if u > 0.0 && u < 1.0 {
        let p = along((from.0, from.1 - 0.9), (b.at.0, b.at.1 - 0.9), u);
        let at = up((p.0, p.1 - 1.7 * bump(u)), MID + 0.8);
        let mut t = Tool::new(Place::facing(at, 0.6 * (u - 0.5) * (b.at.0 - from.0).signum()));
        lick(&mut t, (0.0, 0.0), 1.6, lean(s.seed + 7, s.t), &FIRE[..3]);
        fx.tool(t);
        fx.lit(at, ORANGE, 0.6, 1.8);
    }
    let left = 1.0 - s.on(lands + 0.5, lands + 1.2);
    if b.landed() && left > 0.0 {
        let grown = 0.7 + 0.3 * pop(seg(b.now, 0.0, 0.12));
        blaze(
            fx,
            up(b.at, LOW),
            2.1 * grown * left,
            &FIRE,
            s.seed + 17 + b.i as u64,
            s.t,
        );
    }
}

/// The fire that opens round `c` as the jet gets there, `r` out: it stands while the jet feeds it, till the beat `dies`,
/// then burns down and goes up in smoke.
fn engulf(fx: &mut Fx, s: &Strike, c: P, r: f64, shot: &Shot, dies: f64) {
    let grown = 0.72 + 0.28 * pop(seg(s.now - s.age + shot.age, 0.0, 0.12));
    let left = 1.0 - eio(s.on(dies, dies + if dies < 1.0 { 0.45 } else { 1.1 }));
    let boils = 1.0 + 0.05 * sin(9.0 * s.t);
    blaze(fx, up(c, LOW), r * grown * boils * left, &FIRE, s.seed + 11, s.t);
    fx.lit(up(c, 2.4), ORANGE, 1.5 * left, r);
    for i in 0..5u64 {
        let u = s.on(0.9 + 0.2 * i as f64, 2.5 + 0.2 * i as f64);
        let p = polar(
            c,
            i as f64 * TAU / 5.0 + rnd(s.seed, 60 + i),
            1.3 + 0.8 * rnd(s.seed, 65 + i),
        );
        if u > 0.0 {
            smoke(fx, up((p.0, p.1 - 1.4 * eo(u)), 0.9), 0.75, REEK, u, s.seed + 20 + i);
        }
    }
}

/// The page under the jet, browned like toast: it fades as the turn ends.
fn lane(fx: &mut Fx, s: &Strike, p: P, way: f64, to: f64) {
    let a = 1.0 - s.on(2.4, 3.9);
    if a <= 0.0 || to < 0.4 {
        return;
    }
    for (w, col) in [(1.0, hex(0xecd2a4)), (0.72, hex(0xdfbc88)), (0.42, hex(0xcb9d66))] {
        let edge = |up: f64| {
            (0..=24u64).map(move |i| {
                let u = i as f64 / 24.0;
                let wild = 0.86 + 0.28 * rnd(s.seed + (up > 0.0) as u64, 700 + i);
                off(p, way, to * u, up * w * wild * lerp(0.35, 1.0, u))
            })
        };
        let mut pts: Vec<P> = edge(1.0).collect();
        pts.extend(edge(-1.0).rev());
        fx.stain().poly(&pts, col, 0.7 * a);
    }
}

/// The ball that was in the fire: soot all round it but for a window wiped round its instrument, a little flame on its
/// head like a candle's; on the third beat it shakes itself, and the soot is off. Of a ball that burst only the little
/// flame is left, on its mat.
fn sooty(fx: &mut Fx, s: &Strike, b: &Blow) {
    if b.shielded {
        return;
    }
    if is_gone(s, b.ball) {
        if b.slot == 0 {
            candle(fx, s, (b.at.0, b.at.1 + 0.7), s.on(0.5, 0.8) * (1.0 - s.on(2.0, 2.3)));
        }
        return;
    }
    let (c, shake) = shaken(s, b);
    black(fx, s, c, seg(b.age, 0.05, 0.3) * (1.0 - seg(shake, 0.05, 0.25)));
    candle(fx, s, c, seg(b.age, 0.35, 0.6) * (1.0 - s.on(2.7, 3.0)));
    if (0.0..0.6).contains(&shake) {
        for i in 0..6u64 {
            let an = i as f64 * TAU / 6.0 + 0.4;
            let p = polar(c, an, 0.9 + 1.1 * eo(shake / 0.5));
            smoke(
                fx,
                up(p, MID + 0.3),
                0.45,
                mix(SOOT, REEK, 0.4),
                0.15 + 0.85 * seg(shake, 0.05, 0.6),
                s.seed + 40 + i,
            );
        }
    }
}

/// The struck ball on the third beat, as it shakes off what is on it: where its middle is, and how long that has gone on
/// (seconds, below 0 before).
fn shaken(s: &Strike, b: &Blow) -> (P, f64) {
    let shake = s.since(3.0);
    let at = jolt(b, 1.0).off;
    let c = (b.at.0 + at.0 + 0.17 * ring(shake, 9.0, 0.4), b.at.1 + at.1);
    (c, shake)
}

/// The shaking itself: the ball's part of [`shaken`].
fn shakes(fx: &mut Fx, s: &Strike, ball: usize) {
    let shake = s.since(3.0);
    if (0.0..0.6).contains(&shake) {
        fx.pose(
            ball,
            Pose {
                off: (0.17 * ring(shake, 9.0, 0.4), 0.0),
                roll: 14.0 * ring(shake, 9.0, 0.4),
                ..Pose::REST
            },
        );
    }
}

/// Soot round the glass of a ball at `c`, `on` of it.
fn black(fx: &mut Fx, s: &Strike, c: P, on: f64) {
    if on <= 0.0 {
        return;
    }
    let n = 26u64;
    let pts: Vec<(P, f64)> = (0..=n)
        .map(|i| {
            let i = i % n;
            let w = 0.12 + 0.13 * rnd(s.seed, 800 + i / 2) + 0.03 * rnd(s.seed, 830 + i);
            (polar(c, i as f64 * TAU / n as f64, 1.0 - w), w * on)
        })
        .collect();
    fx.band(MID + 0.05, pts, SOOT, 0.0, false, 0.92);
}

/// The little flame on the head of a ball at `c`, `burns` of it.
fn candle(fx: &mut Fx, s: &Strike, c: P, burns: f64) {
    let burns = pop(burns);
    if burns > 0.05 {
        let mut t = Tool::new(Place::facing(up((c.0, c.1 - 0.92), MID + 0.6), 0.0));
        lick(&mut t, (0.0, 0.0), 1.15 * burns, lean(s.seed + 5, s.t), &FIRE[..3]);
        fx.tool(t);
    }
}

/// On which side of a ball at `c` a thing that stands `out` from it has most room: -1 left of it, 1 right.
fn roomy(s: &Strike, c: P, out: f64) -> f64 {
    let room = |side: f64| {
        let p = (c.0 + side * out, c.1 + 0.4);
        let near = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p)).fold(4.0, f64::min);
        near + if (1.4..s.page.0 - 1.4).contains(&p.0) {
            0.0
        } else {
            -6.0
        }
    };
    if room(-s.dir()) > room(s.dir()) + 0.8 {
        -s.dir()
    } else {
        s.dir()
    }
}

/// From when to when the extinguisher hisses, in beats.
const FOAMS: (f64, f64) = (0.25, 1.5);

/// The second time it is put out: a fire extinguisher has hopped up beside the ball long before, and waits; no sooner is
/// there a fire than it hisses, drives the whole jet back where it came from, and the ball sits there under a mountain of
/// foam; on the third beat it shakes itself, and the foam flies.
fn put_out(fx: &mut Fx, s: &Strike, b: &Blow) {
    /// When it stands there, from when to when it hisses, when it hops off again: beats.
    const UP: f64 = -2.0;
    const HISS: (f64, f64) = FOAMS;
    const OFF: f64 = 2.5;
    if b.shielded {
        return;
    }
    let gone = is_gone(s, b.ball);
    let (c, shake) = if gone { (b.at, -1.0) } else { shaken(s, b) };
    let left = 1.0 - s.on(HISS.0, HISS.0 + 0.2);
    if gone {
        candle(fx, s, (c.0, c.1 + 0.7), s.on(0.4, 0.7) * left);
    } else {
        black(fx, s, c, seg(b.age, 0.05, 0.3) * (1.0 - seg(shake, 0.05, 0.25)));
        candle(fx, s, c, seg(b.age, 0.35, 0.6) * left);
    }
    // the last of the smoke
    for i in 0..3u64 {
        let u = s.on(HISS.0 + 0.12 * i as f64, HISS.0 + 0.9 + 0.12 * i as f64);
        let p = (c.0 + 0.5 * rnd2(s.seed, 70 + i), c.1 - 1.5 - 1.6 * u);
        if u > 0.0 {
            smoke(fx, up(p, MID + 0.9), 0.55, hex(0xf2eef6), u, s.seed + 70 + i);
        }
    }
    let side = roomy(s, b.at, 2.8);
    let comes = s.on(UP - 0.45, UP);
    let goes = s.on(OFF, OFF + 0.45);
    if comes > 0.0 && goes < 1.0 {
        let stand = (b.at.0 + 2.8 * side, b.at.1 + 1.15);
        let hiss = s.on(HISS.0, HISS.0 + 0.1) * (1.0 - s.on(HISS.1, HISS.1 + 0.1));
        let at = (
            stand.0 + side * (2.2 * (1.0 - comes) + 3.0 * goes) + 0.1 * side * hiss,
            stand.1 - 1.3 * bump(comes) - 1.1 * bump(goes),
        );
        let turned = side * (0.16 * hiss + 0.02 * hiss * sin(60.0 * s.t) + 0.3 * ring(s.since(UP), 5.0, 0.3))
            + side * 0.4 * goes;
        let k = pop(comes) * (1.0 - ei(goes));
        let place = Place::facing(up(at, MID + 0.5), turned).scaled(k.max(0.05), k.max(0.05));
        extinguisher(fx, place, side);
        if s.b < 0.0 {
            fx.dust((stand.0, stand.1 + 1.2), 1.3, seg(s.since(UP), 0.0, 0.5), s.seed + 60);
        }
        if hiss > 0.0 {
            // the jet: puff after puff, each bigger
            let from = place.point((-1.1 * side, 0.95));
            let to = (c.0, c.1 - 0.35);
            let (long, an) = (dist(from, to), angle(from, to));
            let mut t = Tool::new(Place::along(up(from, MID + 0.7), an));
            for i in 0..9u64 {
                let u = (3.4 * s.t + i as f64 / 9.0).fract();
                if u < s.on(HISS.0, HISS.0 + 0.25) {
                    t.dot(
                        (long * u, 0.34 * u * rnd2(s.seed, 75 + i)),
                        (0.2 + 0.5 * u) * hiss,
                        LATHER,
                    );
                }
            }
            fx.tool(t);
        }
    }
    lather(
        fx,
        c,
        if gone { 0.5 } else { MID + 0.45 },
        s.on(HISS.0 + 0.05, HISS.1 - 0.35),
        shake,
        s.on(2.9, 3.5),
    );
    // and all round it on the page
    let lies = s.on(HISS.0 + 0.1, HISS.1);
    let left = 1.0 - ei(s.on(2.6, 3.5));
    if lies > 0.0 && left > 0.05 {
        let mut t = Tool::new(Place::facing(up(c, LOW + 0.1), 0.0));
        for i in 0..13u64 {
            let a = TAU * (i as f64 + 0.4 * rnd(s.seed, 740 + i)) / 13.0;
            let far = 1.45 + 0.75 * rnd(s.seed, 760 + i);
            let grown = pop(seg(lies, 0.05 * i as f64, 0.05 * i as f64 + 0.35));
            t.dot(
                (far * cos(a), 0.92 * far * sin(a) - 0.2),
                (0.46 + 0.3 * rnd(s.seed, 780 + i)) * grown * left,
                LATHER,
            );
        }
        fx.tool(t);
    }
    if !gone {
        shakes(fx, s, b.ball);
    }
}

/// The foam, and the extinguisher's steel.
const LATHER: Col = hex(0xf4fbff);

/// A fire extinguisher standing at `place`, its horn pointing away from `side`.
fn extinguisher(fx: &mut Fx, place: Place, side: f64) {
    const RED: Col = hex(0xe8322c);
    const RUBBER: Col = hex(0x2c2a36);
    let mut t = Tool::new(place);
    let x = |x: f64| -side * x;
    // its hose, out of the valve to the horn
    t.taper(
        &smooth(
            &[
                (x(0.0), 1.45),
                (x(-0.62), 1.4),
                (x(-0.8), 0.95),
                (x(-0.45), 0.62),
                (x(0.4), 0.72),
            ],
            4,
        ),
        0.1,
        0.1,
        RUBBER,
    );
    let mut can: Vec<P> = Vec::new();
    for (cx, cy, r, a) in [
        (0.3, -1.05, 0.25, 1.5 * PI),
        (0.12, 0.72, 0.43, 0.0),
        (-0.12, 0.72, 0.43, 0.5 * PI),
        (-0.3, -1.05, 0.25, PI),
    ] {
        for i in 0..=4 {
            can.push(polar((cx, cy), a + f64::from(i) * PI / 8.0, r));
        }
    }
    t.slab(&can, RED);
    t.bar(-0.53, -0.62, 0.53, 0.06, hex(0xfff4e2)).flat();
    t.bar(-0.4, -1.1, -0.24, 0.8, hex(0xff8a78)).flat();
    t.bar(-0.17, 1.08, 0.17, 1.42, SILVER).metal();
    t.dot((0.0, 1.24), 0.15, WHITE);
    t.rod((x(-0.5), 1.62), (x(0.2), 1.42), 0.1, RUBBER);
    t.rod((x(-0.52), 1.88), (x(0.2), 1.54), 0.1, RUBBER);
    // the horn lies before the can
    t.taper(&[(x(0.3), 0.72), (x(0.62), 0.8)], 0.12, 0.14, RUBBER);
    t.taper(&[(x(0.6), 0.8), (x(1.1), 0.95)], 0.16, 0.36, RUBBER);
    fx.tool(t);
}

/// A heap of foam on a ball at `c`, as high over the page as `h`, `k` of it there: `shake` seconds after the ball began to
/// shake it flies off (never, if that is below 0), and what lies on the page melts by `melts`.
fn lather(fx: &mut Fx, c: P, h: f64, k: f64, shake: f64, melts: f64) {
    const HEAP: [(f64, f64, f64); 12] = [
        (-0.94, -0.3, 0.34),
        (0.96, -0.26, 0.36),
        (-0.8, 0.26, 0.46),
        (0.84, 0.3, 0.46),
        (-0.4, 0.0, 0.4),
        (0.44, 0.02, 0.42),
        (-0.44, 0.74, 0.5),
        (0.42, 0.78, 0.5),
        (0.0, 0.38, 0.52),
        (0.02, 1.14, 0.44),
        (-0.3, 1.36, 0.3),
        (0.14, 1.58, 0.26),
    ];
    let flies = seg(shake, 0.0, 0.5);
    let left = if shake < 0.0 { 1.0 - ei(melts) } else { 1.0 - ei(flies) };
    if k <= 0.0 || left <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, h), 0.0));
    for (i, (x, y, r)) in HEAP.into_iter().enumerate() {
        let grown = pop(seg(k, 0.06 * i as f64, 0.06 * i as f64 + 0.3));
        if grown > 0.05 {
            let out = 1.0 + 2.4 * eo(flies);
            t.dot((x * out, (y - 0.2) * out + 0.2), r * grown * left, LATHER);
        }
    }
    fx.tool(t);
}

/// Its sausages and its corn: where they lie on the grate (the way from its middle), and when they come down on it, beats.
const FARE: [(f64, f64); 3] = [(0.80, -2.0), (0.20, -1.5), (-0.80, -1.0)];

/// The barbecue, which stands ready long before there is a fire: a round grate over coals with the enemy at `c` in its
/// middle, two sausages and a corn cob beside it; once it is lit, flames lick up all round it.
fn grate(fx: &mut Fx, s: &Strike, c: P) {
    const R: f64 = 2.42;
    let stands = pop(s.on(-3.0, -2.5)) * (1.0 - ei(s.on(3.1, 3.6)));
    if stands < 0.05 {
        return;
    }
    let burns = pop(s.on(0.0, 0.25)) * (1.0 - eio(s.on(2.2, 3.1)));
    let mut t = Tool::new(Place::facing(up(c, LOW - 0.2), 0.0).scaled(stands, stands));
    t.oval((0.0, 0.0), R + 0.16, R + 0.16, hex(0x2c222c));
    for i in 0..15u64 {
        let p = polar((0.0, 0.0), i as f64 * 2.4, 2.1 * ((i as f64 + 0.6) / 15.0).sqrt());
        let glow = burns * (0.65 + 0.35 * sin(5.0 * s.t + i as f64));
        t.dot(p, 0.36 * stands, mix(hex(0x5a4a50), mix(ORANGE, FIRE[2], 0.4), glow))
            .flat();
    }
    fx.tool(t);
    let flames = |fx: &mut Fx, front: bool| {
        for i in 0..14u64 {
            let a = i as f64 * TAU / 14.0 + 0.2;
            if (sin(a) > 0.0) != front || burns < 0.05 {
                continue;
            }
            let p = polar(c, a, R + 0.05);
            let k = (0.95 + 0.6 * rnd(s.seed + drawing(s.t), 400 + i)) * burns;
            let mut t = Tool::new(Place::facing(up(p, if front { MID + 0.5 } else { LOW - 0.1 }), 0.0));
            lick(&mut t, (0.0, 0.0), k, lean(s.seed + i, s.t), &FIRE);
            fx.tool(t);
        }
    };
    flames(fx, false);
    let steel = hex(0xa9afc4);
    let mut t = Tool::new(Place::facing(up(c, LOW), 0.0).scaled(stands, stands));
    for i in -4..=4 {
        let x = 0.5 * f64::from(i);
        let y = (R * R - x * x).max(0.0).sqrt();
        t.rod((x, -y), (x, y), 0.075 * stands, steel).metal();
    }
    let hoop: Vec<P> = (0..=36)
        .map(|i| polar((0.0, 0.0), f64::from(i) * TAU / 36.0, R))
        .collect();
    t.taper(&hoop, 0.14 * stands, 0.14 * stands, steel).metal();
    fx.tool(t);
    for (i, (a, lands)) in FARE.into_iter().enumerate() {
        let falls = s.on(lands - 0.4, lands);
        let there = 1.0 - ei(s.on(3.0, 3.4));
        if falls <= 0.0 || there < 0.05 {
            continue;
        }
        // (they hop as they come down, and once more as the ball is tossed)
        let hop = 0.5 * bump(seg(s.since(lands), 0.0, 0.16)) + 1.2 * bump(s.on(1.35, 1.8));
        let p = polar(c, a * PI, 1.68);
        let turned = a * PI + PI / 2.0 + 2.6 * (1.0 - falls) + PI * eio(s.on(1.35, 1.8));
        let place = Place::facing(up(p, LOW + 0.12 + hop + 6.0 * (1.0 - ei(falls))), turned).scaled(there, there);
        let done = s.on(0.2, 1.6);
        let mut t = Tool::new(place);
        if i < 2 {
            let skin = mix(hex(0xe86a4a), hex(0xa23c1e), done);
            t.taper(
                &smooth(&[(-0.62, 0.10), (0.0, -0.10), (0.62, 0.10)], 5),
                0.29 * there,
                0.29 * there,
                skin,
            );
            for x in [-0.36, 0.0, 0.36] {
                t.rod(
                    (x - 0.08, -0.22),
                    (x + 0.08, 0.16),
                    0.045 * there,
                    mix(skin, SOOT, 0.35 + 0.5 * done),
                )
                .flat();
            }
        } else {
            t.taper(
                &[(-0.62, 0.0), (0.0, 0.0), (0.66, 0.0)],
                0.30 * there,
                0.18 * there,
                hex(0xffd23c),
            );
            for x in [-0.45, -0.2, 0.05, 0.3] {
                t.rod((x, -0.2), (x, 0.2), 0.035 * there, hex(0xd8901c)).flat();
            }
            t.rod((-0.5, 0.0), (0.4, 0.0), 0.035 * there, hex(0xd8901c)).flat();
        }
        fx.tool(t);
    }
    flames(fx, true);
}

/// The third time it is a barbecue ([`grate`]): a spatula slides under the ball that lies there, tosses it, and on two it
/// comes down turned over, with a grill's stripes across it; on the third beat it shakes itself, and they are off.
fn well_done(fx: &mut Fx, s: &Strike, b: &Blow) {
    /// When the ball is tossed, and when it is down again, beats.
    const TOSS: f64 = 1.35;
    const DOWN: f64 = 2.0;
    if b.shielded {
        return;
    }
    let gone = is_gone(s, b.ball);
    let (c, shake) = if gone { (b.at, s.since(3.0)) } else { shaken(s, b) };
    let u = s.on(TOSS, DOWN);
    // the spatula: its blade slides in under the ball, flicks, waits for it, and is off
    let side = roomy(s, b.at, 3.0);
    let (comes, goes) = (eo(s.on(0.75, 1.2)), ei(s.on(2.35, 2.85)));
    if s.b > 0.75 && goes < 1.0 {
        let an = if side > 0.0 { 0.42 } else { PI - 0.42 };
        let flick = bump(s.on(TOSS - 0.1, TOSS + 0.45));
        let press = 0.12 * fade(s.since(DOWN), 0.25);
        let at = off(b.at, an, 6.5 * (1.0 - comes) + 6.5 * goes - 0.5 * flick, 0.0);
        spatula(
            fx,
            Place::along(up(at, 0.86), an).scaled(1.0 - 0.32 * flick, 1.0 - press),
        );
    }
    let lift = 2.6 * bump(u);
    if gone {
        // only a lump of coal is left to turn, and that falls to dust
        if s.b > 0.6 && s.b < DOWN {
            let k = pop(s.on(0.6, 0.9));
            let mut t = Tool::new(Place::facing(up(b.at, 1.0 + lift), TAU * u).scaled(k, k));
            t.slab(&jag((0.0, 0.0), 0.95, s.seed), SOOT);
            t.slab(&jag((-0.16, 0.18), 0.5, s.seed + 1), hex(0x4e3c3a)).flat();
            fx.tool(t);
        }
        fx.scraps(up(b.at, 1.0), s.since(DOWN), 0.8, 14, 7.0, SOOT, s.seed + 61);
    } else {
        // (lifted, it is drawn bigger: so are its stripes)
        let grown = 1.0 + 0.075 * lift;
        let on = 1.0 - seg(shake, 0.05, 0.3);
        let turned = TAU * eio(u);
        grilled(fx, c, grown, 0.5 + side * turned, seg(b.age, 0.1, 0.3) * on);
        if u > 0.5 {
            grilled(fx, c, grown, 0.5 + 0.5 * PI + side * turned, on);
        }
        if u > 0.0 && s.b < DOWN + 0.6 {
            fx.pose(
                b.ball,
                Pose {
                    lift,
                    roll: side * 360.0 * eio(u),
                    squash: -0.22 * fade(s.since(DOWN), 0.2),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        shakes(fx, s, b.ball);
    }
    // it hisses as it comes down
    for i in 0..4u64 {
        let v = s.on(DOWN + 0.1 * i as f64, DOWN + 0.8 + 0.1 * i as f64);
        let p = (c.0 + 1.1 * (i as f64 - 1.5) / 1.5, c.1 - 0.7 - 1.7 * v);
        if v > 0.0 {
            smoke(fx, up(p, MID + 0.6), 0.52, hex(0xf2eef6), v, s.seed + 80 + i);
        }
    }
}

/// A grill's stripes, burnt on the glass of a ball at `c` that is drawn `k` of its size, across it at `turned`.
fn grilled(fx: &mut Fx, c: P, k: f64, turned: f64, on: f64) {
    if on < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, MID + 0.05), turned).scaled(k, k));
    for (r, col) in [(0.13, hex(0x8a4a22)), (0.085, hex(0x34180e))] {
        for x in [-0.52, 0.0, 0.52f64] {
            let y = (0.72 - x * x).sqrt() * on;
            t.rod((x, -y), (x, y), r * k * on, col).flat();
        }
    }
    fx.tool(t);
}

/// A steel spatula with a wooden handle, its blade's middle at `place`, the handle along it.
fn spatula(fx: &mut Fx, place: Place) {
    let mut t = Tool::new(place);
    t.taper(&[(1.2, 0.0), (2.6, 0.0)], 0.2, 0.15, SILVER).metal();
    t.rod((2.6, 0.0), (5.0, 0.0), 0.3, WOOD);
    t.rod((2.6, 0.0), (2.75, 0.0), 0.34, hex(0x4a4658));
    t.dot((4.75, 0.0), 0.11, INK).flat();
    t.slab(
        &[
            (-1.5, -1.15),
            (-1.62, 0.0),
            (-1.5, 1.15),
            (0.9, 1.3),
            (1.35, 0.7),
            (1.35, -0.7),
            (0.9, -1.3),
        ],
        hex(0xdfe8f2),
    )
    .metal();
    for y in [-0.72, 0.0, 0.72] {
        t.rod((-1.0, y), (0.6, y), 0.12, hex(0x4a4658)).flat();
    }
    fx.tool(t);
}

/// The horn's bell before the shooter, `hot` how red it glows: where its mouth's middle is.
fn horn(fx: &mut Fx, s: &Strike, spark: Spark) -> P {
    let (begins, ends) = ROARS;
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(3.2, 3.8)));
    let gone = s.since(begins);
    let roars = seg(gone, 0.0, 0.05) * (1.0 - s.on(ends, ends + 0.4));
    // its lighter clicks twice, then it coughs
    let clicks = if spark == Spark::Lighter {
        [-3.5, -3.0]
    } else {
        [-9.0, -9.0]
    };
    let click = clicks.map(|b| fade(s.since(b), 0.14)).into_iter().fold(0.0, f64::max);
    let cough = if spark == Spark::Lighter {
        fade(s.since(-2.5), 0.4)
    } else {
        0.0
    };
    let gulp = if spark == Spark::Chilli {
        eo(s.on(-3.0, -2.8)) * (1.0 - seg(gone, 0.0, 0.1))
    } else {
        0.0
    };
    let boils = (gulp
        * [-2.5, -2.0, -1.5]
            .map(|b| fade(s.since(b), 0.3))
            .into_iter()
            .fold(0.0, f64::max))
    .max(0.0);
    let held = s.on(begins - 0.35, begins) * (1.0 - seg(gone, 0.0, 0.02));
    let kick = fade(gone, 0.35);
    let hot = (0.85 * roars)
        .max(0.5 * s.on(-1.8, -1.0) * (1.0 - s.on(ends, 3.0)))
        .max(0.45 * gulp);
    let puffed = fade(s.since(2.0), 0.35);
    let x1 = (0.9 + 1.25 * out - 0.4 * kick - 0.18 * click + 0.16 * cough - 0.2 * held + 0.12 * puffed) * out.min(1.0);
    let mouth = polar(s.me, s.way, x1);
    if out > 0.05 {
        let shiver = 0.05 * roars * sin(s.t * 80.0);
        let mut t = Tool::new(Place::along(up(off(s.me, s.way, 0.0, shiver), MID + 0.5), s.way));
        let col = mix(COPPER, GLOWS, hot);
        let r = (1.18 + 0.12 * cough + 0.1 * roars - 0.1 * held) * out;
        t.bell(0.35, x1, 0.26, r, 0.8, col);
        t.bar(x1 - 0.92, -0.5 * r, x1 - 0.78, 0.5 * r, mix(COPPER_HI, GLOWS, hot))
            .metal();
        if spark == Spark::Lighter {
            // the pilot light on its lower lip
            let y = -r - 0.12;
            t.rod((x1 - 1.0, y + 0.42), (x1 - 0.25, y), 0.09, SILVER).metal();
            t.rod((x1 - 0.3, y), (x1 + 0.14, y), 0.14, COPPER_LO).metal();
        }
        fx.tool(t);
    }
    if spark == Spark::Lighter {
        let tip = off(mouth, s.way, 0.2, if cos(s.way) >= 0.0 { 1.3 } else { -1.3 });
        for (i, b) in clicks.into_iter().enumerate() {
            fx.star(up(tip, MID + 0.8), 0.62, FIRE[2], s.since(b), s.seed + i as u64);
        }
        // a cough: a black lump of soot rolls out of it and drifts off
        let u = s.on(-2.5, -0.9);
        for i in 0..3u64 {
            let p = off(
                mouth,
                s.way,
                0.5 + (1.6 - 0.35 * i as f64) * eo(u),
                0.3 * (i as f64 - 1.0),
            );
            if u > 0.0 {
                smoke(
                    fx,
                    up((p.0, p.1 - 0.9 * u), MID + 0.7),
                    1.0 - 0.18 * i as f64,
                    mix(SOOT, REEK, 0.35),
                    u,
                    s.seed + 7 * i,
                );
            }
        }
        // and there it is
        let lit = pop(s.on(-2.0, -1.7)) * (1.0 - s.on(ends, ends + 0.5));
        if lit > 0.05 {
            let mut t = Tool::new(Place::facing(up(tip, MID + 0.7), s.way + PI / 2.0));
            let k = 0.7 + 0.5 * s.on(-1.4, -1.0);
            lick(&mut t, (0.0, 0.0), k * lit, lean(s.seed + 3, s.t), &GAS);
            fx.tool(t);
        }
    }
    if gone >= 0.0 {
        fx.star(up(mouth, MID + 0.6), 1.7, ORANGE, gone, s.seed + 2);
        fx.flash(up(mouth, 2.4), ORANGE, 1.6, 3.2, gone);
        // when it is over it blows a smoke ring
        let u = s.on(2.0, 3.6);
        if u > 0.0 && u < 1.0 {
            let c = off(mouth, s.way, 0.4 + 2.4 * eo(u), 0.0);
            fx.ring3(
                up(c, MID + 0.8),
                0.35 + 0.55 * eo(u),
                0.34 * (1.0 - 0.6 * u),
                hex(0xb9aeb0),
                1.0 - ei(u),
            );
        }
    }
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                s.way,
                -0.34 * kick - 0.12 * held - 0.1 * click + 0.12 * cough,
            ),
            size: 1.0 + 0.24 * gulp + 0.08 * boils + 0.06 * held,
            squash: -0.2 * kick + 0.14 * cough,
            way: s.way,
            roll: 5.0 * roars * sin(s.t * 60.0) * 0.3,
            glow: (0.8 * gulp).max(0.6 * roars),
            ..Pose::REST
        },
    );
    mouth
}

/// The match: struck across the page, held to the bell, blown away by what comes out of it.
fn matchstick(fx: &mut Fx, s: &Strike, mouth: P) {
    let side = if cos(s.way) >= 0.0 { 1.0 } else { -1.0 };
    let lip = off(mouth, s.way, 0.55, 0.0);
    // it is struck below the bell, from behind the shooter to before it
    let (p, q) = ((s.me.0 - 2.4 * side, s.me.1 + 2.5), (s.me.0 + 1.6 * side, s.me.1 + 2.1));
    let strikes = eio(s.on(-3.5, -3.0));
    let comes = eio(s.on(-2.7, -1.7));
    let gone = s.since(ROARS.0);
    let fly = seg(gone, 0.0, 0.9);
    if s.b > 2.0 {
        return;
    }
    let head = if comes <= 0.0 {
        (lerp(p.0, q.0, strikes), lerp(p.1, q.1, strikes))
    } else {
        let bow = 1.2 * bump(comes);
        let c = (lerp(q.0, lip.0, comes) + bow * side, lerp(q.1, lip.1, comes));
        off(c, s.way, 5.0 * eo(fly), 2.6 * fly * side)
    };
    let shown = pop(s.on(-4.0, -3.7)) * (1.0 - seg(gone, 0.6, 0.9));
    if shown <= 0.05 {
        return;
    }
    if strikes > 0.0 {
        // the scratch it leaves on the page
        let to = (lerp(p.0, q.0, strikes), lerp(p.1, q.1, strikes));
        fx.paper()
            .line(p, to, 0.13, hex(0x6b3b22), 0.8 * (1.0 - s.on(0.0, 2.0)));
        if strikes < 1.0 {
            fx.embers(
                up(head, MID),
                Some(PI * (0.5 + 0.5 * side)),
                0.05,
                0.3,
                7,
                7.0,
                ORANGE,
                s.seed + drawing(s.t),
            );
        }
    }
    let lit = pop(s.on(-3.05, -2.7));
    let tilt = if comes <= 0.0 { -0.55 } else { lerp(-0.55, -0.15, comes) } * side + 7.0 * fly;
    // (its own page stands so that the stick runs down from its head)
    let mut t = Tool::new(Place::facing(up(head, MID + 1.0 + 2.0 * bump(fly)), tilt).scaled(shown, shown));
    t.bar(-0.13, -3.0, 0.13, 0.0, WOOD);
    if lit > 0.0 {
        t.bar(-0.13, -0.75 - 0.5 * comes, 0.13, 0.0, SOOT);
    }
    t.oval((0.0, 0.08), 0.24, 0.32, if lit > 0.0 { SOOT } else { hex(0xb8322a) });
    fx.tool(t);
    if lit > 0.0 && fly <= 0.0 {
        let mut t = Tool::new(Place::facing(up(head, MID + 1.1), 0.0));
        lick(
            &mut t,
            (0.0, 0.05),
            1.7 * lit + 0.6 * fade(s.since(-3.0), 0.3),
            lean(s.seed + 3, s.t) - 0.2 * side * bump(comes),
            &FIRE,
        );
        fx.tool(t);
        fx.pool(head, 2.0, ORANGE, 0.6);
    }
}

/// The chilli pepper: tossed up, swallowed by the bell; steam whistles out of the horn on each beat until it blows.
fn chilli(fx: &mut Fx, s: &Strike, mouth: P) {
    let u = s.on(-4.0, -3.0);
    let side = if cos(s.way) >= 0.0 { 1.0 } else { -1.0 };
    if u < 1.0 {
        let from = (s.me.0 - 1.6 * side, s.me.1 + 1.8);
        let p = (lerp(from.0, mouth.0, u), lerp(from.1, mouth.1, u) - 1.6 * bump(u));
        let h = MID + 1.2 + 3.2 * bump(u);
        let k = 1.0 - 0.45 * ei(seg(u, 0.75, 1.0));
        pepper(fx, up(p, h), side * (0.6 + 5.6 * u), k * pop(seg(u, 0.0, 0.2)));
        return;
    }
    let gone = s.since(ROARS.0);
    // it sweats steam to both sides
    for (n, b) in [-2.5, -2.0, -1.5].into_iter().enumerate() {
        let u = seg(s.since(b), 0.0, 0.5);
        for dir in [-1.0, 1.0] {
            for i in 0..3u64 {
                let far = 1.1 + (0.5 + 0.6 * i as f64 + 0.3 * n as f64) * eo(u);
                let p = off(s.me, s.way, -0.5 - 0.2 * i as f64, dir * far);
                if u > 0.0 {
                    smoke(
                        fx,
                        up(p, MID + 0.4),
                        0.42 + 0.12 * i as f64,
                        hex(0xe6e2ee),
                        u,
                        s.seed + 9 * i + n as u64,
                    );
                }
            }
        }
    }
    // its stalk is all that comes out again
    let fly = seg(gone, 0.05, 1.0);
    if gone > 0.05 && fly < 1.0 {
        let p = off(mouth, s.way, 3.4 * eo(fly), side * 2.8 * fly);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.6 + 3.0 * bump(fly) - 1.5 * fly), 9.0 * fly));
        t.taper(&[(0.0, 0.0), (0.2, 0.4), (0.12, 0.75)], 0.16, 0.09, LEAF)
            .oval((0.0, -0.05), 0.34, 0.2, LEAF);
        fx.tool(t);
    }
}

/// The pepper itself, its middle at `at`, turned by `roll`, `k` its size.
fn pepper(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let body = smooth(
        &[(-0.62, 0.78), (-0.5, 0.1), (-0.05, -0.55), (0.75, -0.95), (1.25, -0.78)],
        4,
    );
    t.taper(&body, 0.46 * k, 0.05 * k, CHILLI).metal();
    t.taper(
        &smooth(&[(-0.62, 0.98), (-0.66, 1.4), (-0.42, 1.75)], 3),
        0.13 * k,
        0.1 * k,
        LEAF,
    );
    t.oval((-0.62, 0.95), 0.46, 0.24, LEAF);
    fx.tool(t);
}

// ---- STOPPED HORN: an oven mitt over the bell, and one round every ball of its side

/// When the mitt goes off, beats from the one.
const POPS: f64 = -1.0;

fn stopped_horn(fx: &mut Fx, s: &Strike) {
    for (j, g) in s
        .given
        .iter()
        .enumerate()
        .filter(|(_, g)| g.what == Wear::Shield && g.age < 0.0)
    {
        // each ball's own slides in under it on its beat, and shuts on the one
        let from = if g.ball == s.who {
            -0.8
        } else {
            -3.0 + 0.5 * (j % 4) as f64
        };
        let comes = s.on(from, from + 0.5);
        if comes > 0.0 {
            let c = (g.at.0 - s.dir() * 7.0 * (1.0 - eo(comes)), g.at.1);
            hold(
                fx,
                c,
                0.24 * s.dir() + 0.12 * ring(s.since(from + 0.5), 4.0, 0.4),
                0.95,
                ei(s.on(-0.4, 0.0)),
            );
        }
    }
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let k = 1.18;
    let mouth = plugged(fx, s);
    let gone = s.since(POPS);
    if gone < 0.0 {
        return;
    }
    // (its fingertips are 1.98 of its size before its middle)
    let start = off(mouth, s.way, 1.2, 0.0);
    let ends = off(touch, way, -1.98 * k, 0.0);
    if shot.age < 0.0 {
        let u = s.on(POPS, 0.0);
        let u = lerp(u, u * u, 0.5);
        let at = (lerp(start.0, ends.0, u), lerp(start.1, ends.1, u));
        let wobble = 0.12 * sin(24.0 * gone);
        Jet {
            p: at,
            way: way + PI + 0.5 * wobble,
            from: 1.5 * k,
            to: 1.5 * k + 3.6 * eo(gone / 0.12),
            long: 6.0,
            wide: (0.7, 0.75),
            cols: FIRE,
        }
        .draw(fx, MID + 0.1, s.seed, s.t);
        fx.streaks(up(off(at, way, 0.6, 0.0), MID), way, 4.6, 1.7, WHITE, 0.9);
        fx.tool(mitt(Place::facing(up(at, MID + 0.6), way + PI / 2.0 + wobble), k, true));
        fx.pool(at, 3.2, ORANGE, 0.7);
        fx.lit(up(at, 2.2), ORANGE, 1.1, 3.2);
        return;
    }
    // what drove it burns out behind it
    for i in 0..4u64 {
        let u = seg(shot.age, 0.03 * i as f64, 0.5 + 0.07 * i as f64);
        if u > 0.0 {
            let p = off(ends, way, -1.9 - 1.2 * i as f64, 0.5 * rnd2(s.seed, 90 + i));
            smoke(fx, up(p, MID), 0.8, REEK, u, s.seed + 90 + i);
        }
    }
    // slap: flat against the ball, and it slides off and lies there with a hole burnt in it
    let age = shot.age;
    let press = fade(age, 0.12);
    let fly = seg(age, 0.12, 0.8);
    let side = if rnd(s.seed, 3) > 0.5 { 1.0 } else { -1.0 };
    let at = off(ends, way, 0.35 * press * k - 1.5 * eo(fly), side * 2.7 * eo(fly));
    let turned = way + PI / 2.0 + side * (0.25 * ring(age, 6.0, 0.4) + 2.2 * eo(fly));
    let h = lerp(MID + 0.6, 0.35, ei(fly)) + 2.2 * bump(fly);
    fx.tool(mitt(
        Place::facing(up(at, h), turned).scaled(1.0 + 0.2 * press, 1.0 - 0.26 * press),
        k,
        true,
    ));
    if age > 0.3 {
        let burns = seg(age, 0.3, 0.9);
        let mut t = Tool::new(Place::facing(up(at, h + 0.1), turned));
        t.slab(&jag((0.1, 0.35), 0.62 * burns, s.seed), SOOT).flat();
        t.slab(&jag((0.1, 0.35), 0.44 * burns, s.seed + 1), CHAR).flat();
        fx.tool(t);
        let mut t = Tool::new(Place::facing(up(at, h + 0.3), 0.0));
        lick(
            &mut t,
            (0.0, 0.1),
            1.25 * pop(burns) * (1.0 - s.on(3.0, 3.6)),
            lean(s.seed + 5, s.t),
            &FIRE,
        );
        fx.tool(t);
        let u = (s.t * 0.9).fract();
        smoke(
            fx,
            up((at.0 + 0.3 * u, at.1 - 1.0 - 1.4 * u), MID),
            0.6,
            REEK,
            u,
            s.seed,
        );
    }
    for b in s.blows.iter().filter(|b| b.landed() && b.slot == 0) {
        slapped(fx, s, b, way);
    }
}

/// The print of the mitt on the glass it slapped: red hot, then white, steaming; on the third beat the ball shakes itself,
/// and it is off.
fn slapped(fx: &mut Fx, s: &Strike, b: &Blow, way: f64) {
    if b.shielded || is_gone(s, b.ball) {
        return;
    }
    let shake = s.since(3.0);
    let on = seg(b.age, 0.1, 0.22) * (1.0 - seg(shake, 0.05, 0.3));
    let sway = 0.17 * ring(shake, 9.0, 0.4);
    let at = jolt(b, 1.0).off;
    let c = (b.at.0 + at.0 + sway, b.at.1 + at.1);
    if on > 0.05 {
        // (as big as the ball, and its fingers up: so one sees at once what it is)
        let cool = seg(b.age, 0.3, 1.6);
        let k = 0.45 * (1.0 + 0.12 * fade(b.age - 0.1, 0.2));
        let turned = 0.24 * cos(way).signum() + (14.0 * ring(shake, 9.0, 0.4)).to_radians();
        let mut t = Tool::new(Place::facing(up((c.0, c.1 + 0.04), MID + 0.3), turned).scaled(k * on, k * on));
        let edge = mix(FIRE[0], hex(0xc8553c), cool);
        let glow = mix(FIRE[2], hex(0xfff1e4), cool);
        // (narrower than the mitt is, its thumb well off it and its cuff by itself, with no seams: a mitten's plain shape)
        let palm: Vec<P> = smooth(&PALM, 3).iter().map(|p| (0.8 * p.0 - 0.12, p.1)).collect();
        let thumb = smooth(&[(0.5, -0.75), (1.35, -0.2), (1.78, 0.62)], 3);
        for (g, col) in [(0.0, edge), (0.2, glow)] {
            let inner: Vec<P> = palm
                .iter()
                .map(|p| ((1.0 - g) * (p.0 + 0.12) - 0.12, (1.0 - 0.8 * g) * (p.1 - 0.2) + 0.2))
                .collect();
            t.taper(&thumb, (0.46 - g) * k, (0.42 - g) * k, col).flat();
            t.slab(&inner, col).flat();
            t.bar(-1.0 + g, -2.24 + 0.8 * g, 0.76 - g, -1.68 - 0.6 * g, col).flat();
        }
        fx.tool(t);
        for i in 0..5u64 {
            let u = (s.t * 1.1 + 0.2 * i as f64).fract();
            let p = (
                c.0 + 0.6 * rnd2(s.seed, 50 + i) + 0.2 * sin(6.0 * u),
                c.1 - 1.25 - 1.7 * u,
            );
            smoke(fx, up(p, MID + 0.7), 0.52 * on, hex(0xf2eef6), u, s.seed + 50 + i);
        }
    }
    if (0.0..0.6).contains(&shake) {
        fx.pose(
            b.ball,
            Pose {
                off: (sway, 0.0),
                roll: 14.0 * ring(shake, 9.0, 0.4),
                ..Pose::REST
            },
        );
    }
}

/// A burnt hole's edge round `c`, about `r` out.
fn jag(c: P, r: f64, seed: u64) -> Vec<P> {
    (0..12u64)
        .map(|i| polar(c, i as f64 * TAU / 12.0, r * (0.72 + 0.4 * rnd(seed, i))))
        .collect()
}

/// The wind-up: the mitt over the horn's bell, blown up like a balloon in four breaths. Where the bell's mouth is.
fn plugged(fx: &mut Fx, s: &Strike) -> P {
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(-0.5, -0.1)));
    let gone = s.since(POPS);
    let breaths = [-3.0, -2.5, -2.0, -1.5];
    let full: f64 = breaths.map(|b| pop(s.since(b) / 0.16)).into_iter().sum::<f64>() / 4.0;
    let puff = breaths.map(|b| fade(s.since(b), 0.22)).into_iter().fold(0.0, f64::max);
    let kick = fade(gone, 0.4);
    let held = if gone < 0.0 { full } else { 0.0 };
    let x1 = (0.9 + 1.1 * out - 0.45 * kick) * out.min(1.0);
    let mouth = polar(s.me, s.way, x1);
    // (both lie under a ball of its side that stands in their way)
    let blocked = (s.mates.iter()).any(|m| dist(m.at, polar(s.me, s.way, 3.8)) < 2.9);
    let high = if blocked { LOW } else { MID + 0.8 };
    if out > 0.05 {
        let mut t = Tool::new(Place::along(up(s.me, high - 0.3), s.way));
        t.bell(
            0.35,
            x1,
            0.26,
            1.12 * out,
            0.8,
            mix(COPPER, GLOWS, (0.6 * held).max(0.7 * fade(gone, 1.0))),
        );
        t.bar(x1 - 0.92, -0.55 * out, x1 - 0.78, 0.55 * out, COPPER_HI).metal();
        fx.tool(t);
    }
    if gone < 0.0 {
        // it drops on from above, and stands up more with every breath
        let on = s.on(-3.9, -3.45);
        let shakes = 0.10 * held * sin(s.t * 34.0) + 0.18 * ring(s.since(-3.45), 5.0, 0.4);
        let k = 0.66 + 0.52 * full + 0.07 * puff;
        let limp = 1.0 - full;
        let at = off(mouth, s.way, 1.35 * k, 0.55 * limp);
        if on > 0.0 {
            let place = Place::facing(
                up(at, high + 5.0 * (1.0 - ei(on))),
                s.way + PI / 2.0 + shakes + 0.35 * limp,
            );
            fx.tool(mitt(place.scaled(1.0 - 0.18 * limp, 1.0), k, true));
        }
        // the fire that wants out squirts out round its cuff
        for side in [-1.0, 1.0] {
            let mut t = Tool::new(Place::facing(
                up(off(mouth, s.way, -0.1, side * 1.15), MID + 0.9),
                s.way + PI / 2.0 + side * 1.25,
            ));
            lick(
                &mut t,
                (0.0, 0.0),
                (0.25 + 1.1 * puff) * seg(full, 0.2, 0.4),
                lean(s.seed + 4, s.t),
                &FIRE,
            );
            if full > 0.2 {
                fx.tool(t);
            }
        }
        fx.pool(mouth, 2.6, ORANGE, 0.7 * full);
    } else {
        fx.star(up(mouth, MID + 0.6), 2.0, ORANGE, gone, s.seed + 2);
        fx.flash(up(mouth, 2.4), ORANGE, 1.7, 3.4, gone);
        for i in 0..5u64 {
            let u = seg(gone, 0.02 * i as f64, 0.9);
            let p = off(
                s.me,
                s.way,
                2.3 + 1.9 * eo(u) * rnd(s.seed, 30 + i),
                1.2 * rnd2(s.seed, 20 + i) * eo(u),
            );
            smoke(fx, up(p, MID + 0.5), 0.85, REEK, u, s.seed + i);
        }
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.42 * kick - 0.1 * puff),
            size: 1.0 + 0.16 * held - 0.08 * puff,
            squash: -0.24 * kick + 0.10 * puff,
            way: s.way,
            glow: 0.7 * held,
            ..Pose::REST
        },
    );
    mouth
}

/// The mitt itself, its fingertips up its own page and its middle at `place`, `k` its size, with its `thumb` or without.
fn mitt(place: Place, k: f64, thumb: bool) -> Tool {
    let mut t = Tool::new(place.scaled(k, k));
    t.taper(
        &smooth(&[(-0.85, -2.1), (-1.25, -2.55), (-0.85, -2.85), (-0.5, -2.2)], 4),
        0.09 * k,
        0.09 * k,
        HEM,
    );
    if thumb {
        t.taper(
            &smooth(&[(0.7, -0.9), (1.45, -0.3), (1.9, 0.62)], 4),
            0.56 * k,
            0.45 * k,
            MITT,
        );
    }
    t.slab(&smooth(&PALM, 3), MITT);
    for (p, q) in [
        ((-1.15, 0.55), (0.15, 1.75)),
        ((-1.28, -0.45), (0.95, 1.45)),
        ((-0.95, -1.15), (1.18, 0.62)),
        ((0.1, -1.3), (1.1, -0.45)),
        ((1.12, 0.6), (-0.1, 1.75)),
        ((1.18, -0.45), (-0.95, 1.4)),
        ((0.9, -1.2), (-1.25, 0.6)),
        ((-0.1, -1.3), (-1.2, -0.45)),
    ] {
        t.rod(p, q, 0.035 * k, SEAM).flat();
    }
    t.slab(&[(-1.24, -2.3), (1.24, -2.3), (1.12, -1.42), (-1.12, -1.42)], CUFF);
    t.bar(-1.14, -1.72, 1.14, -1.56, HEM).flat();
    t
}

/// The outline of a mitt's palm and fingers.
const PALM: [P; 12] = [
    (-0.98, -1.5),
    (-1.3, -0.7),
    (-1.38, 0.3),
    (-1.2, 1.2),
    (-0.65, 1.8),
    (0.05, 1.98),
    (0.7, 1.8),
    (1.18, 1.2),
    (1.3, 0.3),
    (1.22, -0.7),
    (0.98, -1.5),
    (-0.98, -1.5),
];

/// A mitt holding the ball at `c`: it lies under it, its fingers and its thumb folded over the rim as far as it is `shut`,
/// tilted by `tilt`, `k` its size.
fn hold(fx: &mut Fx, c: P, tilt: f64, k: f64, shut: f64) {
    fx.tool(mitt(Place::facing(up(c, LOW), tilt), k, shut < 0.5));
    if shut < 0.5 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, MID + 0.4), tilt).scaled(k, k));
    let low = lerp(1.5, 0.5, seg(shut, 0.5, 1.0));
    let flap = [
        (-1.3, 0.75),
        (-1.2, 1.2),
        (-0.65, 1.8),
        (0.05, 1.98),
        (0.7, 1.8),
        (1.18, 1.2),
        (1.28, 0.75),
        (0.75, low + 0.16),
        (0.0, low),
        (-0.8, low + 0.16),
        (-1.3, 0.75),
    ];
    let cloth = mix(MITT, WHITE, 0.14);
    t.slab(&smooth(&flap, 3), cloth);
    t.taper(
        &smooth(
            &[
                (-1.2, 0.72),
                (-0.75, low + 0.2),
                (0.0, low + 0.05),
                (0.7, low + 0.2),
                (1.18, 0.72),
            ],
            3,
        ),
        0.07 * k,
        0.07 * k,
        HEM,
    )
    .flat();
    t.taper(
        &smooth(&[(1.08, -1.0), (1.45, -0.5), (1.25, -0.08), (0.86, 0.0)], 4),
        0.38 * k,
        0.27 * k,
        cloth,
    );
    fx.tool(t);
}

/// The mitt a ball of its side sits in; the blow it takes burns its fingers: it shakes itself, and is off.
fn mitts(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let tilt = 0.24 * if w.ball.is_multiple_of(2) { 1.0 } else { -1.0 };
    let Some(gone) = w.ended else {
        let clap = fade(w.age, 0.16);
        hold(fx, w.at, 0.24 * mitt_side(w), 0.95 * (1.0 + 0.10 * clap), 1.0);
        for dir in [-0.9, 0.9] {
            let a = -PI / 2.0 + dir;
            fx.arc3(
                up(w.at, MID + 0.5),
                2.2 + 0.5 * (1.0 - clap),
                a - 0.3,
                a + 0.3,
                0.2,
                WHITE,
                0.95 * clap,
            );
        }
        return;
    };
    let ouch = seg(gone, 0.0, 0.42);
    let fly = seg(gone, 0.42, 1.15);
    let left = 1.0 - ei(seg(gone, 0.85, 1.2));
    if left < 0.05 {
        return;
    }
    let way = w.blow.unwrap_or(PI);
    let at = polar(w.at, way + 0.5 * tilt, 0.8 * eo(seg(gone, 0.0, 0.12)) + 3.6 * eo(fly));
    let shakes = 0.4 * ring(gone, 9.0, 0.6);
    let place = Place::facing(
        up(at, MID + 0.5 + 2.6 * bump(fly) - 1.6 * fly),
        tilt + shakes + 5.0 * tilt.signum() * fly,
    );
    fx.tool(mitt(place, 0.95 * left * (1.0 + 0.16 * bump(ouch)), true));
    for i in 0..4u64 {
        let u = seg(gone, 0.05 * i as f64, 0.7 + 0.08 * i as f64);
        let p = polar(at, i as f64 * 1.7, 0.7);
        if u > 0.0 {
            smoke(fx, up((p.0, p.1 - 1.4 * u), MID + 0.9), 0.55, REEK, u, w.seed + i);
        }
    }
}

/// Which way a side's mitts lean: toward the enemy.
fn mitt_side(w: &Worn) -> f64 {
    if w.blow.is_some_and(|b| cos(b) > 0.0) {
        -1.0
    } else {
        1.0
    }
}

/// What STOPPED HORN leaves: a mitt burnt into the page like a branding iron's mark.
fn branded(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let on = seg(shot.age, 0.5, 1.2);
    if on <= 0.0 {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let side = if rnd(s.seed, 3) > 0.5 { 1.0 } else { -1.0 };
    let at = off(touch, way, -1.98 * 1.18 - 1.5, side * 2.7);
    let place = Place::facing(up(at, 0.0), way + PI / 2.0 + side * 2.2);
    let thumb = smooth(
        &[
            (1.0, -0.8),
            (1.6, -0.55),
            (2.25, 0.35),
            (2.2, 0.85),
            (1.7, 0.95),
            (1.3, 0.4),
            (1.0, -0.8),
        ],
        3,
    );
    let palm = smooth(&PALM, 3);
    let mut pen = fx.paper();
    for (k, col, a) in [
        (1.24, hex(0xa9713c), 0.45),
        (1.12, hex(0x6b3d1f), 0.6),
        (0.92, hex(0x3a2015), 0.55),
    ] {
        for shape in [&palm, &thumb] {
            let pts: Vec<P> = shape.iter().map(|p| place.point((p.0 * k, p.1 * k))).collect();
            pen.poly(&pts, col, a * on);
        }
    }
}

// ---- HORN RIP: a firework rocket out of a soda bottle, and what the sticks of rockets do

/// The rocket's red and its cream, its stick; the bottle's glass and its label.
const RED: Col = hex(0xff3f4f);
const CREAM: Col = hex(0xfff7e6);
const STICK: Col = hex(0xf0cf98);
const BOTTLE: Col = hex(0x2fa56a);
const BOTTLE_HI: Col = hex(0x9ff0c0);
/// The firework's own colours: no gold, for that is the winner's.
const SPARKS: [Col; 4] = [hex(0xff4a5c), hex(0x45e07a), hex(0xffffff), hex(0x8fdcff)];

/// When the bottle falls over, when the rocket goes, when it bursts, when its stick comes down and when the ball does:
/// beats from the one.
const TIPS: f64 = -1.92;
const GOES: f64 = -1.0;
const BURSTS: f64 = 1.0;
const TOCK: f64 = 2.0;
const PLOCK: f64 = 2.5;
/// How big the rocket is and how far its nose is before its middle; how big the bottle is, and how far from its foot the
/// rocket's middle sits in it.
const ROCKET: f64 = 1.0;
/// And as it strikes: it has come nearer to the eye.
const FLIES: f64 = 1.62;
const NOSE: f64 = 1.55;
const BOTTLED: f64 = 0.92;
const SITS: f64 = 3.65;
/// How far over its mat the ball sits on the stick.
const HIGH_UP: f64 = 2.35;

/// Whom the rocket takes along on the one: the ball it hits, unless that is gone with it or a dome took it.
fn carried(s: &Strike) -> Option<&Blow> {
    s.blows.iter().find(|b| b.slot == 0 && !b.shielded && !b.popped)
}

/// Where the one is: the ball's middle, or the page.
fn struck(s: &Strike) -> P {
    (s.blows.iter().find(|b| b.slot == 0)).map_or_else(|| s.shots.first().map_or(s.to, |shot| shot.at(1.0).0), |b| b.at)
}

/// Where the ball is on the rocket's nose while it climbs, `u` of the way from the one to the bang: hardly off its mat, for
/// it goes straight at the lens, rocking.
fn climb(s: &Strike, u: f64) -> P {
    let c = struck(s);
    let gone = s.blows.iter().any(|b| b.slot == 2 && b.popped);
    let high = if gone { 0.0 } else { 1.3 };
    (c.0 + 0.4 * sin(TAU * 1.5 * u) * bump(u), c.1 - high * u)
}

/// Where the bottle stands: beside the shooter, where there is room for it and for the rocket in it; if the enemy stands so
/// near that there is none to fly in, on the shooter's other side.
fn stand(s: &Strike) -> P {
    let (d, c) = (s.dir(), struck(s));
    let low = (s.me.1 + 1.6).max(7.4).min(s.page.1 - 0.9);
    let mut best = (f64::MIN, (s.me.0 + 2.4 * d, low));
    for i in 0..8 {
        let (behind, out) = (i >= 5, 0.7 * f64::from(i % 5));
        let x = if behind { -1.9 - out } else { 2.0 + out };
        for j in 0..4 {
            let p = (s.me.0 + x * d, low + 0.8 * f64::from(j));
            if p.1 > s.page.1 - 0.6 || !(1.2..s.page.0 - 1.2).contains(&p.0) {
                continue;
            }
            // (from its foot to the rocket's nose)
            let room = (s.mates.iter())
                .flat_map(|m| (0..6).map(move |k| dist(m.at, (p.0, p.1 - f64::from(k)))))
                .fold(2.0, f64::min);
            let near = (6.2 - dist(p, c)).max(0.0) + if behind { 0.8 } else { 0.0 };
            let score = room - 0.43 * out - 0.35 * f64::from(j) - near;
            if score > best.0 {
                best = (score, p);
            }
        }
    }
    best.1
}

fn horn_rip(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.dim(0.62 * eio(s.on(-1.6, 0.9)) * (1.0 - eio(s.on(1.9, 3.7))));
    let c = struck(s);
    let d = s.dir();
    let foot = stand(s);
    lights(fx, s, foot);
    // the bottle: it drops in on the aim, wobbles, falls over
    let falls = seg(s.b, TIPS, TIPS + 0.42);
    let aims = angle(foot, c);
    let wobble = 0.05 * sin(s.t * 26.0) * s.on(-3.0, -2.4) * (1.0 - falls) + 0.2 * ring(s.since(-2.5), 3.4, 0.6);
    let axis = turn(-PI / 2.0, aims, ei(falls)) + wobble * d + 0.12 * ring(s.since(TIPS + 0.42), 5.0, 0.35);
    let drop = 1.0 - ei(s.on(-4.0, -3.5));
    let kick = eo(seg(s.since(GOES), 0.0, 0.5));
    let h = MID + 0.4 + 5.0 * drop;
    let left = 1.0 - ei(s.on(0.2, 0.9));
    let base = off(foot, aims, -1.3 * kick, 0.0);
    let gone = s.since(GOES);
    if gone < 0.0 {
        let shake = 0.05 * s.on(GOES - 0.4, GOES) * sin(s.t * 80.0);
        let start = off(foot, axis, SITS, shake);
        rocket(fx, up(start, h - 0.1), axis, d, ROCKET * pop(s.on(-4.0, -3.8)), 1.0);
        fuse(fx, s, start, axis, s.on(-3.0, GOES), h + 0.2);
    }
    if left > 0.05 {
        bottle(
            fx,
            up(base, h),
            axis + 1.1 * kick * d,
            BOTTLED * pop(s.on(-4.0, -3.8)) * left,
        );
    }
    if s.b < TIPS + 0.42 && s.b >= TIPS {
        let a = axis - PI / 2.0 * d;
        fx.streaks(
            up(off(off(foot, axis, 4.4, 0.0), a, -0.8, 0.0), MID),
            a + PI,
            1.8,
            0.9,
            WHITE,
            0.8 * falls,
        );
    }
    fx.dust(foot, 1.5, seg(s.since(-3.5), 0.0, 0.4), s.seed + 1);
    fx.dust(foot, 1.5, seg(s.since(TIPS + 0.42), 0.0, 0.4), s.seed + 2);
    if gone >= 0.0 && s.b < 0.0 {
        flight(fx, s, foot, aims, c);
    } else if s.b >= 0.0 && s.b < BURSTS {
        climbs(fx, s, aims);
    }
    if s.b >= BURSTS {
        let at = climb(s, 1.0);
        blossom(fx, s, at, 0, BURSTS, 1.0);
        // and two small ones after it, on either side
        blossom(fx, s, (at.0 - 4.4, at.1 + 1.4), 1, BURSTS + 0.4, 0.6);
        blossom(fx, s, (at.0 + 4.2, at.1 - 1.2), 2, BURSTS + 0.75, 0.6);
        after(fx, s, c);
    }
    for b in s.blows.iter().filter(|b| b.slot == 0 && b.landed()) {
        fx.star(up(off(b.at, aims, -1.0, 0.0), LOW + 0.3), 3.0, CREAM, b.now, s.seed + 4);
        fx.embers(
            up(off(b.at, aims, -1.0, 0.0), MID),
            Some(aims + PI),
            b.age,
            0.6,
            9,
            7.0,
            SPARKS[0],
            s.seed + 5,
        );
    }
}

/// It goes: once head over heels, as they do, and then straight into the ball.
fn flight(fx: &mut Fx, s: &Strike, foot: P, aims: f64, c: P) {
    let from = off(foot, aims, SITS, 0.0);
    let to = off(c, aims, -0.95 - NOSE * FLIES, 0.0);
    // (the loop goes round up the page, a small one where the way is short)
    let side = if cos(aims) >= 0.0 { -1.0 } else { 1.0 };
    let wide = (0.35 + 0.55 * dist(from, to)).clamp(0.75, 1.55);
    let at = |u: f64| {
        let v = seg(u, 0.12, 0.78);
        let a = TAU * v;
        let p = along(from, to, 0.35 * u + 0.65 * u * u);
        off(p, aims, wide * sin(a), side * wide * (1.0 - cos(a)))
    };
    let u = s.on(GOES, 0.0);
    let k = lerp(ROCKET, FLIES, eo(u));
    let way = angle(at((u - 0.03).max(0.0)), at((u + 0.03).min(1.0)));
    let tail: Vec<P> = (0..=16)
        .map(|i| {
            let v = (u - 0.45 * (1.0 - f64::from(i) / 16.0)).max(0.0);
            let way = angle(at((v - 0.03).max(0.0)), at((v + 0.03).min(1.0)));
            off(at(v), way, -1.15 * k, 0.0)
        })
        .collect();
    burning(fx, s, &tail, way, MID + 0.5);
    rocket(fx, up(at(u), MID + 0.8), way, s.dir(), k, 1.0);
}

/// The rocket with the ball on its nose, from the one to the bang: it turns up, and up it goes, straight at the lens, a
/// spout of sparks under it.
fn climbs(fx: &mut Fx, s: &Strike, aims: f64) {
    let u = seg(s.age, 0.02, BURSTS * s.beat);
    let p = climb(s, u);
    // (seen from above it is the shorter the steeper it goes)
    let steep = eo(seg(u, 0.0, 0.35));
    let way = turn(aims, -PI / 2.0 + 0.22 * sin(TAU * 1.5 * u + 1.0), steep);
    let short = lerp(1.0, 0.72, steep);
    let lift = 7.5 * u * (0.4 + 0.6 * u);
    let k = 1.0 + 0.075 * lift;
    let mid = off(p, way, -(0.9 + NOSE * FLIES * short) * k, 0.0);
    let end = off(mid, way, -1.15 * FLIES * short * k, 0.0);
    let from = off(struck(s), aims, -2.0, 0.0);
    let tail = curve(from, off(end, way, -1.6 * u, 0.0), end, 12);
    burning(fx, s, &tail, way, LOW + 0.4);
    rocket(fx, up(mid, LOW + 0.6), way, s.dir(), FLIES * k, short);
    let Some(b) = carried(s) else { return };
    fx.pose(
        b.ball,
        Pose {
            off: (p.0 - b.at.0, p.1 - b.at.1),
            lift,
            roll: 22.0 * sin(TAU * 1.5 * u),
            squash: -0.16,
            way,
            ..Pose::REST
        },
    );
}

/// The rocket's tail along `line`, its end at the rocket's: smoke, sparks, and a short white-hot flame.
fn burning(fx: &mut Fx, s: &Strike, line: &[P], way: f64, h: f64) {
    let Some(&end) = line.last() else { return };
    let n = line.len() as f64;
    for (w, col) in [(0.55, hex(0xe9d5e8)), (0.34, WHITE)] {
        let pts: Vec<(P, f64)> = line
            .iter()
            .enumerate()
            .map(|(i, p)| (*p, w * (0.10 + 0.90 * i as f64 / n)))
            .collect();
        fx.band(h - 0.2, pts, col, 0.0, w > 0.5, 0.95);
    }
    let new = drawing(2.0 * s.t);
    for i in 0..9u64 {
        let u = rnd(new, i);
        let (p, a) = along_path(line, u);
        let q = off(p, a, 0.0, 1.0 * rnd2(new, 20 + i) * (1.3 - u));
        let mut t = Tool::new(Place::facing(up(q, h), rnd(new, 40 + i)));
        t.slab(
            &jagged((0.0, 0.0), 0.36, 4, 0.36, 0.0, 0.0, 1),
            SPARKS[(i % 4) as usize],
        )
        .flat();
        fx.tool(t);
    }
    let mut t = Tool::new(Place::facing(up(off(end, way, 0.2, 0.0), h + 0.1), way - PI / 2.0));
    lick(&mut t, (0.0, 0.0), 2.0, lean(s.seed + 3, 2.0 * s.t), &FIRE);
    fx.tool(t);
    fx.lit(up(end, 2.4), ORANGE, 1.1, 3.4);
}

/// The rocket, its middle at `at`, its nose toward `way`, `k` its size and `short` of its length seen: red and cream stripes, a
/// red point, its long stick on the side `side`.
fn rocket(fx: &mut Fx, at: P3, way: f64, side: f64, k: f64, short: f64) {
    if k < 0.05 {
        return;
    }
    let (co, si) = (cos(way), sin(way));
    let place = Place {
        at,
        x: (co, si),
        y: (si * side, -co * side),
    };
    let mut t = Tool::new(place.scaled(k * short, k));
    t.bar(-3.9, -0.7, 0.3, -0.45, STICK);
    t.bar(-0.95, -0.5, 0.75, 0.5, CREAM);
    for x in [-0.78, -0.2, 0.38] {
        t.slab(
            &[(x - 0.12, -0.5), (x + 0.17, -0.5), (x + 0.37, 0.5), (x + 0.08, 0.5)],
            RED,
        )
        .flat();
    }
    t.bar(-0.95, 0.26, 0.75, 0.4, WHITE).flat();
    t.slab(&[(0.7, -0.68), (0.7, 0.68), (NOSE, 0.0)], RED);
    t.slab(&[(0.78, 0.12), (0.78, 0.5), (1.3, 0.1)], hex(0xffb0a8)).flat();
    t.bar(-1.1, -0.36, -0.92, 0.36, SOOT);
    fx.tool(t);
}

/// Its fuse, `burnt` of it burnt, a spark at its end, for the rocket at `at` that points at `axis`.
fn fuse(fx: &mut Fx, s: &Strike, at: P, axis: f64, burnt: f64, h: f64) {
    let out = pop(s.on(-3.9, -3.6));
    if out < 0.1 {
        return;
    }
    let side = s.dir();
    let line = smooth(
        &[
            (-1.15, 0.05),
            (-1.6, 0.45),
            (-1.35, 1.0),
            (-1.75, 1.4),
            (-2.3, 1.15),
            (-2.5, 1.6),
        ]
        .map(|(x, y)| off(at, axis, ROCKET * x, -ROCKET * y * side)),
        5,
    );
    let left = 1.0 - burnt;
    let n = ((line.len() - 1) as f64 * left).ceil().max(1.0) as usize;
    let mut pts: Vec<P> = line[..n].to_vec();
    let end = along_path(&line, left).0;
    pts.push(end);
    let mut t = Tool::new(Place::page(h));
    t.taper(&pts, 0.1, 0.1, hex(0xe9e2f2));
    fx.tool(t);
    if s.b >= -3.0 {
        let new = drawing(2.0 * s.t);
        let k = 0.75 + 0.35 * rnd(new, 3) + 0.5 * fade(s.since(-3.0), 0.25);
        let mut t = Tool::new(Place::facing(up(end, h + 0.2), rnd(new, 4)));
        t.slab(&jagged((0.0, 0.0), k, 7, 0.42, 0.3, 0.0, new), FIRE[1])
            .flat()
            .slab(&jagged((0.0, 0.0), 0.62 * k, 7, 0.45, 0.3, 0.0, new), FIRE[3])
            .flat();
        fx.tool(t);
        fx.lit(up(end, 2.2), FIRE[2], 0.8, 2.6);
    }
}

/// The soda bottle, its foot at `at`, its neck toward `axis`, `k` its size.
fn bottle(fx: &mut Fx, at: P3, axis: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, axis + PI / 2.0).scaled(k, k));
    let half = [
        (0.0, 0.0),
        (0.66, 0.05),
        (0.72, 0.6),
        (0.62, 1.05),
        (0.7, 1.5),
        (0.5, 2.0),
        (0.25, 2.45),
        (0.24, 2.95),
    ];
    let mut pts: Vec<P> = smooth(&half, 3);
    let other: Vec<P> = pts.iter().rev().map(|p| (-p.0, p.1)).collect();
    pts.extend(other);
    t.slab(&pts, BOTTLE);
    t.slab(&[(-0.66, 0.72), (0.66, 0.72), (0.68, 1.4), (-0.68, 1.4)], CREAM);
    t.dot((0.0, 1.06), 0.24, RED).flat();
    t.taper(&[(-0.44, 0.2), (-0.46, 0.6)], 0.07, 0.07, BOTTLE_HI).flat();
    t.taper(&[(-0.4, 1.7), (-0.14, 2.6)], 0.07, 0.05, BOTTLE_HI).flat();
    t.bar(-0.32, 2.85, 0.32, 3.1, mix(BOTTLE, WHITE, 0.35));
    fx.tool(t);
}

/// The shooter: its bell breathes a little flame at the fuse; then it ducks away, and jumps as the bottle falls over.
fn lights(fx: &mut Fx, s: &Strike, foot: P) {
    // (it looks at the end of the fuse)
    let look = angle(s.me, (foot.0 - 1.2 * s.dir(), foot.1 - 1.4));
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(-2.4, -2.0)));
    let x1 = (0.9 + 0.9 * out) * out.min(1.0);
    let puff = bump(s.on(-3.35, -2.6));
    if out > 0.05 {
        let mut t = Tool::new(Place::along(up(s.me, MID + 0.3), look));
        t.bell(0.35, x1, 0.26, 1.05 * out, 0.8, mix(COPPER, GLOWS, 0.6 * puff));
        t.bar(x1 - 0.8, -0.5 * out, x1 - 0.66, 0.5 * out, COPPER_HI).metal();
        fx.tool(t);
        if puff > 0.05 {
            let mut t = Tool::new(Place::facing(
                up(off(s.me, look, x1 + 0.1, 0.0), MID + 0.5),
                look + PI / 2.0,
            ));
            lick(&mut t, (0.0, 0.0), 1.5 * puff, lean(s.seed + 3, s.t), &FIRE);
            fx.tool(t);
        }
    }
    let duck = eo(s.on(-2.4, -1.9)) * (1.0 - eo(s.on(GOES, -0.4)));
    let start = fade(s.since(TIPS), 0.3);
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                s.way,
                -0.35 * duck - 0.12 * puff + 0.03 * duck * sin(s.t * 60.0),
            ),
            size: 1.0 - 0.14 * duck + 0.1 * puff,
            lift: 1.4 * bump(seg(s.since(TIPS), 0.0, 0.3)),
            squash: -0.12 * start,
            way: s.way,
            ..Pose::REST
        },
    );
}

/// The firework round `c`, the `nth` (0 is the one the rocket makes), on the beat `bursts` and `k` as big as that one: three
/// shells of coloured stars that run out, hang there, sink and go out.
fn blossom(fx: &mut Fx, s: &Strike, c: P, nth: usize, bursts: f64, k: f64) {
    let age = s.since(bursts);
    let left = 1.0 - ei(s.on(bursts + 0.75, bursts + 1.75));
    if age < 0.0 || left <= 0.02 {
        return;
    }
    let wide = k.sqrt() * left;
    let out = eo(seg(age, -0.01, 0.42));
    let sinks = 1.5 * k * seg(age, 0.2, 1.75 * s.beat) * seg(age, 0.2, 1.75 * s.beat);
    let mut t = Tool::new(Place::page(LOW + 0.2));
    for (n, far, a, b) in [(20u64, 6.5, 0usize, 2usize), (15, 4.9, 1, 3), (11, 3.4, 2, 0)] {
        for i in 0..n {
            let id = n * 40 + i + 900 * nth as u64;
            let an = (i as f64 + 0.34 * rnd2(s.seed, id)) * TAU / n as f64 + 0.3 * n as f64;
            let r = far * k * out * (0.88 + 0.2 * rnd(s.seed, id + 20));
            let at = |on: f64| {
                let p = polar(c, an, r * on);
                (p.0, p.1 + sinks * on)
            };
            let blinks = if age > 0.6 && (drawing(s.t) + i).is_multiple_of(3) {
                0.4
            } else {
                1.0
            };
            let col = SPARKS[((if i % 2 == 0 { a } else { b }) + nth) % 4];
            t.taper(
                &[at(lerp(0.30, 0.68, seg(age, 0.0, 1.4 * s.beat))), at(1.0)],
                0.04,
                0.19 * wide,
                col,
            )
            .flat();
            t.dot(at(1.0), 0.38 * wide * blinks, col).flat();
            t.dot(at(1.0), 0.17 * wide * blinks, WHITE).flat();
        }
    }
    fx.tool(t);
    fx.star(up(c, LOW + 0.1), 2.2 * k, CREAM, age, s.seed + 21);
    fx.lit(up(c, 3.0), hex(0xffd9e6), 1.3 * k * seg(age, 0.0, 0.16) * left, 6.0 * k);
    if nth == 0 {
        // paper of the rocket's flutters down
        fx.scraps(up(c, 4.0), age, 1.4, 10, 5.0, RED, s.seed + 31);
    }
}

/// After the bang: the ball is blown out of the picture, sprinkled all over; the stick comes down as they always do, and
/// stands; and the ball comes down on it.
fn after(fx: &mut Fx, s: &Strike, c: P) {
    // the stick: its foot in the mat, its top under the ball
    let foot = (c.0, c.1 + 1.05);
    let lands = s.since(TOCK);
    let ball = (s.blows.iter())
        .filter(|b| b.landed() && !b.shielded && !is_gone(s, b.ball))
        .find(|b| dist(b.at, c) < 0.5);
    let sits = s.since(PLOCK);
    let sway = 0.34 * ring(lands, 6.0, 0.5)
        + if ball.is_some() {
            0.3 * ring(sits, 2.3, 1.6)
        } else {
            0.0
        };
    let falls = s.on(TOCK - 0.42, TOCK);
    let home = ei(s.on(4.05, 4.35));
    if falls > 0.0 && home < 1.0 {
        let p = (foot.0, foot.1 - 16.0 * (1.0 - falls));
        let mut t = Tool::new(Place::facing(up(p, MID - 0.3), sway).scaled(1.0 - home, 1.0 - home));
        t.bar(-0.21, 0.0, 0.21, 4.3, hex(0xd9984f));
        t.bar(-0.21, 0.0, -0.05, 4.3, hex(0xf7cd8d)).flat();
        t.slab(&[(-0.21, 3.8), (0.21, 3.5), (0.15, 4.4), (-0.12, 4.15)], SOOT);
        fx.tool(t);
        if lands < 0.0 {
            fx.streaks(up((p.0, p.1 - 3.6), MID), PI / 2.0, 3.0, 0.7, WHITE, 0.9);
        }
    }
    thud(fx, foot, 1.5, lands, s.seed + 40);
    let Some(b) = ball else { return };
    let top = |k: f64| {
        (
            foot.0 + (HIGH_UP + 1.05) * k * sin(sway),
            foot.1 - (HIGH_UP + 1.05) * k * cos(sway),
        )
    };
    let gone = s.since(BURSTS);
    let (p, lift, squash, roll) = if s.b < TOCK {
        // blown up out of the picture
        let u = seg(gone, 0.16, 0.42);
        let from = climb(s, 1.0);
        ((from.0, from.1 - 17.0 * ei(u)), 6.0 + 3.0 * u, 0.0, 500.0 * u)
    } else {
        let u = s.on(PLOCK - 0.35, PLOCK);
        let on = top(1.0);
        if u < 1.0 {
            ((on.0, on.1 - 16.0 * (1.0 - u)), 0.8, 0.12, 300.0 * u)
        } else {
            let p = along(on, b.at, home);
            (
                p,
                0.8 * (1.0 - home),
                -0.24 * fade(sits, 0.16),
                300.0 + sway.to_degrees(),
            )
        }
    };
    fx.pose(
        b.ball,
        Pose {
            off: (p.0 - b.at.0, p.1 - b.at.1),
            lift,
            squash,
            way: PI / 2.0,
            roll: roll % 360.0,
            ..Pose::REST
        },
    );
    if s.b >= BURSTS + 0.1 {
        sprinkles(fx, p, 1.0 + 0.075 * lift, roll.to_radians(), s.seed, 1.0 - home);
    }
    if (0.0..0.5).contains(&sits) {
        fx.shock(top(1.0), 2.6, seg(sits, 0.0, 0.3), CREAM);
    }
}

/// Coloured sugar sprinkles all over the ball round `c`, `k` its size, turned with it.
fn sprinkles(fx: &mut Fx, c: P, k: f64, roll: f64, seed: u64, left: f64) {
    if left < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, MID + 0.4), roll).scaled(k, k));
    let cols = [SPARKS[0], SPARKS[1], SPARKS[2], SPARKS[3], hex(0xff9ad0)];
    for i in 0..13u64 {
        let p = polar(
            (0.0, 0.0),
            i as f64 * 2.4 + 0.3 * rnd(seed, i),
            0.23 * (i as f64 + 0.4).sqrt(),
        );
        let a = rnd(seed, 30 + i) * PI;
        let (q, r) = (polar(p, a, 0.11), polar(p, a, -0.11));
        t.rod(q, r, 0.075 * k * left, cols[(i % 5) as usize]).flat();
    }
    fx.tool(t);
}

/// What the rocket leaves: its firework printed on the paper in its four colours, as if the page had been under it.
fn printed(fx: &mut Fx, s: &Strike) {
    let on = s.on(BURSTS + 0.3, BURSTS + 1.6);
    if on <= 0.0 {
        return;
    }
    let c = struck(s);
    let mut pen = fx.stain();
    for (n, far, a, b) in [(16u64, 4.2, 0usize, 3usize), (12, 2.9, 1, 0)] {
        for i in 0..n {
            let an = (i as f64 + 0.34 * rnd2(s.seed, n * 40 + i)) * TAU / n as f64;
            let r = far * (0.86 + 0.24 * rnd(s.seed, n * 40 + i + 20));
            let col = mix(SPARKS[if i % 2 == 0 { a } else { b }], INK, 0.12);
            pen.stroke(&[polar(c, an, 0.5 * r), polar(c, an, r)], 0.06, 0.2, col, 0.6 * on);
            pen.disc(polar(c, an, r), 0.26, col, 0.65 * on);
        }
    }
}

// ---- FLASHOVER: the staves are a gas hob; then all of it burns at once, and there is toast

/// Where the page's staff lines run: their first and last page unit across, the top line of each staff down the page and
/// how far apart its five lines are, as the page prints them; and the page's height in the same units.
const STAVES: ([f64; 2], [f64; 4], f64) = ([112.0, 608.0], [38.0, 130.0, 222.0, 314.0], 9.0);
/// How fast the wall of fire rolls, balls a beat, and how deep it is.
const ROLLS: f64 = 7.0;
const DEEP: f64 = 6.2;

/// How many page units a ball's radius is.
fn unit(s: &Strike) -> f64 {
    bf_barfight::page::PAGE_H / s.page.1
}

/// Where the fire stands up: a little on the enemy's side of the page's middle.
fn hearth(s: &Strike) -> f64 {
    0.5 * s.page.0 - 0.3 * s.dir()
}

/// The page's far edge, seen from the shooter.
fn far_edge(s: &Strike) -> f64 {
    if s.side == 0 { s.page.0 } else { 0.0 }
}

fn flashover(fx: &mut Fx, s: &Strike) {
    fx.dim(0.5 * eio(s.on(-4.0, -2.0)) * (1.0 - eio(s.on(2.0, 3.4))));
    cook(fx, s);
    hob(fx, s);
    wall(fx, s);
    // and it tosses butter on it: a pat on the head of every ball it has toasted, and one on the page if there is none
    let on = toasted(s);
    if on.is_empty() {
        tossed(fx, s, pat(s), LANDS);
    }
    for (i, b) in on.iter().enumerate() {
        let lands = LANDS + 0.5 * i as f64;
        let c = (b.at.0, b.at.1 - 0.72);
        let age = s.since(lands);
        if age < 0.0 {
            tossed(fx, s, c, lands);
            continue;
        }
        melts(fx, s, b, age);
        fx.pose(
            b.ball,
            Pose {
                squash: -0.2 * fade(age, 0.18),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// When the first pat of butter lands, beats from the one: the next ones an eighth apart.
const LANDS: f64 = 2.0;

/// The balls that were in the fire and still stand, one blow of each, in the order it met them.
fn toasted(s: &Strike) -> Vec<&Blow> {
    let mut on: Vec<&Blow> = Vec::new();
    for b in &s.blows {
        let gone = s.blows.iter().any(|o| o.ball == b.ball && o.popped);
        if !gone && !b.shielded && !b.friendly && !on.iter().any(|o| o.ball == b.ball) {
            on.push(b);
        }
    }
    on
}

/// A pat of butter on its way from the cook to `to`, where it lands on the beat `lands`, splashing on the bare page.
fn tossed(fx: &mut Fx, s: &Strike, to: P, lands: f64) {
    let u = s.on(lands - 1.0, lands);
    if u > 0.0 && u < 1.0 {
        let p = (lerp(s.me.0, to.0, u), lerp(s.me.1, to.1, u));
        let h = MID + 0.6 + 5.0 * bump(u) - 0.4 * u * u;
        butter(
            fx,
            up(p, h),
            -0.2 - 5.0 * (1.0 - u) * s.dir(),
            1.0,
            0.45 + 0.55 * cos(9.0 * (1.0 - u)).abs(),
        );
    }
    if u >= 1.0 {
        let age = s.since(lands);
        let squash = 0.3 * ring(age + 0.05, 3.6, 0.5);
        butter(fx, up(to, 0.3), -0.2, 1.0 + 0.12 * squash, 1.0 - squash);
        for i in 0..7u64 {
            let u = seg(age, 0.0, 0.42);
            let p = polar(to, i as f64 * TAU / 7.0, 1.1 + 0.9 * eo(u));
            if u > 0.0 && u < 1.0 {
                let mut t = Tool::new(Place::facing(up(p, 0.5 + 1.6 * bump(u)), 0.0));
                t.dot((0.0, 0.0), 0.17 * (1.0 - 0.6 * u), BUTTER);
                fx.tool(t);
            }
        }
    }
}

/// The butter on a ball's head, `age` seconds after it landed there: it runs down over the glass in fat drops, and the pat
/// itself sinks into it.
fn melts(fx: &mut Fx, s: &Strike, b: &Blow, age: f64) {
    let left = 1.0 - ei(s.on(3.9, 4.35));
    if left < 0.05 {
        return;
    }
    let runs = eo(seg(age, 0.05, 1.5 * s.beat));
    let mut t = Tool::new(Place::facing(up(b.at, MID + 0.35), 0.0).scaled(left, left));
    let top = |g: f64| -> Vec<P> {
        (0..=12)
            .map(|i| polar((0.0, 0.0), PI * (0.14 + 0.72 * f64::from(i) / 12.0), 1.04 - g))
            .collect()
    };
    // its lower edge: a drop hangs from it every so often, each as long as it likes
    let long = [0.35, 0.95, 0.5, 1.25, 0.62, 0.85, 0.3];
    let edge = |g: f64| -> Vec<P> {
        let mut pts = Vec::new();
        for (i, l) in long.iter().enumerate() {
            let x = -0.84 + 0.28 * i as f64;
            let y = 0.42 - 1.15 * l * runs + 0.6 * g;
            pts.extend([
                (x - 0.13, 0.36),
                (x - 0.10 + 0.5 * g, y + 0.1),
                (x, y),
                (x + 0.10 - 0.5 * g, y + 0.1),
            ]);
        }
        smooth(&pts, 3)
    };
    let mut pts = top(0.0);
    pts.extend(edge(0.0));
    t.slab(&pts, BUTTER);
    t.taper(&[(-0.62, 0.62), (-0.2, 0.82)], 0.07, 0.07, hex(0xfff6c8))
        .flat();
    for (i, l) in long.iter().enumerate().skip(1).step_by(2) {
        let x = -0.84 + 0.28 * i as f64;
        t.dot((x - 0.03, 0.52 - 1.1 * l * runs), 0.05, hex(0xfff6c8)).flat();
    }
    fx.tool(t);
    let squash = 0.3 * ring(age + 0.05, 3.6, 0.4);
    let sunk = 0.35 * runs;
    butter(
        fx,
        up((b.at.0, b.at.1 - 0.95 + 0.3 * sunk), MID + 0.6),
        -0.16 + 0.1 * sin(2.0 * age),
        (0.8 - 0.2 * sunk) * left.max(0.05),
        (1.0 - squash) * (1.0 - sunk),
    );
}

/// The cook: it clicks its lighter twice, turns the gas up, ducks as it goes off, and tosses the butter.
fn cook(fx: &mut Fx, s: &Strike) {
    let out = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(-0.4, 0.0)));
    let x1 = (0.9 + 1.05 * out) * out.min(1.0);
    let mouth = polar(s.me, s.way, x1);
    let clicks = [-3.75, -3.25]
        .map(|b| fade(s.since(b), 0.14))
        .into_iter()
        .fold(0.0, f64::max);
    if out > 0.05 {
        let mut t = Tool::new(Place::along(up(s.me, MID + 0.5), s.way));
        t.bell(0.35, x1, 0.26, 1.12 * out, 0.8, COPPER);
        t.bar(x1 - 0.92, -0.55 * out, x1 - 0.78, 0.55 * out, COPPER_HI).metal();
        fx.tool(t);
        let lit = pop(s.on(-3.0, -2.7));
        if lit > 0.05 {
            let mut t = Tool::new(Place::facing(
                up(off(mouth, s.way, 0.05, 0.0), MID + 0.6),
                s.way + PI / 2.0,
            ));
            lick(&mut t, (0.0, 0.0), 1.5 * lit * out.min(1.0), lean(s.seed, s.t), &GAS);
            fx.tool(t);
        }
    }
    for (i, b) in [-3.75, -3.25].into_iter().enumerate() {
        fx.star(
            up(off(mouth, s.way, 0.4, 0.0), MID + 0.8),
            0.75,
            FIRE[2],
            s.since(b),
            s.seed + i as u64,
        );
    }
    let duck = eo(s.on(-0.6, -0.1)) * (1.0 - pop(s.on(0.9, 1.3)));
    let toss = bump(s.on(0.9, 1.4));
    fx.pose(
        s.who,
        Pose {
            size: 1.0 - 0.16 * duck + 0.05 * clicks,
            lift: 1.3 * toss,
            off: polar((0.0, 0.0), s.way, -0.12 * clicks - 0.25 * duck),
            ..Pose::REST
        },
    );
}

/// The staff lines burn with little blue flames, lit from the shooter outward: turned up, then down again, and quiet.
fn hob(fx: &mut Fx, s: &Strike) {
    let runs = eio(s.on(-3.0, -1.4));
    if runs <= 0.0 || s.b > 0.6 {
        return;
    }
    let u = unit(s);
    let ([x0, x1], tops, gap) = STAVES;
    let (x0, x1) = (x0 / u, x1 / u);
    let edge = far_edge(s);
    let from = s.me.0;
    let to = lerp(from, edge, runs);
    let (lo, hi) = (from.min(to).max(x0), from.max(to).min(x1));
    if hi - lo < 0.3 {
        return;
    }
    // (it burns up as it is lit, sinks as the gas gathers, and is gone where the wall has passed)
    let left = 1.0 - ei(seg(s.b, 0.1, 0.6));
    let high = left * (0.62 - 0.30 * s.on(-1.0, -0.5)) * (1.0 + 0.25 * bump(s.on(-1.6, -1.0)));
    let new = drawing(s.t);
    const EVERY: f64 = 0.55;
    for (n, top) in tops.into_iter().enumerate() {
        for line in 0..5u64 {
            let y = (top + gap * line as f64) / u;
            if !(-1.0..s.page.1 + 1.0).contains(&y) {
                continue;
            }
            let id = n as u64 * 5 + line;
            let mut t = Tool::new(Place::page(LOW));
            for (k, col) in [(1.0, GAS[0]), (0.6, GAS[1]), (0.28, GAS[2])] {
                let first = (lo / EVERY).ceil() as u64;
                let last = (hi / EVERY).floor() as u64;
                let foot = 0.07 * k * left;
                let mut pts = vec![(hi, y + foot), (lo, y + foot)];
                for i in first..=last {
                    let x = i as f64 * EVERY + 0.12 * rnd2(id, i);
                    let near = seg((to - x).abs(), 0.0, 1.5);
                    let h = k * high * near * (0.65 + 0.55 * rnd(s.seed + new + id, i));
                    pts.push((x - 0.2 * k, y - 0.7 * foot));
                    pts.push((x + 0.1 * rnd2(new + id, i), y - h));
                    pts.push((x + 0.2 * k, y - 0.7 * foot));
                }
                t.slab(&pts, col).flat();
            }
            fx.tool(t);
        }
    }
    fx.lit(up((0.5 * (lo + hi), s.to.1), 2.4), GAS[1], 0.9 * runs * left, 6.0);
}

/// The wall of fire: it stands up in the middle of the page and rolls over the enemy's half and off its edge, meeting
/// each ball on that ball's own hit.
fn wall(fx: &mut Fx, s: &Strike) {
    if s.b > 3.2 {
        return;
    }
    let (dir, start) = (s.dir(), hearth(s));
    let new = drawing(s.t);
    // (seen from where it starts, in its own way)
    let on = |x: f64| (x - start) * dir;
    let end = on(far_edge(s)) + 1.6;
    const ROW: f64 = 1.25;
    let rows = (s.page.1 / ROW).ceil() as i64 + 1;
    let front = |y: f64| on(s.front(y, ROLLS));
    // (before it rolls it stands there all along the middle of the page)
    let stands = eo(s.on(-0.7, -0.2));
    if stands <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(LOW));
    for (j, col) in FIRE.iter().enumerate() {
        let (behind, before) = ([0.0, 0.7, 1.45, 2.55][j], [0.0, 0.75, 1.5, 2.75][j]);
        let k = [1.0, 0.85, 0.7, 0.55][j];
        let mut ahead: Vec<P> = Vec::new();
        let mut back: Vec<P> = Vec::new();
        for i in -1..=rows {
            let id = (i + 5) as u64;
            let y = (i as f64 + 0.25 * rnd2(s.seed, 600 + id)) * ROW;
            // the fire of this row, from its back to its front: what lies inside it keeps inside it
            let root = 0.9 * rnd2(s.seed + new / 2, 690 + id);
            let tip = front(y).min(end).max(root);
            let tail = (front(y) - DEEP * (0.75 + 0.35 * rnd(s.seed, 620 + id))).clamp(root - 1.8 * stands, end);
            let wide = ((tip - tail) / (0.75 * DEEP)).min(1.0);
            let (f, b) = (tip - before * wide, tail + behind * wide);
            let grown = seg(tip - tail, 0.2, 2.2);
            let long = k * (0.7 + 1.5 * rnd(s.seed, 640 + id)) * (0.75 + 0.5 * rnd(s.seed + new, 660 + id)) * grown;
            let lick = k * (0.5 + 1.1 * rnd(s.seed + new, 680 + id)) * grown;
            let at = |x: f64, y: f64| (start + dir * x, y);
            ahead.push(at(f, y - 0.5 * ROW));
            ahead.push(at(f + 0.72 * long, y - 0.22 * ROW));
            ahead.push(at(f + long, y - 0.16 * ROW));
            ahead.push(at(f + 0.5 * long, y + 0.2 * ROW));
            back.push(at(b, y - 0.5 * ROW));
            back.push(at(b - lick, y - 0.1 * ROW));
            back.push(at(b - 0.1 * lick, y + 0.25 * ROW));
        }
        back.reverse();
        ahead.extend(back);
        t.slab(&ahead, *col).flat();
    }
    fx.tool(t);
    for i in 0..3 {
        let y = s.page.1 * (0.2 + 0.3 * f64::from(i));
        let f = front(y);
        let k = 1.5 * stands * seg(f, -1.0, 4.0) * (1.0 - seg(f, end - 4.0, end));
        fx.lit(up((start + dir * (f - 1.5), y), 2.6), ORANGE, k, 5.0);
    }
    for i in 0..9u64 {
        let y = s.page.1 * rnd(s.seed, 700 + i);
        let u = (s.t * 1.1 + rnd(s.seed, 710 + i)).fract();
        let x = front(y) - DEEP * (0.7 + 0.5 * rnd(s.seed, 720 + i));
        if x > 0.0 && x < end {
            smoke(
                fx,
                up((start + dir * x, y - 1.6 * u), 1.0),
                0.95,
                REEK,
                u,
                s.seed + 30 + i,
            );
        }
    }
}

/// Where the butter lands: on the toast near those it hit, as far from every ball as there is room for.
fn pat(s: &Strike) -> P {
    let n = s.blows.len().max(1) as f64;
    let mid = if s.blows.is_empty() {
        s.to
    } else {
        (
            s.blows.iter().map(|b| b.at.0).sum::<f64>() / n,
            s.blows.iter().map(|b| b.at.1).sum::<f64>() / n,
        )
    };
    let mut best = (f64::MIN, mid);
    for i in 0..60u64 {
        let p = polar(mid, i as f64 * 2.4, 0.35 * (i as f64).sqrt() * 1.6);
        let on = (p.0 - hearth(s)) * s.dir();
        if on < 2.0 || (far_edge(s) - p.0) * s.dir() < 1.6 || !(2.0..s.page.1 - 2.0).contains(&p.1) {
            continue;
        }
        let room = (s.foes.iter().chain(&s.mates))
            .map(|b| dist(b.at, p))
            .fold(3.4, f64::min);
        let score = room - 0.12 * dist(p, mid);
        if score > best.0 {
            best = (score, p);
        }
    }
    best.1
}

/// The pat of butter, its middle at `at`, turned by `roll`, drawn `k` as big and `tall` as high.
fn butter(fx: &mut Fx, at: P3, roll: f64, k: f64, tall: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * tall));
    let block = |x: f64, y: f64, g: f64| {
        smooth(
            &[
                (x - 0.95 + g, y - 0.62 + g),
                (x + 0.95 - g, y - 0.62 + g),
                (x + 1.0 - g, y),
                (x + 0.95 - g, y + 0.72 - g),
                (x, y + 0.78 - g),
                (x - 0.95 + g, y + 0.72 - g),
                (x - 1.0 + g, y),
                (x - 0.95 + g, y - 0.62 + g),
            ],
            2,
        )
    };
    t.slab(&block(0.0, -0.26, 0.0), BUTTER_LO).flat();
    t.slab(&block(0.0, 0.06, 0.03), BUTTER).flat();
    t.slab(&block(-0.12, 0.2, 0.42), hex(0xfff3a8)).flat();
    fx.tool(t);
}

/// What FLASHOVER leaves: the enemy's half of the page is toast, the staff lines still glowing for a while like the wires
/// of a toaster, and the butter melts on it.
fn toast(fx: &mut Fx, s: &Strike) {
    let (dir, start) = (s.dir(), hearth(s));
    let end = (far_edge(s) - start) * dir;
    let on = |y: f64| (s.front(y, ROLLS) - start) * dir - 0.55 * DEEP;
    let row = 0.7;
    let rows = (s.page.1 / row).ceil() as i64;
    for (k, (g, col, a)) in [
        (0.0, hex(0xecca92), 0.8),
        (0.55, TOAST, 0.62),
        (1.6, hex(0xd9a766), 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        let edge = |x: f64, wild: f64, i: i64| x + g + wild * rnd(s.seed + k as u64, 900 + (i + 2) as u64);
        let mut pts: Vec<P> = Vec::new();
        for i in -1..=rows {
            pts.push((start + dir * edge(-0.5, 0.9, i), i as f64 * row));
        }
        for i in (-1..=rows).rev() {
            let y = i as f64 * row;
            pts.push((start + dir * on(y).clamp(edge(-0.5, 0.9, i), end + 0.5), y));
        }
        fx.stain().poly(&pts, col, a);
    }
    // the crust along the page's own edges
    let done = s.on(1.2, 2.4);
    if done > 0.0 {
        let (h, far) = (s.page.1, start + dir * end);
        let mut pen = fx.stain();
        for (w, a) in [(0.75, 0.35), (0.35, 0.5)] {
            pen.line((start + dir, 0.0), (far, 0.0), 2.0 * w, CRUST, a * done)
                .line((start + dir, h), (far, h), 2.0 * w, CRUST, a * done)
                .line((far, 0.0), (far, h), 2.0 * w, CRUST, a * done);
        }
        for i in 0..46u64 {
            let p = (
                start + dir * (1.0 + (end - 1.6) * rnd(s.seed, 1000 + i)),
                h * rnd(s.seed, 1100 + i),
            );
            pen.disc(p, 0.06 + 0.10 * rnd(s.seed, 1200 + i), CRUST, 0.5 * done);
        }
    }
    // the wires
    let glows = 1.0 - s.on(1.6, 3.4);
    if glows > 0.0 {
        let u = unit(s);
        let ([x0, x1], tops, gap) = STAVES;
        for top in tops {
            for line in 0..5 {
                let y = (top + gap * f64::from(line)) / u;
                let to = start + dir * on(y).min(end);
                let (lo, hi) = (start.min(to).max(x0 / u), start.max(to).min(x1 / u));
                if (to - start) * dir > 0.4 && hi - lo > 0.2 {
                    fx.light()
                        .line((lo, y), (hi, y), 0.1, mix(FIRE[0], FIRE[2], glows), glows);
                }
            }
        }
    }
    let age = s.since(LANDS);
    let on = toasted(s);
    if age > 0.0 {
        // under each ball it runs off, or round the pat on the page
        let melts = seg(age, 0.0, 14.0);
        for (i, b) in on.iter().enumerate() {
            let r = 1.5 + 0.7 * eo(seg(age, 0.4, 2.4)) + 0.4 * melts;
            fx.soak(
                b.at,
                r,
                hex(0xf7cf5a),
                0.75 * seg(age, 0.3, 0.8),
                s.seed + 77 + i as u64,
            );
        }
        if !on.is_empty() {
            return;
        }
        let c = pat(s);
        fx.soak(
            c,
            1.35 + 1.0 * eo(age / 3.0) + 0.6 * melts,
            hex(0xf7cf5a),
            0.75,
            s.seed + 77,
        );
        if s.b >= 4.0 {
            let mut pen = fx.paper();
            let k = 1.0 - 0.25 * melts;
            let shape = |g: f64, x: f64, y: f64| -> Vec<P> {
                [
                    (-0.95, -0.72),
                    (0.0, -0.8),
                    (0.95, -0.72),
                    (1.0, 0.0),
                    (0.95, 0.62),
                    (0.0, 0.68),
                    (-0.95, 0.62),
                    (-1.0, 0.0),
                ]
                .map(|p| off((c.0 + x, c.1 + y), -0.2, k * p.0 * (1.0 + g), k * p.1 * (1.0 + 1.3 * g)))
                .to_vec()
            };
            pen.poly(&shape(0.07, 0.0, 0.26), INK, 0.9)
                .poly(&shape(0.07, 0.0, -0.06), INK, 0.9)
                .poly(&shape(0.0, 0.0, 0.26), BUTTER_LO, 1.0)
                .poly(&shape(-0.03, 0.0, -0.06), BUTTER, 1.0)
                .poly(&shape(-0.45, -0.12, -0.2), hex(0xfff3a8), 1.0);
        }
    }
}
