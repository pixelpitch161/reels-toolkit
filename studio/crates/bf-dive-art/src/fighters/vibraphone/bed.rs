//! UNDER THE BED: the stage is a bed, two yellow eyes blink under its front edge, and long furry arms reach up over it.

use super::dream::star;
use super::*;

const FUR: V3 = [170.0, 84.0, 238.0];
const TIPS: V3 = [222.0, 168.0, 255.0];
const CLAW: V3 = [255.0, 242.0, 206.0];
const GAP: V3 = [20.0, 8.0, 36.0];
const RIM: V3 = [186.0, 166.0, 240.0];
const QUILT: [V3; 2] = [[38.0, 46.0, 132.0], [58.0, 70.0, 172.0]];
const WOOD: V3 = [176.0, 104.0, 62.0];

/// When the bed is made, and how long it takes to clear it away.
const MADE: (f64, f64) = (-3.0, -2.2);

// ---- the arms

/// Somebody is grabbed, pulled under and thrown out again.
struct Grab {
    who: usize,
    /// On which square, and where over the edge the arm comes.
    on: (f64, f64),
    edge: (f64, f64),
    /// When it has it, and when that one flies out again and how long.
    b: f64,
    out: f64,
    flies: f64,
    /// From when on the paw feels about for it.
    feels: f64,
    /// 0 and 1: one arm for each of two; 2: both arms for one.
    arm: f64,
}

/// Where over the edge an arm gets to floor point `p`: rather over the front one.
fn edge_for(s: &Scene, p: (f64, f64)) -> (f64, f64) {
    let (w, d) = (s.geo.side(), s.geo.depth());
    let ways = [
        (d - p.1, (p.0, d)),
        (p.0 + 170.0, (0.0, p.1)),
        (w - p.0 + 170.0, (w, p.1)),
        (p.1 + 420.0, (p.0, 0.0)),
    ];
    ways.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(p, |w| w.1)
}

impl Grab {
    fn all(s: &Scene, told: &[Told], feels: f64) -> Vec<Grab> {
        let grabs = told.iter().filter(|t| t.name == "grab");
        grabs
            .filter_map(|t| {
                let who = *t.who.first()?;
                let on = s.at(*t.sq.first()?);
                let out = told
                    .iter()
                    .find(|o| o.name == "out" && o.b >= t.b && o.who.first() == Some(&who));
                Some(Grab {
                    who,
                    on,
                    edge: edge_for(s, on),
                    b: t.b,
                    out: out.map_or(t.b + 1.0, |o| o.b),
                    flies: out.map_or(0.6, |o| o.n),
                    feels,
                    arm: t.n,
                })
            })
            .collect()
    }

    /// When it is pulled, from when until when.
    fn pull(&self) -> (f64, f64) {
        let k = (self.out - self.b).min(1.4) / 1.4;
        (self.b + 0.3 * k, self.b + 0.7 * k)
    }

    /// How far it has been pulled to the edge at beat `b`, and how deep under it.
    fn dragged(&self, b: f64) -> (f64, f64) {
        let (from, to) = self.pull();
        let u = seg(b, from, to);
        (ei(seg(u, 0.0, 0.8)), seg(u, 0.72, 1.0))
    }

    /// How far the arm on its `side` comes up beside the middle: two of them for one are further apart over a side edge, where one lies
    /// behind the other as we see them.
    fn apart(&self, into: f64, side: f64) -> f64 {
        let c = dmath::cos(into);
        if self.arm > 1.5 {
            side * (58.0 + 34.0 * c * c)
        } else {
            0.0
        }
    }

    /// The middle of its paw at beat `b`, how high the arm arches, and how tight it grips; for the arm on its `side`.
    fn paw(&self, s: &Scene, b: f64, side: f64) -> Option<(P3, f64, f64)> {
        let c = b - self.b;
        if c < self.feels || b > self.pull().1 {
            return None;
        }
        // (into the stage from the edge)
        let into = angle(self.edge, self.on);
        let apart = self.apart(into, side);
        let (dx, dy) = (-dmath::sin(into) * apart, dmath::cos(into) * apart);
        let there = |p: (f64, f64), h: f64| (p.0 + dx, p.1 + dy, h);
        let near = polar(self.edge, into, 56.0);
        let low = there(polar(self.edge, into, -16.0), -60.0);
        let grips = 0.35 * there_k(self.arm);
        let over = (
            self.on.0 + grips * dx,
            self.on.1 + grips * dy,
            MID + 52.0 - 14.0 * hop(c, 0.0, 0.3),
        );
        let long = dist(self.edge, self.on);
        let arch = (0.4 * long + 70.0).min((headroom(s, up(self.on, 0.0)) - 60.0).max(60.0));
        let reach = -0.3;
        if c < reach {
            // it comes up over the edge, pats here and there, and stands still
            let comes = eo(seg(c, self.feels, self.feels + 0.3));
            let pats = hop(c, -0.95, -0.75) + hop(c, -0.72, -0.55);
            let slides =
                26.0 * side_of_arm(self.arm, side) * wave(0.9 * c) * seg(c, -1.1, -0.9) * (1.0 - seg(c, -0.6, -0.5));
            let at = there(near, 26.0 + 30.0 * pats);
            let at = (at.0 + slides, at.1, at.2);
            return Some((between(low, at, comes), 26.0, 0.12 + 0.2 * pats));
        }
        if c < 0.0 {
            let u = seg(c, reach, 0.0);
            let v = u * u * (3.0 - 2.0 * u);
            let from = if self.feels < -0.5 { there(near, 26.0) } else { low };
            let at = between(from, over, v);
            let jumps = 70.0 * bump(u);
            return Some((moved(at, (0.0, 0.0, jumps)), lerp(26.0, arch, v), -0.5 * bump(u)));
        }
        let (u, deep) = self.dragged(b);
        let to = there(near, MID + 40.0);
        let at = between(between(over, to, u), low, deep);
        Some((at, lerp(arch, 30.0, u), 1.0))
    }

    fn draw(&self, fx: &mut Fx, s: &Scene, b: f64, seed: u32) {
        let sides: &[f64] = if self.arm > 1.5 { &[-1.0, 1.0] } else { &[1.0] };
        for &side in sides {
            if let Some((paw, arch, grip)) = self.paw(s, b, side) {
                let into = angle(self.edge, self.on);
                let apart = self.apart(into, side);
                let root = polar(self.edge, into, -20.0);
                let root = (
                    root.0 - dmath::sin(into) * apart,
                    root.1 + dmath::cos(into) * apart,
                    // (its paw always comes up first)
                    (paw.2 - 72.0).min(-46.0),
                );
                arm(fx, s, root, paw, (arch, grip), side_of_arm(self.arm, side));
            }
        }
        // it has it
        let c = b - self.b;
        if c >= 0.0 {
            fx.blow(
                up(self.on, MID + 20.0),
                None,
                FUR,
                1.3,
                c * s.beat,
                u64::from(seed) + self.who as u64,
            );
        }
        // the boards where it was dragged
        let (from, to) = self.pull();
        if let Some(u) = after(b, from, 0.8) {
            let at = along(self.on, self.edge, eo(seg(b, from, to)));
            fx.dust(at, 52.0, u, u64::from(seed) + 3);
        }
        if b >= self.out {
            self.spat_out(fx, s, b, seed);
        }
    }

    /// Out of the dark it flies with a puff, and a feather follows, much later.
    fn spat_out(&self, fx: &mut Fx, s: &Scene, b: f64, seed: u32) {
        let from = (self.edge.0, self.edge.1 + 10.0, -20.0);
        if let Some(u) = after(b, self.out, 0.7) {
            for i in 0..6u32 {
                let d = |k: u64| dice(seed, 60 + 5 * u64::from(i) + k);
                let q = polar(
                    (0.0, 0.0),
                    -dmath::PI * (f64::from(i) + d(0)) / 6.0,
                    30.0 + 60.0 * eo(u),
                );
                let col = if i % 2 == 0 { WHITE } else { [196.0, 186.0, 224.0] };
                fx.puff(
                    moved(from, (q.0, 0.0, -q.1)),
                    17.0 + 8.0 * d(1),
                    col,
                    u,
                    u64::from(seed + i),
                );
            }
        }
        if !s.there(self.who) {
            return;
        }
        let lands = self.out + self.flies;
        if b >= lands {
            let k = 1.0 - seg(b, lands + 1.0, lands + 1.4);
            dizzy(fx, s.top(self.who), 1.2 * (b - lands), k, SAND);
        }
        let u = seg(b, self.out + 0.25, lands + 1.5);
        if u > 0.0 && u < 1.0 {
            let to = s.mid(self.who);
            let rocks = wave(2.2 * u);
            let x = lerp(from.0, to.0, eo(seg(u, 0.0, 0.4))) + 34.0 * rocks;
            let y = lerp(from.1, to.1 + 40.0, eo(seg(u, 0.0, 0.4)));
            let h = lerp(20.0, 190.0, eo(seg(u, 0.0, 0.3))) * (1.0 - ei(seg(u, 0.3, 1.0)) * 0.95) + 10.0;
            feather(fx, (x, y, h), 0.5 + 0.7 * rocks, 1.0 - seg(u, 0.93, 1.0));
        }
    }

    /// What it does to its ball at beat `b`.
    fn body(&self, s: &Scene, b: f64) -> Body {
        let c = b - self.b;
        if c < 0.0 || !s.there(self.who) {
            let fear = seg(c, -0.55, -0.4) * (1.0 - seg(c, -0.04, 0.0));
            return Body {
                by: (2.2 * fear * wave(8.0 * c), 0.0, 0.0),
                ..Body::SAME
            };
        }
        if b < self.out {
            let (u, deep) = self.dragged(b);
            if deep >= 0.6 {
                return Body::HIDDEN;
            }
            let near = polar(self.edge, angle(self.edge, self.on), 40.0);
            let tight = 0.75 + 0.25 * hop(c, 0.0, 0.3);
            return Body {
                by: (u * (near.0 - self.on.0), u * (near.1 - self.on.1), -70.0 * deep),
                squash: (1.0 - 0.2 * tight + 0.1 * u, 1.0 + 0.1 * tight - 0.2 * u),
                roll: 14.0 * wave(3.0 * c) * (1.0 - u) + 40.0 * u,
                bar: 1.0 - u,
                ring: 1.0 - u,
                ..Body::SAME
            };
        }
        // out: from the edge it comes, not from where it was
        let u = seg(b, self.out, self.out + self.flies);
        let left = 1.0 - eo(u);
        let lands = b - self.out - self.flies;
        let flat = hop(lands, -0.02, 0.35);
        let chewed = 1.0 - seg(lands, 1.0, 1.5);
        Body {
            by: (
                left * (self.edge.0 - self.on.0),
                left * (self.edge.1 - self.on.1),
                -60.0 * (1.0 - seg(u, 0.0, 0.2)),
            ),
            squash: (1.0 + 0.3 * flat, 1.0 - 0.34 * flat),
            roll: chewed * (18.0 + 12.0 * wave(0.7 * lands.max(0.0))) * eo(seg(u, 0.6, 1.0)),
            tint: [1.0 - 0.18 * chewed, 1.0 - 0.24 * chewed, 1.0 - 0.06 * chewed],
            ..Body::SAME
        }
    }
}

fn there_k(arm: f64) -> f64 {
    if arm > 1.5 { 1.0 } else { 0.0 }
}

/// Which way the thumb of an arm lies: 1 to the right.
fn side_of_arm(arm: f64, side: f64) -> f64 {
    if arm > 1.5 {
        -side
    } else if arm > 0.5 {
        -1.0
    } else {
        1.0
    }
}

/// An arm and its paw in one outline: from `root` under the edge up in an arch to `paw`. `grip` 0: its fingers are spread, 1: shut.
fn arm(fx: &mut Fx, s: &Scene, root: P3, paw_at: P3, (arch, grip): (f64, f64), thumb: f64) {
    // everything on one page before the whole stage: where a point of the world is on it
    let front = (paw_at.0.clamp(0.0, s.geo.side()), s.geo.depth() + 40.0, 40.0);
    let (x, y, _) = s.geo.whole();
    let view = s.geo.view((x, y, 1.0), (0.0, 0.0));
    let place = Place::facing(front, 0.0);
    let on = |p: P3| view.to_screen(p.0, p.1, p.2);
    let mid = on(front);
    let across = on(place.point((100.0, 0.0))).0 - mid.0;
    let high = mid.1 - on(place.point((0.0, 100.0))).1;
    let page = |p: P3| {
        let q = on(p);
        (100.0 * (q.0 - mid.0) / across, 100.0 * (mid.1 - q.1) / high)
    };
    // (further away it is a bit smaller)
    let size = (page(moved(paw_at, (50.0, 0.0, 0.0))).0 - page(moved(paw_at, (-50.0, 0.0, 0.0))).0) / 100.0;
    let pts: Vec<(f64, f64)> = (0..=14)
        .map(|i| {
            let u = f64::from(i) / 14.0;
            let (x, y, h) = between(root, paw_at, u);
            page((x, y, h + arch * bump(u)))
        })
        .collect();
    let mut t = Tool::new(place);
    let (thick, thin) = (25.0, 21.0 * size);
    // the hair sticks out on both sides
    let long: Vec<f64> = std::iter::once(0.0)
        .chain(pts.windows(2).scan(0.0, |l, w| {
            *l += dist(w[0], w[1]);
            Some(*l)
        }))
        .collect();
    let whole = long.last().copied().unwrap_or(0.0);
    let n = ((whole / 13.0) as u32).max(3);
    for i in 0..n {
        let u = (f64::from(i) + 0.3) / f64::from(n);
        let (p, a) = along_path(&pts, u);
        let r = lerp(thick, thin, u);
        for side in [-1.0, 1.0] {
            let out = a + side * 0.5 * dmath::PI;
            let base = polar(p, out, 0.6 * r);
            let more = 5.0 + 9.0 * dice(i, if side > 0.0 { 3 } else { 4 });
            let tip = polar(polar(p, out, r + more), a, -12.0);
            t.slab(&[polar(base, a, 10.0), tip, polar(base, a, -8.0)], FUR);
        }
    }
    t.taper(&pts, thick, thin, FUR);
    for i in 0..n {
        // (here and there one: more of them are only a chequered pattern)
        if i % 2 == 1 {
            continue;
        }
        let u = (f64::from(i) + 0.8) / f64::from(n);
        let (p, a) = along_path(&pts, u);
        let r = lerp(thick, thin, u);
        let at = polar(p, a + 0.5 * dmath::PI, 1.3 * r * (dice(i, 5) - 0.5));
        let to = polar(at, a + dmath::PI + 0.9 * (dice(i, 6) - 0.5), 17.0);
        tuft(&mut t, at, to, 3.6, if i % 6 == 0 { mix(FUR, INK, 0.35) } else { TIPS });
    }
    let (end, before) = (pts[14], pts[12]);
    paw(&mut t, end, angle(before, end), 0.95 * size, grip, thumb);
    fx.tool(t);
}

/// A tuft of hair from `at`, `wide` across, to its point `to`.
fn tuft(t: &mut Tool, at: (f64, f64), to: (f64, f64), wide: f64, col: V3) {
    let side = angle(at, to) + 0.5 * dmath::PI;
    t.slab(&[polar(at, side, wide), to, polar(at, side, -wide)], col).flat();
}

/// A big furry paw on a page round `at`, that points along `way`: three thick fingers with a claw each, and a thumb. All of it is
/// about 170 wide.
fn paw(t: &mut Tool, at: (f64, f64), way: f64, k: f64, grip: f64, thumb: f64) {
    let p = |u: f64, v: f64| {
        let q = polar(at, way, k * u);
        polar(q, way + 0.5 * dmath::PI, k * v)
    };
    let shut = grip.clamp(-0.6, 1.0);
    let mut finger = |root: (f64, f64), mid: (f64, f64), tip: (f64, f64), r: f64| {
        // the claw first: it comes out from under the finger
        let a = angle(p(mid.0, mid.1), p(tip.0, tip.1));
        let end = p(tip.0, tip.1);
        let side = a + 0.5 * dmath::PI;
        t.slab(
            &[
                polar(end, side, 0.62 * k * r),
                polar(polar(end, a, k * (r + 14.0)), side, 0.2 * k * r),
                polar(polar(end, a, k * (r + 27.0)), side, -0.12 * k * r),
                polar(polar(end, a, k * (r + 9.0)), side, -0.4 * k * r),
                polar(end, side, -0.62 * k * r),
            ],
            CLAW,
        );
        t.taper(&[p(root.0, root.1), p(mid.0, mid.1), end], k * (r + 2.0), k * r, FUR);
    };
    for i in [-1.0, 1.0, 0.0] {
        let spread = 1.0 - 0.38 * shut;
        let long = if i == 0.0 { 12.0 } else { 0.0 };
        finger(
            (14.0, 32.0 * i),
            (46.0 + 0.6 * long, 50.0 * i * (0.5 + 0.5 * spread)),
            (76.0 + long - 4.0 * shut, 62.0 * i * spread),
            19.0,
        );
    }
    finger(
        (-14.0, 34.0 * thumb),
        (4.0, 60.0 * thumb),
        (30.0 + 8.0 * shut, (74.0 - 16.0 * shut) * thumb),
        15.0,
    );
    // the back of its hand, with hair at the wrist
    for i in 0..5 {
        let v = f64::from(i) / 2.0 - 1.0;
        let root = p(-34.0, 30.0 * v);
        t.slab(
            &[
                p(-20.0, 30.0 * v + 11.0),
                polar(root, way + dmath::PI + 0.4 * v, 18.0 * k),
                p(-20.0, 30.0 * v - 11.0),
            ],
            FUR,
        );
    }
    t.dot(p(0.0, 0.0), 45.0 * k, FUR);
    for (u, v) in [(4.0, -20.0), (14.0, 2.0), (2.0, 22.0)] {
        let q = p(u, v);
        tuft(t, q, polar(q, way + dmath::PI + 0.02 * v, 30.0 * k), 3.6 * k, TIPS);
    }
}

/// A white feather, turned by `roll`.
fn feather(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    let mut t = Tool::sized(Place::facing(at, roll), k.max(0.01));
    t.slab(
        &[
            (-26.0, 0.0),
            (-14.0, 9.0),
            (6.0, 10.0),
            (24.0, 2.0),
            (30.0, -2.0),
            (10.0, -8.0),
            (-12.0, -7.0),
        ],
        WHITE,
    )
    .taper(&[(-36.0, 1.0), (22.0, 0.0)], 1.6, 1.0, [176.0, 168.0, 206.0])
    .flat();
    fx.tool(t);
}

pub(super) fn arms(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let grabs = Grab::all(s, &p.told, -1.3);
    for g in &grabs {
        g.draw(fx, s, b, p.sn);
    }
    // a fight under the blanket: the whole bed shakes
    if let Some(g) = grabs.first() {
        let (from, to) = (g.pull().1, g.out);
        let k = there(b, from, to, 0.06);
        if k > 0.0 {
            fx.stage(Moved {
                by: (0.0, 0.0, 5.0 * k * wave(5.0 * b)),
                ..Moved::tipped(1.7 * k * wave(3.7 * b), 1.0 * k * wave(4.3 * b))
            });
            for i in 0..3u32 {
                let a = 4.6 * b + 2.1 * f64::from(i);
                let (w, d) = (s.geo.side(), s.geo.depth());
                let at = (
                    0.5 * w + 0.24 * w * dmath::cos(a),
                    0.5 * d + 0.2 * d * dmath::sin(1.3 * a + f64::from(i)),
                );
                lump(
                    fx,
                    at,
                    40.0 + 6.0 * f64::from(i),
                    k * (0.8 + 0.3 * wave(2.0 * b + 0.3 * f64::from(i))),
                );
            }
        }
    }
}

/// Something round that moves about under the blanket.
fn lump(fx: &mut Fx, at: (f64, f64), r: f64, k: f64) {
    let mut t = Tool::new(Place::facing(up(at, 4.0), 0.0));
    let round: Vec<(f64, f64)> = (0..=12)
        .map(|i| {
            let p = polar((0.0, 0.0), dmath::PI * f64::from(i) / 12.0, 1.0);
            (1.12 * r * p.0, 1.35 * r * k * p.1)
        })
        .collect();
    t.slab(&round, QUILT[1])
        .slab(&star(0.0, 0.72 * r * k, 0.36 * r), SAND)
        .flat();
    fx.tool(t);
}

pub(super) fn pulled(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if let Some(g) = Grab::all(s, &p.told, -1.3).iter().find(|g| g.who == who) {
        return g.body(s, b);
    }
    if who == p.who {
        // it shakes out the blanket, and looks on
        let k = hop(b, MADE.0, MADE.0 + 0.5);
        return Body {
            by: (0.0, 0.0, 16.0 * k),
            squash: (1.0 - 0.1 * k, 1.0 + 0.14 * k),
            ..Body::SAME
        };
    }
    Body::SAME
}

// ---- the bed

/// The squares of the row that is furthest to the back or to the front: from where to where it goes, and at which floor line.
fn row(s: &Scene, front: bool) -> (f64, f64, f64) {
    let rows = s.geo.squares().map(|q| q.1);
    let r = if front { rows.max() } else { rows.min() }.unwrap_or(0);
    let of = |least: bool| {
        let all = s.geo.squares().filter(|q| q.1 == r).map(|q| q.0);
        if least { all.min() } else { all.max() }.unwrap_or(0)
    };
    let (a, z) = (of(true), of(false));
    let (x0, y0, _, h) = s.geo.sq_rect(f64::from(a), f64::from(r), 0.0);
    let (x1, _, w, _) = s.geo.sq_rect(f64::from(z), f64::from(r), 0.0);
    (x0, x1 + w, if front { y0 + h } else { y0 })
}

pub(super) fn stays(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    // (it came on the first beat of its turn)
    let c = b + MADE.0;
    let made = eo(seg(c, MADE.0, MADE.1)) * (1.0 - ei(seg(b, it.goes + 0.7, it.goes + 1.3)));
    if made <= 0.0 {
        return;
    }
    let night = eo(seg(c, -2.3, -1.7)) * (1.0 - eo(seg(b, it.goes + 0.3, it.goes + 1.0)));
    // (dark while the arms are about; for the rest of the round it is a night with a lamp on, in which the others can be seen)
    let seen = it
        .all("grab")
        .map(|t| there(b, t.b - 0.8, t.b + 2.4, 0.5))
        .fold(0.0, f64::max);
    let dark = night * lerp(1.0, 0.3, eo(seg(c, 2.0, 3.2)) * (1.0 - seen));
    sky(fx, s, night, dark, b);
    let edges = &it.came.sq;
    let inner: Vec<(i32, i32)> = s
        .geo
        .squares()
        .filter(|q| !edges.iter().any(|e| (i32::from(e.c), i32::from(e.r)) == *q))
        .collect();
    quilt(fx, s, &inner, made);
    headboard(
        fx,
        s,
        spring(seg(c, MADE.0, -2.3)) * if b > it.goes { made } else { 1.0 },
    );
    let grabs = Grab::all(s, &it.did, -0.32);
    for g in &grabs {
        if (g.b - 0.5..g.out + g.flies + 1.6).contains(&b) {
            g.draw(fx, s, b, it.id);
        }
    }
    eyes(fx, s, it, b, c, &grabs);
}

/// Night: the stage gets `dark`, and on the wall there are stars and a moon, `k` of them there.
fn sky(fx: &mut Fx, s: &Scene, k: f64, dark: f64, b: f64) {
    if k <= 0.0 {
        return;
    }
    fx.out.dark = fx.out.dark.max(0.42 * dark);
    for (c, r) in s.geo.squares() {
        let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
        fx.floor().rect(x, y, w, h, [12.0, 10.0, 52.0], 0.4 * dark);
    }
    let lamps = fx.lamps();
    lamps.fill([14.0, 18.0, 66.0], 0.94 * k);
    lamps
        .disc((3.6, 0.1), 0.62, [255.0, 236.0, 170.0], k)
        .disc((3.9, 0.24), 0.52, [14.0, 18.0, 66.0], k);
    for i in 0..15u32 {
        let d = |n: u64| dice(70 + i, n);
        let x = -5.8 + 0.8 * f64::from(i);
        if (x - 3.6).abs() > 0.9 {
            let blinks = 0.6 + 0.4 * wave(0.25 * b + d(2));
            lamps.disc(
                (x, 1.5 * d(0) - 0.75),
                0.07 + 0.06 * d(1),
                [230.0, 236.0, 255.0],
                k * blinks,
            );
        }
    }
}

/// The blanket over the middle squares, pulled up from the front to the back, `k` of it there.
fn quilt(fx: &mut Fx, s: &Scene, inner: &[(i32, i32)], k: f64) {
    let Some(top) = inner.iter().map(|q| q.1).min() else {
        return;
    };
    let (_, first, _, _) = s.geo.sq_rect(0.0, f64::from(top), 0.0);
    let last = inner.iter().map(|q| q.1).max().unwrap_or(top);
    let (_, y, _, h) = s.geo.sq_rect(0.0, f64::from(last), 0.0);
    let low = y + h;
    // (it unrolls from the pillows on)
    let until = lerp(first, low, k);
    let is_in = |c: i32, r: i32| inner.contains(&(c, r));
    for &(c, r) in inner {
        let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
        let end = (y + h).min(until);
        if end <= y {
            continue;
        }
        let high = end - y;
        let mut pen = fx.floor();
        pen.rect(x, y, w, high, QUILT[usize::from((c + r).rem_euclid(2) == 1)], 0.96);
        // seams in pale stitches
        for i in 0..5 {
            let u = (f64::from(i) + 0.25) / 5.0;
            if y + (u + 0.1) * h < until && is_in(c + 1, r) {
                pen.rect(x + w - 1.5, y + u * h, 3.0, 0.1 * h, RIM, 0.75);
            }
            if y + h < until && is_in(c, r + 1) {
                pen.rect(x + u * w, y + h - 1.5, 0.1 * w, 3.0, RIM, 0.75);
            }
        }
        // a star on one, a moon on the next
        let (mx, my) = (x + 0.5 * w, y + 0.5 * h);
        if my + 26.0 < until {
            if (c + r).rem_euclid(2) == 0 {
                let pts: Vec<(f64, f64)> = star(0.0, 0.0, 24.0).into_iter().map(|p| (mx + p.0, my - p.1)).collect();
                pen.poly(&pts, SAND, 0.9);
            } else {
                pen.disc((mx, my), 18.0, [236.0, 232.0, 255.0], 0.9);
                pen.disc((mx + 9.0, my - 5.0), 15.0, QUILT[1], 1.0);
            }
        }
    }
    // the sheet, turned down at the top, and a pale hem all round
    for &(c, r) in inner {
        let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
        let end = (y + h).min(until);
        if end <= y {
            continue;
        }
        let mut pen = fx.floor();
        if r == top {
            pen.rect(x, y - 2.0, w, 30.0, [244.0, 242.0, 255.0], 0.97);
            pen.rect(x, y + 24.0, w, 4.0, [170.0, 164.0, 214.0], 0.9);
        }
        for (out, side) in [(!is_in(c - 1, r), x - 3.0), (!is_in(c + 1, r), x + w - 4.0)] {
            if out {
                pen.rect(side - 2.0, y, 11.0, end - y, INK, 0.5);
                pen.rect(side, y, 7.0, end - y, RIM, 0.95);
            }
        }
        if !is_in(c, r + 1) || until < y + h {
            pen.rect(x, end - 4.0, w, 13.0, INK, 0.5);
            pen.rect(x, end - 3.0, w, 8.0, RIM, 0.95);
        }
    }
}

/// A wooden headboard behind the back edge, with two fat pillows before it.
fn headboard(fx: &mut Fx, s: &Scene, k: f64) {
    if k <= 0.02 {
        return;
    }
    let (x0, x1, y) = row(s, false);
    let (mid, half) = (0.5 * (x0 + x1), 0.42 * (x1 - x0));
    let mut t = Tool::new(Place::facing((mid, y - 26.0, 0.0), 0.0));
    let line = [-1.0, -0.8, -0.4, 0.0, 0.4, 0.8, 1.0_f64].map(|v| (half * v, k * (76.0 + 34.0 * (1.0 - v * v))));
    let mut board: Vec<(f64, f64)> = line.to_vec();
    board.extend([(half, 0.0), (-half, 0.0)]);
    t.slab(&board, WOOD);
    t.taper(&line, 6.0, 6.0, [222.0, 148.0, 92.0]);
    for side in [-1.0, 1.0] {
        t.taper(&[(side * half, 0.0), (side * half, 96.0 * k)], 10.0, 10.0, WOOD)
            .dot((side * half, 108.0 * k), 15.0, [240.0, 176.0, 104.0]);
    }
    fx.tool(t);
    for side in [-1.0, 1.0] {
        let mut t = Tool::sized(
            Place::facing((mid + side * 0.46 * half, y - 8.0, 26.0 * k), -0.06 * side),
            k,
        );
        let w = 0.38 * half;
        let puffy: Vec<(f64, f64)> = [
            (-1.0, -0.9),
            (-0.5, -1.05),
            (0.0, -1.0),
            (0.5, -1.05),
            (1.0, -0.9),
            (0.93, 0.0),
            (1.04, 0.95),
            (0.5, 0.86),
            (0.0, 0.94),
            (-0.5, 0.86),
            (-1.04, 0.95),
            (-0.93, 0.0),
        ]
        .map(|(u, v)| (w * u, 27.0 * v))
        .to_vec();
        t.slab(&puffy, [246.0, 244.0, 255.0])
            .taper(&[(-0.8 * w, 14.0), (-0.55 * w, 5.0)], 1.8, 1.8, RIM)
            .flat()
            .taper(&[(0.8 * w, 14.0), (0.55 * w, 5.0)], 1.8, 1.8, RIM)
            .flat();
        fx.tool(t);
    }
}

/// Two yellow eyes in the dark under the front edge. They blink, look at whoever has its turn, and get wide when it grabs.
fn eyes(fx: &mut Fx, s: &Scene, it: &Stay, b: f64, c: f64, grabs: &[Grab]) {
    let (x0, x1, y) = row(s, true);
    let opens = eo(seg(c, -1.9, -1.6)) * (1.0 - seg(b, it.goes + 0.2, it.goes + 0.45));
    if opens <= 0.02 {
        return;
    }
    // (beside where the first arms come up, so that all of it can be seen)
    let (from, d) = (it.from, s.geo.depth());
    let alone = it.came.who.len() == 1;
    let arms = it.came.who.iter().map(|&v| s.foot_at(v, from)).map(|p| edge_for(s, p));
    let arms: Vec<f64> = arms.filter(|e| e.1 >= d).map(|e| e.0).collect();
    let room = if alone { 205.0 } else { 150.0 };
    let bad = |x: f64| {
        let near = arms.iter().map(|a| (room - (a - x).abs()).max(0.0)).fold(0.0, f64::max);
        near + 0.1 * (x - 0.5 * (x0 + x1)).abs()
    };
    let (least, most) = (x0 + 96.0, (x1 - 96.0).max(x0 + 96.0));
    let places = (0..=24).map(|i| lerp(least, most, f64::from(i) / 24.0));
    let x = places.min_by(|a, b| bad(*a).total_cmp(&bad(*b))).unwrap_or(least);
    let at = (x, y + 14.0, -34.0);
    let blink = |at: f64| hop(c, at - 0.13, at + 0.13);
    let now_and_then = {
        let u = (c / 3.0).rem_euclid(1.0);
        if c > 2.0 { bump(seg(u, 0.4, 0.5)) } else { 0.0 }
    };
    let shut = (blink(-1.0) + blink(-0.75) + now_and_then).min(1.0);
    let wide = grabs
        .iter()
        .map(|g| hop(b, g.b - 0.4, g.b + 0.6))
        .fold(hop(c, -0.4, 0.5), f64::max);
    let open = opens * (1.0 - 0.94 * shut) * (0.86 + 0.24 * wide);
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.oval((0.0, 0.0), 104.0 * opens, 40.0 * opens, RIM)
        .flat()
        .oval((0.0, 0.0), 99.0 * opens, 35.5 * opens, GAP)
        .flat();
    // where it looks
    let near = s.nearest((x, y), 900.0, |v| s.ring(v) == s.ring(it.by));
    let look = near.map_or(0.0, |v| ((s.foot(v).0 - x) / 220.0).clamp(-1.0, 1.0));
    for side in [-1.0, 1.0] {
        let (cx, high) = (44.0 * side, 27.0 * open);
        t.oval((cx, 0.0), 36.0, high + 2.0, [255.0, 176.0, 40.0])
            .flat()
            .oval((cx, 0.0), 33.0, high, [255.0, 232.0, 72.0])
            .flat();
        if open > 0.3 {
            t.oval(
                (cx + 13.0 * look, 0.0),
                6.5 + 3.0 * wide,
                0.84 * high,
                [30.0, 8.0, 40.0],
            )
            .flat()
            .dot((cx + 13.0 * look - 5.0, 0.4 * high), 4.4, WHITE)
            .flat();
        }
    }
    fx.tool(t);
    fx.glow(moved(at, (0.0, 6.0, 0.0)), 96.0, [255.0, 220.0, 60.0], 0.3 * open);
}

pub(super) fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let grabs = Grab::all(s, &it.did, -0.32);
    if let Some(g) = grabs
        .iter()
        .find(|g| g.who == who && (g.b - 0.6..g.out + g.flies + 1.6).contains(&b))
    {
        return g.body(s, b);
    }
    if who == it.by {
        // is there really nothing under it? just to be sure
        let k = there(b, it.goes + 0.8, it.goes + 1.7, 0.25);
        return Body {
            roll: 34.0 * k,
            by: (12.0 * k, 10.0 * k, 0.0),
            squash: (1.0 + 0.08 * k, 1.0 - 0.1 * k),
            ..Body::SAME
        };
    }
    Body::SAME
}
