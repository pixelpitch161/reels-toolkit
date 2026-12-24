//! MOTHERSHIP: the giant saucer over the stage, and the nine squares that it cuts out, lifts, turns half round and drops.

use bf_picture::dive::air::Panes;
use bf_picture::dive::tricks::Moved;

use super::super::prelude::*;
use super::saucer::{AMBER, COPPER, COPPER_DARK, COPPER_LIT, DRUMSKIN, MINT, STEEL, STEEL_DARK};
use super::soft;

type P2 = (f64, f64);

/// When its line runs round the piece, when that goes up, when it turns, and when the ship lets go of it.
const CUTS: (f64, f64) = (-2.95, -1.75);
const LIFTS: (f64, f64) = (-1.7, -0.8);
const TURNS: (f64, f64) = (-1.3, -0.4);
const LETS_GO: f64 = -0.24;
/// How high the piece goes.
const HIGH: f64 = 104.0;
/// Where on its page the ship has its hatch.
const HATCH: f64 = -76.0;
/// What falls off it.
const EARTH: V3 = [104.0, 76.0, 140.0];

/// What it cuts out.
pub struct Cut {
    /// The middle of the piece on the boards.
    pub mid: P2,
    squares: Vec<Sq>,
    /// Who is on it.
    pub on: Vec<usize>,
}

impl Cut {
    pub fn of(s: &Scene, p: &Played) -> Option<Cut> {
        let t = p.told("cuts")?;
        let (&mid, squares) = t.sq.split_first()?;
        Some(Cut {
            mid: s.at(mid),
            squares: squares.to_vec(),
            on: t.who.clone(),
        })
    }

    /// How high the piece is at beat `b`: it jerks free, goes up, hangs there, and falls.
    fn high(b: f64) -> f64 {
        let free = 16.0 * spring(seg(b, LIFTS.0, LIFTS.0 + 0.3));
        let rise = (HIGH - 16.0) * soft(seg(b, LIFTS.0 + 0.25, LIFTS.1));
        (free + rise) * (1.0 - ei(seg(b, LETS_GO, 0.0)))
    }

    /// Whoever is on it, a `friend` or not: it holds on, it floats as the floor falls away under it, and it is thrown up again
    /// as that lands.
    pub fn rides(&self, b: f64, friend: bool) -> Body {
        if b < 0.0 {
            let shakes = seg(b, LIFTS.0, LIFTS.0 + 0.1) * (1.0 - seg(b, LIFTS.1, LETS_GO));
            let floats = 52.0 * hop(b, LETS_GO, 0.0);
            return Body {
                roll: 9.0 * wave(3.0 * b) * shakes,
                ring: 1.0 - seg(floats, 0.0, 20.0),
                ..Body::up(floats + 7.0 * wave(2.5 * b).abs() * shakes)
            };
        }
        if friend {
            return Body::up(20.0 * hop(b, 0.05, 0.5));
        }
        let flat = 1.0 - seg(b, 0.12, 0.3);
        let lands = hop(b, 0.88, 1.15);
        Body {
            roll: 360.0 * soft(seg(b, 0.16, 0.9)),
            squash: (1.0 + 0.45 * flat + 0.2 * lands, 1.0 - 0.6 * flat - 0.2 * lands),
            ring: 1.0 - hop(b, 0.16, 0.9),
            ..Body::up(96.0 * hop(b, 0.16, 0.9))
        }
    }

    /// The whole of it.
    pub fn draws(&self, fx: &mut Fx, s: &Scene, b: f64, seed: u32) {
        let rim = outline(s, &self.squares);
        self.shadow(fx, s, b);
        if b < 0.0 {
            let u = seg(b, CUTS.0, CUTS.1);
            let k = 1.0 - seg(b, LIFTS.0 + 0.1, LIFTS.0 + 0.5);
            trace(fx, &rim, u, 6.0 + 9.0 * k, mix(INK, MINT, k), 0.0);
            if b > LIFTS.0 {
                self.piece(fx, s, &rim, b);
            }
        } else {
            // the whole stage gives way under it, and the cut is seen for a while
            let sinks = 26.0 * hop(b, 0.0, 0.26) - 9.0 * hop(b, 0.26, 0.5);
            fx.stage(Moved::up(-sinks));
            self.crash(fx, s, &rim, b, seed);
        }
        fx.apart_from_stage(|fx| {
            self.ship(fx, s, &rim, b, seed);
            if b > LIFTS.0 && b < 0.4 {
                crumbs(fx, &rim, b, seed);
            }
        });
    }

    /// How far it is turned at beat `b`, degrees.
    fn turned(b: f64) -> f64 {
        180.0 * soft(seg(b, TURNS.0, TURNS.1))
    }

    /// Where a point of it is at beat `b`.
    pub fn goes(&self, p: P3, b: f64) -> P3 {
        if b >= 0.0 {
            return p;
        }
        let a = Cut::turned(b).to_radians();
        let (c, d, x, y) = (dmath::cos(a), dmath::sin(a), p.0 - self.mid.0, p.1 - self.mid.1);
        (
            self.mid.0 + c * x - d * y,
            self.mid.1 + d * x + c * y,
            p.2 + Cut::high(b),
        )
    }

    /// The piece in the air: cut out with everything on it, and its boards once more before the ship behind it.
    fn piece(&self, fx: &mut Fx, s: &Scene, rim: &[P2], b: f64) {
        let moved = Moved {
            turn: Cut::turned(b),
            about: Some(self.mid),
            ..Moved::up(Cut::high(b))
        };
        let ends = |f: fn(i8, i8) -> i8, from: i8| {
            let (c, r) = (self.squares.iter().map(|q| q.c), self.squares.iter().map(|q| q.r));
            Sq::new(c.fold(from, f), r.fold(from, f))
        };
        let (from, to) = (ends(i8::min, i8::MAX), ends(i8::max, i8::MIN));
        if self.squares.len() == usize::from((to.c - from.c + 1) as u8) * usize::from((to.r - from.r + 1) as u8) {
            fx.piece(from, to, moved);
        } else {
            for &q in &self.squares {
                fx.piece(q, q, moved);
            }
        }
        let k = seg(b, LIFTS.0, LIFTS.0 + 0.15);
        let pulls = there(b, LIFTS.0 - 0.1, LETS_GO, 0.08);
        let lit = |col: V3| mix(col, MINT, 0.42 * pulls);
        let quad = |(x, y): P2, r: f64| {
            let at = |dx: f64, dy: f64| (x + r * dx, y + r * dy, 0.6);
            vec![at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)]
        };
        let mut panes = Vec::new();
        for &q in &self.squares {
            let at = s.at(q);
            let warm = seg((at.0 - s.geo.x0) / (s.geo.x1() - s.geo.x0), 0.0, 0.8);
            let col = mix([176.0, 124.0, 158.0], [128.0, 92.0, 204.0], warm);
            panes.push((quad(at, 50.0), lit(mix(col, INK, 0.45)), k));
            panes.push((quad(at, 46.5), lit(col), k));
            // (the boards)
            for y in [-16.0, 16.0] {
                let line = |dx: f64, dy: f64| (at.0 + dx, at.1 + y + dy, 0.8);
                let pts = vec![line(-46.0, -1.6), line(46.0, -1.6), line(46.0, 1.6), line(-46.0, 1.6)];
                panes.push((pts, lit(mix(col, INK, 0.3)), k));
            }
        }
        for &who in &self.on {
            let foot = s.foot(who);
            let round = (0..16).map(|i| up(polar(foot, f64::from(i) * dmath::TAU / 16.0, 38.0), 1.0));
            panes.push((round.collect(), INK, 0.4 * k));
        }
        // (it is as far away as its square that is farthest away just now)
        let away = |&&q: &&Sq| self.goes(up(s.at(q), 0.0), b).1;
        let Some(&far) = self.squares.iter().min_by(|p, q| away(p).total_cmp(&away(q))) else {
            return;
        };
        let edge = rim.iter().skip(1).map(|&q| up(q, 0.6)).collect();
        fx.panes(
            up(s.at(far), 0.0),
            Panes {
                edge,
                panes,
                glint: 0.0,
            },
        );
    }

    /// Its shadow slides over the stage, and off again as it goes.
    fn shadow(&self, fx: &mut Fx, s: &Scene, b: f64) {
        let (x0, x1, deep) = (s.geo.x0, s.geo.x1(), s.geo.depth());
        let comes = soft(seg(b, -4.0, -3.1));
        let goes = soft(seg(b, 0.5, 1.4));
        let mut pen = fx.floor();
        for (k, a) in [(0.86, 0.34), (0.74, 0.3)] {
            let at = (
                0.5 * (x0 + x1),
                s.geo.y0 + deep * (0.5 - 1.5 * (1.0 - comes) - 1.5 * goes),
            );
            pen.ellipse(at, k * (x1 - x0), k * deep, [16.0, 8.0, 40.0], a);
        }
    }

    /// The ship itself, behind everybody, its line and its light.
    fn ship(&self, fx: &mut Fx, s: &Scene, rim: &[P2], b: f64, seed: u32) {
        let (mid, y0) = (0.5 * (s.geo.x0 + s.geo.x1()), s.geo.y0);
        let top = headroom(s, (mid, y0, 0.0)) * std::f64::consts::FRAC_1_SQRT_2;
        let k = (s.geo.x1() - s.geo.x0).clamp(480.0, 900.0) / 640.0;
        // (it comes down heavily, gives way as it lifts, leaps as it lets go, and is off)
        let comes = spring(seg(b, -4.0, -3.0));
        let gives = 10.0 * hop(b, LIFTS.0, LIFTS.0 + 0.5) - 22.0 * hop(b, LETS_GO, 0.5);
        let off = 330.0 * (1.0 - comes) + 420.0 * ei(seg(b, 0.55, 1.45)) - gives;
        if off > 400.0 {
            return;
        }
        let x = mid + (self.mid.0 - mid).clamp(-110.0, 110.0);
        let lean = 0.018 * wave(0.4 * b) + 0.16 * seg(b, 0.55, 1.45);
        // (before the wall, behind everybody)
        let high = (top + off - 106.0 * k) * std::f64::consts::SQRT_2;
        let page = Place::facing((x, y0 - 0.5 * high - 20.0, 0.5 * high - 20.0), lean);
        let at = |p: P2| page.point((k * p.0, k * p.1));
        // it goes dark as it lets go
        let on = 1.0 - there(b, LETS_GO, 0.3, 0.05);
        let pulls = there(b, LIFTS.0 - 0.1, LETS_GO, 0.08);
        let cuts = there(b, CUTS.0, CUTS.1 + 0.05, 0.05);
        let bowl = |wide: f64, down: f64, from: f64, to: f64| -> Vec<P2> {
            let at = |i: u32| {
                let a = dmath::PI * lerp(from, to, f64::from(i) / 24.0);
                (wide * dmath::cos(a), 56.0 + down * dmath::sin(a))
            };
            (0..=24).map(at).collect()
        };
        let mut hull = Tool::sized(page, k);
        hull.slab(&bowl(318.0, 134.0, 1.0, 2.0), COPPER_DARK)
            .slab(&bowl(312.0, 110.0, 1.0, 2.0), COPPER);
        let mut lit = bowl(296.0, 98.0, 1.06, 1.4);
        lit.extend(bowl(284.0, 52.0, 1.06, 1.4).into_iter().rev());
        hull.slab(&lit, COPPER_LIT);
        // the hatch
        hull.oval((0.0, HATCH + 1.0), 104.0, 17.0, STEEL_DARK).oval(
            (0.0, HATCH),
            84.0,
            11.0,
            mix(INK, mix(MINT, WHITE, 0.4 * pulls), pulls.max(0.8 * cuts)),
        );
        // the lugs
        for a in [1.16, 1.34, 1.66, 1.84] {
            let (c, d) = (dmath::cos(a * dmath::PI), dmath::sin(a * dmath::PI));
            hull.rod(
                (322.0 * c, 52.0 + 36.0 * d),
                (296.0 * c, 50.0 + 88.0 * d),
                9.0,
                STEEL_DARK,
            )
            .metal();
        }
        let ring = |rx: f64, ry: f64, h: f64| -> Vec<P2> {
            let at = |i: u32| {
                let a = f64::from(i) * dmath::TAU / 32.0;
                (rx * dmath::cos(a), h + ry * dmath::sin(a))
            };
            (0..32).map(at).collect()
        };
        hull.slab(&ring(338.0, 36.0, 52.0), STEEL_DARK)
            .slab(&ring(332.0, 34.0, 66.0), STEEL)
            .slab(&ring(296.0, 25.0, 70.0), DRUMSKIN);
        let lamps: Vec<(P2, f64)> = (0..9)
            .map(|i| {
                let a = dmath::PI * (1.08 + 0.84 * f64::from(i) / 8.0);
                let run = 0.5 + 0.5 * dmath::cos(3.0 * a - dmath::PI * b);
                (
                    (334.0 * dmath::cos(a), 58.0 + 35.0 * dmath::sin(a)),
                    on * (0.35 + 0.65 * run),
                )
            })
            .collect();
        for &(p, on) in &lamps {
            hull.dot(p, 19.0, mix([92.0, 50.0, 30.0], [255.0, 226.0, 112.0], on));
        }
        fx.tool(hull);
        for &(p, on) in &lamps {
            fx.glow(at(p), 52.0 * k, AMBER, 0.55 * on);
        }
        let hatch = at((0.0, HATCH));
        if cuts > 0.0 && b < CUTS.1 {
            // its line of light goes round the piece
            let head = along_path(rim, seg(b, CUTS.0, CUTS.1)).0;
            fx.beam(hatch, up(head, 4.0), 17.0, MINT, cuts);
            fx.glow(up(head, 8.0), 60.0, MINT, 0.9);
            fx.lit(up(head, 60.0), MINT, 1.4, 150.0);
        }
        for i in 0..10_u32 {
            let t = lerp(CUTS.0, CUTS.1, f64::from(i) / 10.0);
            let (head, way) = along_path(rim, f64::from(i) / 10.0);
            fx.embers(
                up(head, 6.0),
                way + dmath::PI,
                (b - t) * s.beat,
                0.4,
                6,
                300.0,
                MINT,
                u64::from(seed + i),
            );
        }
        if pulls > 0.0 {
            self.light(fx, at, pulls, b);
        }
    }

    /// The light that lifts the piece: from the hatch down round it.
    fn light(&self, fx: &mut Fx, at: impl Fn(P2) -> P3, a: f64, b: f64) {
        let high = Cut::high(b);
        let cone = |r: f64, top: f64| -> Vec<P3> {
            let mut pts = vec![at((-top, HATCH))];
            pts.extend((0..=12).map(|i| up(polar(self.mid, dmath::PI * (1.0 - f64::from(i) / 12.0), r), high)));
            pts.push(at((top, HATCH)));
            pts
        };
        let back = vec![
            (cone(212.0, 84.0), MINT, 0.42 * a),
            (cone(150.0, 52.0), mix(MINT, WHITE, 0.5), 0.36 * a),
        ];
        fx.panes(
            up((self.mid.0, self.mid.1 - 170.0), 0.0),
            Panes {
                edge: Vec::new(),
                panes: back,
                glint: 0.9,
            },
        );
        // rings of light go up in it
        let hatch = at((0.0, HATCH));
        for i in 0..3 {
            let u = (0.9 * b + f64::from(i) / 3.0).rem_euclid(1.0);
            let (x, y, h) = between(up(self.mid, high), hatch, u);
            fx.arc3(
                (x, y, h),
                lerp(200.0, 80.0, u),
                0.1,
                dmath::PI - 0.1,
                11.0,
                mix(MINT, WHITE, 0.5),
                0.8 * a * (1.0 - u) * seg(u, 0.0, 0.15),
            );
        }
        fx.light().disc(self.mid, 230.0, MINT, 0.3 * a);
        fx.lit(up(self.mid, 120.0 + high), MINT, 1.5 * a, 330.0);
    }

    /// It is back in its hole: a wall of dust all round it.
    fn crash(&self, fx: &mut Fx, s: &Scene, rim: &[P2], b: f64, seed: u32) {
        let age = b * s.beat;
        let k = 1.0 - seg(b, 1.0, 2.2);
        if k > 0.0 {
            let mut pen = fx.floor();
            for l in rim.windows(2) {
                pen.line(l[0], l[1], 11.0, [14.0, 6.0, 26.0], 0.85 * k);
            }
        }
        fx.shock(self.mid, 330.0, seg(age, 0.0, 0.5), [250.0, 236.0, 214.0]);
        fx.flash(up(self.mid, 140.0), [255.0, 240.0, 220.0], 2.6, 420.0, age);
        for i in 0..18_u32 {
            let d = |n: u32| dice(seed, u64::from(4 * i + n));
            let (q, _) = along_path(rim, f64::from(i) / 18.0);
            let out = (q.0 - self.mid.0, q.1 - self.mid.1);
            let u = seg(age, 0.02 * d(0), 0.75 + 0.25 * d(1));
            let to = 1.0 + 0.22 * eo(u);
            let at = (self.mid.0 + to * out.0, self.mid.1 + to * out.1);
            let col = mix([176.0, 160.0, 214.0], WHITE, 0.5 * d(2));
            fx.puff(
                up(at, 24.0 + 60.0 * eo(u)),
                62.0 + 16.0 * d(3),
                col,
                u,
                u64::from(seed + i),
            );
            if i % 2 == 0 {
                fx.chips(
                    up(q, 10.0),
                    Some(angle(self.mid, q)),
                    age,
                    0.7,
                    4,
                    320.0,
                    CRUMB,
                    u64::from(seed + i),
                );
            }
        }
    }
}

/// Lumps that break off the edge of the piece as it goes up, and fall into the hole.
fn crumbs(fx: &mut Fx, rim: &[P2], b: f64, seed: u32) {
    for i in 0..20_u32 {
        let d = |n: u32| dice(seed + 7, u64::from(4 * i + n));
        let t = lerp(LIFTS.0, LETS_GO, d(0));
        let Some(u) = after(b, t, 0.7) else { continue };
        let ((x, y), _) = along_path(rim, d(1));
        let h = Cut::high(t) - 22.0 - 300.0 * u * u;
        if h < -40.0 {
            continue;
        }
        let r = 9.0 + 9.0 * d(2);
        let mut lump = Tool::new(Place::facing((x, y, h), 6.0 * d(3) + 5.0 * u));
        lump.slab(
            &[
                (-r, -0.4 * r),
                (-0.3 * r, -r),
                (0.9 * r, -0.6 * r),
                (r, 0.5 * r),
                (0.1 * r, r),
                (-0.8 * r, 0.6 * r),
            ],
            mix(EARTH, CRUMB, d(1)),
        );
        fx.tool(lump);
    }
}
