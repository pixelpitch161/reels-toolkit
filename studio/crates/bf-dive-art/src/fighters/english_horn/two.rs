//! NEITHER ENGLISH NOR A HORN: a ball in a giant steaming teacup with the British flag on it, and a fat golden horn. They rise out
//! of black water on both sides of the real one, who looks away; whoever wants to hit it hits one of them, and it bursts into
//! black drops.

use super::*;

const TEA: V3 = [176.0, 92.0, 30.0];
const TEA_LIGHT: V3 = [226.0, 146.0, 66.0];
const CHINA: V3 = [252.0, 250.0, 246.0];
const CHINA_SHADE: V3 = [204.0, 212.0, 232.0];
const NAVY: V3 = [34.0, 56.0, 140.0];
const FLAG_RED: V3 = [212.0, 36.0, 52.0];
const HORN: V3 = [255.0, 200.0, 62.0];
const HORN_SHADE: V3 = [212.0, 142.0, 34.0];

/// When each of them comes out of the water: the cup, the horn.
const RISES: [f64; 2] = [-2.0, -1.0];
/// When each of them hits.
const HITS: [f64; 2] = [0.0, 0.25];

/// Where a stand-in stands: the cup (0) on its left, the horn (1) on its right, but never over anybody else.
fn beside(s: &Scene, me: usize, which: usize) -> (f64, f64) {
    let side = if which == 0 { -1.0 } else { 1.0 };
    let foot = s.foot(me);
    let wide = (foot.0 + 88.0 * side, foot.1 + 3.0);
    let full = s
        .nearest(wide, 100.0, |f| f == me)
        .map_or(0.0, |v| 1.0 - seg(dist(s.foot(v), wide), 44.0, 96.0));
    let at = (foot.0 + side * lerp(88.0, 52.0, full), foot.1 + lerp(3.0, -44.0, full));
    // (at the edge of the stage it comes closer, and stands behind)
    let x = at.0.clamp(s.geo.x0 + 44.0, s.geo.x1() - 44.0);
    (x, (at.1 - 0.8 * (x - at.0).abs()).max(18.0))
}

/// How a stand-in holds itself.
#[derive(Clone, Copy)]
struct Pose {
    at: (f64, f64),
    /// 1 when it looks to the right, -1 to the left.
    side: f64,
    /// How far it is under the water, how it leans (radians, clockwise), and how big it is.
    deep: f64,
    roll: f64,
    size: f64,
}

impl Pose {
    /// A page through its foot, `by` further from the camera.
    fn page(&self, s: &Scene, by: f64) -> Tool {
        let (near, k) = set_back(s, up(self.at, -self.deep), by);
        Tool::sized(Place::facing(near, self.roll), k * self.size)
    }

    /// The point of the world at `p` on that page.
    fn point(&self, p: (f64, f64)) -> P3 {
        let (c, n) = (dmath::cos(self.roll), dmath::sin(self.roll));
        let (x, y) = (self.size * (p.0 * c + p.1 * n), self.size * (p.1 * c - p.0 * n));
        let h = std::f64::consts::FRAC_1_SQRT_2;
        (self.at.0 + x, self.at.1 - y * h, y * h - self.deep)
    }
}

/// The one who is very English: a small ball in a giant teacup.
fn cup(fx: &mut Fx, s: &Scene, who: usize, n: Pose, b: f64) {
    let mut t = n.page(s, 10.0);
    let handle = [(38.0, 52.0), (57.0, 57.0), (69.0, 45.0), (62.0, 28.0), (36.0, 22.0)].map(|(x, y)| (-n.side * x, y));
    t.taper(&handle, 9.0, 7.0, CHINA_SHADE);
    t.oval((0.0, 4.0), 62.0, 11.0, CHINA);
    t.oval((0.0, 5.0), 50.0, 7.5, [150.0, 176.0, 232.0]).flat();
    t.oval((0.0, 64.0), 47.0, 11.0, CHINA);
    t.oval((0.0, 63.0), 41.0, 8.0, TEA).flat();
    fx.tool(t);
    // whoever sits in it is a little English Horn
    let mid = n.point((0.0, 78.0 + 2.0 * wave(0.5 * b)));
    fx.ball(Ball {
        scale: 0.72 * n.size,
        roll: 57.3 * n.roll + 8.0 * wave(0.5 * b),
        contact: false,
        ..Ball::new(who, mid)
    });
    let mut t = n.page(s, -10.0);
    // the cup, in upright strips
    let low = |x: f64| 8.0 + 44.0 * (x.abs() / 46.0).powi(3);
    let rim = |x: f64| 64.0 - 10.0 * (1.0 - (x / 46.0) * (x / 46.0)).max(0.0).sqrt();
    let xs: Vec<f64> = (0..=10).map(|i| lerp(-46.0, 46.0, f64::from(i) / 10.0)).collect();
    for l in xs.windows(2) {
        let col = if l[0] * n.side < -20.0 { CHINA_SHADE } else { CHINA };
        t.slab(
            &[
                (l[0], low(l[0])),
                (l[1], low(l[1])),
                (l[1], rim(l[1])),
                (l[0], rim(l[0])),
            ],
            col,
        );
    }
    flag(&mut t);
    let lip: Vec<(f64, f64)> = xs.iter().map(|&x| (x, rim(x))).collect();
    t.taper(&lip, 4.5, 4.5, CHINA).flat();
    t.taper(&lip, 1.6, 1.6, HORN).flat();
    fx.tool(t);
    // steam
    for i in 0..3_u32 {
        let u = (0.4 * b + f64::from(i) / 3.0).rem_euclid(1.0);
        let x = 34.0 * (dice(5, i.into()) - 0.5) * 2.0;
        let (x, y, h) = n.point((x + 8.0 * wave(u + 0.3 * f64::from(i)), 96.0 + 46.0 * u));
        fx.puff(
            (x, y, h),
            13.0,
            [246.0, 246.0, 255.0],
            0.12 + 0.86 * u,
            50 + u64::from(i),
        );
    }
}

/// The British flag on the front of the cup.
fn flag(t: &mut Tool) {
    let (w, a, z) = (31.0, 23.0, 49.0);
    let mid = 0.5 * (a + z);
    let h = z - mid;
    t.slab(
        &[
            (-w - 2.0, a - 2.0),
            (w + 2.0, a - 2.0),
            (w + 2.0, z + 2.0),
            (-w - 2.0, z + 2.0),
        ],
        CHINA,
    );
    t.slab(&[(-w, a), (w, a), (w, z), (-w, z)], NAVY).flat();
    for (k, col) in [(4.6, CHINA), (1.7, FLAG_RED)] {
        for v in [-1.0, 1.0] {
            // (from corner to corner)
            t.slab(
                &[
                    (-w, mid - v * h),
                    (-w + 1.4 * k, mid - v * h),
                    (w, mid + v * (h - k)),
                    (w, mid + v * h),
                    (w - 1.4 * k, mid + v * h),
                    (-w, mid - v * (h - k)),
                ],
                col,
            )
            .flat();
        }
    }
    for (k, col) in [(6.6, CHINA), (3.8, FLAG_RED)] {
        t.slab(&[(-w, mid - k), (w, mid - k), (w, mid + k), (-w, mid + k)], col)
            .flat();
        t.slab(&[(-k, a), (k, a), (k, z), (-k, z)], col).flat();
    }
}

/// Where its bell is, on its page.
const BELL: (f64, f64) = (70.0, 62.0);

/// The real horn: fat, golden and curly. `swell` is how far its bell is blown up.
fn golden(fx: &mut Fx, s: &Scene, n: Pose, swell: f64) {
    let on = |p: (f64, f64)| (n.side * p.0, p.1);
    let round = |c: (f64, f64), r: f64| -> Vec<(f64, f64)> {
        (0..=16)
            .map(|i| on(polar(c, dmath::TAU * f64::from(i) / 16.0, r)))
            .collect()
    };
    let mut t = n.page(s, 0.0);
    // the pipe to its mouth
    t.taper(
        &[(-14.0, 82.0), (-34.0, 92.0), (-52.0, 94.0)].map(on),
        8.0,
        6.0,
        HORN_SHADE,
    );
    t.taper(&[(-50.0, 94.0), (-62.0, 95.0)].map(on), 6.0, 13.0, HORN);
    // the bell
    let wide = 1.0 + 0.3 * swell;
    let line = [
        (-6.0, 15.0),
        (22.0, 11.0),
        (42.0, 22.0),
        (54.0, 39.0),
        (62.0, 52.0),
        BELL,
    ];
    let across = [8.0, 9.0, 11.0, 16.0 * wide, 24.0 * wide, 38.0 * wide];
    let slant = [1.57, 1.75, 2.3, 2.45, 2.4, 2.36];
    let edge = |i: usize, v: f64| on(polar(line[i], slant[i], v * across[i]));
    for i in 0..5 {
        t.slab(
            &[edge(i, -1.0), edge(i + 1, -1.0), edge(i + 1, 1.0), edge(i, 1.0)],
            HORN,
        );
        t.slab(
            &[edge(i, -0.95), edge(i + 1, -0.95), edge(i + 1, -0.35), edge(i, -0.35)],
            HORN_SHADE,
        )
        .flat();
    }
    // its curls
    const C: (f64, f64) = (-8.0, 50.0);
    t.taper(&round(C, 14.0), 8.5, 8.5, HORN_SHADE);
    t.taper(&round(C, 35.0), 14.0, 14.0, HORN);
    let arc = |r: f64, a: f64, z: f64| -> Vec<(f64, f64)> {
        (0..=8)
            .map(|i| on(polar(C, lerp(a, z, f64::from(i) / 8.0), r)))
            .collect()
    };
    t.taper(&arc(31.5, 3.3, 6.1), 4.5, 4.5, HORN_SHADE).flat();
    t.taper(&arc(37.0, 1.3, 3.0), 3.4, 3.4, [255.0, 244.0, 190.0]).flat();
    t.taper(&arc(15.0, 1.3, 3.0), 2.4, 2.4, [255.0, 236.0, 160.0]).flat();
    // (one more curl on top of the others)
    t.taper(&arc(24.5, -0.5, 2.6), 7.5, 7.5, HORN);
    // the dark mouth of its bell
    for (k, col) in [(1.0, HORN), (0.86, [96.0, 44.0, 20.0]), (0.55, [52.0, 20.0, 16.0])] {
        let mouth: Vec<(f64, f64)> = (0..14)
            .map(|i| dmath::TAU * f64::from(i) / 14.0)
            .map(|a| {
                let (long, thin) = (k * across[5] * dmath::cos(a), k * 13.0 * dmath::sin(a));
                let p = polar(BELL, slant[5], long);
                on(polar(p, slant[5] - 1.571, thin + 3.0))
            })
            .collect();
        t.slab(&mouth, col);
    }
    fx.tool(t);
}

/// How the stand-in `which` stands at beat `b` after both have hit: it rises, draws back and hits.
fn stands(s: &Scene, me: usize, which: usize, foe: Option<usize>, b: f64) -> (Pose, f64) {
    let at = beside(s, me, which);
    let from = foe.map_or(at.0 + if which == 0 { -9.0 } else { 9.0 }, |f| s.foot(f).0);
    let side = if from < at.0 { -1.0 } else { 1.0 };
    let since = b - HITS[which];
    let back = seg(b, HITS[which] - 0.55, HITS[which] - 0.2) * (1.0 - seg(since, -0.2, 0.0));
    let forth = seg(since, -0.2, 0.0) * (1.0 - eo(seg(since, 0.15, 0.8)));
    let most = if which == 0 { (0.22, 0.5) } else { (0.24, 0.2) };
    let rise = seg(b, RISES[which] - 0.12, RISES[which] + 0.4);
    let pose = Pose {
        at,
        side,
        deep: 116.0 * (1.0 - eo(rise)) - 6.0 * bump(rise) + 1.6 * wave(0.5 * b + 0.3 * which as f64),
        roll: side * (most.1 * forth - most.0 * back) + 0.03 * wave(0.25 * b),
        size: 1.0,
    };
    (pose, forth)
}

/// How wide the water round a stand-in is.
const ROUND: f64 = 60.0;

/// One of them with its water, `wet` (0 to 1) of it.
fn stand_in(fx: &mut Fx, s: &Scene, me: usize, which: usize, n: Pose, (wet, swell): (f64, f64), b: f64) {
    let (r, seed) = (ROUND * wet, 31 + which as u32);
    water(fx, s, n.at, r, b, seed);
    if n.deep < 0.95 * r {
        if which == 0 {
            cup(fx, s, me, n, b);
        } else {
            golden(fx, s, n, swell);
        }
    }
    let out = 1.0 - seg(n.deep, 4.0, 70.0);
    let wide = if which == 0 { 58.0 } else { 40.0 };
    before_by(fx, s, n.at, r, (66.0, wide * out, 9.0 * out), (b, seed), 16.0);
}

/// They come out of the water, one after the other, and hit the nearest enemy.
pub fn rise(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let foe = |which: usize| {
        let name = ["tea", "blast"][which];
        p.told(name).and_then(|t| t.who.first().copied()).or(p.foe())
    };
    if b < 0.0 {
        for which in 0..2 {
            let (n, swell) = stands(s, p.who, which, foe(which), b);
            let wet = eo(seg(b, RISES[which] - 1.0, RISES[which] - 0.3));
            stand_in(fx, s, p.who, which, n, (wet, swell), b);
        }
    }
    for which in 0..2 {
        let at = beside(s, p.who, which);
        for (b0, high) in [(RISES[which], 74.0), (0.0, 52.0)] {
            if let Some(u) = after(b, b0 - 0.05, 0.8) {
                crown(fx, at, 52.0, high, u, SHEEN, 33 + which as u32);
            }
        }
    }
    // the tea, in a high bow
    if let (Some(t), Some(foe)) = (p.told("tea"), foe(0)) {
        let (n, _) = stands(s, p.who, 0, Some(foe), -0.1);
        let hit = s.side(foe, n.at).0;
        let flies = Throw::new(n.point((n.side * 44.0, 66.0)), hit, 60.0).in_view(s, 12.0);
        let (head, tail) = (seg(b, t.b - 0.45, t.b), seg(b, t.b - 0.12, t.b + 0.3));
        if head > 0.0 && tail < 1.0 {
            const N: usize = 9;
            for (w, col) in [(1.0, TEA), (0.45, TEA_LIGHT)] {
                let pts: Vec<(P3, f64)> = (0..=N)
                    .map(|i| i as f64 / N as f64)
                    .map(|u| {
                        let v = lerp(tail, head, u);
                        let (x, y, h) = flies.at(v);
                        (
                            (x, y, h + 3.0 * wave(2.0 * v - b)),
                            w * 13.0 * bump(lerp(0.12, 0.86, u)),
                        )
                    })
                    .collect();
                fx.pipe(&pts, col, 0.0);
            }
        }
        let age = (b - t.b) * s.beat;
        fx.blow(hit, Some(angle(n.at, s.foot(foe))), TEA_LIGHT, 0.9, age, 34);
        fx.splash(hit, age, 0.9, 16, 330.0, TEA, 35);
        for i in 0..4_u32 {
            if let Some(u) = after(b, t.b + 0.1 * f64::from(i), 1.1) {
                let (x, y, h) = s.top(foe);
                let x = x + 30.0 * (dice(36, i.into()) - 0.5) * 2.0;
                fx.puff(
                    (x, y, h - 20.0 + 60.0 * u),
                    17.0,
                    [250.0, 246.0, 250.0],
                    0.1 + 0.9 * u,
                    37 + u64::from(i),
                );
            }
        }
    }
    // the blast, in golden waves
    if let (Some(t), Some(foe)) = (p.told("blast"), foe(1)) {
        let (n, _) = stands(s, p.who, 1, Some(foe), HITS[1]);
        let from = n.point((n.side * BELL.0, BELL.1));
        let hit = s.side(foe, n.at).0;
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let ang = dmath::atan2(h * (hit.2 - from.2) - h * (hit.1 - from.1), hit.0 - from.0);
        for i in 0..5 {
            let i = f64::from(i);
            let Some(u) = after(b, t.b - 0.32 + 0.11 * i, 0.42) else {
                continue;
            };
            let (near, k) = set_back(s, between(from, hit, u), -40.0);
            let r = lerp(24.0, 62.0, u);
            let line: Vec<(f64, f64)> = (-4..=4)
                .map(|j| polar((0.0, 0.0), ang + 0.24 * f64::from(j), r))
                .map(|(x, y)| (x - 0.6 * r * dmath::cos(ang), y - 0.6 * r * dmath::sin(ang)))
                .collect();
            let mut t = Tool::sized(Place::facing(near, 0.0), k);
            let w = 8.0 * (1.0 - 0.5 * u);
            t.taper(&line, w, w, HORN).taper(&line, 0.4 * w, 0.4 * w, WHITE).hot();
            fx.tool(t);
        }
        fx.blow(hit, Some(angle(n.at, s.foot(foe))), HORN, 1.1, (b - t.b) * s.beat, 38);
    }
}

/// The real one looks away: it has nothing to do with them.
pub fn looks_away(b: f64) -> Body {
    let k = seg(b, -2.4, -1.8);
    Body {
        turn: 62.0 * k,
        ..sways(b)
    }
}

/// They stand there, catch a hit each, and sink back.
pub fn stand_by(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    for which in 0..2 {
        let foe = s.nearest(s.foot(it.by), 2000.0, |f| f == it.by || s.color(f) == s.color(it.by));
        let (mut n, swell) = stands(s, it.by, which, foe, b);
        let caught = it.all("caught").find(|t| t.n as usize == which);
        let Some(t) = caught else {
            let sinks = ei(seg(b, it.goes, it.goes + 0.6));
            n.deep += 120.0 * sinks;
            let wet = 1.0 - ei(seg(b, it.goes + 0.5, it.goes + 1.0));
            stand_in(fx, s, it.by, which, n, (wet, swell), b);
            continue;
        };
        // it slides in between, and bursts
        let Some(&by) = t.who.first() else { continue };
        let then = it.from + t.b * s.beat - 0.02;
        let (home, me) = (n.at, s.foot_at(it.by, then));
        let to = polar(me, angle(me, s.foot_at(by, then)), 46.0);
        let u = eo(seg(b, t.b - 0.45, t.b - 0.05));
        n.at = (lerp(home.0, to.0, u), lerp(home.1, to.1, u));
        n.side = if s.foot(by).0 < n.at.0 { -1.0 } else { 1.0 };
        if b < t.b {
            stand_in(fx, s, it.by, which, n, (1.0, swell), b);
            continue;
        }
        let (age, since) = ((b - t.b) * s.beat, b - t.b);
        let r = ROUND * (1.0 - ei(seg(since, 0.2, 0.9)));
        water(fx, s, to, r, b, 31 + which as u32);
        bursts(
            fx,
            to,
            since,
            if which == 0 { CHINA } else { HORN },
            40 + 3 * which as u32,
        );
        fx.blow(up(to, 50.0), None, [150.0, 186.0, 240.0], 0.9, age, 44);
    }
}

/// Nothing but black water after all: drops as big as fists fly every way, with a few pieces of what it seemed to be.
fn bursts(fx: &mut Fx, at: (f64, f64), since: f64, col: V3, seed: u32) {
    let Some(u) = after(since, 0.0, 1.3) else { return };
    for i in 0..16_u32 {
        let (d, e) = (dice(seed, i.into()), dice(seed + 1, i.into()));
        let way = dmath::TAU * (f64::from(i) + d) / 16.0;
        let out = lerp(26.0, 128.0, eo(u)) * (0.55 + 0.6 * e);
        let h = 52.0 + (40.0 + 110.0 * d) * (1.4 * u) - 250.0 * u * u;
        if h < -4.0 {
            continue;
        }
        let r = lerp(15.0, 5.0, u) * (0.6 + 0.7 * d);
        let mut t = Tool::new(Place::facing(up(polar(at, way, out), h.max(2.0)), 0.0));
        t.oval((0.0, 0.0), r, r * (1.0 + 0.5 * u), if i % 5 == 4 { col } else { WATER });
        t.oval((-0.3 * r, 0.35 * r), 0.3 * r, 0.26 * r, SHEEN).flat();
        fx.tool(t);
    }
    if let Some(u) = after(since, 0.0, 0.8) {
        crown(fx, at, 46.0, 72.0, u, DEEP, seed + 2);
    }
}
