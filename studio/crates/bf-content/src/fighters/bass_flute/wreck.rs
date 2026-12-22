//! Its K.O.: what is left on the floor is one umbrella, half shut, three panels gone and their ribs bare, the bass
//! flute beside it, and a few scraps; and the hat comes down on top of it.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::config::ease as smooth;
use bf_picture::img::Img;
use bf_picture::scene::{A, to_world};

use super::kit::{Canopy, Flute, INK, LONG, Layer, P2, Sheet, W2, ease, ease_out, lerp, lerp2, see, unit};
use super::scene::{Scene, arch};

/// Seconds of the shards' own time (slow at first) until it lies on the floor, and until it has stopped rocking.
const LANDS: f64 = 0.8;
const STILL: f64 = 1.25;
/// How far from the ring's middle it lies at least (its winner comes to stand there), in units.
const CLEAR: f64 = 2.15;

/// Where it comes to lie.
fn rest(s: &Scene) -> W2 {
    let (me, foe) = (s.p.p_ko[s.k], s.p.p_ko[1 - s.k]);
    // on the way it was thrown, off the middle, inside the ropes
    let d = [me[0] - foe[0], me[1] - foe[1]];
    let n = dmath::hypot(d[0], d[1]).max(1e-6);
    let mut q = [me[0] + 0.7 * d[0] / n, me[1] + 0.7 * d[1] / n];
    let r = dmath::hypot(q[0], q[1]);
    if r < CLEAR {
        let way = if r < 0.2 {
            [d[0] / n, d[1] / n]
        } else {
            [q[0] / r, q[1] / r]
        };
        q = [way[0] * CLEAR, way[1] * CLEAR];
    }
    let lim = A - 0.95;
    q.map(|v| v.clamp(-lim, lim))
}

/// How far it is on its way: the shards' own time, and how far it has gone back to its ball at the end (0 to 1).
fn clock(s: &Scene) -> (f64, f64) {
    let g = &s.p.show.grid;
    let back = smooth((s.t - g.t_reassemble) / (g.t_glide - 0.1 - g.t_reassemble));
    (s.p.part_time(s.t), back.clamp(0.0, 1.0))
}

/// Where the hat comes to lie on it, on the picture.
pub(super) fn top(s: &Scene) -> P2 {
    let q = rest(s);
    let p = see(s.cam, to_world(q[0], q[1], 0.62)).0;
    (p.0 - 9.0, p.1 + 3.0)
}

/// Draws it.
pub(super) fn layers(s: &Scene, out: &mut Vec<Layer>) {
    let g = &s.p.show.grid;
    if s.t < s.p.t_hs || s.t >= g.t_glide - 0.1 {
        return;
    }
    let (age, back) = clock(s);
    let (from, to) = (s.p.p_ko[s.k], rest(s));
    let u = (age / LANDS).clamp(0.0, 1.0);
    let at = lerp2(lerp2(from, to, ease_out(u)), from, back);
    let up = 1.9 * arch(u) + 0.5 * (1.0 - u) + 0.35 * arch((age - LANDS) / (STILL - LANDS)) + 1.2 * arch(back);
    // it turns over in the air and rocks to rest on its rim
    let rock = 0.22 * dmath::sin((age - LANDS) * 13.0) * (1.0 - ease((age - LANDS) / (STILL - LANDS + 0.4)));
    let over = (1.0 - u) * 1.6 * PI + if u >= 1.0 { rock } else { 0.0 } + 5.0 * back;
    let lie = [0.52, 0.72, 0.34];
    let axis = {
        let (sn, c) = (dmath::sin(over), dmath::cos(over));
        unit([lie[0] * c - lie[1] * sn, lie[0] * sn + lie[1] * c, lie[2]])
    };
    let small = 1.0 - 0.5 * back;
    let r = 0.86 * small;
    let floor = to_world(at[0], at[1], 0.0);
    let mut c = Canopy::new([floor[0], floor[1] + 0.62 * small + up, floor[2]], axis, r);
    c.open = lerp(1.15, 0.6, ease(age / LANDS)) + 0.1 * arch((age - LANDS) / 0.25);
    c.spin = 0.35 + 3.0 * (1.0 - u);
    c.torn = 3;
    c.red = s.tr.red(s.p.t_ko).min(3);
    let mut sh = Sheet::new();
    // the flute, thrown the other way, comes to lie across in front of it
    let away = [at[0] + 0.42 * u * (1.0 - back), at[1] + 0.98 * u * (1.0 - back)];
    let (p, ppu, _) = see(s.cam, to_world(away[0], away[1], 0.1 + 1.25 * up));
    Flute {
        c: p,
        r: 0.84 * LONG * ppu * small,
        foot: 0.42 + 2.2 * TAU * (1.0 - ease_out(u)) + 0.3 * rock + 6.0 * back,
        mirror: false,
        cloth: 0.0,
        red: 0,
        pole: None,
    }
    .draw(&mut sh, s.sprites, s.mesh());
    c.draw(&mut sh, s.cam);
    sh.outline(1, INK);
    // over everything in the air; on the floor behind whoever stands there
    let z = see(s.cam, floor).2;
    let z = if up > 0.4 {
        s.foe_z().min(z) - 0.3
    } else {
        z.max(s.foe_z() + 0.02)
    };
    out.push(Layer::new(z, sh));
}

/// A scrap of its cloth.
pub(super) fn scrap(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: [f64; 3], rot: f64, size: f64, curl: f64) {
    let (c, ppu, _) = see(cam, to_world(pos[0], pos[2], pos[1]));
    // ten pixels at the most
    let r = (0.75 * ppu * size).clamp(2.5, 5.0);
    let at = |a: f64, k: f64| {
        (
            c.0 + k * r * dmath::cos(rot + a),
            c.1 + 0.8 * k * r * dmath::sin(rot + a),
        )
    };
    let w = 0.5 + 0.4 * dmath::cos(2.0 * rot + curl).abs();
    let col = match kind {
        "blue" => [0.0, 88.0, 232.0],
        "red" => [216.0, 24.0, 56.0],
        _ => [232.0, 240.0, 255.0],
    };
    let mut sh = Sheet::new();
    sh.poly(&[at(0.0, 1.0), at(2.2, w), at(PI, 0.4), at(-2.2, w)], col);
    sh.outline(1, INK);
    sh.lay(arr, |_, _| true);
}
