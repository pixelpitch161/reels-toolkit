//! MY DOG HAS FLEAS: everything round the two while the flea bites and the dog scratches: the outline the flea leaves on the
//! lump, the star where the paw lands, the dots of the way the enemy flew, tufts of fur, dust, the four words.

use bf_core::dmath::{self, PI};
use bf_picture::camera::V3;
use bf_picture::scene::R_BALL as R;

use super::acts::{CONTACT, LUMP};
use super::hop;
use super::ink::{
    CREAM, Fit, GOLD, INK, Mask, P2, PINK, PLUM, Pen, ROSE, W2, WHITE, dust_ring, lerp2, mix, pop, puff, rnd, ss, star,
    still, word,
};
use super::scene::{Scene, add, mul, norm, sub};
use super::story::Kick;

/// Where the flea sits, from the enemy's middle.
fn seat(side: f64) -> P2 {
    (-4.0 * side, -57.0)
}

/// Where the lump is that the paw is for.
fn lump(side: f64) -> P2 {
    (LUMP.0 * side, LUMP.1)
}

/// How long fur lies about, in beats.
const FUR: f64 = 8.0;

/// A tuft of fur: a clump of hairs.
fn tuft(pen: &mut Pen<'_>, c: P2, k: f64, th: f64, col: V3) {
    if k < 0.1 {
        return;
    }
    let hairs = [(-7.0, -1.0), (-3.0, -5.0), (1.5, -6.0), (7.0, -3.0)];
    let f = Fit::at(c).scaled(k).turned(0.6 * dmath::sin(th));
    let mut m = Mask::default();
    for tip in hairs {
        m = m.or(&f.line(&[(0.0, 3.0), (0.6 * tip.0, 0.3 * tip.1 + 1.0), tip], 2.2));
    }
    pen.obj(&m, mix(col, WHITE, 0.4), Some(col), (-1, 0), 1);
}

/// The tufts of one kick: where each is (ring frame, height), how big, how it is turned.
fn tufts(s: &Scene<'_>, k: &Kick, n: usize) -> Vec<(W2, f64, f64, f64)> {
    let age = s.t - k.t;
    if age < 0.0 || age > FUR * s.beat || k.half {
        return Vec::new();
    }
    let left = 1.0 - ss((FUR - 0.6) * s.beat, FUR * s.beat, age);
    (0..3)
        .map(|i| {
            let id = 31 * n as u64 + i;
            let g = std::f64::consts::TAU * rnd(id, 1);
            let far = 0.7 + 0.9 * rnd(id, 2);
            let land = 0.42 + 0.2 * rnd(id, 3);
            let u = (age / land).min(1.0);
            let to = add(k.at, [dmath::cos(g) * far, dmath::sin(g) * far]);
            let h = (1.8 * (1.0 - u) + 4.0 * u * (1.0 - u)).max(0.0);
            (lerp2(k.at, to, u), h, left * (0.8 + 0.4 * rnd(id, 4)), g + 7.0 * u)
        })
        .collect()
}

/// On the floor, under everything.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let from = s.st.kicks.partition_point(|k| k.t < s.t - FUR * s.beat);
    for (n, k) in s.st.kicks.iter().enumerate().skip(from) {
        if k.t > s.t {
            break;
        }
        let age = s.t - k.t;
        // the way it flew: dots, the oldest go first
        let gone = s.t - k.t1 - 0.25 * s.beat;
        if k.body != 2 && gone < 0.5 * s.beat {
            let now = ((age - CONTACT) / (k.t1 - k.t - CONTACT).max(0.05)).clamp(0.0, 1.0);
            let far = norm(sub(k.to, k.at)) * 36.0;
            let n = (far / 11.0).ceil().max(1.0);
            let off = (gone / (0.5 * s.beat)).max(0.0);
            for i in 1..n as usize {
                let u = i as f64 / n;
                if u > now - 0.04 || u < off {
                    continue;
                }
                let c = s.px(lerp2(k.at, k.to, u), R + 0.5 * dmath::sin(PI * u));
                pen.obj(&Mask::ell(c, 3.4, 3.4, 0.0), PINK, Some(PLUM), (-1, -1), 1);
            }
        }
        for (q, h, size, th) in tufts(s, k, n) {
            if h <= 0.05 {
                tuft(pen, s.px(q, 0.02), size, th, s.coat.ear());
            }
        }
        // where it braked
        if k.body != 2 && !(k.body == 1 && k.foot == 0) {
            let since = s.t - k.t1;
            let u = mul(k.u, 1.0);
            let a = 0.8 * (1.0 - ss(1.5 * s.beat, 3.0 * s.beat, since));
            if since > 0.0 && a > 0.02 {
                let long = 0.8 * ss(0.0, 0.12, since);
                for y in [-0.16, 0.16] {
                    let side = mul([-u[1], u[0]], y);
                    let b = add(k.to, side);
                    let l = [s.px(sub(b, mul(u, long + 0.3)), 0.01), s.px(sub(b, mul(u, 0.3)), 0.01)];
                    pen.glaze(&Mask::line(&l, 4.0), INK, 0.6 * a);
                    pen.glaze(&Mask::line(&l, 2.0), ROSE, a);
                }
            }
        }
    }
    // a miss: the dust of nothing
    for m in &s.st.misses {
        dust_ring(pen, s.cam(), m.1, s.t - m.0, 0.4, 7, 0.8, (m.0 * 50.0) as u64);
    }
}

/// In the air, over everybody.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let foe = s.foe_px();
    let z = s.size(s.foe);
    let fit = Fit::at(foe).scaled(z);
    // the flea has just gone; its outline has not
    if let Some(i) = s.st.itch(s.t)
        && i.body != 2
        && let Some(l) = s.st.leaps.iter().rev().find(|l| l.what == 2 && l.t0 <= s.t)
        && l.t0 >= i.cock - 0.01
        && s.t < i.paw + 0.2
    {
        let q = seat(i.side);
        let at = if s.t < i.paw {
            fit.p(q)
        } else {
            let was = s.px(s.was(1 - s.k, i.paw), R);
            (was.0 + z * q.0, was.1 + z * q.1)
        };
        let a = 1.0 - ss(0.04, 0.2, s.t - i.paw);
        hop::ghost(pen, &Fit::at(at).scaled(z), a, (s.t * 24.0) as usize);
    }
    for (n, k) in s.st.kicks.iter().enumerate() {
        let age = s.t - k.t;
        if !(0.0..1.2).contains(&age) {
            continue;
        }
        for (q, h, size, th) in tufts(s, k, n) {
            if h > 0.05 {
                tuft(pen, s.px(q, h), size * 1.2, th, s.coat.ear());
            }
        }
        if k.body == 2 {
            continue;
        }
        let side = k.leg_side();
        // it hits itself
        if age < 0.2 {
            let c = if age < CONTACT {
                fit.p(lump(side))
            } else {
                let was = s.px(k.at, R);
                (was.0 + z * lump(side).0, was.1 + z * lump(side).1)
            };
            let big = if k.half { 0.72 } else { 1.0 };
            let r = big * (17.0 + 16.0 * ss(0.0, 0.05, age)) * (1.0 - ss(0.13, 0.2, age));
            star(pen, c, 0.48 * r, r, 9, 0.3 + 0.2 * side, PINK, 0.55);
        }
        // and the ropes
        dust_ring(pen, s.cam(), k.to, s.t - k.t1, 0.36, 7, 0.9, 900 + n as u64);
    }
    // a bite: two small teeth of light
    if let Some(i) = s.st.itch(s.t) {
        let age = s.t - i.t;
        if age < 0.16 {
            let r = 13.0 * (1.0 - age / 0.16) + 3.0;
            star(pen, fit.p(lump(i.side)), 0.4 * r, r, 4, 0.785, WHITE, 0.0);
        }
    }
    // every stroke of the strings puts the enemy's paw on the floor
    if let Some(d) = s.st.perches.iter().rev().find(|d| d.t <= s.t) {
        for q in d.strokes.iter().filter(|q| q.2 && q.1 == 0) {
            let age = s.t - q.0;
            if (0.0..0.24).contains(&age) {
                let side = s.st.itch(s.t).map_or(1.0, |i| i.side);
                let c = fit.p((31.0 * side, 34.0));
                for (x, k) in [(-1.0, 0.8), (1.0, 1.0)] {
                    let far = 5.0 + 60.0 * age;
                    puff(
                        pen,
                        (c.0 + x * far, c.1 + 1.0 - 14.0 * age),
                        4.5 * k * (1.0 - age / 0.3),
                        CREAM,
                        1.0 - age / 0.3,
                    );
                }
            }
        }
    }
}

/// MY. DOG. HAS. FLEAS! Over the first kick only: after that everybody can sing it.
pub(super) fn words(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(i) = s.st.itches.first() else { return };
    let Some(l) = s.st.leaps.iter().rev().find(|l| l.t1 <= i.t + 0.02) else {
        return;
    };
    let end = i.paw + 1.1 * s.beat;
    if i.off.is_some() || !(l.t0..end).contains(&s.t) {
        return;
    }
    // a line of a song, a word a beat, up where the crowd is; the last word is the kick
    let out = 1.0 - ss(end - 0.12, end, s.t);
    let line = [("MY", l.t0, -64.0), ("DOG", i.t, -9.0), ("HAS", i.cock, 56.0)];
    for (text, t0, x) in line {
        let k = pop(((s.t - t0) / 0.12).clamp(0.0, 1.0)) * out;
        if s.t >= t0 {
            word(pen, text, (180.0 + x, 40.0), 3.0 * k, [WHITE, CREAM], still);
        }
    }
    if s.t >= i.paw {
        let age = s.t - i.paw;
        let k = pop((age / 0.12).min(1.0)) * out;
        let jolt = |n: usize| (0.0, 4.0 * dmath::sin(40.0 * age + n as f64) * dmath::exp(-7.0 * age));
        word(
            pen,
            "FLEAS!",
            (180.0, 74.0),
            5.0 * k,
            [mix(PINK, WHITE, 0.4), PINK],
            jolt,
        );
    }
}

/// Up on the ropes with its strings: what it plays leaves them.
pub(super) fn notes(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(d) = s.st.perches.iter().rev().find(|d| d.t <= s.t) else {
        return;
    };
    for q in d.strokes.iter().filter(|q| q.1 < 2) {
        note(pen, s, s.t - q.0, q.1 == 0, q.0);
    }
}

/// One note that leaves its strings, `age` seconds after the stroke at `t0`: they go to the left and the right by turns.
pub(super) fn note(pen: &mut Pen<'_>, s: &Scene<'_>, age: f64, down: bool, t0: f64) {
    if !(0.0..0.5).contains(&age) {
        return;
    }
    let (me, z) = (s.me_px(), s.size(s.me));
    let u = age / 0.5;
    let way = if ((t0 / (0.5 * s.beat)).round() as i64) % 4 < 2 {
        1.0
    } else {
        -1.0
    };
    let c = (
        me.0 + z * way * (20.0 + 16.0 * u) + 3.0 * dmath::sin(9.0 * u),
        me.1 - z * (26.0 + 30.0 * u),
    );
    let k = z * (1.0 - ss(0.7, 1.0, u)) * pop((age / 0.1).min(1.0));
    if k > 0.2 {
        let m = quaver(&Fit::at(c).scaled(k));
        pen.obj(&m, if down { PINK } else { GOLD }, None, (0, 0), 1);
    }
}

/// A quaver, its head at the fit's origin.
pub(super) fn quaver(f: &Fit) -> Mask {
    f.ell((0.0, 0.0), 3.6, 2.8, -0.4)
        .or(&f.line(&[(3.0, -1.0), (3.0, -12.0)], 1.8))
        .or(&f.line(&[(3.0, -12.0), (7.0, -8.0)], 2.2))
}
