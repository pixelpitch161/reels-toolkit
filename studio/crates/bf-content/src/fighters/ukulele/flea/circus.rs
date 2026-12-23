//! FLEA CIRCUS: a red and gold cannon drops into the ring, takes aim, and BOOM: one flea. It lands: minus one. Then the enemy
//! goes up into the air, and nobody knows why until a magnifying glass slides in under it. The second time the enemy knows
//! the cannon, and hides from it: in the cannon.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::scene::R_BALL as R;

use super::hop::{self, Hop};
use super::ink::{
    CREAM, Fit, GOLD, GOLD_D, INK, Mask, P2, PINK, Pen, RED, RED_D, WHITE, dust_ring, lerp_p, mix, pop, puff, rnd,
    sprite, ss, star, still, word,
};
use super::mutt::{self, Ears, Mutt};
use super::scene::{Ball, Scene, on_screen};
use super::story::Circus;

/// The barrel's red, lit.
const ROSY: [f64; 3] = [246.0, 116.0, 112.0];
const SMOKE: [f64; 3] = [222.0, 214.0, 222.0];

impl Circus {
    fn beats(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// When the cannon stands.
    fn thud(&self) -> f64 {
        self.beats(1.0)
    }

    fn fired(&self) -> f64 {
        self.fire.map_or(f64::MAX, |f| f.0)
    }
}

/// How the barrel points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Aim {
    Up,
    Mid,
    Down,
}

impl Aim {
    fn sprite(self) -> &'static str {
        match self {
            Aim::Up => "cannon_big_up",
            Aim::Mid => "cannon_big_mid",
            Aim::Down => "cannon_big_down",
        }
    }

    /// Its mouth and its breech, from the sprite's middle (it faces right), and which way the barrel runs.
    fn bore(self) -> (P2, P2, f64) {
        match self {
            Aim::Up => ((33.0, -27.0), (-22.0, 19.0), -0.72),
            Aim::Mid => ((45.0, -18.0), (-28.0, 5.0), -0.31),
            Aim::Down => ((47.0, 6.0), (-26.0, -6.0), 0.16),
        }
    }
}

fn aim(s: &Scene<'_>, d: &Circus) -> Aim {
    if d.rise.is_some_and(|r| s.t >= r.0) || d.panic.is_some_and(|p| s.t >= p.0) {
        return if d.load.is_some_and(|l| s.t >= l + 0.12) {
            Aim::Mid
        } else {
            Aim::Up
        };
    }
    let boom = d.boom.map_or(f64::MAX, |b| b.0);
    let foe = s.was(1 - s.k, s.t.min(boom));
    let (x, y) = (on_screen(foe), on_screen(d.gun));
    let gap = (x.1 - y.1) / (x.0 - y.0).abs().max(0.8);
    if gap < -0.35 {
        Aim::Up
    } else if gap > 0.45 {
        Aim::Down
    } else {
        Aim::Mid
    }
}

/// Where the cannon is drawn, if it is there.
fn gun(s: &Scene<'_>, d: &Circus) -> Option<Fit> {
    let (t, away) = (s.t, d.end.min(s.p.t_ko + 0.6));
    let come = d.thud() - 0.32;
    if t < come {
        return None;
    }
    let mut lift = 0.0;
    let mut sq = 1.0;
    if t < d.thud() {
        let u = (t - come) / 0.32;
        lift = 330.0 * (1.0 - u * u);
    } else {
        // it lands heavily, once and a little
        let age = t - d.thud();
        sq = 1.0 - 0.2 * dmath::exp(-age / 0.07) * dmath::cos(TAU * age * 5.0);
        if (0.1..0.26).contains(&age) {
            lift = 9.0 * dmath::sin(PI * (age - 0.1) / 0.16);
        }
    }
    if t > away - 0.05 {
        // up again on whatever let it down
        let u = (t - away + 0.05) / 0.36;
        if u >= 1.0 {
            return None;
        }
        lift = 380.0 * u * u;
    }
    let mut back = 0.0;
    for shot in [d.boom.map(|b| b.0), d.fire.map(|f| f.0)].into_iter().flatten() {
        let age = t - shot;
        if age >= 0.0 {
            back += 15.0 * ss(0.0, 0.04, age) * (1.0 - ss(0.12, 0.6, age));
        } else if age > -0.14 {
            // it takes a breath
            sq *= 1.0 + 0.1 * ss(-0.14, 0.0, age);
        }
    }
    let c = s.px(d.gun, 0.0);
    let z = s.size(d.gun);
    let base = Fit::at((c.0 + d.side * back * z, c.1 + (8.0 - lift) * z));
    Some(
        Fit {
            ky: z * sq,
            kx: z * (2.0 - sq),
            ..base
        }
        .mirrored(d.side > 0.0),
    )
}

/// The sprite's middle, over the fit's foot.
const RISE: f64 = -33.0;

/// Where the mouth of the barrel is on the picture.
fn mouth(s: &Scene<'_>, d: &Circus) -> P2 {
    let a = aim(s, d);
    gun(s, d).map_or(s.px(d.mouth, 1.0), |f| {
        let m = a.bore().0;
        f.p((m.0, m.1 + RISE))
    })
}

/// How deep the cannon stands.
pub(super) fn deep(s: &Scene<'_>, d: &Circus) -> f64 {
    s.deep(d.gun, 0.7)
}

/// The cannon.
pub(super) fn cannon(s: &Scene<'_>, d: &Circus, pen: &mut Pen<'_>) {
    let Some(f) = gun(s, d) else { return };
    let a = aim(s, d);
    let floor = s.px(d.gun, 0.0);
    let lift = ((floor.1 + 8.0 - f.o.1) / 300.0).clamp(0.0, 0.8);
    pen.shadow(
        (floor.0, floor.1 + 6.0),
        52.0 * (1.0 - 0.5 * lift),
        14.0 * (1.0 - 0.5 * lift),
        0.42,
    );
    // two ears look out of it: behind the mouth's ring
    let (m, b, th) = a.bore();
    let inside = d.load.is_some_and(|l| s.t >= l) && s.t < d.fired();
    let body = Fit {
        o: f.p((0.0, RISE)),
        ..f
    };
    if inside {
        let age = s.t - d.load.unwrap_or(s.t);
        let up = pop((age / 0.18).min(1.0));
        let shy = if d.look.is_some_and(|l| (l - 0.1..l + 0.9 * d.beat).contains(&s.t)) {
            0.35
        } else {
            1.0
        };
        let at = body.p((m.0 - 2.0, m.1 + 1.0));
        let wig = 0.12 * dmath::sin(TAU * s.t * 3.0);
        mutt::ears_out(
            pen,
            &Fit::at(at)
                .scaled(1.15 * f.ky * up * shy)
                .turned((if d.side > 0.0 { -1.0 } else { 1.0 }) * (th + 0.5 * PI) + wig),
            s.coat,
        );
    }
    sprite(a.sprite()).draw(pen, &body);
    // what it has swallowed goes down the barrel, and comes back up
    if let Some(l) = d.load.filter(|&l| s.t >= l) {
        let fired = d.fired();
        let down = ss(0.02, 0.34, s.t - l);
        let u = if s.t < fired {
            down
        } else {
            1.0 - ss(0.0, 0.07, s.t - fired)
        };
        let k = if s.t < fired {
            1.0
        } else {
            1.0 - ss(0.05, 0.08, s.t - fired)
        };
        if k > 0.05 {
            let c = lerp_p((m.0 - 12.0, m.1 + 4.0), (b.0 + 6.0, b.1 - 2.0), 0.86 * u);
            let fat = 1.0 + 0.05 * dmath::sin(TAU * s.t * 4.0);
            let (rx, ry) = (22.0 * k, 25.0 * k * fat);
            let ball = body.ell(c, rx, ry, th);
            pen.obj(&ball, RED, Some(RED_D), (if d.side > 0.0 { 2 } else { -2 }, -5), 2);
            pen.put(
                &body.ell((c.0 - 3.0, c.1 - 14.0 * k), 9.0 * k, 4.0 * k, th).and(&ball),
                ROSY,
            );
            // the band round it, stretched
            let (co, si) = (dmath::cos(th), dmath::sin(th));
            let q = |x: f64, y: f64| (c.0 + x * co - y * si, c.1 + x * si + y * co);
            let band: Vec<P2> = (-6..=6)
                .map(|i| {
                    let v = f64::from(i) / 6.0;
                    q(5.0 * (1.0 - v * v).sqrt(), v * ry)
                })
                .collect();
            pen.put(&body.line(&band, 6.0).and(&ball), GOLD_D);
            pen.put(&body.line(&band, 3.6).and(&ball), GOLD);
        }
    }
    // the fuse burns
    let (from, to) = (d.fuse.unwrap_or(d.fired() - 1.4 * d.beat), d.fired());
    if s.t >= from && s.t < to {
        let c = body.p(match a {
            Aim::Up => (-44.0, 1.0),
            _ => (-41.0, -19.0),
        });
        let k = 5.0 + 3.0 * rnd((s.t * 30.0) as u64, 3);
        star(pen, c, 0.4 * k, k * 1.5, 6, s.t * 9.0, GOLD, 0.6);
    }
}

/// The flash, the smoke, the bang of a shot.
fn bang(s: &Scene<'_>, d: &Circus, pen: &mut Pen<'_>, t0: f64, at: P2, big: f64) {
    let age = s.t - t0;
    let w = -d.side;
    if !(0.0..0.95).contains(&age) {
        return;
    }
    for i in 0..9_u64 {
        let id = (t0 * 10.0) as u64 + 17 * i;
        let u = age / (0.55 + 0.4 * rnd(id, 1));
        if u >= 1.0 {
            continue;
        }
        let go = 1.0 - (1.0 - u) * (1.0 - u);
        let c = (
            at.0 + w * (6.0 + (20.0 + 62.0 * rnd(id, 2)) * go * big),
            at.1 + (rnd(id, 3) - 0.6) * 58.0 * go * big,
        );
        puff(
            pen,
            c,
            (6.0 + 9.0 * rnd(id, 4)) * big * (0.6 + 0.6 * go),
            SMOKE,
            1.0 - u * u,
        );
    }
    if age < 0.2 {
        let r = big * 46.0 * (0.55 + 0.45 * ss(0.0, 0.05, age)) * (1.0 - ss(0.12, 0.2, age));
        star(pen, (at.0 + w * 12.0, at.1), 0.45 * r, r, 11, 0.2, GOLD, 0.55);
    }
}

/// The glass: where its middle is, and how big it is.
fn glass(s: &Scene<'_>, d: &Circus) -> Option<(P2, f64)> {
    let t0 = d.lens? - 0.16;
    let off = d.load.unwrap_or(f64::MAX).min(d.toss.map_or(f64::MAX, |t| t.0 + 0.55));
    if s.t < t0 || s.t > off + 0.25 {
        return None;
    }
    let up = d.rise.map(|r| r.1)?;
    // (it stays where the strongman stands when the enemy leaves)
    let c = s.px(up, R + HELD);
    let z = s.size(up);
    let u = 1.0 - pop(((s.t - t0) / 0.24).clamp(0.0, 1.0)) + ss(0.0, 0.25, s.t - off);
    Some(((c.0 + 170.0 * u, c.1 + 47.0 * z + 150.0 * u), z))
}

/// How high the strongman holds the enemy (ring units).
pub(super) const HELD: f64 = 2.3;

/// The magnifying glass with what it shows.
pub(super) fn lens(s: &Scene<'_>, d: &Circus, pen: &mut Pen<'_>) {
    let Some((c, z)) = glass(s, d) else { return };
    let f = Fit::at(c).scaled(z);
    let handle = [(32.0, 32.0), (70.0, 70.0)];
    pen.put(&f.line(&handle, 17.0), INK);
    pen.put(&f.line(&handle, 12.0), [146.0, 60.0, 78.0]);
    pen.put(&f.line(&[(35.0, 30.0), (68.0, 63.0)], 3.0), PINK);
    let rim = f.ell((0.0, 0.0), 47.0, 47.0, 0.0);
    pen.obj(&rim, GOLD, Some(GOLD_D), (-3, -4), 2);
    let inner = f.ell((0.0, 0.0), 41.0, 41.0, 0.0);
    pen.put(&inner.grow(1), INK);
    pen.put(&inner, [206.0, 196.0, 236.0]);
    pen.put(&inner.only(|_, y| y as f64 > c.1 + 22.0 * z), [164.0, 148.0, 212.0]);
    let easy = d.visit == 2;
    let strain = if easy { 0.0 } else { 0.7 * dmath::sin(s.t * 60.0) };
    let hup = d.hup.map_or(0.0, |h| {
        let a = s.t - h;
        if a < -0.12 {
            0.0
        } else if a < 0.0 {
            -4.0 * ss(-0.12, 0.0, a)
        } else {
            4.0 * dmath::exp(-a / 0.12)
        }
    });
    let who = if easy { "flea_newspaper" } else { "flea_strongman" };
    // (his hands are under the ball: he stands a little out of the glass's middle)
    let man = Fit {
        ky: z * (1.0 + hup * 0.02),
        kx: z,
        ..Fit::at((c.0 + strain * z, c.1 + (2.0 - hup) * z))
    };
    sprite(who).draw(pen, &man);
    for (w, a) in [
        ([(-30.0, -10.0), (-14.0, -31.0)], 5.0),
        ([(-33.0, 2.0), (-32.0, -3.0)], 4.0),
    ] {
        pen.glaze(&f.line(&w, a), WHITE, 0.85);
    }
}

/// The flea at the breech.
pub(super) fn hop(d: &Circus, t: f64) -> Hop {
    let mut h = Hop::REST;
    let side = d.side;
    let b = (t - d.t0) / d.beat;
    if b < 0.9 {
        return Hop::with(hop::TUCK);
    }
    let bob = 1.0 - b.rem_euclid(1.0);
    h.sy = 1.0 - 0.04 * bob * bob;
    h.head = -0.2 * side;
    if let (1, Some(look)) = (d.visit, d.look) {
        // round to the mouth: is anybody in there? It looks at us. It goes back
        let (over, back) = (look - 0.75 * d.beat, look + 1.15 * d.beat);
        let far = -side * 153.0;
        let arc = |a: f64, z: f64| {
            let u = ((t - a) / (z - a)).clamp(0.0, 1.0);
            (u, 50.0 * 4.0 * u * (1.0 - u))
        };
        let (u, up) = arc(over, look - 0.1 * d.beat);
        let (v, down) = arc(back, back + 0.65 * d.beat);
        let air = up + down;
        if air > 4.0 {
            h = Hop::with(hop::TUCK);
        }
        h.off = (far * (u - v), air);
        if u >= 1.0 && v <= 0.0 {
            // its headstock goes in; out again; and it looks at us
            let look_in = ss(0.0, 0.1, t - look) * (1.0 - ss(0.62 * d.beat, 0.8 * d.beat, t - look));
            h.head = 0.9 * side * look_in;
            h.lean = 0.45 * side * look_in;
            h.neck = 1.0 + 0.25 * look_in;
        }
    }
    for (i, shot) in [d.boom.map(|b| b.0), d.fire.map(|f| f.0)].into_iter().enumerate() {
        let Some(shot) = shot else { continue };
        let age = t - shot;
        if age < 0.0 && age > -0.9 * d.beat {
            // it covers what it has for ears, and waits
            let u = ss(-0.9 * d.beat, -0.6 * d.beat, age);
            let mut low = Hop::with(hop::FOLD).squash(1.14, 0.84);
            low.arm = 1.0;
            low.hand = (-7.0, -26.0);
            low.neck = 0.55;
            low.lean = 0.12 * side;
            low.off = (h.off.0, h.off.1 - 4.0);
            h = Hop::between(&h, &low, u);
        } else if (0.0..0.5).contains(&age) {
            let u = age / 0.5;
            let mut up = Hop::with(hop::TUCK);
            up.off = (0.0, if i == 0 { 14.0 } else { 26.0 } * 4.0 * u * (1.0 - u));
            h = Hop::between(&up, &h, ss(0.75, 1.0, u));
        }
    }
    h
}

/// The enemy in it.
pub(super) fn mutt(d: &Circus, t: f64, idle: &Mutt, wind: (f64, f64)) -> Option<Mutt> {
    if let Some((t0, t1, _)) = d.fire.filter(|f| t >= f.0) {
        if t < t1 {
            // out: long, and all ears
            let mut m = idle.ears(Ears::Half, Ears::Half).blown((wind.0 * 1.3, wind.1));
            (m.sx, m.sy) = (1.26, 0.8);
            m.turn = -d.side * TAU * 1.5 * (t - t0) / (t1 - t0).max(1e-3);
            return Some(m);
        }
        let age = t - t1;
        if age < 0.7 {
            let q = dmath::exp(-age / 0.1);
            let mut m = idle.ears(Ears::Over, Ears::Over);
            (m.sx, m.sy) = (1.0 - 0.26 * q, 1.0 + 0.2 * q);
            m.wag = 0.0;
            return Some(m);
        }
        return None;
    }
    if let Some((t0, t1)) = d.panic.filter(|p| t >= p.0) {
        let mut m = idle.ears(Ears::Alert, Ears::Alert).blown((wind.0, wind.1.min(0.0)));
        m.runs = 1.0;
        m.wag = 0.0;
        m.off.1 = 2.0 * dmath::sin(TAU * t * 9.0).abs();
        if t > t0 + 0.75 * (t1 - t0) {
            m.runs = 0.4;
        }
        return Some(m);
    }
    if let Some((t0, t1)) = d.toss.filter(|p| t >= p.0) {
        let u = ((t - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
        let mut m = idle.ears(Ears::Half, Ears::Half).blown(wind);
        m.runs = 0.8;
        m.turn = d.side * TAU * u;
        (m.sx, m.sy) = (0.92, 1.1);
        return Some(m);
    }
    if let Some((t0, _, _)) = d.rise.filter(|p| t >= p.0) {
        // its feet still walk
        let first = t - t0 < 0.3;
        let mut m = if first {
            idle.ears(Ears::Alert, Ears::Alert)
        } else {
            idle.ears(Ears::Half, Ears::Half)
        };
        m.runs = 0.85;
        m.wag = 0.0;
        if let Some(h) = d.hup {
            let a = t - h;
            if (0.0..0.4).contains(&a) {
                let q = dmath::exp(-a / 0.08);
                (m.sx, m.sy) = (1.0 + 0.16 * q, 1.0 - 0.18 * q);
            }
        }
        return Some(m);
    }
    if let Some((at, _)) = d.land.filter(|l| t >= l.0) {
        // is that all? It wags its tail
        let mut m = idle.ears(Ears::Half, Ears::Hang);
        m.wag = if t - at > 0.3 { 1.6 } else { 0.0 };
        m.tail = 1.0;
        return Some(m);
    }
    if let Some((at, _)) = d.boom
        && t >= at
    {
        let mut m = idle.ears(Ears::Over, Ears::Over);
        m.paws = 1.0;
        m.front = (12.0, -15.0);
        (m.sx, m.sy) = (1.1, 0.88);
        m.tail = 0.0;
        m.wag = 0.0;
        return Some(m);
    }
    (t >= d.thud()).then(|| {
        let mut m = idle.ears(Ears::Alert, Ears::Alert);
        m.wag = 0.0;
        m.tail = 0.1;
        m
    })
}

/// In the barrel nobody sees it.
pub(super) fn ball(d: &Circus, t: f64) -> Option<Ball> {
    let hidden = d.load.is_some_and(|l| t >= l) && t < d.fired();
    hidden.then(Ball::gone)
}

/// In the air over everybody: shots, smoke, the speck.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = s.st.circuses.iter().rev().find(|d| d.t0 <= s.t) else {
        return;
    };
    let z = s.size(s.foe);
    dust_ring(pen, s.cam(), d.gun, s.t - d.thud(), 0.5, 11, 1.7, 77);
    if let Some((t0, t1)) = d.boom
        && s.t >= t0
    {
        let m = mouth(s, d);
        bang(s, d, pen, t0, m, 1.0);
        // one flea
        let gone = d.rise.map_or(f64::MAX, |r| r.0);
        if s.t < t1 {
            let u = (s.t - t0) / (t1 - t0).max(1e-3);
            let a = s.px(d.mouth, 1.0);
            let b = s.foe_px();
            let c = lerp_p(a, (b.0, b.1 - 30.0 * z), u);
            let c = (c.0, c.1 - 74.0 * 4.0 * u * (1.0 - u));
            for j in 1..5 {
                let v = (u - 0.05 * f64::from(j)).max(0.0);
                let q = lerp_p(a, (b.0, b.1 - 30.0 * z), v);
                let q = (q.0, q.1 - 74.0 * 4.0 * v * (1.0 - v));
                pen.obj(&Mask::ell(q, 1.6, 1.6, 0.0), CREAM, None, (0, 0), 1);
            }
            sprite("speck").draw(pen, &Fit::at(c).scaled(1.6).mirrored(d.side > 0.0));
        } else if s.t < gone {
            let c = s.foe_px();
            let hop = 5.0 * dmath::sin(PI * ((s.t - t1) / d.beat).rem_euclid(1.0));
            sprite("speck").draw(
                pen,
                &Fit::at((c.0 + 2.0, c.1 - (32.0 + hop) * z))
                    .scaled(1.6)
                    .mirrored(d.side > 0.0),
            );
        }
    }
    if let Some((t0, _, _)) = d.rise
        && glass(s, d).is_none()
        && d.lens.is_none_or(|l| s.t < l)
        && s.t >= t0
    {
        // two hands under it, too small to be believed
        let c = s.foe_px();
        sprite("speck").draw(pen, &Fit::at((c.0, c.1 + 33.0 * z)).scaled(1.6));
    }
    if let Some((t0, t1, to)) = d.fire
        && s.t >= t0
    {
        let a = {
            let f = gun(s, d);
            f.map_or(s.px(d.mouth, 1.0), |f| {
                let m = Aim::Mid.bore().0;
                f.p((m.0, m.1 + RISE))
            })
        };
        bang(s, d, pen, t0, a, 1.5);
        // it smokes as it goes
        for i in 0..7_u64 {
            let at = t0 + (t1 - t0) * (0.12 + 0.13 * i as f64);
            let age = s.t - at;
            if (0.0..0.5).contains(&age) {
                let u = age / 0.5;
                let q = s.was(1 - s.k, at);
                let c = s.px(q, R + 0.9);
                puff(pen, (c.0, c.1 - 14.0 * u), 9.0 * (1.0 - 0.5 * u), SMOKE, 1.0 - u);
            }
        }
        let age = s.t - t1;
        if (0.0..0.24).contains(&age) {
            let r = 40.0 * (0.6 + 0.4 * ss(0.0, 0.05, age)) * (1.0 - ss(0.15, 0.24, age));
            star(pen, s.px(to, R), 0.5 * r, r, 11, 0.4, PINK, 0.55);
        }
        dust_ring(pen, s.cam(), to, age, 0.5, 11, 1.4, 501);
        // and after it has come to rest
        if (0.2..1.9).contains(&age) {
            let c = s.foe_px();
            for i in 0..2 {
                let u = (age * 1.4 + 0.5 * f64::from(i)).rem_euclid(1.0);
                puff(
                    pen,
                    (
                        c.0 + z * (6.0 * dmath::sin(5.0 * u + f64::from(i)) - 4.0),
                        c.1 - z * (28.0 + 30.0 * u),
                    ),
                    z * (3.0 + 5.0 * u),
                    mix(SMOKE, INK, 0.25),
                    (1.0 - u) * (1.0 - ss(1.5, 1.9, age)),
                );
            }
        }
    }
}

/// BOOM, minus one, BOOM.
pub(super) fn words(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = s.st.circuses.iter().rev().find(|d| d.t0 <= s.t) else {
        return;
    };
    let mut boom = |t0: f64, long: f64, top: Option<f64>, cell: f64, col| {
        let age = s.t - t0;
        if (0.0..long).contains(&age) {
            let k = pop((age / 0.1).min(1.0)) * (1.0 - ss(long - 0.1, long, age));
            let c = s.px(d.gun, 1.0);
            let jolt = |n: usize| {
                (
                    0.0,
                    6.0 * dmath::sin(44.0 * age + 2.0 * n as f64) * dmath::exp(-6.0 * age),
                )
            };
            word(
                pen,
                "BOOM!",
                (180.0 + 0.45 * (c.0 - 180.0), top.unwrap_or((c.1 - 104.0).max(158.0))),
                cell * k,
                col,
                jolt,
            );
        }
    };
    if let Some(b) = d.boom {
        boom(b.0, d.beat, None, 6.0, [WHITE, GOLD]);
    }
    if let Some(f) = d.fire {
        boom(f.0, 1.1, Some(66.0), 9.0, [WHITE, PINK]);
    }
    if let Some((t0, _)) = d.land {
        let age = s.t - t0;
        let long = 1.75 * d.beat;
        if (0.0..long).contains(&age) {
            let k = pop((age / 0.14).min(1.0)) * (1.0 - ss(long - 0.1, long, age));
            let c = s.foe_px();
            word(
                pen,
                "-1",
                (c.0.clamp(80.0, 280.0), (c.1 - 104.0).max(165.0)),
                12.0 * k,
                [mix(PINK, WHITE, 0.4), PINK],
                still,
            );
        }
    }
}
