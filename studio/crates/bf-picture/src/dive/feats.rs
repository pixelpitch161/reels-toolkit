//! The specials' forms that are one great thing each: a big fan's five standing waves, the drop from the sky and the
//! leap, the giant's ghost, the sticky charge, the guard's glass dome, the freeze and its block of ice, the swarm's
//! comets, the bank of fog, the tricks and IDENTITY CRISIS's mirror. Written with [`super::fx`]; which special draws which
//! is in [`super::specials`], and what every push shows on top of them in [`super::push`].

use bf_core::dmath;
use bf_stagedive::stage::Sq;

use super::air::{Band, Dome, P3, Panes};
use super::fx::{
    DUST, Fx, MID, Place, Tool, WHITE, along, along_path, angle, behind, bump, dist, ei, eo, lerp, polar, seg, up,
};
use super::geo::Geo;
use super::pen::{INK, mix};
use super::powers::{Motif, Play, Scene, Strike, fan_main, main_dir};
use super::push::touch;
use super::rounds::quake;
use crate::bold::px::rnd;
use crate::camera::V3;

/// Frost, and the deeper blue inside ice.
const FROST: V3 = [206.0, 244.0, 255.0];
const ICE: V3 = [116.0, 190.0, 240.0];
/// Dark iron and its lit edge.
const IRON: V3 = [70.0, 72.0, 88.0];

/// How much colour a colour has, 0 to 1.
fn chroma(c: V3) -> f64 {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    (hi - lo) / hi.max(1.0)
}

/// The colour a special of the play `p` burns in: the fighter's own, or its power's where that is the bolder, at its
/// full strength.
pub(super) fn burns(scene: &Scene, p: &Play) -> V3 {
    let own = scene.color(p.who);
    let look = p.look.map_or(own, |l| {
        if chroma(l.hi) > chroma(l.col) + 0.3 {
            l.hi
        } else {
            l.col
        }
    });
    let col = if chroma(look) > chroma(own) { look } else { own };
    let (hi, lo) = (col[0].max(col[1]).max(col[2]), col[0].min(col[1]).min(col[2]));
    // up to full brightness, and part of what greys it taken out
    let off = lo * 0.8 * (chroma(col) / 0.35).min(1.0);
    col.map(|c| (c - off) * 250.0 / (hi - off).max(1.0))
}

/// `col`, but a violet or a blue as dark to the eye as the boards goes to a light gold: on them it would be lost.
fn off_boards(col: V3) -> V3 {
    if col[2] > col[1] + 60.0 && col[0] > 90.0 {
        mix(col, [244.0, 168.0, 52.0], 0.85)
    } else {
        col
    }
}

/// Cracks full of light in the boards round `at`, out to `r`, `a` strong.
fn crater(fx: &mut Fx, at: (f64, f64), r: f64, col: V3, a: f64, seed: u64) {
    if a <= 0.0 {
        return;
    }
    fx.scorch(at, 0.9 * r, a.min(1.0), seed);
    for i in 0..9u64 {
        let mut an = (i as f64 + 0.6 * rnd(seed, i)) * dmath::TAU / 9.0;
        let mut p = polar(at, an, 0.16 * r);
        let long = r * (0.62 + 0.38 * rnd(seed, 20 + i)) / 4.0;
        for j in 0..4u64 {
            an += 0.9 * (rnd(seed + i, 40 + j) - 0.5);
            let q = polar(p, an, long);
            let w = 9.0 - 2.0 * j as f64;
            fx.floor().line(p, q, w + 4.0, INK, 0.8 * a.min(1.0));
            let mut pen = fx.light();
            pen.line(p, q, w, col, 0.7 * a);
            pen.line(p, q, 0.36 * w, WHITE, 0.45 * a);
            p = q;
        }
    }
}

/// Big fan: five great plumes of sound stand up off the boards and burst out in a half circle, like a peacock's fan, each
/// with its eye, its light on the boards and the dust it pushes before it.
pub(super) fn big_fan(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64) {
    if !(-0.14..0.64).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let col = burns(scene, p);
    // (a pale one takes some of its side's colour, or its plumes would be plain white)
    let col = if chroma(col) < 0.3 {
        mix(col, scene.ring(p.who), 0.38)
    } else {
        col
    };
    let main = fan_main(p, s);
    let grow = eo(seg(age, -0.14, 0.10)) * (1.0 + 0.10 * eo(seg(age, 0.10, 0.6)));
    let left = 1.0 - ei(seg(age, 0.12, 0.60));
    for (i, d) in [main.ccw().ccw(), main.ccw(), main, main.cw(), main.cw().cw()]
        .into_iter()
        .enumerate()
    {
        let ang = scene.ang(d);
        let c = if i % 2 == 0 { col } else { mix(col, WHITE, 0.32) };
        fx.lane(
            polar(me, ang, 30.0),
            polar(me, ang, 60.0 + 190.0 * grow),
            150.0 * grow,
            c,
            1.0 * left,
        );
        plume(fx, me, ang, 236.0 * grow, c, col, left);
        // one wave of it runs on
        let q = seg(age, -0.02, 0.44);
        if q > 0.0 && q < 1.0 {
            fx.arc3(
                up(me, 20.0 + 26.0 * q),
                110.0 + 190.0 * eo(q),
                ang - 0.30,
                ang + 0.30,
                4.0 + 13.0 * (1.0 - q),
                mix(c, WHITE, 0.2),
                ((1.0 - q) * 2.2).min(1.0),
            );
        }
        let q = seg(age, -0.02, 0.6);
        if q > 0.0 {
            for k in [-0.2, 0.2] {
                let at = polar(me, ang + k, 104.0 + 200.0 * eo(q));
                fx.puff(up(at, 9.0 + 12.0 * q), 25.0, DUST, q, i as u64 * 3 + 2);
            }
            let from = up(polar(me, ang, 90.0), 30.0);
            fx.embers(from, ang, age, 0.6, 6, 430.0, mix(c, WHITE, 0.4), 40 + i as u64);
        }
        // the Flugelhorn's are its own feathers
        if matches!(p.look.map(|l| l.motif), Some(Motif::Wings)) && age > 0.0 {
            let u = seg(age, 0.0, 0.64);
            let v = i as f64 - 2.0;
            let at = up(polar(me, ang + 0.16, 130.0 + 170.0 * eo(u)), 70.0 + 40.0 * bump(u));
            feather(fx, at, ang + age * 4.0 * v, 1.0 - ei(u), mix(col, WHITE, 0.5));
        }
    }
    fx.pool(me, 130.0, col, 0.9 * (1.0 - seg(age, 0.0, 0.4)));
    fx.flash(up(me, 90.0), col, 1.2, 170.0, age);
}

/// One plume of a big fan: a leaf of light rising off the boards from the mover at `me` out to `r` along `ang`, ribbed,
/// with an eye near its tip.
fn plume(fx: &mut Fx, me: (f64, f64), ang: f64, r: f64, col: V3, deep: V3, a: f64) {
    if r < 70.0 || a <= 0.0 {
        return;
    }
    // a point of the leaf: `u` of the way out, `v` across it (-1 to 1); it rises as it goes, its middle highest
    let wide = |u: f64| 0.13 * r * dmath::pow(bump(0.10 + 0.86 * dmath::pow(u, 1.5)), 0.6) * (0.5 + 1.1 * u);
    let on = |u: f64, v: f64| -> P3 {
        let p = polar(me, ang, lerp(48.0, r, u));
        let p = polar(p, ang + dmath::PI / 2.0, v * wide(u));
        up(p, 6.0 + 78.0 * u * u * (1.0 - 0.35 * v * v))
    };
    let leaf = |k: f64, u0: f64, u1: f64| -> Vec<P3> {
        let side = |v: f64| (0..=9).map(move |i| (lerp(u0, u1, f64::from(i) / 9.0), v));
        side(k)
            .chain(side(-k).collect::<Vec<_>>().into_iter().rev())
            .map(|(u, v)| on(u, v))
            .collect()
    };
    let eye = |k: f64| -> Vec<P3> {
        (0..14)
            .map(|i| {
                let w = f64::from(i) * dmath::TAU / 14.0;
                on(0.77 + 0.13 * k * dmath::cos(w), 0.55 * k * dmath::sin(w))
            })
            .collect()
    };
    let mut panes = vec![
        (leaf(1.0, 0.0, 1.0), col, 0.66 * a),
        (leaf(0.62, 0.04, 0.95), mix(col, WHITE, 0.35), 0.46 * a),
        (eye(1.0), mix(deep, INK, 0.45), 0.85 * a),
        (eye(0.62), mix(deep, WHITE, 0.25), 0.95 * a),
        (eye(0.28), WHITE, a),
    ];
    // its ribs
    for i in 1..5 {
        let u = 0.12 * f64::from(i);
        for v in [-0.9, 0.9] {
            panes.push((
                vec![on(u, 0.0), on(u + 0.13, v), on(u + 0.17, v), on(u + 0.05, 0.0)],
                WHITE,
                0.4 * a,
            ));
        }
    }
    // (whoever stands in it stands before it)
    let mid = polar(me, ang, 60.0);
    fx.panes(
        (mid.0, mid.1 - 34.0, 0.0),
        Panes {
            edge: leaf(1.0, 0.0, 1.0),
            panes,
            glint: 0.35,
        },
    );
    fx.glow(on(0.77, 0.0), 40.0, col, 0.4 * a);
}

/// A feather with its middle at `at`, its quill turned by `roll`, about 60 long at `size` 1.
fn feather(fx: &mut Fx, at: P3, roll: f64, size: f64, col: V3) {
    if size < 0.05 {
        return;
    }
    let q = |x: f64, y: f64| (x * size, (y + 0.006 * x * x) * size);
    let mut f = Tool::new(Place::facing(at, roll));
    f.slab(
        &[
            q(-22.0, 0.0),
            q(-14.0, 9.0),
            q(4.0, 13.0),
            q(22.0, 9.0),
            q(34.0, 0.0),
            q(20.0, -7.0),
            q(12.0, -4.0),
            q(9.0, -10.0),
            q(-6.0, -9.0),
            q(-10.0, -5.0),
            q(-14.0, -7.0),
        ],
        col,
    )
    .taper(
        &[q(-36.0, 0.0), q(0.0, 0.0), q(30.0, 0.0)],
        1.8 * size,
        0.8 * size,
        mix(col, INK, 0.45),
    );
    fx.tool(f);
}

/// How high a dropped thing starts, how long it falls (seconds), and how high its foot is on a fighter's head.
const SKY: (f64, f64, f64) = (700.0, 0.34, 82.0);

/// Drop: each marked square is hit from the sky as its push lands: a shadow grows on it, a streak comes down, and
/// something heavy of the fighter's own slams into the boards.
pub(super) fn drops(fx: &mut Fx, scene: &Scene, p: &Play, leap: bool, t: f64) {
    let col = burns(scene, p);
    // it aims once the mover is on the square it fires from
    let aim = p.strikes.first().map_or(p.t_start, |s| s.ready.max(p.t_start));
    for (i, &m) in p.marked.iter().enumerate() {
        let near = |q: Sq| (q.c - m.c).abs().max((q.r - m.r).abs()) <= 1;
        // one a beat, each with the strike its own beat brought
        let own = p.t_one + i as f64 * p.beat;
        // (what puts someone out is struck a beat early)
        let early = |s: &&Strike| p.marked.len() == 1 || (-1.2 * p.beat..0.4 * p.beat).contains(&(s.t - own));
        let rank = |s: &Strike| (!s.hits.iter().any(|h| h.at == m), (s.t - own).abs());
        let strike = (p.strikes.iter())
            .filter(|s| s.hits.iter().any(|h| near(h.at)))
            .filter(early)
            .min_by(|a, b| {
                let (a, b) = (rank(a), rank(b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            });
        let land = strike.map_or(own, |s| s.t);
        let unseen = Strike {
            t: land,
            ready: aim,
            ..Strike::default()
        };
        // (the thing falls at its own pace; only its shadow is pressed into the time since its mover was ready)
        let by = strike.unwrap_or(&unseen);
        let (age, falling) = (by.age(t, 0.6), by.age(t, SKY.1));
        let at = scene.at(m);
        if t >= aim && t < land {
            // the shadow of what comes, and the light round it closing in
            let u = seg(age, -0.6, 0.0).max(0.12 * seg(t, aim, aim + 0.3));
            fx.pool(at, 60.0 + 50.0 * u, col, 0.5 + 0.7 * u);
            for (k, a) in [(1.0, 0.22), (0.82, 0.28), (0.62, 0.34)] {
                fx.floor()
                    .disc(at, (16.0 + 44.0 * u) * k, [10.0, 6.0, 18.0], a + 0.4 * a * u);
            }
        }
        // (the leaper itself is what lands: [`leap`]; where it could not, a ghost of it does)
        if leap && p.strikes.iter().any(|s| !s.leapt.is_empty()) {
            continue;
        }
        let on = (strike.and_then(|s| s.hits.iter().find(|h| h.at == m)).map(|h| h.who)).or_else(|| scene.on(m, land));
        let still = age > 0.0 && scene.on(m, t).is_some();
        falls(fx, at, p, (col, leap), (on.is_some(), still), falling, i as u64);
        if age >= 0.0 {
            slam(fx, at, on.map_or(col, |f| scene.ring(f)), col, age, 13 + i as u64);
        }
    }
}

/// What slams down at `at`: the crater of light, the ring of dust, the boards jumping, a column of light.
fn slam(fx: &mut Fx, at: (f64, f64), ring: V3, col: V3, age: f64, seed: u64) {
    if !(0.0..1.0).contains(&age) {
        return;
    }
    quake(fx, at, 190.0, ring, age, seed);
    crater(fx, at, 118.0, col, 1.0 - seg(age, 0.3, 0.95), seed);
    fx.sparks(up(at, 20.0), mix(col, WHITE, 0.3), 16, age, seed);
    fx.flash(up(at, 70.0), col, 1.6, 150.0, age);
}

/// The heavy thing on its way down onto `at`, its foot stopping on whoever stands there (`on`), then on the boards;
/// off it at once if that one stays (`still`). For a `leap` it is a ghost of the mover itself.
fn falls(
    fx: &mut Fx,
    at: (f64, f64),
    p: &Play,
    (col, leap): (V3, bool),
    (on, still): (bool, bool),
    age: f64,
    seed: u64,
) {
    let (sky, fall, head) = SKY;
    if !(-fall..0.62).contains(&age) {
        return;
    }
    let motif = p.look.map(|l| l.motif);
    let foot = if age < 0.0 {
        let u = seg(age, -fall, 0.0);
        (if on { head } else { 0.0 }) + sky * (1.0 - dmath::pow(u, 1.35))
    } else if on {
        // off the head it lands on, up a little, and down on the boards that one has left
        let u = seg(age, 0.0, 0.3);
        if still {
            head + 120.0 * u
        } else {
            head * (1.0 - u) + 62.0 * bump(u)
        }
    } else {
        // it bounces once and stands
        26.0 * bump(seg(age, 0.0, 0.2))
    };
    if age < 0.0 {
        let u = seg(age, -fall, 0.0);
        let pts: Vec<P3> = (0..6)
            .map(|i| up(at, foot + 60.0 + 420.0 * (1.0 - f64::from(i) / 5.0) * (0.4 + 0.6 * u)))
            .collect();
        fx.trail(&pts, 78.0, col, 0.55);
        for (x, long) in [(-52.0, 260.0), (-34.0, 380.0), (36.0, 420.0), (54.0, 240.0)] {
            let from = (at.0 + x, at.1);
            fx.trail(
                &[up(from, foot + 60.0 + long), up(from, foot + 60.0)],
                5.0,
                mix(col, WHITE, 0.6),
                0.9,
            );
        }
    }
    let gone = if still {
        seg(age, 0.05, 0.28)
    } else {
        ei(seg(age, 0.48, 0.62))
    };
    if gone < 1.0 {
        let tilt = if age < 0.0 {
            0.16 * dmath::sin(age * 20.0 + seed as f64)
        } else {
            0.3 * dmath::sin(age * 24.0 + 0.4) * (1.0 - seg(age, 0.0, 0.34))
        };
        if leap {
            fx.ghost(up(at, foot + MID), p.who, MID, col, 0.95 * (1.0 - gone));
        } else {
            heavy(fx, (at.0, at.1 + 4.0, foot), motif, col, tilt, 1.0 - gone);
        }
    }
    if gone > 0.0 {
        fx.puff(up(at, foot + 40.0), 52.0, mix(col, WHITE, 0.55), gone, seed);
        fx.chips(up(at, foot + 40.0), None, 0.4 * gone, 0.6, 7, 260.0, col, seed);
    }
}

/// The heavy thing of the fighter whose power is `motif`, its foot at `foot`, turned by `tilt`: a speaker, or what its
/// own special calls for.
fn heavy(fx: &mut Fx, foot: P3, motif: Option<Motif>, col: V3, tilt: f64, k: f64) {
    let (dark, light) = (mix(col, INK, 0.42), mix(col, WHITE, 0.35));
    // (its middle is 42 over its foot, and it turns about that)
    let mut b = Tool::new(Place::facing((foot.0, foot.1, foot.2 + 42.0 * k), tilt));
    let q = |x: f64, y: f64| (x * k, (y - 42.0) * k);
    let steel = [206.0, 210.0, 224.0];
    match motif {
        Some(Motif::Lance | Motif::Rests) => {
            // an iron weight with its ring
            b.taper(
                &[
                    q(-14.0, 66.0),
                    q(-18.0, 86.0),
                    q(0.0, 98.0),
                    q(18.0, 86.0),
                    q(14.0, 66.0),
                ],
                6.0 * k,
                6.0 * k,
                steel,
            )
            .metal()
            .slab(
                &[q(-52.0, 0.0), q(52.0, 0.0), q(36.0, 70.0), q(-36.0, 70.0)],
                mix(IRON, col, 0.22),
            )
            .slab(&[q(-49.0, 14.0), q(49.0, 14.0), q(45.0, 32.0), q(-45.0, 32.0)], col)
            .slab(
                &[q(-36.0, 70.0), q(36.0, 70.0), q(28.0, 79.0), q(-28.0, 79.0)],
                mix(IRON, WHITE, 0.3),
            );
        }
        Some(Motif::Drumheads) => {
            // a bass drum on its side
            b.oval(q(0.0, 6.0), 54.0 * k, 17.0 * k, steel)
                .slab(&[q(-54.0, 8.0), q(54.0, 8.0), q(54.0, 62.0), q(-54.0, 62.0)], col);
            for i in 0..4 {
                let x = -42.0 + 28.0 * f64::from(i);
                b.rod(q(x - 7.0, 10.0), q(x + 7.0, 60.0), 2.2 * k, light);
            }
            b.oval(q(0.0, 64.0), 56.0 * k, 21.0 * k, steel).metal().oval(
                q(0.0, 66.0),
                48.0 * k,
                16.0 * k,
                [250.0, 244.0, 230.0],
            );
        }
        Some(Motif::Steamroller) => {
            // a cannon ball, its fuse alight
            b.dot(q(0.0, 42.0), 43.0 * k, mix(IRON, col, 0.12))
                .oval(q(-14.0, 58.0), 11.0 * k, 7.0 * k, [226.0, 228.0, 240.0])
                .slab(&[q(6.0, 76.0), q(22.0, 70.0), q(28.0, 82.0), q(12.0, 89.0)], IRON)
                .taper(
                    &[q(20.0, 84.0), q(28.0, 96.0), q(42.0, 100.0)],
                    3.0 * k,
                    2.4 * k,
                    [236.0, 206.0, 150.0],
                )
                .dot(q(44.0, 102.0), 9.0 * k, col)
                .hot();
            fx.glow((foot.0 + 44.0, foot.1, foot.2 + 120.0 * k), 34.0, col, 0.7);
        }
        Some(Motif::Pipes) => {
            // an organ's biggest pipe
            b.slab(
                &[q(-10.0, 0.0), q(10.0, 0.0), q(26.0, 34.0), q(-26.0, 34.0)],
                mix(steel, col, 0.35),
            )
            .slab(
                &[q(-26.0, 32.0), q(26.0, 32.0), q(26.0, 128.0), q(-26.0, 128.0)],
                mix(steel, col, 0.2),
            )
            .metal()
            .slab(&[q(-15.0, 40.0), q(15.0, 40.0), q(11.0, 54.0), q(-11.0, 54.0)], INK)
            .rod(q(-28.0, 36.0), q(28.0, 36.0), 4.0 * k, col)
            .oval(q(0.0, 128.0), 27.0 * k, 9.0 * k, [40.0, 38.0, 56.0]);
        }
        Some(Motif::WreckingBall) => {
            // a stage lantern torn off its cable
            b.taper(
                &[q(4.0, 92.0), q(-10.0, 116.0), q(12.0, 138.0), q(2.0, 158.0)],
                3.0 * k,
                2.0 * k,
                IRON,
            )
            .taper(
                &[
                    q(-46.0, 38.0),
                    q(-42.0, 82.0),
                    q(0.0, 94.0),
                    q(42.0, 82.0),
                    q(46.0, 38.0),
                ],
                5.0 * k,
                5.0 * k,
                steel,
            )
            .slab(
                &[q(-40.0, 8.0), q(40.0, 8.0), q(26.0, 74.0), q(-26.0, 74.0)],
                mix(IRON, col, 0.18),
            )
            .slab(&[q(-34.0, 36.0), q(34.0, 36.0), q(31.0, 48.0), q(-31.0, 48.0)], col)
            .oval(q(0.0, 8.0), 42.0 * k, 14.0 * k, light)
            .hot();
            fx.glow((foot.0, foot.1, foot.2), 90.0, col, 0.55);
        }
        Some(Motif::Swan) => {
            // a flight case, its lid's catches shining
            b.slab(&[q(-56.0, 0.0), q(56.0, 0.0), q(56.0, 66.0), q(-56.0, 66.0)], dark)
                .slab(&[q(-56.0, 66.0), q(56.0, 66.0), q(48.0, 82.0), q(-48.0, 82.0)], col);
            for y in [2.0, 42.0, 65.0] {
                b.rod(q(-56.0, y), q(56.0, y), 3.4 * k, steel).metal();
            }
            for x in [-55.0, 55.0] {
                b.rod(q(x, 2.0), q(x, 65.0), 3.4 * k, steel);
            }
            for x in [-28.0, 28.0] {
                b.slab(
                    &[q(x - 7.0, 32.0), q(x + 7.0, 32.0), q(x + 7.0, 50.0), q(x - 7.0, 50.0)],
                    light,
                );
            }
        }
        _ => {
            // a speaker, its cone thumping
            b.slab(
                &[q(-46.0, 0.0), q(46.0, 0.0), q(46.0, 92.0), q(-46.0, 92.0)],
                mix(col, INK, 0.2),
            )
            .slab(&[q(-46.0, 92.0), q(46.0, 92.0), q(38.0, 107.0), q(-38.0, 107.0)], light)
            .slab(
                &[q(-39.0, 6.0), q(39.0, 6.0), q(39.0, 86.0), q(-39.0, 86.0)],
                [44.0, 40.0, 58.0],
            )
            .oval(q(0.0, 34.0), 29.0 * k, 26.0 * k, steel)
            .oval(q(0.0, 34.0), 24.0 * k, 21.0 * k, [34.0, 30.0, 46.0])
            .dot(q(0.0, 34.0), 10.0 * k, col)
            .oval(q(0.0, 73.0), 13.0 * k, 10.0 * k, steel)
            .dot(q(0.0, 73.0), 6.0 * k, light);
        }
    }
    fx.tool(b);
}

/// The Tenor Sax's STAGE DIVE: it goes up with a trail of its own light and comes down on its marked square, as the strike
/// lands, as the thing that slams.
pub(super) fn leap(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    let (air, col) = (p.beat / 2.0, burns(scene, p));
    let (Some(&off), Some(&last)) = (s.leapt.first(), s.leapt.last()) else {
        return;
    };
    let me = scene.at(off);
    if (-air..0.1).contains(&age) {
        let left = 1.0 - seg(age, 0.0, 0.1);
        let from = s.t - air;
        // (it ends just short of the ball, so it stays off whoever that one lands on)
        let pts: Vec<P3> = (2..11)
            .rev()
            .filter_map(|i| {
                let was = t - 0.02 * f64::from(i);
                let (at, _) = scene.fighters.ball3(p.who, was.max(from))?;
                Some(behind(at, 8.0))
            })
            .collect();
        fx.trail(&pts, 78.0, col, 0.75 * left);
        fx.trail(&pts, 34.0, WHITE, 0.4 * left);
        if let Some(&at) = pts.last() {
            fx.glow(at, 100.0, col, 0.5 * left);
            fx.lit(at, col, 1.2 * left, 130.0);
        }
        for i in 1..4 {
            let was = t - 0.04 * f64::from(i);
            if let Some((at, r)) = scene.fighters.ball3(p.who, was).filter(|_| was > from) {
                fx.ghost(
                    behind(at, 12.0 + 4.0 * f64::from(i)),
                    p.who,
                    r,
                    col,
                    (0.6 - 0.14 * f64::from(i)) * left,
                );
            }
        }
    }
    // the boards it kicks off from
    let since = age + air;
    if since >= 0.0 {
        fx.dust(me, 90.0, seg(since, 0.0, 0.5), 5);
        fx.shock(me, 120.0, seg(since, 0.0, 0.35), col);
    }
    if age >= 0.0 {
        slam(fx, scene.at(last), scene.ring(p.who), col, age, 19);
    }
}

/// Giant: its own ball and ring swell up behind it, huge, in light, draw breath, and blast everyone away.
pub(super) fn giant(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    if !(-0.6..0.75).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let (col, ring) = (off_boards(burns(scene, p)), scene.ring(p.who));
    let ang = scene.ang(main_dir(p, s));
    let grow = eo(seg(age, -0.6, -0.2));
    // it draws breath, then throws itself forward
    let breath = bump(seg(age, -0.24, 0.02));
    let lunge = eo(seg(age, -0.03, 0.16));
    let left = 1.0 - ei(seg(age, 0.12, 0.6));
    let r = (46.0 + 92.0 * grow) * (1.0 + 0.10 * breath - 0.05 * lunge);
    let back = 74.0 * grow + 22.0 * breath - 46.0 * lunge;
    let mut at = polar(me, ang, -back);
    // (behind its mover, whichever way it blows, and before the LED wall)
    at.1 = at.1.min(me.1 - 30.0).max(6.0);
    let middle = up(at, r * 0.86 + 8.0 * dmath::sin(t * 5.0));
    let a = grow * left;
    // (it stands behind its mover, however high it towers)
    let by = ((middle.1 + middle.2 - me.1 - 2.0) / 2.0).max(0.0);
    fx.ghost(behind(middle, by), p.who, r, col, 0.8 * a);
    if a > 0.05 {
        // one hard rim round it, so it stands off the night and the boards alike
        let page = Place::facing(behind(middle, by), 0.0);
        let rim = (0..=36).map(|i| {
            let an = f64::from(i) * dmath::TAU / 36.0;
            (page.point(polar((0.0, 0.0), an, 1.02 * r)), 4.0)
        });
        fx.band(
            Band {
                pts: rim.collect(),
                col: mix(col, WHITE, 0.25),
                core: 0.35,
                ink: true,
                a: a.min(1.0),
            },
            36,
        );
    }
    fx.glow(middle, 1.1 * r, col, 0.25 * a);
    fx.lit((at.0, at.1 + 60.0, 150.0), col, 1.1 * a, 240.0);
    // its ring, huge, over the boards
    let huge = 92.0 + 78.0 * grow;
    if a > 0.0 {
        fx.floor().ring(me, huge, 22.0, INK, 0.5 * a);
        fx.floor().ring(me, huge, 14.0, ring, 0.9 * a);
        fx.light().ring(me, huge, 14.0, ring, 0.5 * a);
        fx.light().ring(me, huge, 4.0, WHITE, 0.4 * a);
    }
    match p.look.map(|l| l.motif) {
        Some(Motif::Hammer) => shield(fx, me, ang, col, age),
        Some(Motif::Endpin) => {
            let to = s.hits.first().map_or(polar(me, ang, 210.0), |h| scene.at(h.at));
            tongue(fx, me, to, age);
        }
        _ => {}
    }
    if age < 0.0 {
        // the air goes in
        for i in 0..14u64 {
            let u = (t * 2.6 + rnd(3, i)).fract();
            let an = i as f64 * dmath::TAU / 14.0 + rnd(5, i);
            let spot = |u: f64| {
                (
                    middle.0 + dmath::cos(an) * r * (1.9 - 1.1 * u),
                    middle.1 + 12.0,
                    middle.2 + dmath::sin(an) * r * (1.9 - 1.1 * u),
                )
            };
            fx.trail(
                &[spot((u - 0.22).max(0.0)), spot(u)],
                6.0,
                mix(col, WHITE, 0.5),
                grow * bump(u),
            );
        }
        return;
    }
    // the blast: tall waves over its whole front
    let u = seg(age, -0.10, 0.55);
    for j in 0..4u32 {
        let q = seg(u, 0.12 * f64::from(j), 0.62 + 0.12 * f64::from(j));
        if q <= 0.0 || q >= 1.0 {
            continue;
        }
        let far = 74.0 + (330.0 - 30.0 * f64::from(j)) * eo(q);
        let c = if j % 2 == 0 { col } else { mix(col, WHITE, 0.4) };
        fx.standing(
            me,
            far,
            (ang - 0.62, ang + 0.62),
            (108.0 - 14.0 * f64::from(j)) * (0.6 + 0.4 * eo(2.0 * q)),
            c,
            ((1.0 - q) * 2.2).min(1.0),
        );
    }
    fx.lane(
        polar(me, ang, 30.0),
        polar(me, ang, 90.0 + 320.0 * eo(u)),
        260.0,
        col,
        0.55 * left,
    );
    for i in 0..8u64 {
        let q = seg(age, 0.0, 0.7);
        let an = ang + (i as f64 / 7.0 - 0.5) * 1.3;
        let spot = polar(me, an, 90.0 + 330.0 * eo(q) * (0.7 + 0.3 * rnd(8, i)));
        if q > 0.0 {
            fx.puff(up(spot, 10.0 + 16.0 * q), 32.0, DUST, q, 70 + i);
        }
    }
    fx.streaks(
        up(polar(me, ang, 60.0 + 260.0 * eo(u)), MID),
        ang,
        190.0,
        90.0,
        col,
        left,
    );
    fx.flash(up(polar(me, ang, 60.0), 110.0), col, 2.0, 230.0, age);
}

/// The Bass Trumpet's SHIELD CHARGE: a great round shield comes up before the mover and drives on the way `ang`.
fn shield(fx: &mut Fx, me: (f64, f64), ang: f64, col: V3, age: f64) {
    let size = eo(seg(age, -0.42, -0.24)) * (1.0 - ei(seg(age, 0.34, 0.5)));
    if size < 0.05 {
        return;
    }
    // drawn back, then rammed home and on after them
    let d = 58.0 - 16.0 * bump(seg(age, -0.2, 0.0)) + 190.0 * eo(seg(age, 0.0, 0.4));
    let at = polar(me, ang, d);
    // (seen from its side it is narrow)
    let (rx, ry) = (54.0 * size * (0.5 + 0.5 * dmath::sin(ang).abs()), 54.0 * size);
    let (iron, gold) = ([186.0, 194.0, 214.0], [255.0, 206.0, 88.0]);
    let mut tool = Tool::new(Place::facing(up(at, MID + 12.0), 0.10 * dmath::cos(ang)));
    let slice = |a0: f64| -> Vec<(f64, f64)> {
        let rim = (0..=6).map(|i| {
            let a = a0 + f64::from(i) * dmath::PI / 12.0;
            (0.84 * rx * dmath::cos(a), 0.84 * ry * dmath::sin(a))
        });
        [(0.0, 0.0)].into_iter().chain(rim).collect()
    };
    tool.oval((0.0, 0.0), rx, ry, iron)
        .metal()
        .oval((0.0, 0.0), 0.84 * rx, 0.84 * ry, mix(col, INK, 0.12));
    for a in [0.0, dmath::PI] {
        tool.slab(&slice(a), [250.0, 240.0, 220.0]);
    }
    for i in 0..8 {
        let a = (f64::from(i) + 0.5) * dmath::TAU / 8.0;
        tool.dot((0.92 * rx * dmath::cos(a), 0.92 * ry * dmath::sin(a)), 3.6 * size, gold);
    }
    tool.oval((0.0, 0.0), 0.32 * rx, 0.32 * ry, gold)
        .metal()
        .dot((-0.08 * rx, 0.10 * ry), 4.0 * size, WHITE);
    fx.tool(tool);
    if age >= 0.0 {
        fx.streaks(up(at, MID), ang, 120.0, 46.0, col, 1.0 - seg(age, 0.1, 0.4));
    }
}

/// The Bass Clarinet's SLAP TONGUE: a long pink tongue lashes out from `me`, slaps the one at `to` and snaps back.
fn tongue(fx: &mut Fx, me: (f64, f64), to: (f64, f64), age: f64) {
    if !(-0.16..0.4).contains(&age) {
        return;
    }
    let out = if age < 0.0 {
        eo(seg(age, -0.16, 0.0))
    } else {
        1.0 - ei(seg(age, 0.1, 0.4))
    };
    let way = angle(me, to);
    let end = touch(to, way);
    // it bows up over the way there and ripples as it comes back; toward the camera or away it swings out to the side
    let aside = 60.0 * dmath::sin(way).abs();
    let from = polar(me, way, 26.0);
    let at = |u: f64| -> P3 {
        let v = u * out;
        let p = along(from, (end.0, end.1), v);
        let wave = 12.0 * dmath::sin(9.0 * u - 30.0 * age) * u * seg(age, 0.02, 0.2);
        (
            p.0 + aside * bump(v),
            p.1 + 4.0,
            lerp(MID - 8.0, end.2, v) + 52.0 * bump(v) + wave,
        )
    };
    let pink = [255.0, 116.0, 148.0];
    let line = |half: fn(f64) -> f64| -> Vec<(P3, f64)> {
        (0..=14)
            .map(|i| f64::from(i) / 14.0)
            .map(|u| (at(u), half(u)))
            .collect()
    };
    fx.pipe(&line(|u| 12.0 + 7.0 * u), pink, 0.0);
    // its tip, broad and wet, pressed flat as it slaps
    let (tip, flat) = (at(1.0), 1.0 - seg(age, 0.0, 0.12));
    let flat = if age < 0.0 { 0.0 } else { flat };
    let mut end = Tool::new(Place::along(tip, way));
    end.oval((0.0, 0.0), 22.0 - 8.0 * flat, 22.0 + 10.0 * flat, pink)
        .rod((-16.0, 0.0), (6.0, 0.0), 2.2, [206.0, 62.0, 104.0])
        .oval((6.0, 9.0), 4.0, 6.0, [255.0, 214.0, 224.0]);
    fx.tool(end);
    fx.splash(tip, age, 0.5, 6, 260.0, [170.0, 224.0, 255.0], 91);
}

/// Where a sticky charge sits beside the ball at `at`, `r` in radius, that it sends the way `dc`: where the floor's marks
/// keep it from then on ([`super::floor`]).
fn stuck_at(at: (f64, f64), r: f64, dc: i8) -> P3 {
    let side = if dc > 0 { -1.0 } else { 1.0 };
    (at.0 + side * r * 1.42, at.1 + r * 0.52, 12.0)
}

/// Sticky: a glowing charge thrown in an arc splats on by the fighter it is meant for, holds it by strings of its own
/// stuff, and counts: rings close in on it, faster and faster.
pub(super) fn orb(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    let col = burns(scene, p);
    let me = scene.at(s.from);
    let Some((on, dir)) = s.stuck else {
        if let Some(h) = s.hits.first() {
            let at = touch(scene.at(h.at), angle(me, scene.at(h.at)));
            fx.flash(at, col, 1.4, 90.0, age);
            fx.sparks(at, col, 14, age, 3);
        }
        return;
    };
    let (ball, r) = scene.fighters.ball(on, t).unwrap_or((me, Geo::BALL_R));
    let to = stuck_at(ball, r, dir.dc);
    let way = angle(me, (to.0, to.1));
    if (-0.45..0.0).contains(&age) {
        // the throw: up and over
        let spot = |age: f64| {
            let u = seg(age, -0.45, 0.0);
            let q = along(me, (to.0, to.1), u);
            up(q, lerp(MID + 30.0, to.2 + 8.0, u) + 130.0 * 4.0 * u * (1.0 - u))
        };
        let path: Vec<P3> = (0..8).rev().map(|i| spot(age - 0.022 * f64::from(i))).collect();
        fx.shot(&path, 19.0 + 2.0 * dmath::sin(t * 50.0), col);
        fx.lit(path[7], col, 1.2, 110.0);
        let q = path[7];
        fx.pool((q.0, q.1), 46.0, col, 0.8);
        crackle(fx, q, 28.0, col, 0.9, t);
    }
    if !(0.0..1.3).contains(&age) {
        return;
    }
    // it splats, and strings of it hold on to the ball
    let left = 1.0 - seg(age, 0.95, 1.3);
    let splat = eo(seg(age, 0.0, 0.08));
    let throb = 0.5 + 0.5 * dmath::cos(dmath::TAU * (1.6 * age + 2.6 * age * age));
    let size = (15.0 + 5.0 * throb) * (1.0 + 0.2 * (1.0 - seg(age, 0.0, 0.18)));
    fx.star(behind(up((to.0, to.1), 26.0), 10.0), 58.0, col, age, 51);
    for i in 0..5 {
        let an = f64::from(i) * dmath::TAU / 5.0 + 0.4;
        let end = up(polar((to.0, to.1), an, 38.0 * splat), 3.0);
        fx.tool(arm(
            (to.0, to.1, 8.0),
            end,
            (6.5 * left, 2.5 * left),
            mix(col, INK, 0.12),
        ));
    }
    let mut charge = Tool::new(Place::facing((to.0, to.1 + 3.0, 16.0), 0.0));
    charge
        .dot((0.0, 0.0), size * (0.4 + 0.6 * left), mix(col, WHITE, 0.25 * throb))
        .dot((-0.3 * size, 0.32 * size), 0.28 * size * left, WHITE);
    fx.tool(charge);
    fx.glow((to.0, to.1, 18.0), 60.0, col, (0.35 + 0.4 * throb) * left);
    fx.pool((to.0, to.1), 66.0, col, (0.6 + 0.9 * throb) * left);
    // the count: rings of light closing in on it, each sooner than the last
    let beat = (1.6 * age + 2.6 * age * age).fract();
    fx.light()
        .ring((to.0, to.1), 20.0 + 74.0 * (1.0 - beat), 6.0, col, 0.8 * beat * left);
    fx.light()
        .ring((to.0, to.1), 20.0 + 74.0 * (1.0 - beat), 2.0, WHITE, 0.7 * beat * left);
    if age < 0.5 {
        crackle(fx, (to.0, to.1, 20.0), 34.0, col, 1.0 - 2.0 * age, t);
        fx.embers(
            (to.0, to.1, 20.0),
            way + dmath::PI,
            age,
            0.5,
            10,
            260.0,
            mix(col, WHITE, 0.4),
            9,
        );
    }
    fx.flash((to.0, to.1, 60.0), col, 1.1, 74.0, age);
}

/// An arm of stuff from `p` to `q` (world points), its radius at each.
fn arm(p: P3, q: P3, (r0, r1): (f64, f64), col: V3) -> Tool {
    let (dx, dy, dh) = (q.0 - p.0, q.1 - p.1, q.2 - p.2);
    let l = (dx * dx + dy * dy + dh * dh).sqrt().max(1e-6);
    let mut arm = Tool::new(Place::axis(p, (dx, dy, dh)));
    arm.taper(&[(0.0, 0.0), (0.5 * l, 0.0), (l, 0.0)], r0, r1, col);
    arm
}

/// Small lightning jumping about `at`, `r` out.
fn crackle(fx: &mut Fx, at: P3, r: f64, col: V3, a: f64, t: f64) {
    let flick = (t * 24.0) as u64;
    for i in 0..3u64 {
        let an = rnd(flick, i) * dmath::TAU;
        let end = (
            at.0 + r * dmath::cos(an),
            at.1 + 4.0,
            (at.2 + r * dmath::sin(an)).max(4.0),
        );
        fx.bolt(&[(at.0, at.1 + 4.0, at.2), end], 3.6, col, a, flick + 7 * i);
    }
}

/// How far a guard's dome reaches round its fighter, floor units.
const DOME_R: f64 = 88.0;

/// A guard going up: a dome of glass springs up round each fighter it guards, in that fighter's ring colour, a streak of
/// light running over it.
pub(super) fn guard(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    if !(0.0..0.9).contains(&age) {
        return;
    }
    for &f in &s.guarded {
        let Some((at, _)) = scene.fighters.ball(f, t) else {
            continue;
        };
        let ring = scene.ring(f);
        if p.look.is_some_and(|l| l.motif == Motif::Strings) && s.guarded.len() > 1 {
            angel(fx, at, age);
        }
        let a = 1.0 - seg(age, 0.1, 0.5);
        // (a whole side's domes together are no brighter than one)
        let share = 1.0 / (s.guarded.len() as f64).max(1.0).sqrt();
        // (a guard that strikes too leaves the boards and the air to its blow: only its light and its glass are seen)
        let alone = s.hits.is_empty();
        fx.pool(at, 150.0, ring, 0.6 * a * share);
        // the foot of its glass, a hard line of its ring's colour
        fx.light().ring(at, DOME_R + 4.0, 8.0, ring, 0.9 * a);
        if !alone {
            continue;
        }
        if s.guarded.len() == 1 {
            fx.shock(at, 190.0, seg(age, 0.0, 0.45), ring);
        }
        fx.dust(at, 100.0, seg(age, 0.0, 0.5), f as u64);
        fx.flash(up(at, 110.0), ring, 1.0 * share, 120.0, age);
        // sparks run up its sides to its top
        for i in 0..6u64 {
            let an = i as f64 * dmath::TAU / 6.0 + 0.5;
            let u = seg(age, 0.0, 0.32);
            let on = |u: f64| {
                let lift = u * dmath::PI / 2.0;
                up(polar(at, an, DOME_R * dmath::cos(lift)), DOME_R * dmath::sin(lift))
            };
            if u < 1.0 {
                fx.trail(
                    &[on((u - 0.3).max(0.0)), on((u - 0.15).max(0.0)), on(u)],
                    9.0,
                    mix(ring, WHITE, 0.6),
                    1.0,
                );
            }
        }
        fx.glow(up(at, DOME_R), 70.0, ring, 0.6 * share * bump(seg(age, 0.1, 0.5)));
    }
}

/// The Harp's ANGEL WINGS: a pair of white wings with golden arms opens behind the fighter at `at`, high, and folds down
/// round it.
fn angel(fx: &mut Fx, at: (f64, f64), age: f64) {
    let open = eo(seg(age, 0.0, 0.16)) * (1.0 - ei(seg(age, 0.66, 0.9)));
    if open < 0.05 {
        return;
    }
    // raised at first, then coming down round it
    let fold = seg(age, 0.22, 0.6);
    let fold = fold * fold * (3.0 - 2.0 * fold);
    let (gold, white) = ([255.0, 206.0, 92.0], [250.0, 250.0, 255.0]);
    for side in [-1.0, 1.0] {
        let mut wing = Tool::new(Place::facing(behind(up(at, MID + 6.0), 24.0), 0.0));
        let q = |x: f64, y: f64| (x * open * side, y * open);
        let wrist = (lerp(66.0, 72.0, fold), lerp(62.0, 34.0, fold));
        for row in 0..2 {
            let n = 7 - row;
            for j in 0..n {
                let v = f64::from(j) / f64::from(n - 1);
                let root = along((26.0, 10.0), wrist, v);
                // hanging at the shoulder, straight up at the hand; all hang once it is folded
                let a = lerp(lerp(-1.3, 1.15, v), lerp(-1.75, -0.95, v), fold);
                let long = lerp(44.0, 66.0, v) * if row == 0 { 1.0 } else { 0.55 };
                let (c, sn) = (dmath::cos(a), dmath::sin(a));
                let f = |x: f64, y: f64| q(root.0 + x * long * c - y * sn, root.1 + x * long * sn + y * c);
                let col = match (row, j % 2) {
                    (0, 0) => white,
                    (0, _) => [206.0, 212.0, 238.0],
                    _ => [255.0, 238.0, 190.0],
                };
                wing.slab(
                    &[
                        f(0.0, 7.0),
                        f(0.6, 9.5),
                        f(0.9, 7.0),
                        f(1.0, 0.0),
                        f(0.9, -7.0),
                        f(0.6, -9.5),
                        f(0.0, -7.0),
                    ],
                    col,
                );
            }
        }
        wing.taper(
            &[
                q(22.0, 6.0),
                q(lerp(46.0, 58.0, fold), lerp(44.0, 38.0, fold)),
                q(wrist.0, wrist.1),
            ],
            8.0 * open,
            5.5 * open,
            gold,
        );
        fx.tool(wing);
    }
}

/// The dome over a guarded fighter at `at`, up for `age` seconds, `left` seconds from going, last struck `struck` seconds
/// ago from the way `from`: it stands in the ring colour `ring` as long as the guard holds. `k` strong, one of `n` that went up together.
pub(super) fn dome(
    fx: &mut Fx,
    at: (f64, f64),
    ring: V3,
    (age, left): (f64, f64),
    struck: Option<(f64, f64)>,
    (k, n): (f64, usize),
) {
    if age < 0.0 || k <= 0.0 {
        return;
    }
    // it springs up past its size and settles
    let spring = 1.0 + 0.14 * dmath::sin(seg(age, 0.0, 0.3) * dmath::PI * 1.6) * (1.0 - seg(age, 0.1, 0.4));
    let r = DOME_R * (0.84 + 0.16 * eo(seg(age, 0.0, 0.12))) * spring;
    // (several that go up together stay fainter: they overlap)
    // (and it clears up out of the blow it goes up with)
    let fresh = seg(age, 0.12, 0.4) * (1.0 - seg(age, 0.6, 1.2)) / n.max(1) as f64;
    let mut a = (0.32 + 0.36 * fresh) * (0.5 + 0.5 * seg(age, 0.05, 0.35)) * seg(left, 0.0, 0.25);
    if n > 1 {
        a *= 0.75;
    }
    let mut sheen = lerp(-1.2, 1.4, seg(age, 0.08, 0.5));
    let mut crack = (0.0, 0.0);
    if let Some((since, from)) = struck.filter(|b| (0.0..1.1).contains(&b.0)) {
        let share = 1.0 / (n.max(1) as f64).sqrt();
        // (not so strong that its light hides whoever is under it)
        a = (a + 0.3 * share * (1.0 - seg(since, 0.0, 0.6))).min(0.75);
        crack = (seg(since, -0.03, 0.12) * (1.0 - seg(since, 0.8, 1.1)), from);
        sheen = lerp(-1.2, 1.4, seg(since, 0.1, 0.6));
        // it rings: light off its rim, splinters off where it was struck
        // (struck from the crowd's side it is low on the glass, off the fighter's face)
        let low = dmath::sin(from).max(0.0);
        let hit = up(polar(at, from, (0.82 + 0.2 * low) * DOME_R), 52.0 - 38.0 * low);
        fx.star(hit, 34.0, ring, since, 61);
        fx.chips(hit, Some(from), since, 0.6, 6, 280.0, mix(ring, WHITE, 0.55), 62);
        fx.flash(hit, ring, 1.6 * share, 120.0, since);
        {
            let u = seg(since, 0.0, 0.4);
            if u > 0.0 && u < 1.0 {
                fx.ring3(
                    up(at, 20.0),
                    DOME_R + 60.0 * eo(u),
                    9.0 * (1.0 - u) + 1.5,
                    ring,
                    1.0 - u,
                );
            }
        }
    }
    fx.dome(Dome {
        foot: at,
        r,
        col: ring,
        a: a * k,
        sheen,
        crack,
    });
    // its foot on the boards
    fx.light().ring(at, r + 3.0, 5.0, ring, 0.55 * a * k);
}

/// Freeze: a beam of frost from the mover to each fighter it roots, the boards white under it.
pub(super) fn freeze(fx: &mut Fx, scene: &Scene, s: &Strike, age: f64, t: f64) {
    if !(-0.4..0.8).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    for (n, &f) in s.marked_fighters.iter().enumerate() {
        let to = (s.hits.iter())
            .find(|h| h.who == f)
            .map_or_else(|| scene.ball(f, t, me), |h| scene.at(h.at));
        let way = angle(me, to);
        let end = touch(to, way);
        let long = (dist(me, (end.0, end.1)) - 40.0).max(1.0);
        let out = eo(seg(age, -0.32, -0.04));
        let left = 1.0 - seg(age, 0.12, 0.34);
        let from = polar(me, way, 40.0);
        let tip = along(from, (end.0, end.1), out);
        if out > 0.0 && left > 0.0 {
            // the beam, a thread of cold wound round it
            let h = |u: f64| lerp(MID, end.2, u);
            fx.beam(up(from, MID), up(tip, h(out)), 17.0 * left, ICE, 1.0);
            let coil = |phase: f64| -> Vec<P3> {
                (0..=24)
                    .map(|i| {
                        let u = f64::from(i) / 24.0;
                        let w = u * long / 26.0 - t * 22.0 + phase;
                        let q = polar(along(from, tip, u), way + dmath::PI / 2.0, 15.0 * dmath::cos(w));
                        up(q, h(u * out) + 15.0 * dmath::sin(w))
                    })
                    .collect()
            };
            fx.trail(&coil(0.0), 6.0, FROST, 0.9 * left);
            fx.trail(&coil(dmath::PI), 6.0, FROST, 0.9 * left);
            fx.lane(me, tip, 60.0, FROST, 0.9 * left);
            // cold rolls off it
            for i in 0..4u64 {
                let u = (t * 2.2 + i as f64 / 4.0).fract();
                let q = along(from, tip, (i as f64 + 0.5) / 4.0);
                fx.puff(up(q, 22.0 - 10.0 * u), 21.0, FROST, 0.35 + 0.6 * u, 90 + i);
            }
            fx.lit(up(tip, 60.0), ICE, 1.3 * left, 120.0);
        }
        // it hits: a burst of frost
        flake(
            fx,
            behind(up(to, 118.0), -10.0),
            38.0 * eo(seg(age, -0.06, 0.04)),
            age,
            1.0 - seg(age, 0.12, 0.24),
        );
        if age >= 0.0 {
            let u = seg(age, 0.0, 0.7);
            for i in 0..7u64 {
                let an = i as f64 * dmath::TAU / 7.0;
                fx.puff(
                    up(polar(to, an, 62.0 + 46.0 * eo(u)), 12.0 + 12.0 * u),
                    27.0,
                    FROST,
                    u,
                    30 + i,
                );
            }
            fx.chips(up(to, 60.0), None, age, 0.7, 10, 260.0, FROST, 21 + n as u64);
            fx.shock(to, 150.0, seg(age, 0.0, 0.42), ICE);
            fx.flash(up(to, 90.0), ICE, 1.5, 130.0, age);
        }
    }
}

/// A flake of snow facing the camera, `r` out.
fn flake(fx: &mut Fx, at: P3, r: f64, turn: f64, k: f64) {
    if r * k < 4.0 {
        return;
    }
    let r = r * k;
    let mut f = Tool::new(Place::facing(at, 0.8 * turn));
    for i in 0..3 {
        let an = f64::from(i) * dmath::PI / 3.0 + dmath::PI / 6.0;
        let on = |d: f64, side: f64| {
            let p = polar((0.0, 0.0), an, d);
            polar(p, an + dmath::PI / 2.0, side)
        };
        f.rod(on(-r, 0.0), on(r, 0.0), 2.6, FROST);
        for e in [-1.0, 1.0] {
            for side in [-1.0, 1.0] {
                f.rod(on(0.58 * r * e, 0.0), on(0.86 * r * e, 0.26 * r * side), 2.0, FROST);
            }
        }
    }
    f.dot((0.0, 0.0), 5.0, WHITE);
    fx.tool(f);
}

/// The block of ice a rooted fighter at `at` stands in, `r` its ball's radius: `grown` of the way up (0 to 1), bursting
/// into shards for `burst` seconds once it is over (below 0: it still holds).
pub(super) fn ice_block(fx: &mut Fx, at: (f64, f64), r: f64, grown: f64, burst: f64, seed: u64) {
    if burst >= 0.0 {
        let from = up(at, 44.0);
        fx.star(behind(from, 40.0), 96.0, ICE, burst, seed);
        for i in 0..11u64 {
            let life = 0.75;
            if burst >= life {
                break;
            }
            let an = i as f64 * dmath::TAU / 11.0 + rnd(seed, i);
            let d = 40.0 + (90.0 + 70.0 * rnd(seed, 20 + i)) * eo(burst / life);
            let h = (30.0 + 250.0 * burst * (0.6 + 0.6 * rnd(seed, 40 + i)) - 620.0 * burst * burst).max(2.0);
            shard(
                fx,
                up(polar(at, an, d), h),
                (11.0 + 13.0 * rnd(seed, 60 + i)) * (1.0 - seg(burst, 0.5, life)),
                burst * 9.0 * (rnd(seed, 80 + i) - 0.5) + an,
            );
        }
        fx.dust(at, 90.0, seg(burst, 0.0, 0.5), seed);
        fx.flash(from, ICE, 1.6, 110.0, burst);
        return;
    }
    if grown <= 0.0 {
        return;
    }
    // six corners round it, the top a little in and uneven, as ice breaks
    let (w, h) = (1.36 * r, 2.32 * r * grown);
    let corner = |i: usize| (i as f64 + 0.18) * dmath::TAU / 6.0 + 0.16 * (rnd(seed, i as u64) - 0.5);
    let foot: Vec<P3> = (0..6).map(|i| up(polar(at, corner(i), w), 0.0)).collect();
    let top: Vec<P3> = (0..6)
        .map(|i| {
            up(
                polar(at, corner(i), 0.80 * w),
                h * (0.88 + 0.16 * rnd(seed, 9 + i as u64)),
            )
        })
        .collect();
    let peak = up((at.0 - 6.0, at.1 - 4.0), 1.12 * h);
    let mut panes: Vec<(Vec<P3>, V3, f64)> = Vec::new();
    for i in 0..6 {
        let j = (i + 1) % 6;
        let an = (corner(i) + corner(i) + dmath::TAU / 6.0) / 2.0;
        // (the near sides only: the far ones would only fog it)
        if dmath::sin(an) > -0.25 {
            let tone = 0.5 - 0.5 * dmath::cos(an + 0.5);
            let col = mix(mix(ICE, INK, 0.10), FROST, tone);
            // each side broken in two facets
            panes.push((vec![foot[i], foot[j], top[j]], mix(col, ICE, 0.35), 0.32));
            panes.push((vec![foot[i], top[j], top[i]], mix(col, WHITE, 0.18), 0.25));
        }
        panes.push((
            vec![top[i], top[j], peak],
            if i % 2 == 0 { WHITE } else { FROST },
            if i % 2 == 0 { 0.54 } else { 0.40 },
        ));
    }
    // round the outside: the near feet and the tops of the far corners
    let mut edge: Vec<P3> = Vec::new();
    let near: Vec<usize> = (0..6).filter(|&i| dmath::sin(corner(i)) > -0.30).collect();
    edge.extend(near.iter().map(|&i| foot[i]));
    if let (Some(&a), Some(&b)) = (near.first(), near.last()) {
        let mut i = b;
        loop {
            edge.push(top[i]);
            if i == a {
                break;
            }
            i = (i + 1) % 6;
        }
    }
    fx.panes(
        (at.0, at.1 + 0.9 * w, 20.0),
        Panes {
            edge,
            panes,
            glint: 0.9,
        },
    );
    // spikes round its foot
    for i in 0..7u64 {
        let an = (i as f64 + 0.3 + 0.4 * rnd(seed, 30 + i)) * dmath::PI / 7.0;
        let p = polar(at, an, 1.42 * r);
        spike(fx, p, (16.0 + 20.0 * rnd(seed, 50 + i)) * grown, 0.5 * dmath::cos(an));
    }
}

/// A splinter of ice `r` long, turned by `roll`.
fn shard(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    if r < 2.0 {
        return;
    }
    let mut b = Tool::new(Place::facing(at, roll));
    b.slab(
        &[(-r, -0.2 * r), (0.2 * r, -0.55 * r), (r, 0.1 * r), (-0.1 * r, 0.5 * r)],
        ICE,
    )
    .slab(&[(-0.8 * r, -0.1 * r), (r, 0.1 * r), (-0.1 * r, 0.45 * r)], FROST);
    fx.tool(b);
}

/// A spike of ice standing at floor point `p`, `h` high, leaning by `lean`.
fn spike(fx: &mut Fx, p: (f64, f64), h: f64, lean: f64) {
    let mut b = Tool::new(Place::facing(up(p, 0.0), lean));
    b.slab(
        &[(-8.0, 0.0), (-3.0, 0.75 * h), (0.0, h), (5.0, 0.6 * h), (8.0, 0.0)],
        ICE,
    )
    .slab(&[(-4.0, 0.0), (-2.0, 0.65 * h), (0.0, 0.92 * h), (1.0, 0.0)], FROST);
    fx.tool(b);
}

/// Swarm: three comets circle the mover once and home in on the enemies nearest it.
pub(super) fn swarm(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    const LEAD: f64 = 0.7;
    let col = burns(scene, p);
    let me = scene.at(s.from);
    let n = s.hits.len().max(1);
    for (i, h) in s.hits.iter().enumerate() {
        let foot = scene.at(h.at);
        let way = angle(me, foot);
        let end = touch(foot, way);
        let c = [col, mix(col, WHITE, 0.35), mix(col, INK, 0.1)][i % 3];
        let spin = i as f64 * dmath::TAU / n as f64;
        // one after the other they leave the ring; all are there as it strikes
        let off = -0.34 + 0.05 * i as f64;
        let spot = |age: f64| -> P3 {
            let round = |age: f64| {
                let u = seg(age, -LEAD, off);
                let an = way - dmath::TAU * 1.0 + spin * (1.0 - u) + dmath::TAU * u;
                up(polar(me, an, 40.0 + 42.0 * eo(3.0 * u)), 54.0 + 16.0 * dmath::sin(an))
            };
            if age < off {
                return round(age);
            }
            let u = seg(age, off, 0.0);
            let u = u * u * (1.6 - 0.6 * u);
            let a = round(off);
            let q = along((a.0, a.1), (end.0, end.1), u);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let q = polar(q, way + dmath::PI / 2.0, side * 46.0 * bump(u));
            up(q, lerp(a.2, end.2, u) + 46.0 * bump(u))
        };
        if (-LEAD..0.1).contains(&age) {
            let path: Vec<P3> = (0..12)
                .rev()
                .map(|j| spot((age - 0.016 * f64::from(j)).max(-LEAD)))
                .collect();
            let head = path[11];
            let fade = 1.0 - seg(age, 0.02, 0.1);
            fx.trail(&path, 40.0 * fade, c, 0.75);
            fx.trail(&path[4..], 20.0 * fade, mix(c, [255.0, 226.0, 140.0], 0.6), 0.8);
            let was = path[9];
            comet(
                fx,
                head,
                (head.0 - was.0, head.1 - was.1, head.2 - was.2),
                19.0 * fade,
                c,
                t,
            );
            fx.lit(head, c, 1.1 * fade, 80.0);
            fx.glow(head, 46.0, c, 0.5 * fade);
            fx.pool((head.0, head.1), 40.0, c, 0.9 * fade);
        }
        if age >= 0.0 {
            fx.shock(foot, 130.0, seg(age, 0.0, 0.36), c);
            fx.chips(
                end,
                Some(way + dmath::PI),
                age,
                0.5,
                4,
                270.0,
                mix(IRON, c, 0.4),
                80 + i as u64,
            );
            fx.sparks(end, c, 12, age, 90 + i as u64);
        }
    }
}

/// A comet's head going the way `dir`, `r` in radius: a burning rock in a cap of light.
fn comet(fx: &mut Fx, at: P3, dir: P3, r: f64, col: V3, t: f64) {
    if r < 2.0 {
        return;
    }
    let dir = if dir.0.abs() + dir.1.abs() + dir.2.abs() < 1e-6 {
        (1.0, 0.0, 0.0)
    } else {
        dir
    };
    let mut c = Tool::new(Place::axis(at, dir));
    let lick = 1.0 + 0.18 * dmath::sin(t * 60.0);
    c.slab(
        &[
            (-2.6 * r * lick, 0.1 * r),
            (-1.3 * r, 0.55 * r),
            (-1.9 * r, 0.95 * r),
            (-0.2 * r, 1.05 * r),
            (0.9 * r, 0.55 * r),
            (1.15 * r, 0.0),
            (0.9 * r, -0.55 * r),
            (-0.2 * r, -1.05 * r),
            (-2.0 * r, -0.9 * r),
            (-1.2 * r, -0.45 * r),
        ],
        col,
    )
    .hot()
    .dot((0.1 * r, 0.0), 0.72 * r, mix(IRON, col, 0.35))
    .dot((0.32 * r, 0.24 * r), 0.24 * r, WHITE);
    fx.tool(c);
}

/// FOG BANK: a bank of fog rolls out from behind its mover to where it stands, light glowing in it.
pub(super) fn fog(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    if !(-0.55..1.0).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let col = burns(scene, p);
    let grey = [196.0, 204.0, 230.0];
    let a = 1.0 - seg(age, 0.5, 1.0);
    for (i, q) in s.walls.iter().enumerate() {
        let to = scene.at(*q);
        let from = if to.0 > me.0 { -1.0 } else { 1.0 };
        let seed = 7 * i as u64;
        // it comes rolling over the boards, the squares nearer its mover first
        let late = 0.10 * (dist(me, to) / Geo::SQ - 1.0).clamp(0.0, 2.0);
        let u = eo(seg(age, -0.55 + late, 0.12));
        if u <= 0.0 {
            continue;
        }
        let x = to.0 + from * 210.0 * (1.0 - u);
        for j in 0..6u64 {
            let r = |k: u64| rnd(seed + j, k);
            let turn = t * (2.0 + r(1)) + 6.3 * r(2);
            let at = (
                x + (j as f64 - 2.5) * 21.0 + 8.0 * dmath::sin(turn),
                to.1 + 60.0 * (r(3) - 0.5) + 6.0 * dmath::cos(turn),
            );
            let h = 16.0 + (30.0 + 34.0 * r(4)) * u * bump(0.2 + 0.6 * (j as f64 / 5.0));
            fx.puff(
                up(at, h),
                40.0 + 16.0 * r(5),
                mix(grey, col, 0.06 + 0.12 * r(6)),
                0.30 + 0.65 * (1.0 - a),
                seed + j,
            );
        }
        // the light inside
        let glow = 0.5 + 0.5 * dmath::sin(t * 7.0 + 1.7 * i as f64);
        fx.glow((x, to.1 + 10.0, 40.0), 74.0, col, (0.12 + 0.14 * glow) * a);
        fx.pool((x, to.1), 96.0, mix(col, WHITE, 0.3), 0.4 * a);
        if i % 2 == 0 {
            fx.lit((x, to.1 + 20.0, 70.0), col, 0.5 * a, 120.0);
        }
        if u < 1.0 {
            fx.dust((x - from * 40.0, to.1), 56.0, 0.2 + 0.6 * u, seed);
        }
    }
}

/// Wall: a pillar of light bursts up through each of its squares as it goes up.
pub(super) fn pillars(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64) {
    if !(-0.2..0.7).contains(&age) {
        return;
    }
    let col = burns(scene, p);
    let rise = eo(seg(age, -0.2, 0.05));
    let left = 1.0 - ei(seg(age, 0.2, 0.7));
    for (i, q) in s.walls.iter().enumerate() {
        let at = scene.at(*q);
        fx.square(*q, col, left);
        let r = 40.0;
        let h = 170.0 * rise * (0.4 + 0.6 * left);
        let c = |x: f64, y: f64, h: f64| (at.0 + x * r, at.1 + y * r, h);
        let (a, b) = (0.42 * left, 0.30 * left);
        fx.panes(
            up((at.0, at.1 + r), 10.0),
            Panes {
                edge: vec![
                    c(-1.0, 1.0, 0.0),
                    c(1.0, 1.0, 0.0),
                    c(1.0, 1.0, h),
                    c(1.0, -1.0, h),
                    c(-1.0, -1.0, h),
                    c(-1.0, 1.0, h),
                ],
                panes: vec![
                    (
                        vec![c(-1.0, 1.0, 0.0), c(1.0, 1.0, 0.0), c(1.0, 1.0, h), c(-1.0, 1.0, h)],
                        col,
                        a,
                    ),
                    (
                        vec![c(-0.4, 1.0, 0.0), c(0.4, 1.0, 0.0), c(0.4, 1.0, h), c(-0.4, 1.0, h)],
                        WHITE,
                        b,
                    ),
                    (
                        vec![c(-1.0, 1.0, h), c(1.0, 1.0, h), c(1.0, -1.0, h), c(-1.0, -1.0, h)],
                        mix(col, WHITE, 0.5),
                        1.4 * a,
                    ),
                ],
                glint: 0.8,
            },
        );
        fx.dust(at, 74.0, seg(age, 0.0, 0.5), i as u64);
        fx.embers(
            up(at, 30.0),
            -dmath::PI / 2.0,
            age,
            0.6,
            5,
            260.0,
            mix(col, WHITE, 0.4),
            i as u64,
        );
        fx.glow(up(at, 70.0), 70.0, col, 0.4 * left);
    }
}

/// The Turntables' REWIND: a record spins backwards under its mover, and everyone put back runs home along ghosts of
/// itself, the picture torn into a tape's lines round them.
pub(super) fn rewind(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    let run = p.beat / 2.0;
    if !(-0.45..run + 0.55).contains(&age) {
        return;
    }
    let col = burns(scene, p);
    let me = scene.ball(p.who, t, scene.at(s.from));
    let a = seg(age, -0.45, -0.2) * (1.0 - seg(age, run + 0.15, run + 0.55));
    // the record: black, its grooves, its label, a streak of light going round the wrong way
    let r = 176.0 * eo(seg(age, -0.45, -0.15));
    if r > 1.0 {
        let spin = -age * 16.0;
        let mut pen = fx.floor();
        pen.disc(me, r, INK, 0.85 * a);
        pen.disc(me, 0.97 * r, [34.0, 28.0, 46.0], 0.9 * a);
        for i in 0..6 {
            pen.ring(me, r * (0.90 - 0.075 * f64::from(i)), 1.6, [78.0, 70.0, 98.0], 0.8 * a);
        }
        let mut pen = fx.light();
        pen.ring(me, r, 4.0, col, 0.8 * a);
        for k in 0..2 {
            let from = spin + dmath::PI * f64::from(k);
            for (j, w) in [(0.9, 7.0), (0.78, 6.0), (0.66, 5.0)] {
                pen.arc(me, r * j, w, from, from + 0.9, mix(col, WHITE, 0.3), 0.55 * a);
            }
        }
    }
    for (n, &(f, from, to)) in s.rewound.iter().enumerate() {
        let (from, to) = (scene.at(from), scene.at(to));
        let (at, ball_r) = scene.fighters.ball(f, t).unwrap_or((to, Geo::BALL_R));
        let ring = scene.ring(f);
        let way = angle(from, to);
        let gone = 1.0 - seg(age, run + 0.1, run + 0.5);
        let on = seg(age, -0.3, -0.05) * gone;
        // ghosts of itself along the way it came, those it has passed gone
        let long = dist(from, to);
        if long > 20.0 {
            fx.lane(from, to, 70.0, col, 0.9 * on);
            let steps = (long / 44.0).ceil().clamp(2.0, 9.0) as u32;
            for i in 0..steps {
                let u = f64::from(i) / f64::from(steps);
                let q = along(from, to, u);
                if dist(q, at) > 26.0 {
                    let flick = if rnd((t * 24.0) as u64 + u64::from(i), 3) < 0.25 {
                        0.3
                    } else {
                        1.0
                    };
                    fx.ghost(up(q, MID), f, ball_r, mix(col, ring, 0.4), 0.46 * on * flick);
                }
            }
        }
        // two arrowheads run over it, back the way it goes: the tape's own sign
        let sign = if dmath::cos(way) >= 0.0 { 1.0 } else { -1.0 };
        let shift = 10.0 * (t * 5.0).fract();
        let mut arrows = Tool::new(Place::facing(up((at.0, at.1 + 4.0), 128.0), 0.0));
        let k = on.max(0.01);
        for x in [-16.0, 12.0] {
            let x = (x + shift) * sign;
            arrows.slab(
                &[
                    (x - 13.0 * sign * k, 15.0 * k),
                    (x + 13.0 * sign * k, 0.0),
                    (x - 13.0 * sign * k, -15.0 * k),
                ],
                mix(col, WHITE, 0.25),
            );
        }
        if on > 0.1 {
            fx.tool(arrows);
        }
        // the tape's lines tearing across it
        for i in 0..6u64 {
            let flick = (t * 30.0) as u64 + 31 * n as u64;
            let h = 8.0 + 84.0 * rnd(flick, i);
            let x = 60.0 * (rnd(flick, 20 + i) - 0.5);
            let w = 34.0 + 46.0 * rnd(flick, 40 + i);
            let y = at.1 + 44.0;
            fx.trail(
                &[(at.0 + x - w, y, h), (at.0 + x + w, y, h)],
                4.0 + 3.0 * rnd(flick, 60 + i),
                if i % 2 == 0 { WHITE } else { col },
                0.5 * on,
            );
        }
        if age >= run {
            fx.shock(to, 130.0, seg(age, run, run + 0.4), ring);
            fx.dust(to, 70.0, seg(age, run, run + 0.5), f as u64);
        }
    }
    fx.lit(up(me, 90.0), col, 1.4 * a, 170.0);
}

/// The Bass Clarinet's LIGHTS OUT: the show's lights go down; a small light creeps over the dark boards to the one it is
/// after, and strikes.
pub(super) fn lights_out(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64) {
    if !(-0.75..0.7).contains(&age) {
        return;
    }
    let dark = seg(age, -0.75, -0.55) * (1.0 - seg(age, 0.14, 0.7));
    fx.out.dark = fx.out.dark.max(0.90 * dark);
    let col = burns(scene, p);
    let me = scene.at(s.from);
    let Some(h) = s.hits.first() else {
        fx.lit(up(me, 70.0), col, 0.8 * dark, 80.0);
        return;
    };
    let foot = scene.at(h.at);
    let way = h.dir.map_or_else(|| angle(me, foot), |d| scene.ang(d));
    // round behind it: the blow comes from the side it is sent from
    let pts = [
        me,
        along(me, polar(foot, way, -150.0), 0.55),
        polar(foot, way, -150.0),
        polar(foot, way, -54.0),
    ];
    let end = touch(foot, way);
    let spot = |age: f64| {
        let u = seg(age, -0.55, 0.0);
        let (q, _) = along_path(&pts, u * u * (3.0 - 2.0 * u));
        up(q, 26.0 + (end.2 - 26.0) * ei(u) + 5.0 * dmath::sin(age * 30.0))
    };
    if (-0.55..0.0).contains(&age) {
        let path: Vec<P3> = (0..9)
            .rev()
            .map(|i| spot((age - 0.02 * f64::from(i)).max(-0.55)))
            .collect();
        fx.shot(&path, 10.0, mix(col, WHITE, 0.4));
        fx.lit(path[8], mix(col, WHITE, 0.3), 1.5, 90.0);
        fx.pool((path[8].0, path[8].1), 66.0, col, 0.9);
    }
    // whom it is after stands in a thin spot of its own colour
    fx.lit((foot.0, foot.1 + 30.0, 130.0), scene.ring(h.who), 0.8 * dark, 70.0);
    if age >= 0.0 {
        // the blow lights up the whole stage once
        let left = 1.0 - seg(age, 0.0, 0.3);
        fx.star(behind(end, 14.0), 104.0, col, age, 71);
        fx.lit(
            (end.0, end.1 + 20.0, 130.0),
            mix(col, WHITE, 0.4),
            3.4 * left * left,
            260.0,
        );
        fx.glow(end, 130.0, col, 0.7 * left);
        fx.shock(foot, 250.0, seg(age, 0.0, 0.5), col);
        fx.shock(foot, 170.0, seg(age, 0.06, 0.5), mix(col, WHITE, 0.5));
        fx.streaks(
            up(polar(foot, way, 80.0 * eo(seg(age, 0.0, 0.3))), MID),
            way,
            150.0,
            50.0,
            col,
            left,
        );
        crackle(fx, end, 74.0, col, left, age);
    }
}

/// The Soprillo's YOUR OWN SIZE: the fighter it hits weighs no more than a feather: feathers whirl up round it and it
/// stands in a bubble of light air.
pub(super) fn feathers(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    if !(0.0..1.5).contains(&age) {
        return;
    }
    let col = burns(scene, p);
    for &f in &s.marked_fighters {
        let Some((at, _)) = scene.fighters.ball(f, t) else {
            continue;
        };
        let left = 1.0 - seg(age, 1.0, 1.5);
        for i in 0..7u32 {
            let q = age - 0.05 * f64::from(i);
            let u = seg(q, 0.0, 1.25);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let an = f64::from(i) * dmath::TAU / 7.0 + 3.4 * q;
            let spot = up(
                polar(at, an, 58.0 + 22.0 * bump(u)),
                14.0 + 132.0 * u + 7.0 * dmath::sin(q * 9.0),
            );
            let tilt = 0.7 * dmath::sin(q * 6.0 + f64::from(i)) - 0.5;
            let c = if i % 2 == 0 { WHITE } else { mix(col, WHITE, 0.45) };
            feather(fx, spot, tilt, 0.85 * bump(0.12 + 0.88 * u).min(1.0), c);
        }
        // light air rising off the boards
        for i in 0..2 {
            let u = (age * 1.3 + f64::from(i) / 2.0).fract();
            fx.ring3(
                up(at, 6.0 + 96.0 * u),
                94.0 - 26.0 * u,
                7.0 * (1.0 - u) + 1.5,
                mix(col, WHITE, 0.3),
                0.8 * bump(u) * left,
            );
        }
        fx.pool(at, 120.0, col, 0.9 * left);
        fx.lit(up(at, 20.0), col, 0.9 * left, 80.0);
    }
}

/// The Soprillo's 33 CENTIMETRES: a tiny dart flies dead calm in a straight thin line, and what it touches is hit by
/// something huge.
pub(super) fn dart(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64) {
    let Some(h) = s.hits.first() else {
        return;
    };
    let col = burns(scene, p);
    let (me, foot) = (scene.at(s.from), scene.at(h.at));
    let way = angle(me, foot);
    let end = touch(foot, way);
    if (-0.6..0.12).contains(&age) {
        let u = seg(age, -0.6, 0.0);
        let from = polar(me, way, 46.0);
        let at = up(along(from, (end.0, end.1), u), lerp(MID, end.2, u));
        // the line it flies, as thin as a hair
        fx.trail(&[up(from, MID), at], 3.0, WHITE, 0.9 * (1.0 - seg(age, 0.0, 0.12)));
        if age < 0.04 {
            let mut d = Tool::new(Place::along(at, way));
            d.slab(
                &[
                    (-20.0, 9.0),
                    (-10.0, 0.0),
                    (-20.0, -9.0),
                    (-27.0, -7.0),
                    (-22.0, 0.0),
                    (-27.0, 7.0),
                ],
                col,
            )
            .rod((-20.0, 0.0), (6.0, 0.0), 3.2, WHITE)
            .slab(&[(4.0, 5.0), (19.0, 0.0), (4.0, -5.0)], mix(col, WHITE, 0.3));
            fx.tool(d);
            fx.glow(at, 24.0, col, 0.6);
            fx.pool((at.0, at.1), 26.0, col, 0.8);
        }
    }
    if age >= 0.0 {
        // out of all proportion
        let left = 1.0 - seg(age, 0.0, 0.5);
        fx.star(behind(end, 12.0), 96.0, col, age, 81);
        quake(fx, foot, 215.0, col, age, 83);
        for j in 0..4u32 {
            let q = seg(age, -0.06 + 0.05 * f64::from(j), 0.42 + 0.06 * f64::from(j));
            if q > 0.0 && q < 1.0 {
                let c = if j % 2 == 0 { col } else { mix(col, WHITE, 0.55) };
                fx.standing(
                    polar(foot, way, -40.0),
                    96.0 + 280.0 * eo(q),
                    (way - 0.5, way + 0.5),
                    110.0 - 16.0 * f64::from(j),
                    c,
                    ((1.0 - q) * 2.0).min(1.0),
                );
            }
        }
        fx.lane(foot, polar(foot, way, 330.0), 210.0, col, 0.5 * left);
        fx.flash(up(foot, 110.0), col, 2.2, 240.0, age);
        fx.sparks(end, WHITE, 26, age, 85);
    }
}

/// The Euphonium's IDENTITY CRISIS, before the special it copied: a tall sheet of mirror glass sweeps over the mover,
/// shows it itself, and breaks.
pub(super) fn mirror(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64) {
    const BREAK: f64 = -0.3;
    if !(-0.8..BREAK + 0.5).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let ring = scene.ring(p.who);
    let u = seg(age, -0.8, BREAK);
    let glass = [196.0, 222.0, 246.0];
    // it comes in from the left, past it, and back over it
    let x = me.0 + lerp(-150.0, 0.0, eo(u)) + 26.0 * bump(u);
    let (w, h, y) = (66.0 * eo(3.0 * u), 146.0, me.1 + 50.0);
    if age < BREAK {
        let c = |a: f64, b: f64| (x + a * w, y, b * h);
        let frame = [226.0, 184.0, 92.0];
        fx.ghost((x, y - 1.0, 0.5 * h), p.who, 40.0, ring, 0.75 * u);
        let glide = 2.4 * u - 0.7;
        let band = |from: f64, wide: f64| {
            let k = |v: f64| v.clamp(-1.0, 1.0);
            vec![
                c(k(from - 0.35), 0.0),
                c(k(from + wide - 0.35), 0.0),
                c(k(from + wide + 0.35), 1.0),
                c(k(from + 0.35), 1.0),
            ]
        };
        fx.panes(
            (x, y + 2.0, 20.0),
            Panes {
                edge: vec![c(-1.0, 0.0), c(1.0, 0.0), c(1.0, 1.0), c(-1.0, 1.0)],
                panes: vec![
                    (vec![c(-1.0, 0.0), c(1.0, 0.0), c(1.0, 1.0), c(-1.0, 1.0)], glass, 0.34),
                    (band(glide - 0.5, 0.5), WHITE, 0.42),
                    (band(glide + 0.2, 0.16), WHITE, 0.5),
                ],
                glint: 0.6,
            },
        );
        let mut f = Tool::new(Place::facing((x, y + 3.0, 0.0), 0.0));
        // (the page leans back with the camera: heights show as they do on it at 0.707)
        let top = h * std::f64::consts::FRAC_1_SQRT_2;
        f.rod((-w, 0.0), (-w, top), 4.5, frame)
            .rod((w, 0.0), (w, top), 4.5, frame)
            .rod((-w - 3.0, top), (w + 3.0, top), 5.0, frame)
            .rod((-w - 6.0, 0.0), (w + 6.0, 0.0), 5.5, frame)
            .dot((0.0, top + 7.0), 7.0, mix(frame, WHITE, 0.3));
        fx.tool(f);
        fx.lit((x, y + 20.0, 90.0), glass, 0.8 * u, 90.0);
        return;
    }
    let since = age - BREAK;
    let at = (me.0, y, 0.45 * h);
    fx.star(at, 66.0, glass, since, 91);
    for i in 0..11u64 {
        let r = |k: u64| rnd(91 + i, k);
        let (px, ph) = ((r(1) - 0.5) * 2.0 * w, h * r(2));
        let q = (
            x + px * (1.0 + 2.2 * eo(since)),
            y + 60.0 * since * r(3),
            (ph + 130.0 * since * r(4) - 520.0 * since * since).max(3.0),
        );
        shard(
            fx,
            q,
            (10.0 + 14.0 * r(5)) * (1.0 - seg(since, 0.2, 0.48)),
            8.0 * (r(6) - 0.5) * since + 6.0 * r(7),
        );
    }
    fx.flash(at, glass, 1.5, 120.0, since);
    fx.sparks(at, WHITE, 18, since, 92);
}

#[cfg(test)]
mod tests {
    use super::super::air::What;
    use super::super::fighters::Fighters;
    use super::super::powers::Powers;
    use super::super::sheet::Sheet;
    use super::super::tests::{every_kit, matches};
    use super::*;
    use bf_stagedive::kit::Form;

    /// The first strike of a special of `form` in the fixtures that `takes`, and what it shows off the boards `age`
    /// seconds after it.
    fn shown(form: Form, age: f64, takes: fn(&Play) -> bool) -> (Play, super::super::fx::Struck) {
        for m in every_kit().iter().chain(matches()) {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            let cols = vec![[200.0, 90.0, 40.0]; m.fighters.len()];
            for p in pw.plays() {
                if p.special.is_some_and(|sp| sp.form == form) && takes(p) {
                    let t = p.strikes[0].t + age;
                    let struck = pw.draw(&mut Sheet::black(&geo), t, &fs, &cols, &cols);
                    return (p.clone(), struck);
                }
            }
        }
        panic!("no {form:?} in the fixtures");
    }

    #[test]
    fn a_big_fan_stands_up_five_plumes() {
        let (_, struck) = shown(Form::BigFan, 0.05, |_| true);
        let plumes = struck
            .air
            .iter()
            .filter(|a| matches!(&a.what, What::Panes(p) if p.panes.len() > 6));
        assert_eq!(plumes.count(), 5);
    }

    /// The giant is a ghost of its mover's own ball, more than twice as big, and it stands behind it.
    #[test]
    fn a_giant_towers_behind_its_mover() {
        let (p, struck) = shown(Form::Giant, -0.1, |p| p.strikes[0].t - p.strikes[0].ready > 0.6);
        let ghost = struck.air.iter().find_map(|a| match a.what {
            What::Ghost(who, r, ..) => Some((who, r, a.at)),
            _ => None,
        });
        let (who, r, at) = ghost.expect("its ghost");
        assert_eq!(who, p.who);
        assert!(r > 2.0 * Geo::BALL_R, "{r}");
        let me = f64::from(p.strikes[0].from.r) * Geo::SQ + 50.0;
        assert!(at.1 + at.2 < me + MID, "behind the mover's ball: {at:?}");
    }

    /// A colour burns at full strength and keeps its hue; a grey stays a grey.
    #[test]
    fn a_special_burns_in_colour() {
        assert!(chroma([250.0, 90.0, 40.0]) > 0.8);
        assert!(chroma([200.0; 3]) < 1e-9);
    }
}
