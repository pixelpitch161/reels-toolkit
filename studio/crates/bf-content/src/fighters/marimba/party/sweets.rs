//! The sweets: they jump out of whoever is whacked, bounce once and lie on the floor until somebody steps on them, the
//! children come, or Grandma takes one.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;

use super::act::Scene;
use super::can::Paper;
use super::kit::{P2, W2, deep, lerp, lerp2, pop, rnd, ss};
use super::marks;
use super::sprites::{Lay, sweet};

/// Seconds a sweet that is gone still needs to go.
const GOES: f64 = 0.4;

/// One of them.
#[derive(Clone, Copy, Debug)]
struct Sweet {
    no: i64,
    t: f64,
    from: W2,
    to: W2,
    which: i64,
    lies: f64,
    /// When it went, and how: 0 somebody slid on it, 1 there were too many, 2 the children, 3 Grandma.
    gone: Option<(f64, i64)>,
}

/// All of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Sweets {
    all: Vec<Sweet>,
}

/// Where a sweet is and how it lies.
struct Now {
    q: W2,
    h: f64,
    th: f64,
    k: P2,
    /// It lies on the floor.
    lies: bool,
}

impl Sweet {
    fn at(&self, t: f64) -> Option<Now> {
        if t < self.t {
            return None;
        }
        let sd = 400 + self.no.unsigned_abs();
        let air = (self.lies - self.t).max(0.12);
        let u = (t - self.t) / air;
        // most of them lie flat; a few a little askew
        let rest = 0.35 * (rnd(sd, 1) - 0.5);
        if u < 1.0 {
            // up out of the ball, down, and one bounce
            let first = 0.78;
            let (h, along, turns) = if u < first {
                let v = u / first;
                let top = 1.1 + 0.5 * air + 0.5 * rnd(sd, 2);
                (lerp(0.7, 0.0, v) + 4.0 * top * v * (1.0 - v), 0.86 * v, v)
            } else {
                let v = (u - first) / (1.0 - first);
                (4.0 * 0.22 * v * (1.0 - v), lerp(0.86, 1.0, v), 1.0)
            };
            let spin = (1.0 + (2.0 * rnd(sd, 3)).floor())
                * if self.to[0] - self.to[1] > self.from[0] - self.from[1] {
                    1.0
                } else {
                    -1.0
                };
            let k = pop((u / 0.12).min(1.0)).max(0.3);
            // (it lands a little squashed)
            let land = 1.0 - ((u - first).abs() / 0.07).min(1.0);
            return Some(Now {
                q: lerp2(self.from, self.to, along),
                h,
                th: spin * TAU * turns + rest,
                k: (k * (1.0 + 0.25 * land), k * (1.0 - 0.3 * land)),
                lies: false,
            });
        }
        let settle = ((t - self.lies) / 0.12).min(1.0);
        let mut now = Now {
            q: self.to,
            h: 0.0,
            th: rest,
            k: (1.0 + 0.2 * (1.0 - settle), 1.0 - 0.25 * (1.0 - settle)),
            lies: true,
        };
        if let Some((t1, how)) = self.gone.filter(|g| t >= g.0) {
            let v = (t - t1) / GOES;
            if v >= 1.0 {
                return None;
            }
            match how {
                0 => {
                    // it shoots out from under whoever stepped on it
                    let a = rnd(sd, 5) * TAU;
                    let go = 1.0 - (1.0 - v) * (1.0 - v);
                    now.q = [now.q[0] + 1.5 * go * dmath::cos(a), now.q[1] + 1.5 * go * dmath::sin(a)];
                    now.h = 2.6 * v * (1.0 - v);
                    now.th += 3.0 * TAU * go;
                    let k = 1.0 - ss(0.7, 1.0, v);
                    now.k = (k, k);
                    now.lies = false;
                }
                1 => {
                    let k = 1.0 - ss(0.0, 0.6, v) + 0.25 * dmath::sin(PI * (v / 0.3).min(1.0));
                    now.k = (k, k);
                }
                _ => {
                    // it is picked up
                    now.h = 0.9 * ss(0.0, 0.6, v);
                    let k = 1.0 - ss(0.4, 0.8, v);
                    now.k = (k, k);
                    now.lies = false;
                }
            }
        }
        (now.k.0 > 0.05).then_some(now)
    }
}

impl Sweets {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "mb_sweet" => self.all.push(Sweet {
                no: e.i(3),
                t: e.t,
                from: [e.f(4), e.f(5)],
                to: [e.f(6), e.f(7)],
                which: e.i(8),
                lies: e.f(9),
                gone: None,
            }),
            "mb_eaten" => {
                let no = e.i(3);
                if let Some(s) = self.all.iter_mut().rev().find(|s| s.no == no && s.gone.is_none()) {
                    // (the children take one here and one there, not all of them in the same moment)
                    let early = if e.i(4) == 2 {
                        0.8 * rnd(400 + no.unsigned_abs(), 9)
                    } else {
                        0.0
                    };
                    s.gone = Some(((e.t - early).max(s.lies), e.i(4)));
                }
            }
            _ => {}
        }
    }

    /// Those that are to be seen: how deep each lies, and its number for [`Sweets::draw`].
    pub(super) fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out: Vec<(f64, f64, u32)> = Vec::new();
        for (i, x) in self.all.iter().enumerate() {
            if let Some(n) = x.at(s.t) {
                let z = deep(s.cam(), n.q, n.h);
                out.push((if n.lies { f64::MAX } else { z }, z, i as u32));
            }
        }
        // (those on the floor lie over each other from the back to the front)
        out.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
        out.into_iter().map(|(z, _, i)| (z, i)).collect()
    }

    pub(super) fn draw(&self, s: &Scene<'_>, i: u32, on: &mut dyn Paper) {
        let Some((x, n)) = self.all.get(i as usize).and_then(|x| Some((x, x.at(s.t)?))) else {
            return;
        };
        let k = super::cones::away(s);
        let n = Now {
            k: (n.k.0 * k, n.k.1 * k),
            ..n
        };
        if k < 0.05 {
            return;
        }
        marks::shade(on, s.cam(), n.q, 0.24 * n.k.0 * (1.0 - 0.3 * n.h.min(2.0)), 0.35);
        let c = s.px(n.q, n.h);
        sweet(x.which).draw(
            on,
            (c.0, c.1 - 4.0),
            &Lay {
                k: n.k,
                th: n.th,
                edge: n.lies,
                ..Lay::default()
            },
        );
    }

    /// Where sweet number `no` lies at `t`, and which it is.
    #[allow(dead_code)] // Grandma's turn asks for the one she takes
    pub(super) fn find(&self, no: i64, t: f64) -> Option<(W2, i64)> {
        let x = self.all.iter().rev().find(|x| x.no == no && x.t <= t)?;
        Some((x.to, x.which))
    }
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value::{Float as F, Int as I};

    use super::super::act::tests::event;
    use super::*;

    #[test]
    fn a_sweet_flies_lies_and_goes() {
        let mut s = Sweets::default();
        s.read(&event(
            1.0,
            "mb_sweet",
            &[I(7), F(0.0), F(0.0), F(1.0), F(2.0), I(3), F(1.7)],
        ));
        s.read(&event(5.0, "mb_eaten", &[I(7), I(0)]));
        s.read(&event(5.0, "mb_eaten", &[I(99), I(0)]));
        let x = &s.all[0];
        assert!(x.at(0.9).is_none());
        let mid = x.at(1.25).expect("in the air");
        assert!(mid.h > 0.8 && !mid.lies);
        let down = x.at(3.0).expect("on the floor");
        assert!(down.lies && down.h == 0.0 && down.q == [1.0, 2.0]);
        assert!(x.at(5.1).is_some() && x.at(5.6).is_none());
        assert_eq!(s.find(7, 3.0), Some(([1.0, 2.0], 3)));
        // (never still, never a jump: a sixtieth of a second takes it nowhere far)
        let mut was = x.at(1.0).expect("there");
        for i in 1..60 {
            let n = x.at(1.0 + f64::from(i) / 60.0).expect("there");
            assert!((n.h - was.h).abs() < 0.3 && (n.q[1] - was.q[1]).abs() < 0.2);
            was = n;
        }
    }
}
