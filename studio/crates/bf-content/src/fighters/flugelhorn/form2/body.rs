//! How the moth holds itself in every frame: which way its head has gone round its ball, how open its wings are, what its
//! feelers do. Each thing it does has a posture ([`Held`]); it glides from one into the next.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;

use super::act::{Scene, does};
use super::kit::{P2, Sheet, lerp, px, ss};
use super::moth::{self, LUNA, Mood, Wings};

/// Seconds from one posture to the next.
const GLIDES: f64 = 0.11;

/// How it holds itself.
#[derive(Clone, Copy, Debug)]
pub(super) struct Held {
    /// How far the head has gone round the ball, how far the wings lean (radians on the picture, clockwise from up).
    pub(super) head: f64,
    pub(super) rot: f64,
    /// How far open the wings are (1 flat), each times its own beat; how far swung forward.
    pub(super) open: [f64; 2],
    pub(super) fwd: f64,
    /// How flat its head is pressed against something.
    pub(super) press: f64,
    /// How much it is in the floor's own colours.
    pub(super) hide: f64,
    pub(super) feel: f64,
    pub(super) look: P2,
    pub(super) shut: f64,
    pub(super) daze: bool,
    /// Its wings are drawn somewhere else (round the lamp), or it is not drawn at all.
    pub(super) no_wings: bool,
    pub(super) unseen: bool,
}

impl Default for Held {
    fn default() -> Held {
        Held {
            head: 0.0,
            rot: 0.0,
            open: [1.0; 2],
            fwd: 0.0,
            press: 0.0,
            hide: 0.0,
            feel: 0.0,
            look: (0.0, 0.0),
            shut: 0.0,
            daze: false,
            no_wings: false,
            unseen: false,
        }
    }
}

/// The way from one angle to another, the short way round.
fn turn(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(TAU);
    if d > PI { d - TAU } else { d }
}

impl Held {
    pub(super) fn glide(self, to: Held, u: f64) -> Held {
        let u = ss(0.0, 1.0, u);
        Held {
            head: self.head + turn(self.head, to.head) * u,
            rot: self.rot + turn(self.rot, to.rot) * u,
            open: [lerp(self.open[0], to.open[0], u), lerp(self.open[1], to.open[1], u)],
            fwd: lerp(self.fwd, to.fwd, u),
            press: lerp(self.press, to.press, u),
            hide: lerp(self.hide, to.hide, u),
            feel: lerp(self.feel, to.feel, u),
            look: (lerp(self.look.0, to.look.0, u), lerp(self.look.1, to.look.1, u)),
            ..to
        }
    }
}

/// The angle of a way on the picture, clockwise from straight up.
pub(super) fn heading(d: P2) -> f64 {
    dmath::atan2(d.0, -d.1)
}

/// How fast ball `kk` goes on the picture (pixels a second).
pub(super) fn speed(s: &Scene<'_>, kk: usize, t: f64) -> P2 {
    let (a, b) = (s.was(kk, t - 0.035), s.was(kk, t + 0.035));
    let (a, b) = (px(s.cam(), a, 0.0), px(s.cam(), b, 0.0));
    ((b.0 - a.0) / 0.07, (b.1 - a.1) / 0.07)
}

/// Where its eyes go for something at `d` from it on the picture.
pub(super) fn eyes(d: P2) -> P2 {
    let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1.0);
    (2.2 * d.0 / l, 1.8 * d.1 / l)
}

/// The posture that goes with `doing`.
fn posture(s: &Scene<'_>, doing: i64) -> Held {
    let (me, foe) = (s.me_px(), s.foe_px());
    let d = (foe.0 - me.0, foe.1 - me.1);
    let to = heading(d);
    let v = speed(s, s.k, s.t);
    let going = (v.0 * v.0 + v.1 * v.1).sqrt();
    let b = s.beats();
    let flap = |hz: f64, deep: f64| 1.0 - deep * (0.5 - 0.5 * dmath::cos(TAU * hz * b));
    let look = eyes(d);
    let base = Held {
        look,
        ..Held::default()
    };
    match doing {
        does::STARES => Held {
            // it stops dead: only its feelers quiver
            feel: 1.0,
            open: [1.06; 2],
            head: 0.12 * to,
            ..base
        },
        does::LOADS => {
            // wings up, head low, and its behind wiggles
            let x = s.since(s.pose.since);
            let wiggle = 0.13 * dmath::sin(TAU * 3.2 * x) * ss(0.25, 0.5, x);
            Held {
                feel: -1.0,
                head: 0.62 * to,
                rot: 0.42 * to + wiggle,
                open: [0.46, 0.46],
                ..base
            }
        }
        does::FLIES => Held {
            feel: -1.0,
            head: to,
            rot: to,
            open: [flap(5.0, 0.5); 2],
            ..base
        },
        does::LAPS => {
            let way = if going > 30.0 { heading(v) } else { to };
            let lean = turn(way, to);
            Held {
                feel: 0.6,
                head: way + 0.35 * lean,
                rot: way,
                open: if lean > 0.0 { [1.0, 0.62] } else { [0.62, 1.0] },
                ..base
            }
        }
        does::HANGS => {
            // it looks left; it looks right
            let x = s.since(s.pose.since);
            let side = if x < 0.12 {
                0.0
            } else if x < 0.5 {
                -1.0
            } else if x < 0.88 {
                1.0
            } else {
                0.0
            };
            Held {
                feel: -2.0,
                head: 0.35 * side,
                rot: 0.0,
                open: [flap(3.0, 0.6); 2],
                look: (3.2 * side, 0.6),
                ..base
            }
        }
        does::SHUT => Held {
            feel: -1.0,
            head: to,
            rot: to,
            press: 1.0,
            open: [0.92; 2],
            fwd: 1.12,
            shut: 1.0,
            ..base
        },
        does::THROWN => {
            // it shakes its head
            let x = s.since(s.pose.since);
            let shake = 0.42 * dmath::sin(TAU * 3.4 * x) * (1.0 - ss(0.35, 0.8, x));
            Held {
                feel: 0.0,
                head: 0.5 * to * (1.0 - ss(0.0, 0.6, x)) + shake,
                rot: 0.4 * to * (1.0 - ss(0.0, 0.7, x)),
                open: [0.72; 2],
                daze: x < 0.62,
                ..base
            }
        }
        does::POST => {
            let x = s.since(s.pose.since);
            let way = if going > 60.0 { heading(v) } else { to };
            let hits = x > 0.52 && x < 0.86;
            let way = if hits {
                heading(speed(s, s.k, s.pose.since + 0.4 * s.beat))
            } else {
                way
            };
            Held {
                feel: -1.0,
                head: way,
                rot: way,
                press: if hits { 1.0 } else { 0.0 },
                open: [if hits { 1.0 } else { flap(5.0, 0.45) }; 2],
                fwd: if hits { 0.8 } else { 0.0 },
                shut: if hits { 1.0 } else { 0.0 },
                ..base
            }
        }
        does::FLAT => Held {
            // flat on the floor; only its eyes go after the enemy
            feel: -2.0,
            hide: 1.0,
            open: [1.08; 2],
            look: (1.3 * look.0, 1.3 * look.1),
            ..base
        },
        _ => {
            let lean = (0.0022 * v.0).clamp(-0.34, 0.34);
            Held {
                head: 0.5 * lean,
                rot: lean,
                open: [flap(2.0, 0.42); 2],
                ..base
            }
        }
    }
}

/// How it holds itself in this frame, before a special has its say.
pub(super) fn held(s: &Scene<'_>) -> Held {
    let q = &s.pose;
    let u = (s.t - q.since) / GLIDES;
    let now = posture(s, q.does);
    if u >= 1.0 || q.before == q.does || q.does == does::SHUT {
        return now;
    }
    posture(s, q.before).glide(now, u)
}

/// All of it that is drawn: the wings on one sheet, the head on another.
pub(super) struct Body {
    pub(super) c: P2,
    pub(super) r: f64,
    pub(super) held: Held,
    pub(super) lag: P2,
    pub(super) torn: usize,
    pub(super) scarf: usize,
    pub(super) frizz: f64,
    /// What shines in its eyes.
    pub(super) shine: Option<V3>,
}

impl Body {
    pub(super) fn of(s: &Scene<'_>, held: Held, shine: Option<V3>, hp: f64) -> Body {
        let v = speed(s, s.k, s.t - 0.03);
        let far = (v.0 * v.0 + v.1 * v.1).sqrt().max(1.0);
        let pull = (0.045 * far).min(20.0) / far;
        let sway = 2.0 * dmath::sin(TAU * 0.5 * s.beats());
        Body {
            c: s.me_px(),
            r: s.ball_r(s.me),
            held,
            lag: (-v.0 * pull + sway, -v.1 * pull),
            torn: usize::from(hp < 0.6) + usize::from(hp < 0.3),
            scarf: 0,
            frizz: 0.0,
            shine,
        }
    }

    fn mood(&self) -> Mood {
        Mood {
            feel: self.held.feel,
            look: self.held.look,
            shine: self.shine,
            shut: self.held.shut,
            daze: self.held.daze,
            frizz: self.frizz,
        }
    }

    pub(super) fn wings(&self) -> Wings {
        Wings {
            c: self.c,
            k: moth::scale(self.r),
            rot: self.held.rot,
            open: self.held.open,
            fwd: self.held.fwd,
            lag: self.lag,
        }
    }

    /// Its wings, behind its ball.
    pub(super) fn back(&self) -> Sheet {
        let w = self.wings();
        let mut sh = Sheet::new(self.c, 92.0 * w.k + 22.0);
        for side in 0..2 {
            w.draw(&mut sh, side, &LUNA, self.torn);
        }
        sh
    }

    /// Its collar, head and feelers, before it.
    pub(super) fn front(&self, t: f64) -> Sheet {
        let k = self.r / 22.0;
        let mut sh = Sheet::new(self.c, 92.0 * k);
        moth::scarf(&mut sh, self.c, k, self.held.head, self.scarf, self.lag, t);
        moth::head(&mut sh, self.c, k, self.held.head, self.held.press, &self.mood(), t);
        sh
    }
}
