//! ABDUCTION, the standard attack, and how the saucer flies: how it leans into its darts and shows its belly when it
//! rams, how its mallets strike its own skin on every blow, its light, the ring on the floor before that, the dents, and
//! the cow through all of it.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::state::BallState;

use super::cow::{Cow, Pose as Stance};
use super::craft::{Arms, Dint, Drum, Way, lean, star};
use super::kit::{
    CREAM, DEEP, EDGE, INK, Layer, MINT, P2, Sheet, W2, across, arch, circle, dither, ease, ease_out, part, rnd, spot,
};
use super::scene::{Body, Scene};
use super::track::{Bom, Pose, Track};
use super::{crop, finish, holy, mother};

/// The drum's radius when its dome's is 22, and how far its skin lies under the dome's middle.
const WIDE: f64 = 50.0 / 22.0;
const SEAT: f64 = 15.0 / 22.0;

/// The saucer in one frame.
pub(super) struct Craft {
    pub(super) drum: Drum,
    pub(super) arms: Arms,
    /// Its dome.
    pub(super) dome: P2,
    pub(super) r: f64,
}

impl Craft {
    /// Points its top another way, its dome where the ball is; `size` swells the drum.
    pub(super) fn steer(&mut self, b: Body, top: Way, size: f64) {
        self.drum.top = top;
        self.drum.r = WIDE * b.rp * size;
        self.drum.c = (b.s.0 - top[0] * SEAT * b.rp, b.s.1 + top[1] * SEAT * b.rp);
    }

    /// Whether we see its belly, not its skin: it hides its dome.
    pub(super) fn rears(&self) -> bool {
        self.drum.top[2] < 0.0
    }

    /// The middle of its hatch on the picture.
    pub(super) fn belly(&self) -> P2 {
        self.drum.on(0.0, 0.0, -(0.15 + self.drum.deep)).0
    }

    /// What lies behind its dome.
    pub(super) fn back(&self, sh: &mut Sheet) {
        if self.rears() {
            self.arms.draw(sh, self.dome, self.r, self.drum.top);
            return;
        }
        self.hull(sh);
        self.arms.draw(sh, self.dome, self.r, self.drum.top);
    }

    /// The drum with its lamps.
    pub(super) fn hull(&self, out: &mut Sheet) {
        let mut sh = Sheet::new();
        self.drum.draw(&mut sh);
        sh.outline(1, INK);
        self.drum.lamps(&mut sh, false);
        self.drum.lamps(&mut sh, true);
        out.put(&sh);
    }

    /// What lies before its dome.
    pub(super) fn front(&self, sh: &mut Sheet) {
        if self.rears() {
            self.hull(sh);
        }
    }
}

/// Which lamps burn with this much health left, and the one that flashes now.
pub(super) fn lamps(s: &Scene) -> ([bool; 8], Option<usize>) {
    let left = if s.goes() {
        (s.health() * 8.0).ceil() as usize
    } else {
        8
    };
    // (they do not go out in order)
    const ORDER: [usize; 8] = [2, 5, 0, 6, 3, 7, 1, 4];
    let mut on = [false; 8];
    for (n, &i) in ORDER.iter().enumerate() {
        on[i] = 8 - n <= left;
    }
    let chase = (s.beats() * 2.0).floor().rem_euclid(8.0) as usize;
    (on, Some(chase))
}

/// How far down a mallet is `x` seconds after its blow (before it when under 0).
pub(super) fn swing(x: f64) -> f64 {
    if x < -0.30 {
        0.0
    } else if x < -0.075 {
        -ease(part(x, -0.30, -0.14))
    } else if x < 0.0 {
        let u = part(x, -0.075, 0.0);
        -1.0 + 2.0 * u * u
    } else if x < 0.045 {
        1.0
    } else {
        1.0 - ease_out(part(x, 0.045, 0.30))
    }
}

/// What a blow `x` seconds ago does to the skin at `at`.
pub(super) fn dint(at: P2, x: f64, hard: f64) -> Option<Dint> {
    (0.0..0.55).contains(&x).then(|| Dint {
        at,
        deep: 0.17 * hard * dmath::exp(-x * 16.0),
        wave: 0.08 + 3.4 * x,
        high: 0.075 * hard * dmath::exp(-x * 7.0),
    })
}

/// The two places on the skin its mallets hit.
pub(super) const HITS: [P2; 2] = [(-0.74, 0.20), (0.74, 0.20)];

/// The saucer as it flies now.
pub(super) fn craft(s: &Scene) -> Craft {
    let b = s.mine();
    let k = b.rp / 22.0;
    let (vx, vy) = s.speed();
    // it leans into where it goes, like anything that hovers
    let mut to = ((vx * 0.05).clamp(-0.8, 0.8), (vy * 0.05).clamp(-0.55, 0.8));
    // when it stops it swings on for a moment
    if let Some(d) = s.tr.darts.iter().rev().find(|d| d.t + d.secs <= s.t) {
        let x = s.t - d.t - d.secs;
        if x < 0.5 {
            let (dx, dy) = across([d.to[0] - d.from[0], d.to[1] - d.from[1]]);
            let n = dmath::hypot(dx, dy).max(0.4);
            let w = -0.34 * dmath::exp(-x * 7.0) * dmath::sin(x * 21.0);
            to.0 += dx / n * w;
            to.1 += dy / n * w * 0.6;
        }
    }
    // the ram: belly first
    let last = s.tr.bom(s.t);
    let next = s.tr.next_bom(s.t);
    let mut ram = |q: &Bom, k: f64| {
        let (dx, dy) = across(q.way);
        to = (to.0 * (1.0 - k) - 1.25 * dx * k, to.1 * (1.0 - k) - 0.95 * dy * k);
    };
    if let Some(q) = next.filter(|q| q.how == 3 && q.t - s.t < 0.16) {
        ram(q, ease(part(s.t, q.t - 0.16, q.t - 0.03)));
    } else if let Some(q) = last.filter(|q| q.how == 3 && s.t - q.t < 0.26) {
        ram(q, 1.0 - ease(part(s.t, q.t + 0.05, q.t + 0.26)));
    }
    let bob = 0.05 * dmath::sin(s.t * 2.9);
    let top = lean(to.0 + bob, to.1);
    let mut drum = Drum::new(
        (b.s.0 - top[0] * SEAT * b.rp, b.s.1 + top[1] * SEAT * b.rp),
        WIDE * b.rp,
        top,
    );
    drum.turn = s.t * 0.7;
    (drum.lamps, drum.flash) = lamps(s);
    let mut arms = Arms {
        droop: if s.health() < 0.25 { 0.35 } else { 0.0 },
        look: (vx * 0.10).clamp(-0.7, 0.7),
        ..Arms::default()
    };
    let (lit, since) = s.tr.light(s.t);
    if lit {
        // a roll: the heads in turn, as fast as they go
        let a = (s.t * 13.0).floor() as i64 % 2;
        for (i, d) in arms.down.iter_mut().enumerate() {
            *d = if i as i64 == a { 1.0 } else { 0.80 };
        }
        if s.fights() {
            let u = (s.t * 13.0).fract() / 13.0;
            drum.dints.extend(dint(HITS[a as usize], u + 0.01, 0.35));
        }
        if since < 0.12 {
            arms.down = arms.down.map(|d| d * ease(since / 0.12));
        }
    }
    let mut beats = |q: &Bom, x: f64| {
        let one = q.how == 3;
        for (i, &at) in HITS.iter().enumerate() {
            // (the ram takes one, the one on the enemy's side)
            if one && (i == 1) != (across(q.way).0 >= 0.0) {
                continue;
            }
            let w = swing(x);
            if x >= -0.14 || !lit {
                arms.down[i] = w;
            }
            if x >= 0.0 {
                drum.dints.extend(dint(at, x, if one { 0.7 } else { 1.0 }));
            }
        }
        if x >= 0.0 && !one {
            drum.jump = 0.13 * arch(x / 0.13);
        }
    };
    if let Some(q) = last {
        beats(q, s.t - q.t);
    }
    if let Some(q) = next.filter(|q| q.t - s.t < 0.30 && last.is_none_or(|l| s.t - l.t > 0.12)) {
        beats(q, s.t - q.t);
    }
    if drum.dints.iter().all(|d| d.deep < 0.004 && d.high < 0.004) {
        drum.dints.clear();
    }
    let mut c = Craft {
        drum,
        arms,
        dome: b.s,
        r: 22.0 * k,
    };
    holy::craft(s, &mut c);
    crop::craft(s, &mut c);
    if s.ended() {
        finish::craft(s, &mut c);
    }
    c
}

/// How the balls are drawn: how high, and how squashed.
pub(super) fn shape(tr: &Track, own: bool, st: &mut BallState, t: f64) {
    let q = tr.pose(t);
    if own {
        st.lift = q.h;
        st.air_bias = 0.4;
    } else {
        foe(tr, &q, st, t);
    }
    holy::shape(tr, own, st, t);
    crop::shape(tr, own, st, t);
    mother::shape(tr, own, st, t);
}

/// How the enemy is drawn in the loop.
fn foe(tr: &Track, q: &Pose, st: &mut BallState, t: f64) {
    st.lift = q.foe_h;
    if q.foe_h > 0.05 {
        st.air_bias = 0.3;
    }
    if q.gone {
        st.vis = false;
    }
    if let Some(c) = tr.catches.iter().rev().find(|c| c.t <= t && t < c.t + c.secs) {
        // sucked up: long, then it swings on the spring
        let u = (t - c.t) / c.secs;
        let up = arch(part(u, 0.0, 0.5));
        let down = if c.swing { 0.0 } else { part(u, 0.64, 1.0) };
        let long = 0.17 * up + 0.16 * down * down;
        st.sx = Some(1.0 - 0.6 * long);
        st.sy = Some(1.0 + long);
        return;
    }
    if let Some(b) = tr.boms.iter().rev().find(|b| b.t <= t).filter(|b| b.hit && b.how != 3) {
        let x = t - b.t;
        if x < 0.24 {
            // flat as it lands, and a little too long on the way back
            let k = if x < 0.05 {
                1.0
            } else {
                dmath::cos((x - 0.05) * 22.0) * dmath::exp(-(x - 0.05) * 11.0)
            };
            st.sx = Some(1.0 + 0.20 * k);
            st.sy = Some(1.0 - 0.26 * k);
        }
    }
}

// ------------------------------------------------------------------ the light

/// The light: from the hatch to a round spot on the floor.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beam {
    /// The hatch, and half its width there, in pixels.
    pub(super) from: P2,
    pub(super) wide: f64,
    /// The spot's middle on the picture, and its radii.
    pub(super) to: P2,
    pub(super) rx: f64,
    pub(super) ry: f64,
    /// How the rings in it climb, 0 to 1.
    pub(super) climb: f64,
}

impl Beam {
    /// What lies behind who hangs in it, or before that (its edges).
    pub(super) fn draw(&self, sh: &mut Sheet, front: bool) {
        let (f, g, w, rx, ry) = (self.from, self.to, self.wide, self.rx, self.ry);
        let near = PI;
        if !front {
            let mut cone: Vec<P2> = vec![(f.0 - w, f.1), (f.0 + w, f.1)];
            cone.extend((0..=24).map(|i| {
                let a = near * f64::from(i) / 24.0;
                (g.0 + rx * dmath::cos(a), g.1 + ry * dmath::sin(a))
            }));
            sh.veil(&cone, MINT, 0.52);
            sh.oval_veil(g, rx - 6.0, ry - 5.0, EDGE, 0.55);
            for i in 0..4 {
                let u = (f64::from(i) + 1.0 - self.climb) / 4.0;
                let c = (f.0 + (g.0 - f.0) * u, f.1 + (g.1 - f.1) * u);
                let r = w + (rx - w) * u;
                sh.bow(c, (r, (ry * r / rx).max(3.0)), 0.35, PI - 0.35, 2.0, EDGE);
            }
            sh.bow(g, (rx + 2.0, ry + 2.0), PI, TAU, 2.0, DEEP);
            sh.bow(g, (rx, ry), PI, TAU, 2.0, EDGE);
        }
        for side in [-1.0, 1.0] {
            sh.seg((f.0 + side * (w + 2.0), f.1), (g.0 + side * (rx + 2.0), g.1), 2.0, DEEP);
            sh.seg((f.0 + side * w, f.1), (g.0 + side * rx, g.1), 2.0, EDGE);
        }
        if front {
            sh.bow(g, (rx + 2.0, ry + 2.0), 0.0, PI, 2.0, DEEP);
            sh.bow(g, (rx, ry), 0.0, PI, 3.0, EDGE);
        }
    }
}

/// The light now, from hatch `from`, on the floor at `at`; `k` its size, `since` when it came on.
pub(super) fn beam(s: &Scene, from: P2, k: f64, at: W2, since: f64, size: f64) -> Beam {
    let (to, ppu, _) = spot(s.cam, at, 0.0);
    let open = ease_out(since / 0.10).max(0.12);
    Beam {
        from: (from.0, from.1 - 5.0 * k),
        wide: 17.0 * k * open,
        to,
        rx: 1.16 * ppu * size * open,
        ry: 0.97 * ppu * size * open,
        climb: (s.t * 2.6).fract(),
    }
}

/// Where the light falls.
fn lit(s: &Scene) -> W2 {
    if s.tr.crop(s.t).is_some_and(|(_, u)| u < 6.0) || s.tr.holy(s.t).is_some_and(|(_, u)| u < 1.2) {
        return s.foe.p;
    }
    if s.tr.catches.iter().any(|c| c.t <= s.t && s.t < c.t + c.secs + 0.05) {
        return s.foe.p;
    }
    if s.pose.ring_on > 0 {
        return s.pose.ring;
    }
    s.pose.cow
}

// ------------------------------------------------------------------ the layers

/// The light and the cow, while the loop goes on.
pub(super) fn layers(s: &Scene, c: &Craft, out: &mut Vec<Layer>) {
    let (on, since) = s.tr.light(s.t);
    if on {
        let b = beam(s, c.belly(), c.r / 22.0, lit(s), since, 1.0);
        let z = spot(s.cam, lit(s), 0.6).2;
        let (far, near) = (
            z.max(s.theirs().z).max(cow_z(s)) + 0.03,
            z.min(s.theirs().z).min(cow_z(s)) - 0.05,
        );
        let mut sh = Sheet::new();
        b.draw(&mut sh, false);
        out.push(Layer::new(far, sh));
        let mut sh = Sheet::new();
        b.draw(&mut sh, true);
        out.push(Layer::new(near, sh));
    }
}

/// How deep the cow is sorted.
fn cow_z(s: &Scene) -> f64 {
    spot(s.cam, s.pose.cow, 0.6 + s.pose.cow_h).2 - if s.pose.cow_h > 0.1 { 0.35 } else { 0.0 }
}

/// The cow as the engine moves her.
pub(super) fn cow(s: &Scene, out: &mut Vec<Layer>) {
    let q = &s.pose;
    if q.doing == 4 || holy::takes_cow(s).is_some() {
        return;
    }
    let (feet, ppu, _) = spot(s.cam, q.cow, q.cow_h);
    let k = ppu / 35.5;
    let mut c = Cow::new((feet.0, feet.1 + 4.0 * k));
    c.size = (k, k);
    let (vx, _) = across(q.cow_v);
    let fast = dmath::hypot(q.cow_v[0], q.cow_v[1]);
    let to_foe = across([s.foe.p[0] - q.cow[0], s.foe.p[1] - q.cow[1]]).0;
    // she chews to the beat, and looks away from whatever goes on
    let beat = s.beats();
    c.mouth = u8::from(beat.rem_euclid(1.0) > 0.5);
    c.left = to_foe > 0.0;
    c.bell = 0.5 * dmath::sin(beat * PI);
    let moo = s.tr.moos.iter().any(|m| (0.0..0.55).contains(&(s.t - m)));
    match q.doing {
        1 => {
            // on her back, spinning like a curling stone
            let spin = (s.t * (1.5 + fast * 0.8)).floor() as i64;
            c.left = spin % 2 == 0;
            c.turn = PI + 0.10 * dmath::sin(s.t * 17.0);
            c.pose = Stance::Up((s.t * 9.0) as i64 % 2 == 0);
            c.wide = true;
            c.feet.1 += 1.0;
            c.bell = dmath::sin(s.t * 23.0);
        }
        2 | 3 | 5 if q.cow_h > 0.02 => {
            c.pose = Stance::Up((s.t * 5.0) as i64 % 2 == 0);
            c.turn = 0.26 * dmath::sin(s.t * 4.3) + if q.doing == 3 { 0.2 } else { 0.0 };
            c.wide = moo;
            c.bell = dmath::sin(s.t * 9.0);
        }
        _ => {
            if fast > 0.7 {
                c.pose = Stance::Walk((s.t * 9.0) as i64 % 2 == 0);
                c.left = vx < 0.0;
                c.wide = true;
                c.mouth = 0;
                // (pushed: she leans against it)
                c.turn = -0.12 * vx.signum() * (fast / 4.0).min(1.0);
            } else if beat.rem_euclid(8.0) > 5.0 && q.cow_h < 0.01 {
                c.pose = Stance::Graze;
            }
        }
    }
    if moo {
        c.mouth = 2;
    }
    // she lands: flat for a moment
    if let Some((t, _, _)) = s.tr.thuds.iter().rev().find(|(t, ..)| *t <= s.t) {
        let x = s.t - t;
        if x < 0.2 {
            let w = dmath::cos(x * 26.0) * dmath::exp(-x * 12.0);
            c.size = (k * (1.0 + 0.16 * w), k * (1.0 - 0.24 * w));
        }
    }
    let mut sh = Sheet::new();
    c.draw(&mut sh);
    out.push(Layer::new(cow_z(s), sh));
}

// ------------------------------------------------------------------ the floor

/// What something dark on the floor is painted with, and how thickly for a shadow of `a`: a near-black floor swallows a
/// shadow, so there the lamps overhead leave a pale pool instead.
pub(super) fn gloom(s: &Scene, a: f64) -> (V3, f64) {
    if s.p.dark_floor() > 0.5 {
        ([164.0, 206.0, 214.0], a)
    } else {
        ([8.0, 4.0, 20.0], a)
    }
}

/// A shadow on the floor under something `h` high.
pub(super) fn shade(sh: &mut Sheet, s: &Scene, at: W2, r: f64, h: f64) {
    let (c, ppu, _) = spot(s.cam, at, 0.0);
    let k = 1.0 / (1.0 + 0.10 * h);
    let (col, a) = gloom(s, 0.42 * k);
    sh.oval_veil(c, r * ppu * k, r * ppu * k * 0.62, col, a);
}

/// The ring on the floor that follows whoever is about to be lifted: dashes that turn, and a whole ring once it stands.
fn target(sh: &mut Sheet, s: &Scene) {
    let q = &s.pose;
    let (on, _) = s.tr.light(s.t);
    if q.ring_on == 0 || on || s.t >= s.p.t_hs {
        return;
    }
    const N: usize = 48;
    let r = if q.ring_on == 2 {
        1.04
    } else {
        1.12 + 0.05 * dmath::sin(s.t * 12.0)
    };
    let pts = circle(s.cam, q.ring, r, N);
    let turn = (s.t * 22.0) as usize;
    for (w, col) in [(5.0, INK), (3.0, CREAM)] {
        for i in 0..N {
            if q.ring_on == 2 || (i + turn) % 6 < 4 {
                sh.seg(pts[i], pts[(i + 1) % N], w, col);
            }
        }
    }
    if q.ring_on == 2 {
        // it stands: four ticks to its middle
        let m = spot(s.cam, q.ring, 0.0).0;
        for i in 0..4 {
            let p = pts[i * N / 4 + N / 8];
            let e = (p.0 + (m.0 - p.0) * 0.28, p.1 + (m.1 - p.1) * 0.28);
            sh.seg(p, e, 5.0, INK);
            sh.seg(p, e, 3.0, CREAM);
        }
    }
}

/// A dent in the floor of radius `r` units, `solid` 0 to 1.
pub(super) fn dent(arr: &mut Img<f32>, s: &Scene, at: W2, r: f64, solid: f64, salt: u64) {
    let (c, ppu, _) = spot(s.cam, at, 0.0);
    let (rx, ry) = (r * ppu, r * ppu * 0.80);
    let dark = s.p.dark_floor();
    let mut sh = Sheet::new();
    // cracks run out of it
    for i in 0..9 {
        let a = TAU * (i as f64 + 0.7 * rnd(i, salt)) / 9.0;
        let far = 1.25 + 0.55 * rnd(i, salt + 1);
        let bend = a + 0.18 * (rnd(i, salt + 2) - 0.5);
        let q = |a: f64, k: f64| (c.0 + rx * k * dmath::cos(a), c.1 + ry * k * dmath::sin(a));
        let col: V3 = if dark > 0.0 {
            [120.0, 120.0, 160.0]
        } else {
            [24.0, 18.0, 34.0]
        };
        sh.seg(q(a, 0.95), q(bend, 0.5 + 0.5 * far), 2.0, col);
        sh.seg(q(bend, 0.5 + 0.5 * far), q(a, far), 1.0, col);
    }
    // (on a near-black floor its slope catches the light)
    let slope = if dark > 0.5 {
        [112.0, 122.0, 160.0]
    } else {
        [10.0, 6.0, 22.0]
    };
    sh.oval_veil(c, rx, ry, slope, 0.42);
    sh.oval_veil((c.0, c.1 - ry * 0.08), rx * 0.74, ry * 0.70, [6.0, 3.0, 14.0], 0.45);
    let rim: V3 = if dark > 0.0 {
        [150.0, 150.0, 190.0]
    } else {
        [255.0, 250.0, 240.0]
    };
    sh.bow(c, (rx, ry), 0.25, PI - 0.25, 2.0, rim);
    let far = if dark > 0.5 { rim } else { [14.0, 8.0, 26.0] };
    sh.bow(c, (rx, ry), PI + 0.3, TAU - 0.3, 2.0, far);
    sh.lay(arr, |x, y| dither(x, y, solid));
}

/// The colours of the floor's splinters.
pub(super) const CLODS: [V3; 4] = [
    [214.0, 206.0, 226.0],
    [150.0, 138.0, 170.0],
    [98.0, 84.0, 118.0],
    [236.0, 232.0, 244.0],
];

/// Bits that fly up out of the floor round a place, `x` seconds after.
#[allow(clippy::too_many_arguments)]
pub(super) fn bits(sh: &mut Sheet, s: &Scene, at: W2, x: f64, n: usize, r: f64, up: f64, cols: &[V3], salt: u64) {
    if !(0.0..0.9).contains(&x) {
        return;
    }
    for i in 0..n {
        let a = TAU * rnd(i, salt);
        let v = r * (0.7 + 1.6 * rnd(i, salt + 1));
        let vy = up * (0.5 + rnd(i, salt + 2));
        let h = vy * x - 9.0 * x * x;
        if h < 0.0 {
            continue;
        }
        let q = [at[0] + dmath::cos(a) * (r + v * x), at[1] + dmath::sin(a) * (r + v * x)];
        let (c, ppu, _) = spot(s.cam, q, h);
        let w = (1.6 + 2.6 * rnd(i, salt + 3)) * ppu / 35.5;
        let turn = a + x * 9.0;
        let pts: Vec<P2> = (0..4)
            .map(|j| {
                let b = turn + TAU * f64::from(j) / 4.0;
                let w = if j % 2 == 0 { w * 1.3 } else { w * 0.8 };
                (c.0 + w * dmath::cos(b), c.1 + w * dmath::sin(b))
            })
            .collect();
        sh.poly(&pts, cols[i % cols.len()]);
    }
}

/// Everything the loop leaves on the floor.
pub(super) fn floor(s: &Scene, arr: &mut Img<f32>) {
    let live = 5.0 * s.beat();
    for (i, b) in s.tr.boms.iter().enumerate() {
        let x = s.t - b.t;
        if (0.0..live).contains(&x) && b.hit && b.how != 3 {
            let grow = 0.7 + 0.3 * ease_out(x / 0.08);
            let r = if b.how == 0 { 1.16 } else { 0.86 };
            if b.how != 1 {
                dent(arr, s, b.at, r * grow, 1.0 - part(x, live - 0.5, live), i as u64);
            }
        }
    }
    let mut sh = Sheet::new();
    if s.pose.doing != 4 && !s.ended() {
        shade(&mut sh, s, s.pose.cow, 0.62, s.pose.cow_h);
    }
    target(&mut sh, s);
    holy::floor(s, &mut sh);
    crop::shadow(s, &mut sh);
    if s.ended() {
        finish::floor(s, &mut sh);
    }
    sh.lay(arr, |_, _| true);
}

/// Bits, stars and dust in the air.
pub(super) fn marks(s: &Scene, sh: &mut Sheet) {
    let mut bits_of = Sheet::new();
    for (i, b) in s.tr.boms.iter().enumerate() {
        let x = s.t - b.t;
        if !(0.0..0.9).contains(&x) || !b.hit {
            continue;
        }
        match b.how {
            0 | 2 => bits(&mut bits_of, s, b.at, x, 16, 0.75, 4.4, &CLODS, 40 + i as u64),
            3 if x < 0.10 => {
                let (c, ppu, _) = spot(s.cam, b.at, 0.55);
                star(&mut bits_of, c, ppu * (0.62 - 3.0 * x), [255.0, 212.0, 154.0]);
            }
            _ => {}
        }
    }
    for (i, (t, at, on)) in s.tr.thuds.iter().enumerate() {
        let x = s.t - t;
        if (0.0..0.6).contains(&x) {
            let n = if *on { 9 } else { 5 };
            bits(&mut bits_of, s, *at, x, n, 0.5, 2.6, &CLODS, 400 + i as u64);
        }
    }
    if !bits_of.empty() {
        bits_of.outline(1, INK);
        sh.put(&bits_of);
    }
    crop::marks(s, sh);
    holy::marks(s, sh);
    mother::marks(s, sh);
    if s.ended() {
        finish::marks(s, sh);
    }
}
