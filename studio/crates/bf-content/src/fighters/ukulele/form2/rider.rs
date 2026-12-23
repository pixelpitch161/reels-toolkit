//! The Ukulele's body: a koa longboard with a pink nose, two bare feet on it, a leash; how it stands on a wave, paddles to the
//! next one, and falls off ([`Stance`]). The ball itself is the ring's; it rides on the deck, [`Stance::legs`] above it.

use bf_core::dmath::{self, PI, TAU};

use super::ink::{
    CREAM, Fit, INK, KOA, KOA_D, KOA_L, Mask, P2, PINK, PLUM, Pen, RIM, WHITE, lerp, lerp_p, rnd, spring, sprite, ss,
};
use super::scene::{Scene, norm, on_screen, sub};
use super::story::{Story, last};
use super::water::{FOAM, FOAM_D};

/// Half the board's length and half its width, in pixels.
pub(super) const LONG: f64 = 42.0;
const WIDE: f64 = 8.5;
/// From the deck to the middle of a ball that sits on it.
pub(super) const SEAT: f64 = 25.0;

/// How it is on its board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stance {
    /// Where the nose points (degrees, 0 right, 90 down), nose up, leaning into the wave (degrees).
    pub(super) nose: f64,
    pub(super) pitch: f64,
    pub(super) roll: f64,
    /// Pixels of leg between the deck and the ball.
    pub(super) legs: f64,
    /// It lies on the deck and paddles with its feet (0..1).
    pub(super) kick: f64,
    /// What is left of the board (1: all of it), and whether it has one at all.
    pub(super) left: f64,
    /// Toes over the nose (0..1); the ball leans (radians).
    pub(super) toes: f64,
    pub(super) lean: f64,
}

impl Stance {
    pub(super) const STAND: Stance = Stance {
        nose: 0.0,
        pitch: 0.0,
        roll: 0.0,
        legs: 9.0,
        kick: 0.0,
        left: 1.0,
        toes: 0.0,
        lean: 0.0,
    };

    /// From one to another; the nose goes the shorter way round.
    pub(super) fn between(a: &Stance, b: &Stance, u: f64) -> Stance {
        let f = |g: fn(&Stance) -> f64| lerp(g(a), g(b), u);
        let turn = (b.nose - a.nose + 180.0).rem_euclid(360.0) - 180.0;
        Stance {
            nose: a.nose + turn * u,
            pitch: f(|s| s.pitch),
            roll: f(|s| s.roll),
            legs: f(|s| s.legs),
            kick: f(|s| s.kick),
            left: f(|s| s.left),
            toes: f(|s| s.toes),
            lean: f(|s| s.lean),
        }
    }
}

/// How it paddles at `t`: flat on the board, the nose where it is going.
pub(super) fn paddles(s: &Scene<'_>, t: f64) -> Stance {
    let (a, b) = (s.was(s.k, t - 0.12), s.was(s.k, t + 0.12));
    let (x, y) = on_screen(sub(b, a));
    let nose = if norm(sub(b, a)) > 0.03 {
        dmath::atan2(0.86 * y, x) * 180.0 / PI
    } else {
        // it waits, its nose up the picture, where the waves come from
        let foe = on_screen(sub(s.was(1 - s.k, t), b));
        if foe.0 > 0.0 { -60.0 } else { -120.0 }
    };
    Stance {
        nose,
        pitch: 8.0,
        legs: -3.0,
        kick: 1.0,
        lean: 0.0,
        ..Stance::STAND
    }
}

/// How it stands at `t` in the fight, whatever it rides.
pub(super) fn stance(s: &Scene<'_>, t: f64) -> Stance {
    let st: &Story = s.st;
    let beat = s.beat;
    if let Some(e) = &s.end {
        return e.stance(s);
    }
    // the special it is in
    let pose = st.pose(t);
    if let Some(p) = super::palm::stance(s, t).or_else(|| super::lava::stance(s, t)) {
        return p;
    }
    if pose.mode == 6
        && let Some(p) = super::tube::stance(s, t)
    {
        return p;
    }
    let rides = |w: &super::story::Surf, t: f64| {
        let r = w.w.rider(t);
        let toes = if w.n % 12 == 6 {
            // now and then it walks to the nose
            ss(0.2, 0.7, w.w.b(t)) * (1.0 - ss(1.4, 1.7, w.w.b(t)))
        } else {
            0.0
        };
        Stance {
            nose: r.nose,
            pitch: r.pitch,
            roll: r.roll,
            legs: r.legs,
            toes,
            lean: 0.004 * r.roll,
            ..Stance::STAND
        }
    };
    if let Some(w) = st.riding(t) {
        let (a, _) = w.on();
        let now = rides(w, t);
        let u = ss(a, a + 0.32 * beat, t);
        // (three frames from its belly to its feet)
        return if u < 1.0 {
            Stance::between(&paddles(s, a), &now, u)
        } else {
            now
        };
    }
    let now = paddles(s, t);
    match last(&st.surfs, t, |w| w.on().1).filter(|w| !w.empty && w.w.fell.is_none()) {
        Some(w) => {
            let end = w.on().1;
            Stance::between(&rides(w, end), &now, ss(end, end + 0.45 * beat, t))
        }
        None => now,
    }
}

/// A place on the board: `u` along it (1 its nose), `v` across it (1 its right-hand rail), pixels over the deck.
#[derive(Clone, Copy, Debug)]
pub(super) struct Deck {
    c: P2,
    l: P2,
    w: P2,
    up: P2,
}

impl Deck {
    /// The board with its middle at `c`, `z` times its size, `left` of it still there.
    pub(super) fn at(c: P2, st: &Stance, z: f64) -> Deck {
        let (a, p, r) = (st.nose.to_radians(), st.pitch.to_radians(), st.roll.to_radians());
        let long = LONG * z * (0.16 + 0.84 * st.left);
        let (co, si) = (dmath::cos(a), dmath::sin(a));
        let lift = dmath::sin(p) * long * 0.62;
        let tilt = dmath::sin(r) * WIDE * z * 0.8;
        let flat = 0.35 + 0.65 * dmath::cos(r).abs();
        Deck {
            c,
            l: (
                co * long * dmath::cos(p).abs().max(0.35),
                si * long * 0.86 * dmath::cos(p).abs().max(0.35),
            ),
            w: (-si * WIDE * z * flat, co * WIDE * z * 0.86 * flat),
            up: (lift, tilt),
        }
    }

    pub(super) fn p(&self, u: f64, v: f64) -> P2 {
        (
            self.c.0 + self.l.0 * u + self.w.0 * v,
            self.c.1 + self.l.1 * u + self.w.1 * v - self.up.0 * u + self.up.1 * v,
        )
    }

    /// Its outline from `a` to `b` along it, `k` times as wide.
    fn plan(&self, a: f64, b: f64, k: f64) -> Vec<P2> {
        let half = |u: f64| {
            // round at the nose, a little narrower at the tail
            let e = if u > 0.0 { u } else { -u };
            let w = (1.0 - dmath::pow(e, 3.2)).max(0.0).sqrt();
            if u < 0.0 { w * (1.0 + 0.18 * u) } else { w }
        };
        let n = 14;
        let at = |i: i32| a + (b - a) * f64::from(i) / f64::from(n);
        let mut out: Vec<P2> = (0..=n).map(|i| self.p(at(i), k * half(at(i)))).collect();
        out.extend((0..=n).rev().map(|i| self.p(at(i), -k * half(at(i)))));
        out
    }
}

/// The board.
pub(super) fn board(pen: &mut Pen<'_>, d: &Deck, st: &Stance, z: f64) {
    let whole = Mask::poly(&d.plan(-1.0, 1.0, 1.0));
    // its thickness: the dark rail below
    let low: Vec<P2> = d.plan(-1.0, 1.0, 1.0).iter().map(|p| (p.0, p.1 + 3.0 * z)).collect();
    let rail = Mask::poly(&low).or(&whole);
    pen.obj(&rail, RIM, None, (0, 0), 1);
    let burnt = st.left < 0.97;
    pen.put(&whole, KOA);
    pen.put(&Mask::poly(&d.plan(-0.96, 0.96, 0.62)), KOA_L);
    // a darker streak of the wood, and the pale stringer
    pen.put(&Mask::line(&[d.p(-0.8, 0.5), d.p(0.5, 0.42)], 1.2).and(&whole), KOA_D);
    pen.put(
        &Mask::line(&[d.p(-0.94, 0.0), d.p(0.94, 0.0)], 1.7 * z).and(&whole),
        CREAM,
    );
    if burnt {
        let ember = |u: f64, v: f64| Mask::ell(d.p(u, v), 3.0 * z, 2.4 * z, 0.0);
        for (u, v) in [
            (0.95, 0.0),
            (0.9, 0.6),
            (0.9, -0.6),
            (-0.95, 0.0),
            (-0.9, 0.6),
            (-0.9, -0.6),
        ] {
            pen.put(&ember(u, v).and(&rail), [36.0, 22.0, 20.0]);
        }
        return;
    }
    pen.put(&Mask::poly(&d.plan(0.66, 1.0, 1.0)), PINK);
    pen.put(
        &Mask::line(&[d.p(0.66, 0.9), d.p(0.66, -0.9)], 1.5 * z).and(&whole),
        WHITE,
    );
    pen.put(&Mask::poly(&d.plan(-0.78, -0.62, 1.0)), PINK);
}

/// Half of the board, broken across: the nose's half, or the tail's.
pub(super) fn half(pen: &mut Pen<'_>, d: &Deck, nose: bool, z: f64) {
    let k = if nose { 1.0 } else { -1.0 };
    // splinters: the one half has what the other has not
    let torn: Vec<P2> = [0.1, -0.08, 0.05, -0.06, 0.09, -0.04]
        .iter()
        .enumerate()
        .map(|(i, &u)| d.p(u, 1.02 - 0.408 * i as f64))
        .collect();
    let far = |v: f64| d.p(1.3 * k, v);
    let mut side = torn.clone();
    side.extend([far(-1.4), far(1.4)]);
    let mine = Mask::poly(&side);
    let whole = Mask::poly(&d.plan(-1.0, 1.0, 1.0)).and(&mine);
    let low: Vec<P2> = d.plan(-1.0, 1.0, 1.0).iter().map(|p| (p.0, p.1 + 3.0 * z)).collect();
    let under: Vec<P2> = side.iter().map(|p| (p.0, p.1 + 3.0 * z)).collect();
    pen.obj(
        &Mask::poly(&low).and(&Mask::poly(&under)).or(&whole),
        RIM,
        None,
        (0, 0),
        1,
    );
    pen.put(&whole, KOA);
    pen.put(&Mask::poly(&d.plan(-0.96, 0.96, 0.62)).and(&whole), KOA_L);
    pen.put(
        &Mask::line(&[d.p(-0.94, 0.0), d.p(0.94, 0.0)], 1.7 * z).and(&whole),
        CREAM,
    );
    if nose {
        pen.put(&Mask::poly(&d.plan(0.66, 1.0, 1.0)), PINK);
        pen.put(
            &Mask::line(&[d.p(0.66, 0.9), d.p(0.66, -0.9)], 1.5 * z).and(&whole),
            WHITE,
        );
    } else {
        pen.put(&Mask::poly(&d.plan(-0.78, -0.62, 1.0)), PINK);
    }
    pen.put(&Mask::line(&torn, 1.6 * z).and(&whole), CREAM);
}

/// Its two feet on the board, and what there is of legs. `c` is the ball's middle.
fn feet(pen: &mut Pen<'_>, d: &Deck, st: &Stance, c: P2, z: f64, t: f64) {
    if st.kick > 0.6 {
        // over the tail, one up, one down, sixteenths
        let one = (t * 9.3).rem_euclid(1.0) < 0.5;
        let at = d.p(-0.95, 0.0);
        let left = d.l.0 > 0.0;
        sprite(if one { "feet_kick_1" } else { "feet_kick_2" })
            .draw(pen, &Fit::at((at.0, at.1 - 3.0 * z)).scaled(0.82 * z).mirrored(left));
        // and what they throw up
        for i in 0..5u64 {
            let g = (t * 5.0 + i as f64 * 0.21).rem_euclid(1.0);
            let far = 6.0 + 15.0 * g;
            let s = (i as f64 - 2.0) * 0.4;
            let back = (-d.l.0 / LONG, -d.l.1 / LONG);
            let q = (
                at.0 + back.0 * far - back.1 * far * s,
                at.1 + back.1 * far + back.0 * far * s - 26.0 * g * (1.0 - g),
            );
            pen.put(
                &Mask::ell(q, 2.4 * (1.0 - 0.6 * g) * z, 2.2 * (1.0 - 0.6 * g) * z, 0.0),
                FOAM,
            );
        }
        return;
    }
    let along = lerp(0.0, 0.92, st.toes);
    let at = d.p(along * 0.9, 0.0);
    // (they turn with the board, but never far from level: one has to see the toes)
    let mut th = dmath::atan2(d.l.1 - d.up.0, d.l.0);
    if th > PI / 2.0 {
        th -= PI;
    } else if th < -PI / 2.0 {
        th += PI;
    }
    // (and level when the board points up or down the picture)
    let th = th.clamp(-0.55, 0.55) * (1.8 * d.l.0.abs() / (d.l.1.abs() + 1.0)).min(1.0);
    let gap = (at.1 - 5.0 * z) - (c.1 + 20.0 * z);
    if gap > 0.0 {
        for x in [-8.0, 8.0] {
            let hip = (c.0 + 0.8 * x * z, c.1 + 18.0 * z);
            let ankle = (
                at.0 + (x - 3.0) * z * dmath::cos(th),
                at.1 - 5.0 * z + x * z * dmath::sin(th),
            );
            let m = Mask::line(&[hip, ankle], 6.0 * z);
            pen.obj(&m, PINK, Some(PLUM), (-1, 0), 1);
        }
    }
    let name = if st.toes > 0.6 { "toes_over_edge" } else { "feet_stand" };
    sprite(name).draw(pen, &Fit::at((at.0, at.1 - 4.0 * z)).scaled(0.92 * z).turned(th));
}

/// Its leash: from the ankle to the board's tail (or wherever the board is).
pub(super) fn leash(pen: &mut Pen<'_>, a: P2, b: P2, slack: f64, t: f64) {
    let pts: Vec<P2> = (0..=10)
        .map(|i| {
            let u = f64::from(i) / 10.0;
            let c = lerp_p(a, b, u);
            let sag = 4.0 * u * (1.0 - u) * slack;
            (c.0 + 0.35 * sag * dmath::sin(9.0 * u + 7.0 * t), c.1 + sag)
        })
        .collect();
    pen.put(&Mask::line(&pts, 3.2), INK);
    pen.put(&Mask::line(&pts, 1.6), PINK);
}

/// The place of the board under a ball whose middle is at `c`.
pub(super) fn deck_under(c: P2, st: &Stance, z: f64) -> Deck {
    let toes = st.toes;
    let d = Deck::at((c.0, c.1 + (SEAT + st.legs) * z), st, z);
    // (with its toes over the nose it stands at the board's end)
    Deck {
        c: (d.c.0 - 0.8 * toes * d.l.0, d.c.1 - 0.8 * toes * (d.l.1 - d.up.0)),
        ..d
    }
}

/// Everything under the ball: the board, the feet.
pub(super) fn draw(s: &Scene<'_>, pen: &mut Pen<'_>, st: &Stance) {
    let (c, z) = (s.me_px(), s.size(s.me));
    let d = deck_under(c, st, z);
    if st.left > 0.0 {
        board(pen, &d, st, z);
    }
    if !super::tube::toes(s, pen, st, c) {
        feet(pen, &d, st, c, z, s.t);
    }
}

/// The leash behind the ball, and the water its board throws up.
pub(super) fn behind(s: &Scene<'_>, pen: &mut Pen<'_>, st: &Stance) {
    let (c, z) = (s.me_px(), s.size(s.me));
    let d = deck_under(c, st, z);
    if st.left > 0.9 {
        leash(
            pen,
            (c.0 - 9.0 * z, c.1 + (SEAT - 5.0) * z),
            d.p(-0.9, 0.0),
            9.0 * z,
            s.t,
        );
    }
    if st.kick < 0.5 {
        spray(s, pen, &d, z);
    }
}

/// Its track: foam where the tail has just been, and a fan of it where the board turns hard.
fn spray(s: &Scene<'_>, pen: &mut Pen<'_>, d: &Deck, z: f64) {
    let Some(w) = s.st.riding(s.t) else { return };
    let turn = |t: f64| {
        let (a, b) = (w.w.rider(t - 0.03).nose, w.w.rider(t + 0.03).nose);
        (b - a) / 0.06
    };
    let tail = d.p(-0.95, 0.0);
    for i in 1..=7 {
        // (where it was then)
        let age = 0.034 * f64::from(i);
        let r = w.w.rider(s.t - age);
        if s.t - age < w.on().0 + 0.05 {
            break;
        }
        let q = s.px(r.p, r.z / super::scene::UP);
        let a = r.nose.to_radians();
        let back = (q.0 - dmath::cos(a) * 34.0 * z, q.1 - dmath::sin(a) * 29.0 * z);
        let k = 1.0 - f64::from(i) / 8.0;
        pen.put(&Mask::ell(back, 5.2 * k * z, 3.6 * k * z, 0.0), FOAM);
    }
    let hard = turn(s.t - 0.03);
    let k = ((hard.abs() - 180.0) / 420.0).clamp(0.0, 1.0);
    if k <= 0.0 || w.w.rider(s.t).z > 1.02 * w.w.kind.tall() {
        return;
    }
    // the fan: out over the rail on the outside of the turn
    let side = -hard.signum();
    let l = norm([d.l.0, d.l.1]).max(1.0);
    let (ux, uy) = (d.l.0 / l, d.l.1 / l);
    let (nx, ny) = (-uy * side, ux * side);
    let frame = (s.t * 15.0).floor() as u64;
    let mut pts = vec![tail];
    for i in 0..=8u64 {
        let v = i as f64 / 8.0;
        let g = -0.35 + 1.5 * v;
        let far = k * z * (44.0 + 20.0 * rnd(i + 5, frame)) * if i % 2 == 0 { 1.0 } else { 0.66 };
        let (co, si) = (dmath::cos(g), dmath::sin(g));
        let dir = (nx * co - ux * si, ny * co - uy * si);
        pts.push((tail.0 + dir.0 * far, tail.1 + dir.1 * far - 0.3 * far));
    }
    let m = Mask::poly(&pts);
    pen.obj(&m, FOAM, Some(FOAM_D), (0, -3), 1);
    for i in 0..9u64 {
        let g = rnd(i, frame) * 1.6 - 0.4;
        let far = k * z * (52.0 + 30.0 * rnd(i + 30, frame));
        let (co, si) = (dmath::cos(g), dmath::sin(g));
        let dir = (nx * co - ux * si, ny * co - uy * si);
        let q = (tail.0 + dir.0 * far, tail.1 + dir.1 * far - 0.35 * far);
        pen.put(
            &Mask::ell(q, 1.9 * z, 1.9 * z, 0.0),
            if i % 3 == 0 { FOAM_D } else { FOAM },
        );
    }
}

// ------------------------------------------------------------------ the wipeout

/// The ball in a wipeout, `b` beats after the hit: pixels off its place (right, up), turned (radians), how wide and tall.
pub(super) fn tumble(b: f64, side: f64) -> (P2, f64, f64, f64) {
    // over the nose, onto its belly, under, and up again with a cap of foam
    let key = |at: [f64; 7]| -> f64 {
        const T: [f64; 7] = [0.0, 0.2, 0.5, 0.75, 1.0, 1.5, 2.4];
        let i = T.partition_point(|&x| x <= b).clamp(1, 6);
        lerp(at[i - 1], at[i], ss(T[i - 1], T[i], b))
    };
    (
        (
            side * key([0.0, 5.0, 16.0, 18.0, 18.0, 14.0, 0.0]),
            key([20.0, 26.0, 22.0, -4.0, -12.0, 0.0, 14.0]),
        ),
        side * key([0.0, 0.5, 1.75, PI, PI, TAU, TAU]),
        key([1.0, 1.0, 0.95, 1.25, 1.1, 1.0, 1.0]),
        key([1.0, 1.0, 1.05, 0.7, 0.8, 1.0, 1.0]),
    )
}

/// Where its loose board is, `t`: on the picture, turned, its size; `None` while it is still under it.
pub(super) fn loose(s: &Scene<'_>, w: &super::story::Wipe, t: f64) -> Option<(P2, f64, f64)> {
    let up = w.t + 0.35 * s.beat;
    if t < up {
        return None;
    }
    let from = s.px(w.at, 0.4);
    let (drop, land, who) = match w.drop {
        Some((d, at, who)) => (d, s.px(at, 1.6), Some(who)),
        None => (w.land - 0.5 * s.beat, from, None),
    };
    let _ = who;
    let high = 118.0;
    let hang = (lerp(from.0, land.0, 0.7), from.1 - high);
    if t < drop {
        // it shoots up on its leash, and takes its time
        let u = ss(up, up + 0.45 * s.beat, t);
        let v = ss(up + 0.3 * s.beat, drop, t);
        let c = (
            lerp(from.0, hang.0, v),
            lerp(from.1, hang.1, u) + 3.0 * dmath::sin(9.0 * t),
        );
        return Some((c, 3.2 * u * PI, 1.0));
    }
    if t < w.land {
        let u = ((t - drop) / (w.land - drop)).clamp(0.0, 1.0);
        return Some((lerp_p(hang, land, u * u), 3.2 * PI + 0.3 * PI * u, 1.0));
    }
    // it stands on that head for a moment, then falls flat beside it
    let age = t - w.land;
    let u = ss(0.28, 0.5, age);
    let side = if land.0 > from.0 { 1.0 } else { -1.0 };
    let c = (
        land.0 + side * 26.0 * u,
        land.1 + 26.0 * u - 6.0 * spring(age, 7.0, 9.0),
    );
    Some((c, 3.5 * PI + 0.5 * PI * u, 1.0))
}

/// The wipeout: soles in the foam, the leash, the board in the air and on whoever it is for.
pub(super) fn wipeout(s: &Scene<'_>, pen: &mut Pen<'_>, w: &super::story::Wipe) {
    let b = (s.t - w.t) / s.beat;
    let z = s.size(s.me);
    let c = s.me_px();
    let foot = s.px(s.me, 0.0);
    if (0.85..1.45).contains(&b) {
        // only two soles stick out
        let one = (s.t * 8.0).rem_euclid(1.0) < 0.5;
        sprite(if one { "feet_kick_1" } else { "feet_kick_2" })
            .draw(pen, &Fit::at((foot.0, foot.1 - 20.0 * z)).scaled(z));
    }
    let cap = ss(1.4, 1.6, b) * (1.0 - ss(2.3, 2.5, b));
    if cap > 0.0 {
        super::water::pile(
            pen,
            &[(-9.0, -17.0, 6.0), (0.0, -21.0, 7.5), (9.0, -17.0, 6.0)].map(|(x, y, r)| super::water::Lump {
                c: (c.0 + x * z, c.1 + y * z),
                r: r * z * cap,
            }),
        );
    }
    match loose(s, w, s.t) {
        Some((q, th, k)) => {
            leash(pen, (c.0, c.1 + 12.0 * z), q, 8.0, s.t);
            let st = Stance {
                nose: th * 180.0 / PI,
                roll: 20.0,
                ..Stance::STAND
            };
            board(pen, &Deck::at(q, &st, k), &st, k);
        }
        None => {
            let st = Stance {
                nose: 20.0,
                roll: lerp(20.0, 75.0, ss(0.0, 0.3, b)),
                ..Stance::STAND
            };
            board(pen, &Deck::at((foot.0, foot.1), &st, z), &st, z);
        }
    }
}

/// Its hand, only once it has won.
pub(super) fn shaka(pen: &mut Pen<'_>, c: P2, k: f64, th: f64) {
    sprite("shaka").draw(pen, &Fit::at(c).scaled(k).turned(th));
}
