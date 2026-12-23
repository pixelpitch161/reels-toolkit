//! HORN's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Flamethrower (straight, area): bursts into flame.
//! - LV2, STOPPED HORN (shield): a copper hand plugs the bell.
//! - LV3, HORN RIP (2 shots): two flame bursts, on the one and on two.
//! - LOW, FLASHOVER (wave): the flame rolls across the whole enemy side.
//!
//! What is drawn, all of it in its Boxing fire (four flat colours, twelve drawings a second): a flamethrower that will not
//! light (click, click, cough; a match; a chilli pepper) and then does, and whom it hits stands there black with soot, a
//! little flame on its head; an oven mitt pulled over the bell and blown up like a balloon until it goes off as a rocket,
//! while every ball of its side sits in a mitt of its own; two burning rips through the paper, into which the enemy falls
//! on the one and is spat out again on two; and the staff lines as the rings of a gas hob, then a wall of fire: what is
//! left of the enemy's half is toast, and it tosses a pat of butter on it.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SCRAP, SILVER, Shot, Show, Strike, Tool, WHITE, Wear,
    Worn, hex, jolt, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(flamethrower).hit(BURNT),
    lv2: Act::new(stopped_horn).marks(branded).hit(BURNT),
    lv3: Act::new(horn_rip).marks(rips).hit(BURNT),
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
/// The desk under a rip.
const DESK: Col = hex(0x22130f);
const DESK_HI: Col = hex(0x4a2c1e);
/// The torn edge of the page.
const LIP: Col = hex(0xfff6e0);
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
        for (j, col) in FIRE.iter().enumerate() {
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
            tool.taper(&[q, p], 0.05, r, FIRE[0])
                .flat()
                .taper(&[q, p], 0.02, 0.6 * r, FIRE[1])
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
    let spark = [Spark::Lighter, Spark::Match, Spark::Chilli][(s.seed % 3) as usize];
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
    // the jet: across the page within a beat, then cut off at the bell, its tail running after it
    let out = s.on(begins, 0.0);
    if out > 0.0 && s.b < ends + 1.5 {
        let long = far - near;
        let cut = ei(s.on(ends, ends + 0.9));
        let jet = Jet {
            p: polar(s.me, way, near),
            way,
            from: long * cut,
            to: long * lerp(0.26, 1.0, lerp(out, out * out, 0.7)) + if s.age >= 0.0 { 0.7 } else { 0.0 },
            long,
            wide: (0.42, 1.05),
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
            if u > 0.0 && dist(at, c) > 2.4 {
                smoke(fx, up((at.0, at.1 - 1.3 * u), MID + 0.2), 0.62, REEK, u, s.seed + i);
            }
        }
    } else if s.b >= ends {
        lane(fx, s, polar(s.me, way, near), way, far - near);
    }
    if shot.age >= 0.0 {
        let k = if shot.on == On::Ball { 1.0 } else { 0.72 };
        engulf(fx, s, c, 1.3 * s.reach.max(1.9) * k, shot);
    }
    for b in s.blows.iter().filter(|b| b.slot > 0) {
        catches(fx, s, c, b);
    }
    for b in s.blows.iter().filter(|b| b.landed()) {
        sooty(fx, s, b);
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

/// The fire that opens round `c` as the jet gets there, `r` out: it stands while the jet feeds it, then burns down and
/// goes up in smoke.
fn engulf(fx: &mut Fx, s: &Strike, c: P, r: f64, shot: &Shot) {
    let grown = 0.72 + 0.28 * pop(seg(s.now - s.age + shot.age, 0.0, 0.12));
    let left = 1.0 - eio(s.on(1.0, 2.1));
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
/// head like a candle's; on the third beat it shakes itself, and the soot is off.
fn sooty(fx: &mut Fx, s: &Strike, b: &Blow) {
    if b.shielded || is_gone(s, b.ball) {
        return;
    }
    let shake = s.since(3.0);
    let on = seg(b.age, 0.05, 0.3) * (1.0 - seg(shake, 0.05, 0.25));
    let sway = 0.17 * ring(shake, 9.0, 0.4);
    let at = jolt(b, 1.0).off;
    let c = (b.at.0 + at.0 + sway, b.at.1 + at.1);
    if on > 0.0 {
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
    let burns = pop(seg(b.age, 0.35, 0.6)) * (1.0 - s.on(2.7, 3.0));
    if burns > 0.05 {
        let mut t = Tool::new(Place::facing(up((c.0, c.1 - 0.92), MID + 0.6), 0.0));
        lick(&mut t, (0.0, 0.0), 1.15 * burns, lean(s.seed + 5, s.t), &FIRE[..3]);
        fx.tool(t);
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
        }
        .draw(fx, MID + 0.1, s.seed, s.t);
        fx.streaks(up(off(at, way, 0.6, 0.0), MID), way, 4.6, 1.7, WHITE, 0.9);
        fx.tool(mitt(Place::facing(up(at, MID + 0.6), way + PI / 2.0 + wobble), k, true));
        fx.pool(at, 3.2, ORANGE, 0.7);
        fx.lit(up(at, 2.2), ORANGE, 1.1, 3.2);
        return;
    }
    let c = off(touch, way, 0.95, 0.0);
    engulf(fx, s, c, 2.7, shot);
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
        t.slab(&jag((0.1, 0.35), 0.44 * burns, s.seed + 1), DESK_HI).flat();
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
    for b in s.blows.iter().filter(|b| b.landed()) {
        sooty(fx, s, b);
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

// ---- HORN RIP: the page rips, the enemy falls through it and is spat out again

/// How long a rip takes from the shooter to where it goes, beats, and how far beside the first the second begins.
const RUNS: f64 = 0.8;
const BESIDE: f64 = 2.1;

/// A rip through the paper: its zigzag from where the horn burnt its hole to what it strikes, and how far it has run.
struct Rip {
    line: Vec<P>,
    /// How far through its way its tip is, 0 to 1, and when that was full, seconds ago.
    out: f64,
    age: f64,
}

/// Where the horn burns its hole: before the shooter.
fn burnt_at(s: &Strike) -> P {
    polar(s.me, s.way, 2.5)
}

fn rip(s: &Strike, shot: &Shot) -> Rip {
    let (touch, way) = shot.at(1.0);
    let to = off(touch, way, if shot.on == On::Ball { 1.0 } else { 0.3 }, 0.0);
    let from = off(burnt_at(s), s.way, 0.0, if shot.i % 2 == 1 { BESIDE } else { 0.0 });
    let long = dist(from, to);
    let n = (long / 0.85).round().max(2.0) as u64;
    let a = angle(from, to);
    let line = (0..=n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let wild = if i == 0 || i == n {
                0.0
            } else {
                0.2 + 0.36 * rnd(s.seed + shot.i as u64, 400 + i)
            };
            off(from, a, long * u + 0.2 * wild * rnd2(s.seed, 430 + i), side * wild)
        })
        .collect();
    let beats = shot.age / s.beat;
    Rip {
        line,
        out: lerp(seg(beats, -RUNS, 0.0), ei(seg(beats, -RUNS, 0.0)), 0.4),
        age: shot.age,
    }
}

/// The rips as they are now: drawn on the paper, to the end of the match.
fn rips(fx: &mut Fx, s: &Strike) {
    // (the hole it was burnt from)
    let hot = 1.0 - s.on(0.5, 6.0);
    let hole = s.on(-2.2, -1.6);
    if hole > 0.0 {
        tear(
            fx,
            &jag(burnt_at(s), 0.95 * hole, s.seed + 5),
            &|k| jag(burnt_at(s), (0.95 + k) * hole, s.seed + 5),
            hot,
        );
    }
    for shot in &s.shots {
        let r = rip(s, shot);
        if r.out <= 0.02 {
            continue;
        }
        let edges = |k: f64| -> Vec<P> { sides(&r, k) };
        tear(fx, &edges(0.0), &edges, 1.0 - seg(r.age, 0.6, 3.5));
    }
}

/// Both sides of a rip, `k` wider than its hole on each: open where it began, narrow at its tip.
fn sides(r: &Rip, k: f64) -> Vec<P> {
    let n = r.line.len() - 1;
    let far = r.out * n as f64;
    let whole = far.floor() as usize;
    let mut mid: Vec<(P, f64)> = (0..=whole.min(n)).map(|i| (r.line[i], i as f64)).collect();
    if whole < n && far > whole as f64 + 0.05 {
        let (p, q) = (r.line[whole], r.line[whole + 1]);
        let u = far - whole as f64;
        mid.push(((lerp(p.0, q.0, u), lerp(p.1, q.1, u)), far));
    }
    let wide = |i: f64| {
        let open = seg(far - i, 0.0, 2.6);
        let began = 0.5 + 0.5 * seg(i, 0.0, 2.0);
        (0.58 * eo(open) * began, k * (0.35 + 0.65 * open.sqrt()))
    };
    let way = angle(r.line[0], r.line[n]);
    let edge = |up: f64| {
        mid.iter().map(move |&(p, i)| {
            let (w, more) = wide(i);
            let wild = 0.82 + 0.36 * rnd((up > 0.0) as u64 + 3, i as u64);
            off(p, way, 0.0, up * (w * wild + more))
        })
    };
    let mut pts: Vec<P> = edge(1.0).collect();
    if let Some(&(p, _)) = mid.last() {
        pts.push(off(p, way, 0.3 + 1.2 * k, 0.0));
    }
    pts.extend(edge(-1.0).collect::<Vec<_>>().into_iter().rev());
    pts
}

/// A burning hole in the page: `hole` the desk's own shape, `wider(k)` the same `k` balls wider all round: its torn lip
/// stands up pale, charred inside, a line of ember along it as long as it is `hot`.
fn tear(fx: &mut Fx, hole: &[P], wider: &dyn Fn(f64) -> Vec<P>, hot: f64) {
    let mut pen = fx.paper();
    let ember = mix(hex(0x4a2015), mix(ORANGE, FIRE[2], 0.25), hot);
    pen.poly(&wider(0.46), hex(0x6b4a34), 0.4)
        .poly(&wider(0.36), INK, 0.85)
        .poly(&wider(0.31), LIP, 1.0)
        .poly(&wider(0.19), hex(0x2c1710), 1.0)
        .poly(&wider(0.09), ember, 1.0)
        .poly(hole, DESK, 1.0);
    let grain: Vec<P> = wider(-0.16);
    pen.poly(&grain, DESK_HI, 0.75);
}

fn horn_rip(fx: &mut Fx, s: &Strike) {
    if s.age < 0.0 {
        browned(fx, s);
        rips(fx, s);
    }
    torch(fx, s);
    let last = s.shots.len().saturating_sub(1);
    for shot in &s.shots {
        let r = rip(s, shot);
        if r.out <= 0.0 {
            continue;
        }
        let seed = s.seed + 50 * shot.i as u64;
        // flames stand along both its edges until it has burnt out
        let left = 1.0 - s.on(2.2 + 0.4 * shot.i as f64, 3.4 + 0.4 * shot.i as f64);
        let n = r.line.len() as u64;
        for i in 0..2 * n {
            let at = 0.5 * i as f64 + 0.3;
            let grown = seg(r.out * n as f64, at, at + 0.8);
            if grown * left > 0.1 && rnd(seed, 40 + i) < 0.72 {
                let p = along_path(&r.line, at / n as f64).0;
                let mut t = Tool::new(Place::facing(up((p.0 + 0.3 * rnd2(seed, 80 + i), p.1 - 0.3), LOW), 0.0));
                let k = 0.45 + 1.25 * rnd(seed, i).powi(2);
                lick(
                    &mut t,
                    (0.0, 0.0),
                    k * pop(grown) * left,
                    1.6 * lean(seed + i, s.t) + 0.2,
                    &FIRE,
                );
                fx.tool(t);
            }
        }
        let (touch, way) = shot.at(1.0);
        let c = off(touch, way, if shot.on == On::Ball { 0.95 } else { 0.0 }, 0.0);
        if shot.age < 0.0 {
            // its head: the flame that cuts, scraps of the page torn up beside it
            let (tip, bends) = along_path(&r.line, r.out);
            let a = turn(way, bends, 0.35);
            Jet {
                p: off(tip, a, -2.6, 0.0),
                way: a,
                from: 0.0,
                to: 3.0,
                long: 2.4,
                wide: (0.16, 0.72),
            }
            .draw(fx, LOW + 0.2, seed, s.t);
            fx.pool(tip, 3.0, ORANGE, 0.8);
            fx.lit(up(tip, 2.2), ORANGE, 1.2, 3.2);
            for i in 0..5u64 {
                let u = (i as f64 + 0.5) / 5.0;
                let since = (r.out - u) * RUNS * s.beat;
                if since > 0.0 {
                    let p = along_path(&r.line, u).0;
                    fx.scraps(up(p, 0.6), since, 0.6, 4, 6.5, SCRAP, seed + i);
                }
            }
            continue;
        }
        let k = if shot.on == On::Ball { 1.0 } else { 0.66 };
        let big = if shot.i == last && last > 0 { 4.1 } else { 3.0 };
        let burns = 1.0 - eio(seg(shot.age, 0.75 * s.beat, 1.35 * s.beat));
        let grown = 0.72 + 0.28 * pop(seg(shot.age, 0.0, 0.1));
        blaze(fx, up(c, LOW), k * big * grown * burns, &FIRE, seed + 11, s.t);
        fx.lit(up(c, 2.4), ORANGE, 1.6 * burns, big);
        fx.embers(up(c, 1.8), None, shot.age, 0.9, 14, 8.0, ORANGE, seed + 6);
        for i in 0..6u64 {
            let u = seg(
                shot.age,
                (0.7 + 0.1 * i as f64) * s.beat,
                (2.1 + 0.15 * i as f64) * s.beat,
            );
            let p = polar(c, i as f64 * TAU / 6.0 + rnd(seed, 60 + i), 1.3);
            if u > 0.0 && shot.i == last {
                smoke(fx, up((p.0, p.1 - 1.4 * eo(u)), 0.9), 0.8, REEK, u, seed + 20 + i);
            }
        }
    }
    for b in s
        .blows
        .iter()
        .filter(|b| b.landed() && !b.shielded && !is_gone(s, b.ball))
    {
        let again = s.blows.iter().any(|o| o.ball == b.ball && o.i > b.i);
        if again {
            // it falls through the page: small and low in the hole, the torn lip before it
            let next = (s.blows.iter())
                .find(|o| o.ball == b.ball && o.i > b.i)
                .map_or(1.0, |o| -o.age);
            let down = eio(seg(b.age, 0.04, 0.26)) * seg(next, 0.0, 0.03);
            if down > 0.0 {
                fx.pose(
                    b.ball,
                    Pose {
                        size: 1.0 - 0.36 * down,
                        roll: 25.0 * down * sin(9.0 * s.t),
                        ..Pose::REST
                    },
                );
                pit(fx, b.at, pop(seg(b.age, 0.0, 0.16)), s.seed + 7 * b.ball as u64);
            }
        } else {
            // spat out: high up over the page, head over heels, and down again with a bump
            let u = seg(b.age, 0.05, 0.05 + 1.5 * s.beat);
            if b.of > 1 && u < 1.0 {
                fx.pose(
                    b.ball,
                    Pose {
                        lift: 5.5 * bump(u),
                        roll: 720.0 * eo(u),
                        ..Pose::REST
                    },
                );
            }
            thud(fx, b.at, 2.4, b.age - 0.05 - 1.5 * s.beat, s.seed + 70);
            if u >= 1.0 || b.of == 1 {
                sooty(fx, s, b);
            }
        }
    }
}

/// The hole a ball has fallen into, as open as `k`: torn like the rip that made it, its near edge up before the ball.
fn pit(fx: &mut Fx, c: P, k: f64, seed: u64) {
    const N: u64 = 18;
    // (`r` out at angle `i`, torn in and out by turns, `more` balls wider than the hole itself)
    let at = |i: u64, more: f64| {
        let i = i % N;
        let wild = if i.is_multiple_of(2) { 1.32 } else { 1.72 };
        polar(
            c,
            i as f64 * TAU / N as f64 + 0.1 * rnd2(seed, i),
            k * (wild + 0.26 * rnd2(seed, 30 + i) + more),
        )
    };
    let shape = |more: f64| -> Vec<P> { (0..N).map(|i| at(i, more)).collect() };
    let mut t = Tool::new(Place::page(LOW + 0.1));
    t.slab(&shape(0.24), LIP).slab(&shape(0.10), hex(0x2c1710)).flat();
    t.slab(&shape(0.02), ORANGE)
        .flat()
        .slab(&shape(-0.07), hex(0x140a08))
        .flat();
    fx.tool(t);
    // (its near edge: from the hole's front up over the ball's lower third)
    let front = 1..=(N / 2 - 1);
    let low = |up: f64| {
        front.clone().map(move |i| {
            let wild = if i % 2 == 0 { 0.0 } else { 0.24 };
            polar(c, i as f64 * TAU / N as f64, k * (0.52 + wild + up))
        })
    };
    let mut t = Tool::new(Place::page(MID + 0.2));
    let mut lip: Vec<P> = low(0.0).collect();
    lip.extend(front.clone().rev().map(|i| at(i, 0.12)));
    t.slab(&lip, LIP);
    let mut burnt: Vec<P> = low(0.0).collect();
    burnt.extend(low(0.16).collect::<Vec<_>>().into_iter().rev());
    t.slab(&burnt, mix(hex(0x2c1710), ORANGE, 0.5)).flat();
    if k > 0.5 {
        fx.tool(t);
    }
}

/// The wind-up on the page: the paper before the bell goes brown, then black, beat by beat, until there is a hole in it.
fn browned(fx: &mut Fx, s: &Strike) {
    let c = burnt_at(s);
    let steps = [
        (-3.5, 1.5, hex(0xe6bf83)),
        (-3.0, 1.25, hex(0xb5793f)),
        (-2.5, 1.0, hex(0x4a2a1a)),
    ];
    for (i, (b, r, col)) in steps.into_iter().enumerate() {
        let on = eo(s.on(b, b + 0.35));
        if on > 0.0 {
            fx.stain().poly(&jag(c, 1.25 * r * on, s.seed + i as u64), col, 0.9);
        }
        let u = s.on(b, b + 1.5);
        if u > 0.0 {
            smoke(
                fx,
                up((c.0 + 0.4 * rnd2(s.seed, i as u64), c.1 - 0.4 - 1.8 * u), MID + 0.4),
                0.5 + 0.2 * i as f64,
                REEK,
                u,
                s.seed + i as u64,
            );
        }
    }
}

/// The shooter as a welder's torch: its bell held down on the page, revving like an engine before it lets the rip go.
fn torch(fx: &mut Fx, s: &Strike) {
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(2.0, 2.8)));
    let revs = [-2.0, -1.5, -1.0]
        .map(|b| fade(s.since(b), 0.34))
        .into_iter()
        .fold(0.0, f64::max);
    let kicks = (s.shots.iter())
        .map(|shot| fade(shot.age + RUNS * s.beat, 0.35))
        .fold(0.0, f64::max);
    let burning = s.on(-3.7, -3.4) * (1.0 - s.on(0.6, 1.2));
    let x1 = (0.9 + 0.85 * out - 0.3 * kicks) * out.min(1.0);
    let mouth = polar(s.me, s.way, x1);
    if out > 0.05 {
        let shiver = 0.05 * revs.max(kicks) * sin(s.t * 80.0);
        let mut t = Tool::new(Place::along(up(off(s.me, s.way, 0.0, shiver), MID + 0.5), s.way));
        let hot = 0.3 + 0.6 * revs.max(kicks);
        t.bell(0.35, x1, 0.26, 1.05 * out, 0.8, mix(COPPER, GLOWS, hot * burning));
        t.bar(
            x1 - 0.8,
            -0.5 * out,
            x1 - 0.66,
            0.5 * out,
            mix(COPPER_HI, GLOWS, hot * burning),
        )
        .metal();
        fx.tool(t);
    }
    if burning > 0.05 {
        // a short sharp flame on the paper: blue, then its own colours as it revs
        let mut t = Tool::new(Place::facing(
            up(off(mouth, s.way, 0.1, 0.0), MID + 0.4),
            s.way + PI / 2.0,
        ));
        let k = burning * (0.95 + 0.9 * revs + 0.7 * kicks);
        let cols: &[Col] = if s.b < -2.0 { &GAS } else { &FIRE };
        lick(&mut t, (0.0, 0.1), k, 0.5 * lean(s.seed + 3, s.t), cols);
        fx.tool(t);
        fx.lit(
            up(burnt_at(s), 2.0),
            if s.b < -2.0 { GAS[1] } else { ORANGE },
            0.8 * burning * (0.5 + revs),
            2.6,
        );
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.36 * kicks - 0.12 * revs),
            squash: -0.16 * kicks + 0.07 * revs,
            size: 1.0 + 0.07 * revs,
            way: s.way,
            glow: 0.7 * revs.max(kicks),
            ..Pose::REST
        },
    );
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
    for b in s.blows.iter().filter(|b| b.landed()) {
        sooty(fx, s, b);
    }
    // and it tosses a pat of butter on it
    let (from, lands) = (1.5, 2.5);
    let u = s.on(from, lands);
    if u > 0.0 && u < 1.0 {
        let to = pat(s);
        let p = (lerp(s.me.0, to.0, u), lerp(s.me.1, to.1, u));
        let h = MID + 0.6 + 5.0 * bump(u) - 1.6 * u * u;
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
        butter(fx, up(pat(s), 0.3), -0.2, 1.0 + 0.12 * squash, 1.0 - squash);
        let c = pat(s);
        for i in 0..7u64 {
            let u = seg(age, 0.0, 0.42);
            let p = polar(c, i as f64 * TAU / 7.0, 1.1 + 0.9 * eo(u));
            if u > 0.0 && u < 1.0 {
                let mut t = Tool::new(Place::facing(up(p, 0.5 + 1.6 * bump(u)), 0.0));
                t.dot((0.0, 0.0), 0.17 * (1.0 - 0.6 * u), BUTTER);
                fx.tool(t);
            }
        }
    }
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
    let toss = bump(s.on(1.35, 1.9));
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
    let age = s.since(2.5);
    if age > 0.0 {
        let c = pat(s);
        let melts = seg(age, 0.0, 14.0);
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
