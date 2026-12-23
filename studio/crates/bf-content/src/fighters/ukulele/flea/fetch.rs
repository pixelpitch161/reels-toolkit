//! FETCH!: a birch stick with one leaf. It is thrown three times, and twice it is not: then it stands behind the flea's back,
//! where only we can see it. The enemy runs all the same, into the ropes, into a corner post (which stays crooked), and
//! when it has had enough of this and turns away, the stick really comes.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::scene::{CORNERS, R_BALL as R};

use super::hop::Hop;
use super::ink::{
    CREAM, Fit, GOLD, GOLD_D, INK, Mask, P2, PINK, Pen, WHITE, dust_ring, lerp_p, lerp2, pop, puff, rnd, sprite, ss,
    star, word,
};
use super::mutt::{Ears, Mutt};
use super::scene::{Scene, add, mul};
use super::story::{Fetch, Story};

/// How long the enemy sees stars.
const DIZZY: f64 = 1.3;
/// How long the broken stick lies there, in beats.
const LIE: f64 = 8.0;

/// The stick, from the flea's middle: where its own middle is, which way it leans (0 upright, plus: to the throw), and
/// whether it is in front of the ball.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stick {
    at: P2,
    th: f64,
    front: bool,
    /// How far it is out of wherever it was kept.
    k: f64,
}

/// Where the stick stands when it is supposed to be flying: behind the flea's back, on the side away from the throw.
const HIDDEN: Stick = Stick {
    at: (-18.0, -43.0),
    th: -0.32,
    front: false,
    k: 1.0,
};
/// Held up for everybody to see, and swung back as far as it goes.
const SHOWN: Stick = Stick {
    at: (22.0, -36.0),
    th: 0.25,
    front: true,
    k: 1.0,
};
const WOUND: Stick = Stick {
    at: (-34.0, -38.0),
    th: -1.35,
    front: true,
    k: 1.0,
};

/// One go with the stick: when it is shown, when it is swung back, when it "goes".
struct Go {
    show: f64,
    wind: f64,
    go: f64,
    real: bool,
    /// How far it is swung back: 1 all the way, or only a twitch.
    big: f64,
}

fn goes(d: &Fetch) -> Vec<Go> {
    let b = d.beat;
    let mut out: Vec<Go> = d
        .fakes
        .iter()
        .enumerate()
        .map(|(i, f)| Go {
            show: if i == 0 { d.t0 + 0.15 * b } else { f.0 - 0.95 * b },
            wind: f.0 - if i == 0 { 1.2 } else { 0.25 } * b,
            go: f.0,
            real: false,
            big: if i == 0 { 1.0 } else { 0.25 },
        })
        .collect();
    if let Some(t) = d.throw {
        // (the third time it only waits until the enemy looks)
        let quick = d.peek.is_some() || d.visit == 0;
        let lead = if quick { 0.45 } else { 1.0 };
        out.push(Go {
            show: if d.visit == 0 { t.0 - 0.45 * b } else { d.t0 + 0.15 * b },
            wind: t.0 - lead * b,
            go: t.0,
            real: true,
            big: if quick { 0.7 } else { 1.0 },
        });
    }
    out
}

fn blend(a: &Stick, b: &Stick, u: f64) -> Stick {
    let u = u.clamp(0.0, 1.0);
    Stick {
        at: lerp_p(a.at, b.at, u),
        th: a.th + (b.th - a.th) * u,
        front: if u < 0.5 { a.front } else { b.front },
        k: a.k + (b.k - a.k) * u,
    }
}

/// Where it has the stick at `t`, while it has it.
fn stick(d: &Fetch, t: f64) -> Option<Stick> {
    if d.throw.is_some_and(|f| t >= f.0) {
        return None;
    }
    let all = goes(d);
    let mut now = Stick { k: 0.0, ..HIDDEN };
    for g in &all {
        if t >= g.show {
            now = blend(&now, &SHOWN, pop(((t - g.show) / 0.2).min(1.0)));
            // look at it. LOOK at it
            now.th += 0.22 * dmath::sin(TAU * (t - g.show) * 3.2) * ss(0.1, 0.2, t - g.show);
        }
        if t >= g.wind {
            let back = blend(&SHOWN, &WOUND, g.big);
            now = blend(&now, &back, ss(0.0, 0.7, (t - g.wind) / (g.go - g.wind).max(1e-3)));
        }
        if t >= g.go && !g.real {
            now = blend(&now, &HIDDEN, ss(0.0, 0.06, t - g.go));
        }
    }
    Some(now)
}

/// How it stands: a pitcher.
pub(super) fn hop(d: &Fetch, t: f64) -> Hop {
    let s = d.way;
    let mut h = Hop::REST;
    let front = usize::from(s > 0.0);
    let bob = dmath::sin(TAU * t * 1.2);
    h.lean = 0.04 * bob;
    let hand = |q: P2| (s * q.0, q.1);
    if let Some(k) = stick(d, t).filter(|k| k.front && k.k > 0.3) {
        h.arm = 1.0;
        h.hand = hand((k.at.0, k.at.1 + 6.0));
    }
    for g in goes(d) {
        if t >= g.wind && t < g.go {
            // the wind-up: one knee under its chin
            let u = g.big * ss(0.0, 0.8, (t - g.wind) / (g.go - g.wind).max(1e-3));
            let up = Hop {
                lean: -0.42 * s,
                sy: 1.1,
                sx: 0.95,
                ..h
            };
            let mut up = up;
            up.legs[front] = [(13.0, 2.0), (32.0, -30.0), (43.0, -8.0)];
            h = Hop::between(&h, &up, u);
        } else if t >= g.go && t < g.go + 1.7 * d.beat {
            let age = t - g.go;
            let out = 1.0 - ss(0.5, 0.75, age);
            // and there it goes! Look, there!
            let mut down = Hop {
                lean: 0.3 * s * g.big.max(0.3),
                arm: 1.0,
                hand: hand((37.0, -12.0)),
                ..h
            };
            down.legs[front] = [(14.0, 8.0), (36.0, -12.0), (43.0, 18.0)];
            h = Hop::between(&h, &down, out);
            if !g.real {
                // it looks at the sky; a foot taps
                h.head = -0.45 * s * ss(0.45, 0.7, age);
                h.legs[1 - front][2].1 -= 5.0 * dmath::sin(TAU * age * 3.0).max(0.0) * ss(0.5, 0.7, age);
            }
        }
    }
    h
}

/// How the enemy takes it.
pub(super) fn mutt(d: &Fetch, t: f64, idle: &Mutt, does: i64, wind: (f64, f64)) -> Option<Mutt> {
    let since = |x: f64| t - x;
    if let Some((at, _)) = d.bonk
        && t >= at
    {
        let age = since(at);
        if age > DIZZY {
            return None;
        }
        let q = dmath::exp(-age / 0.09);
        let mut m = idle.ears(Ears::Over, Ears::Over);
        (m.sx, m.sy) = (1.0 + 0.32 * q, 1.0 - 0.34 * q);
        m.wag = 0.0;
        m.off.0 = 2.0 * dmath::sin(TAU * age * 2.0);
        return Some(m);
    }
    if let Some(c) = d.crashes.iter().rev().find(|c| c.0 <= t).filter(|c| since(c.0) < 0.3) {
        // its nose is in it
        let q = 1.0 - ss(0.05, 0.3, since(c.0));
        let mut m = idle.ears(Ears::Half, Ears::Half);
        m = m.blown((14.0 * q * if c.2[0] > c.2[1] { 1.0 } else { -1.0 }, 0.0));
        (m.sx, m.sy) = (1.0 - 0.25 * q, 1.0 + 0.17 * q);
        return Some(m);
    }
    match does {
        4 => {
            // four feet, and none of them on the floor
            let start = d.fakes.iter().rev().find(|f| f.0 <= t).map_or(1.0, |f| since(f.0));
            let mut m = idle.ears(Ears::Half, Ears::Half).blown(wind);
            m.runs = 1.0;
            (m.sx, m.sy) = if start < 0.12 { (1.16, 0.84) } else { (1.08, 0.93) };
            m.off.1 = 2.0 * dmath::sin(TAU * t * 9.0).abs();
            Some(m)
        }
        5 => {
            // it sits; it looks the other way; one paw does not agree
            let at = d.refuse.unwrap_or(t);
            let mut m = idle.ears(Ears::Hang, Ears::Alert);
            (m.sx, m.sy) = (0.95, 1.06);
            m.paws = ss(0.0, 0.1, since(at));
            m.front = (11.0, 23.0);
            m.tail = 0.0;
            m.wag = 0.0;
            m.turn = -0.25 * d.way;
            Some(m)
        }
        6 => {
            let mut m = idle.ears(Ears::Over, Ears::Over);
            (m.sx, m.sy) = (1.12, 0.86);
            m.paws = 1.0;
            m.front = (12.0, -17.0);
            m.tail = 0.0;
            m.wag = 0.0;
            m.off.1 = -2.0;
            if d.peek.is_some_and(|p| t >= p) {
                // nothing? one ear goes up to see
                m = m.ears(Ears::Over, Ears::Alert);
                m.front = (12.0, -8.0);
            }
            Some(m)
        }
        _ => {
            // the stick is up: nothing else exists
            let up = goes(d).iter().any(|g| t >= g.show + 0.08 && t < g.go);
            up.then(|| {
                let mut m = idle.ears(Ears::Alert, Ears::Alert);
                m.wag = 1.8;
                m.tail = 1.0;
                m.off.1 = 3.0 * dmath::sin(TAU * t * 4.0).max(0.0);
                m
            })
        }
    }
}

/// The post it ran into, and when.
pub(super) fn crooked(st: &Story, corner: usize, t: f64) -> Option<(f64, f64)> {
    let c = CORNERS[corner];
    st.fetches
        .iter()
        .flat_map(|d| &d.crashes)
        .find(|x| x.1 == 1 && x.0 <= t && x.2[0] * c[0] > 0.0 && x.2[1] * c[1] > 0.0)
        .map(|x| {
            let age = t - x.0;
            // it swings, and stays where it stops
            (x.0, 1.0 + 0.9 * dmath::exp(-age * 5.0) * dmath::cos(TAU * age * 4.0))
        })
}

fn draw_stick(pen: &mut Pen<'_>, at: P2, k: f64, th: f64, left: bool) {
    // (the sprite lies on its side, its leaf to the right)
    let up = if left { 0.5 * PI } else { -0.5 * PI };
    sprite("stick").draw(pen, &Fit::at(at).scaled(k).mirrored(left).turned(up + th));
}

/// The stick where the flea has it.
pub(super) fn held(s: &Scene<'_>, d: &Fetch, pen: &mut Pen<'_>, fit: &Fit, front: bool) {
    let Some(k) = stick(d, s.t).filter(|k| k.front == front && k.k > 0.08) else {
        return;
    };
    let at = fit.p((d.way * k.at.0, k.at.1 + 30.0 * (1.0 - k.k)));
    draw_stick(pen, at, fit.ky * k.k.min(1.0), d.way * k.th, d.way < 0.0);
}

/// On the floor: the halves.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    for d in &s.st.fetches {
        let Some((t0, at)) = d.bonk.filter(|b| b.0 <= s.t) else {
            continue;
        };
        for (q, h, th, k) in halves(s, d, t0, at) {
            if h <= 0.02 {
                let c = s.px(q, 0.04);
                pen.shadow((c.0, c.1 + 2.0), 13.0, 5.0, 0.3);
                sprite("stick_half").draw(pen, &Fit::at(c).scaled(k).turned(th));
            }
        }
    }
}

/// The two halves of the stick: where, how high, how turned, how big.
fn halves(s: &Scene<'_>, d: &Fetch, t0: f64, at: [f64; 2]) -> Vec<([f64; 2], f64, f64, f64)> {
    let age = s.t - t0;
    let left = 1.0 - ss((LIE - 0.5) * s.beat, LIE * s.beat, age);
    if left <= 0.0 {
        return Vec::new();
    }
    [-1.0, 1.0]
        .into_iter()
        .map(|w| {
            let id = (d.t0 * 100.0) as u64 + u64::from(w > 0.0);
            let u = (age / 0.55).min(1.0);
            let to = add(at, mul([w, -w], 0.7 + 0.5 * rnd(id, 1)));
            let to = add(to, mul([1.0, 1.0], 0.5 * rnd(id, 2) - 0.1));
            let to = [to[0].clamp(-2.7, 2.7), to[1].clamp(-2.7, 2.7)];
            let h = (1.6 * (1.0 - u) + 5.0 * u * (1.0 - u)).max(0.0);
            (lerp2(at, to, u), h, w * (0.4 + 9.0 * u), left)
        })
        .collect()
}

/// In the air: the stick on its way, the bonk, the stars.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = s.st.fetches.iter().rev().find(|d| d.t0 <= s.t) else {
        return;
    };
    let z = s.size(s.foe);
    let foe = s.foe_px();
    // the swing: a fan of air from its back to the front
    for g in goes(d) {
        let age = s.t - g.go;
        if (0.0..0.13).contains(&age) && g.big > 0.5 {
            let me = s.me_px();
            let k = s.size(s.me);
            let (a, b) = (ss(0.0, 0.06, age), ss(0.03, 0.13, age));
            let at = |u: f64, r: f64| {
                let th = -2.9 + 3.0 * u;
                (
                    me.0 + d.way * k * r * dmath::cos(th),
                    me.1 + k * (r * dmath::sin(th) - 6.0),
                )
            };
            let n = 10;
            let mut pts: Vec<P2> = (0..=n)
                .map(|i| at(b + (a - b) * f64::from(i) / f64::from(n), 74.0))
                .collect();
            pts.extend((0..=n).rev().map(|i| {
                let u = f64::from(i) / f64::from(n);
                at(b + (a - b) * u, 74.0 - 34.0 * u)
            }));
            let m = Mask::poly(&pts);
            pen.glaze(&m.grow(1), INK, 0.5);
            pen.glaze(&m, CREAM, 0.9);
        }
    }
    for c in &d.crashes {
        let age = s.t - c.0;
        if !(0.0..0.9).contains(&age) {
            continue;
        }
        let u = super::scene::on_screen(c.2);
        let way = super::scene::from_screen(u.0.signum() * f64::from(u8::from(u.0.abs() > 0.3)), u.1.signum() * 0.4);
        let at = s.px(add(c.2, mul(way, 0.6)), R);
        let big = if c.1 == 1 { 34.0 } else { 26.0 };
        let r = big * (0.6 + 0.4 * ss(0.0, 0.05, age)) * (1.0 - ss(0.14, 0.22, age));
        star(pen, at, 0.5 * r, r, 9, 0.2, PINK, 0.55);
        dust_ring(pen, s.cam(), c.2, age, 0.42, 9, 1.0, (c.0 * 40.0) as u64);
        if c.1 == 1 {
            let k = pop((age / 0.1).min(1.0)) * (1.0 - ss(0.75, 0.9, age));
            let c = (
                (at.0 - 60.0 * u.0.signum()).clamp(60.0, 300.0),
                (at.1 - 96.0).max(150.0),
            );
            // (it goes on ringing)
            let ring = |n: usize| (2.5 * dmath::sin(70.0 * age + n as f64) * dmath::exp(-3.0 * age), 0.0);
            word(pen, "DONG", c, 4.0 * k, [WHITE, GOLD], ring);
        }
    }
    if let Some(at) = d.refuse {
        // hmph
        let age = s.t - at;
        if (0.0..0.42).contains(&age) && !d.covers {
            for i in 0..2 {
                let u = age / 0.42;
                let c = (
                    foe.0 + z * d.way * (32.0 + 26.0 * u + 8.0 * f64::from(i)),
                    foe.1 + z * (4.0 - 9.0 * f64::from(i)),
                );
                puff(pen, c, 5.0 * (1.0 - 0.5 * u) * z, CREAM, 1.0 - u);
            }
        }
    }
    if let Some((t0, t1, from)) = d.throw
        && s.t >= t0
        && s.t < t1
    {
        // end over end
        let u = ((s.t - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
        let q = lerp2(from, s.foe, u);
        let h = R + 0.9 * (1.0 - u) + 0.7 * u + 5.2 * u * (1.0 - u);
        let turn = d.way * TAU * 2.5 * u;
        for (j, a) in [(2, 0.25), (1, 0.5)] {
            // (two ghosts of where it was)
            let v = (u - 0.05 * f64::from(j)).max(0.0);
            let c = s.px(
                lerp2(from, s.foe, v),
                R + 0.9 * (1.0 - v) + 0.7 * v + 5.2 * v * (1.0 - v),
            );
            let was = pen.a;
            pen.a = was * a;
            draw_stick(pen, c, s.size(q), d.way * TAU * 2.5 * v, d.way < 0.0);
            pen.a = was;
        }
        draw_stick(pen, s.px(q, h), s.size(q), turn, d.way < 0.0);
    }
    if let Some((t0, at)) = d.bonk
        && s.t >= t0
    {
        let age = s.t - t0;
        for (q, h, th, k) in halves(s, d, t0, at) {
            if h > 0.02 {
                sprite("stick_half").draw(pen, &Fit::at(s.px(q, R + h)).scaled(k).turned(th));
            }
        }
        if age < 0.24 {
            let c = s.px(at, R);
            let r = 34.0 * (0.6 + 0.4 * ss(0.0, 0.05, age)) * (1.0 - ss(0.15, 0.24, age));
            star(pen, (c.0, c.1 - 26.0 * z), 0.5 * r, r, 10, 0.1, PINK, 0.55);
        }
        if age < 0.8 {
            let k = pop((age / 0.1).min(1.0)) * (1.0 - ss(0.68, 0.8, age));
            let c = s.px(at, R);
            let jolt = |n: usize| (0.0, 4.0 * dmath::sin(38.0 * age + n as f64) * dmath::exp(-7.0 * age));
            word(
                pen,
                "BONK!",
                (c.0.clamp(80.0, 280.0), (c.1 - 104.0).max(146.0)),
                5.0 * k,
                [WHITE, PINK],
                jolt,
            );
        }
        if (0.1..DIZZY).contains(&age) {
            // little stars go round its head: the front half here, the back half behind it
            stars(pen, foe, z, age, true);
        }
    }
}

/// Three stars round a head.
fn stars(pen: &mut Pen<'_>, c: P2, z: f64, age: f64, front: bool) {
    let k = ss(0.1, 0.2, age) * (1.0 - ss(DIZZY - 0.15, DIZZY, age));
    for i in 0..4 {
        let g = TAU * (age * 1.3 + f64::from(i) / 4.0);
        if (dmath::sin(g) >= 0.0) != front {
            continue;
        }
        let q = (c.0 + z * 27.0 * dmath::cos(g), c.1 + z * (-32.0 + 7.0 * dmath::sin(g)));
        let r = z * k * (6.0 + 1.6 * dmath::sin(g));
        let pts: Vec<P2> = (0..10)
            .map(|j| {
                let r = if j % 2 == 0 { r } else { 0.45 * r };
                let a = f64::from(j) * PI / 5.0 - 0.5 * PI + age * 3.0;
                (q.0 + r * dmath::cos(a), q.1 + r * dmath::sin(a))
            })
            .collect();
        if r > 1.0 {
            pen.obj(&Mask::poly(&pts), GOLD, Some(GOLD_D), (-1, -1), 1);
        }
    }
}

/// Behind the enemy's ball.
pub(super) fn behind(s: &Scene<'_>, pen: &mut Pen<'_>) {
    if let Some(t0) =
        s.st.fetches
            .iter()
            .rev()
            .filter_map(|d| d.bonk)
            .map(|b| b.0)
            .find(|&b| b <= s.t)
        && s.t - t0 < DIZZY
    {
        stars(pen, s.foe_px(), s.size(s.foe), s.t - t0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stick_is_behind_its_back_while_the_enemy_runs() {
        let d = Fetch {
            t0: 10.0,
            end: 20.0,
            beat: 0.4,
            way: 1.0,
            fakes: vec![(10.96, [0.0; 2], [1.0; 2], 11.4), (12.04, [0.0; 2], [1.0; 2], 12.6)],
            throw: Some((12.8, 13.2, [0.0; 2])),
            ..Fetch::default()
        };
        for t in [11.3, 12.3] {
            let k = stick(&d, t).expect("it still has it");
            assert!(
                !k.front && k.at == HIDDEN.at && (k.th - HIDDEN.th).abs() < 1e-9,
                "{k:?}"
            );
        }
        assert!(stick(&d, 10.5).is_some_and(|k| k.front && k.k > 0.9));
        assert_eq!(stick(&d, 12.9), None);
    }
}
