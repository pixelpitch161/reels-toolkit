//! The drum as a footballer: two ink eyes on its white head, two legs in striped socks, orange boots, and white gloves when it has something to
//! act. A [`Stance`] says what it is doing at a moment (how high its ball is, how it leans, what face it makes); [`Figure`] is that stance as this frame
//! shows it, with its feet on the floor and its kicking leg on its way to the enemy.
//!
//! Lengths are screen pixels for a ball of [`RP`] pixels' radius, from the ball's middle, x ahead (the way it faces), y down.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::lay::{Board, INK, Lay, P2, Rgb, WHITE, mix, star};
use super::show::{Act, Do, Show, W2};
use super::spot;

/// A ball's radius the figure is drawn for.
pub(super) const RP: f64 = 21.6;
/// How many pixels a unit of height is on the screen, for such a ball.
pub(super) const UP: f64 = 19.1;
/// How high its ball is carried on its legs, and how many pixels nearer to us than its shadow its soles are: legs that show, under a ball that is
/// still where the enemy's blows land.
pub(super) const TALL: f64 = 0.75;
const NEARER: f64 = 10.0;

const SOCK: Rgb = [240, 240, 244];
const HOOP: Rgb = [40, 40, 58];
const ORANGE: [Rgb; 3] = [[255, 104, 40], [168, 48, 28], [255, 188, 112]];
const GOLD: [Rgb; 3] = [[255, 200, 48], [176, 104, 16], [255, 244, 170]];
const STUD: Rgb = [206, 208, 224];
const MOUTH: Rgb = [120, 20, 34];
const TEAR: Rgb = [120, 200, 255];
const STARS: Rgb = [255, 216, 64];

/// The face it makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Mood {
    #[default]
    Plain,
    Smug,
    Mad,
    /// > < and a wide open mouth.
    Ow,
    /// One eye open.
    Peek,
    /// Eyes shut, a wide grin: it knows that one is in.
    Joy,
    /// Round eyes, a round mouth.
    Oh,
    /// It sees stars.
    Dizzy,
    /// It looks up.
    Up,
    /// Really hurt: small eyes, the mouth open, no sound.
    Hurt,
}

/// A foot: where its ankle is, how the boot is turned (0: flat, toe ahead; more: toe down), how much bigger than usual.
#[derive(Clone, Copy, Debug)]
pub(super) struct Foot {
    pub at: P2,
    pub deg: f64,
    pub k: f64,
    /// Its knee, when the leg does not find it by itself.
    pub knee: Option<P2>,
    /// Where its leg comes out of the ball, when not from under it.
    pub hip: Option<P2>,
    /// Drawn behind the ball.
    pub back: bool,
    /// The boot's toe points the other way.
    pub flip: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grip {
    /// A fist, holding on to something.
    Fist,
    Open,
}

/// What it does at a moment, as far as time alone says it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stance {
    pub act: Act,
    /// How far it is through that (0 to 1), and the seconds since it began.
    pub u: f64,
    pub dt: f64,
    /// How high the ball is, in units, how far the figure is turned (degrees, toward the way it faces), how the ball is squeezed.
    pub lift: f64,
    pub deg: f64,
    pub sx: f64,
    pub sy: f64,
    pub mood: Mood,
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn lerp(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// How far from the ball's middle a kicking leg comes out of it: at its edge, so that it never crosses the face.
const HIP: f64 = 19.0;
/// Seconds everything stands still as the boot meets them (`bf_sim::brain::bdrum::STOP`).
pub(super) const STOP: f64 = 0.1;
/// Seconds the boot takes from the end of its back-swing to the ball.
const WHIP: f64 = 0.11;

impl Stance {
    /// What it does at `t`.
    pub fn of(show: &Show, t: f64) -> Stance {
        let act = show.act(t);
        let len = (act.t1 - act.t0).max(1e-6);
        let u = ((t - act.t0) / len).clamp(0.0, 1.0);
        let dt = t - act.t0;
        let mut s = Stance {
            act,
            u,
            dt,
            lift: TALL,
            deg: 0.0,
            sx: 1.0,
            sy: 1.0,
            mood: Mood::Plain,
        };
        let mile = show.mile(0, t);
        let bob = 0.09 * dmath::sin(mile * STRIDE * 2.0).abs();
        match act.what {
            Do::Free => {
                s.lift += bob;
                s.mood = Mood::Smug;
            }
            Do::Trap => {
                s.lift += bob;
                s.deg = 7.0;
                s.mood = Mood::Mad;
            }
            Do::Plant => {
                // it leans back and sinks a little; then up on its toes into the kick
                let back = ss(0.0, 0.5, u) * (1.0 - ss(1.0 - WHIP / len, 1.0, u));
                s.lift += -0.3 * back;
                s.deg = -13.0 * back;
                s.mood = Mood::Mad;
            }
            Do::Kick => {
                s.lift += 0.3 * ss(0.5, 1.0, u) - 0.3 * (1.0 - ss(0.4, 0.8, u));
                s.deg = -17.0 * (1.0 - 0.5 * u);
                s.mood = Mood::Mad;
            }
            Do::Slide => {
                s.lift = TALL + (0.12 - TALL) * ss(0.0, 0.15, u);
                s.deg = -24.0;
                s.mood = Mood::Mad;
            }
            Do::Fly => {
                s.lift += bob + 0.12;
                s.deg = 4.0 * dmath::sin(mile * STRIDE);
                s.mood = Mood::Joy;
            }
            Do::Knees => {
                let up = ss(0.72, 0.95, u);
                s.lift = 0.38 + (TALL - 0.38) * up;
                s.deg = -12.0 * (1.0 - up);
                s.mood = Mood::Joy;
            }
            Do::Air => {
                // once and a half round, and down on its seat
                if u < 0.42 {
                    let v = u / 0.42;
                    s.deg = -360.0 * (1.0 - (1.0 - v) * (1.0 - v));
                    s.lift = TALL + 0.5 * dmath::sin(PI * v);
                    s.mood = Mood::Oh;
                } else {
                    s.lift = 0.0;
                    let v = (u - 0.42) / 0.58;
                    let b = (1.0 - v * 3.0).max(0.0);
                    (s.sx, s.sy) = (1.0 + 0.16 * b, 1.0 - 0.2 * b);
                    s.mood = Mood::Dizzy;
                }
            }
            Do::Oh => s.mood = Mood::Oh,
            Do::Hurt => {
                s.lift = TALL + (0.2 - TALL) * ss(0.0, 0.12, dt);
                // it rolls as far as it goes, in steps one can see
                s.deg = ((show.mile(0, t) - show.mile(0, act.t0)) / R * 57.3 / 30.0).round() * 30.0;
                s.mood = Mood::Ow;
            }
            Do::Peek => {
                s.lift = 0.0;
                s.deg = -62.0;
                s.mood = if dt < 0.12 { Mood::Ow } else { Mood::Peek };
            }
            Do::Fine => {
                let v = (dt / 0.34).clamp(0.0, 1.0);
                s.lift = TALL * ss(0.0, 0.6, v) + 1.0 * dmath::sin(PI * v);
                s.deg = -62.0 * (1.0 - ss(0.0, 0.5, v));
                s.mood = Mood::Smug;
            }
            Do::Bicycle => {
                // over backwards: upside down at the kick, on its feet again at the end
                let at = BICYCLE;
                let turn = if u < at {
                    180.0 * ss(0.0, at, u)
                } else {
                    180.0 + 180.0 * ss(at + 0.12, 0.92, u)
                };
                s.deg = -turn;
                s.lift = TALL + 0.75 * dmath::sin(PI * (u / 0.95).min(1.0))
                    - 0.35 * ss(0.0, at, u) * (1.0 - ss(0.6, 0.95, u));
                s.mood = Mood::Mad;
            }
            Do::Dazed => {
                s.lift = 0.0;
                let b = (1.0 - dt / 0.22).max(0.0);
                (s.sx, s.sy) = (1.0 + 0.22 * b, 1.0 - 0.3 * b);
                s.mood = Mood::Dizzy;
            }
            Do::Stroll => {
                s.lift += 0.5 * bob;
                s.mood = Mood::Smug;
            }
            Do::Tap => s.mood = Mood::Up,
            Do::Header => {
                // down at the knees, and up
                let v = u / BOOM;
                if v < 1.0 {
                    let crouch = ss(0.35, 0.85, v);
                    s.lift = TALL - 0.5 * crouch;
                    s.sy = 1.0 - 0.1 * crouch;
                    s.sx = 1.0 + 0.08 * crouch;
                    s.mood = Mood::Up;
                } else {
                    let w = (dt - BOOM * len).max(0.0);
                    let up = (1.0 - w / 0.36).max(0.0);
                    s.lift = TALL + 0.75 * up;
                    s.sy = 1.0 + 0.2 * up;
                    s.sx = 1.0 - 0.12 * up;
                    s.mood = if w < 0.3 { Mood::Mad } else { Mood::Smug };
                }
            }
            Do::Stare => s.mood = Mood::Mad,
            Do::Topple => {
                // stiff as a board, over to one side, and it bounces once
                let v = (dt / 0.26).clamp(0.0, 1.0);
                let hop = if dt > 0.26 {
                    dmath::sin(PI * ((dt - 0.26) / 0.16).min(1.0))
                } else {
                    0.0
                };
                s.deg = -62.0 * v * v + 9.0 * hop;
                s.lift = TALL * (1.0 - v * v) + 0.22 * hop;
                s.mood = Mood::Ow;
            }
            Do::Shirt => {
                let hop = dmath::sin(PI * ((t - act.t0) / show.beat).fract());
                let off = t >= show.ends.shirt.map_or(act.t1, |q| q.rip);
                s.lift += if off { 0.35 * hop } else { -0.15 };
                s.deg = if off { 0.0 } else { 6.0 };
                s.mood = if off { Mood::Joy } else { Mood::Mad };
                if !off {
                    // it pulls
                    let v = ss(0.4, 1.0, dt / show.beat);
                    (s.sx, s.sy) = (1.0 - 0.1 * v, 1.0 + 0.16 * v);
                }
            }
            Do::Beaten => {
                // over on its back in the air, and that is that
                s.deg = -180.0 - 360.0 * (1.0 - ss(0.0, 0.42, dt));
                s.lift = 0.0;
                let b = if dt > 0.42 {
                    (1.0 - (dt - 0.42) / 0.2).max(0.0)
                } else {
                    0.0
                };
                (s.sx, s.sy) = (1.0 + 0.2 * b, 1.0 - 0.26 * b);
                s.mood = Mood::Hurt;
            }
        }
        s
    }
}

/// Where in the bicycle kick the boot meets them, and in the header its head does (of the whole).
const BICYCLE: f64 = 0.5 / 1.4;
const BOOM: f64 = 0.5;
/// Radians of its running step for each unit of its way.
const STRIDE: f64 = 3.3;

/// The figure as one frame shows it.
#[derive(Clone, Debug)]
pub(super) struct Figure {
    /// The ball's middle on the screen, how much bigger or smaller than usual everything is, how it is turned and whether it faces left.
    pub c: P2,
    pub s: f64,
    pub deg: f64,
    pub flip: bool,
    pub feet: [Foot; 2],
    pub hands: [Option<(P2, Grip, bool)>; 2],
    pub stance: Stance,
    /// How far its boots are gold.
    pub gold: f64,
    /// What flies round its head: stars (how long already).
    pub stars: Option<f64>,
    /// The boot that has come off: where it is from the ball's middle, how it is turned.
    off: Option<(P2, f64)>,
}

/// A foot that does nothing in particular.
fn foot(x: f64, y: f64, deg: f64) -> Foot {
    Foot {
        at: (x, y),
        deg,
        k: 1.0,
        knee: None,
        hip: None,
        back: false,
        flip: false,
    }
}

/// Where a floor point is on the screen, `h` high.
pub(super) fn screen(cam: &Cam, q: W2, h: f64) -> P2 {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

/// The way `way` over the floor at `q` goes on the screen (length 1).
pub(super) fn heads(cam: &Cam, q: W2, way: W2) -> P2 {
    let (a, b) = (
        screen(cam, q, R),
        screen(cam, [q[0] + 0.5 * way[0], q[1] + 0.5 * way[1]], R),
    );
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dmath::hypot(dx, dy);
    if n < 1e-6 { (1.0, 0.0) } else { (dx / n, dy / n) }
}

/// Whether it faces left at `t`: the way it goes, or its enemy when it stands.
pub(super) fn flips(show: &Show, cam: &Cam, me: W2, foe: W2, t: f64) -> bool {
    let act = show.act(t);
    let going = show.mile(0, t) - show.mile(0, t - 0.12);
    match act.what {
        Do::Free if going < 0.12 => screen(cam, foe, R).0 < screen(cam, me, R).0,
        Do::Free | Do::Fly | Do::Stroll => show.faces_left(t),
        _ => heads(cam, me, act.way).0 < 0.0,
    }
}

/// Where its eyes look, in pixels: at the enemy, as a rule.
pub(super) fn looks(p: &PictureCtx, show: &Show, stance: &Stance, t: f64) -> P2 {
    let cam = p.camera(t);
    let i = p.sim_i(t);
    let (a, b) = (
        screen(&cam, p.run.p(i, show.k), R),
        screen(&cam, p.run.p(i, 1 - show.k), R),
    );
    let high = show.height(1, t).unwrap_or(0.0) * UP;
    let d = (b.0 - a.0, b.1 - high - a.1);
    let n = dmath::hypot(d.0, d.1).max(1.0);
    match stance.act.what {
        Do::Fly | Do::Knees | Do::Air | Do::Dazed | Do::Hurt => (0.0, 0.0),
        Do::Oh => (2.0 * dmath::sin(t * 9.0), 0.5),
        // (after the K.O. there is nobody to look at but the viewer)
        Do::Peek if t > show.ends.home || stance.act.t0 > p.t_ko => (0.0, 0.0),
        Do::Peek => (1.0, 0.0),
        Do::Topple | Do::Shirt | Do::Beaten => (0.0, 0.0),
        Do::Stroll => (2.0 * if show.faces_left(t) { -1.0 } else { 1.0 }, -2.0),
        Do::Tap => (0.0, -2.5),
        Do::Header => (0.0, -3.0),
        _ => (2.0 * d.0 / n, 1.6 * d.1 / n),
    }
}

impl Figure {
    /// The figure of a ball at `p` in the stance `st`, `lift` high.
    pub fn new(show: &Show, f: &FrameCtx<'_>, stance: Stance, t: f64) -> Figure {
        let me = &f.fs[show.k];
        let foe = &f.fs[1 - show.k];
        let cam = f.cam;
        let w = to_world(me.p[0], me.p[1], R + me.lift);
        let c = cam.wp(&[w])[0];
        let s = R * cam.f / cam.depth(&[w])[0] * me.scale / RP;
        let e = screen(cam, foe.p, R + foe.lift);
        let act = stance.act;
        let going = show.mile(0, t) - show.mile(0, t - 0.12);
        let way = heads(cam, me.p, act.way);
        let flip = flips(show, cam, me.p, foe.p, t);
        let floor = RP + stance.lift * UP + NEARER;
        let sole = floor - 12.0;
        let mut g = Figure {
            c,
            s,
            deg: stance.deg,
            flip,
            feet: [foot(-9.0, sole, 0.0), foot(9.0, sole + 2.0, 0.0)],
            hands: [None, None],
            stance,
            gold: 0.0,
            stars: None,
            off: None,
        };
        let dir = if flip { -1.0 } else { 1.0 };
        g.pose(show, t, dir, way, (e.0, e.1), sole, going);
        g.giant(show, f, t, dir, way, floor);
        g
    }

    /// A running step: how far along it is, and how long a step it takes.
    fn run(&mut self, phase: f64, long: f64, high: f64, sole: f64) {
        for (i, ft) in self.feet.iter_mut().enumerate() {
            let a = (phase + PI * i as f64).rem_euclid(TAU);
            *ft = if a < PI {
                // through the air, from behind to in front
                let v = a / PI;
                foot(
                    -long + 2.0 * long * ss(0.0, 1.0, v),
                    sole - high * dmath::sin(a),
                    62.0 * dmath::sin(PI * dmath::pow(v, 0.6)) * (1.0 - v) - 14.0 * v,
                )
            } else {
                let v = (a - PI) / PI;
                foot(long - 2.0 * long * v, sole, 26.0 * ss(0.7, 1.0, v))
            };
            ft.back = i == 0;
        }
    }

    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn pose(&mut self, show: &Show, t: f64, dir: f64, way: P2, foe: P2, sole: f64, going: f64) {
        let (st, act) = (self.stance, self.stance.act);
        let (u, dt) = (st.u, st.dt);
        let len = (act.t1 - act.t0).max(1e-6);
        let phase = show.mile(0, t) * STRIDE;
        self.feet[0].back = true;
        match act.what {
            Do::Free | Do::Trap | Do::Fly => {
                if going > 0.03 {
                    let k = (going / 0.3).clamp(0.35, 1.0);
                    self.run(phase, 20.0 * k, 13.0 * k, sole);
                    if act.what == Do::Free {
                        self.deg = 8.0 * k;
                    }
                }
                if act.what == Do::Trap && dt < 0.13 {
                    // the inside of its boot touches them: tip
                    self.feet[1] = foot(27.0, sole - 8.0, -18.0);
                }
                if act.what == Do::Fly {
                    // arms out, like an aeroplane
                    let w = 5.0 * dmath::sin(phase);
                    self.hands = [
                        Some(((-34.0, -8.0 + w), Grip::Open, true)),
                        Some(((34.0, -8.0 - w), Grip::Open, false)),
                    ];
                }
            }
            Do::Plant => {
                let back = ss(0.0, 0.45, u);
                let whip = ((dt - (len - WHIP)) / WHIP).clamp(0.0, 1.0);
                self.feet[0] = foot(4.0, sole + 1.0, 0.0);
                self.feet[0].back = way.1 > 0.2;
                let drawn = self.drawn_back(way, dir);
                let strike = self.strike(foe, dir);
                let mut k = foot(0.0, 0.0, 0.0);
                if whip > 0.0 {
                    // from behind it, down past the standing foot, to the ball
                    let low = (6.0, sole - 4.0);
                    k.at = lerp(lerp(drawn.at, low, whip), lerp(low, strike.at, whip), whip);
                    k.deg = drawn.deg + (strike.deg - drawn.deg) * whip;
                    k.k = 1.0 + (strike.k - 1.0) * whip;
                    k.hip = strike.hip.filter(|_| whip > 0.6);
                } else {
                    let from = foot(14.0, sole, 0.0);
                    k.at = lerp(from.at, drawn.at, back);
                    k.deg = drawn.deg * back;
                    // it trembles there
                    if back >= 1.0 {
                        k.at.0 += 1.0 * dmath::sin(t * 60.0);
                    }
                }
                self.feet[1] = k;
            }
            Do::Kick => {
                // the boot goes on where it went, and up
                self.feet[0] = foot(2.0, sole + 1.0, 0.0);
                self.feet[0].back = way.1 > 0.2;
                self.feet[1] = if dt < STOP {
                    self.strike(foe, dir)
                } else {
                    self.follow(way, dir, (dt - STOP) / (len - STOP).max(1e-6))
                };
            }
            Do::Slide => {
                let y = way.1 * 34.0;
                self.feet[1] = foot(48.0, sole.min(14.0) + 4.0 + 0.4 * y, -14.0);
                self.feet[1].k = 1.2;
                self.feet[1].knee = Some((26.0, 14.0 + 0.2 * y));
                self.feet[0] = foot(8.0, 17.0, 10.0);
                self.feet[0].knee = Some((24.0, 6.0));
                self.hands[0] = Some(((-28.0, 10.0), Grip::Fist, true));
                self.unturn();
            }
            Do::Knees => {
                let up = ss(0.72, 0.95, u);
                let knee = |x: f64| (x, 26.0);
                if up < 0.5 {
                    self.feet[0] = foot(-26.0, 23.0, 80.0);
                    self.feet[0].knee = Some(knee(2.0));
                    self.feet[1] = foot(-19.0, 25.0, 80.0);
                    self.feet[1].knee = Some(knee(12.0));
                    self.unturn();
                }
                let w = 3.0 * dmath::sin(t * 22.0);
                self.hands = [
                    Some(((-27.0, -24.0 + w), Grip::Open, true)),
                    Some(((27.0, -24.0 - w), Grip::Open, false)),
                ];
            }
            Do::Air => {
                if u < 0.42 {
                    self.feet[0] = foot(-4.0, 34.0, 10.0);
                    self.feet[1] = foot(38.0, 6.0, -20.0);
                } else {
                    self.sit();
                    self.stars = Some(dt);
                }
            }
            Do::Dazed => {
                self.sit();
                self.stars = Some(dt);
            }
            Do::Oh => {
                self.hands = [
                    Some(((-14.0, -20.0), Grip::Fist, true)),
                    Some(((14.0, -20.0), Grip::Fist, false)),
                ];
            }
            Do::Topple if dt < 0.2 => {
                self.hands = [
                    Some(((-26.0, -18.0), Grip::Open, true)),
                    Some(((26.0, -18.0), Grip::Open, false)),
                ];
            }
            Do::Shirt => {
                let Some(q) = show.ends.shirt else { return };
                if t < q.rip {
                    // both hands on the edge of its head
                    let v = 3.0 * ss(0.4, 1.0, dt / show.beat);
                    self.hands = [
                        Some(((-13.0, -17.0 - v), Grip::Fist, true)),
                        Some(((13.0, -17.0 - v), Grip::Fist, false)),
                    ];
                } else if t < q.toss {
                    self.hands = [
                        Some(((-24.0, 9.0), Grip::Fist, true)),
                        Some((super::ends::hand(show, t).0, Grip::Fist, false)),
                    ];
                } else {
                    self.hands = [
                        Some(((-30.0, -18.0), Grip::Open, true)),
                        Some(((30.0, -18.0), Grip::Open, false)),
                    ];
                }
            }
            Do::Beaten => {
                // (its feet are where its head was)
                let kick = 5.0 * dmath::exp(-dt * 3.0) * dmath::sin(dt * 20.0);
                self.feet = [foot(-10.0 - kick, 38.0, -14.0), foot(9.0 + kick, 41.0, 8.0)];
                self.hands = [
                    Some(((-25.0, -16.0), Grip::Open, true)),
                    Some(((25.0, -16.0), Grip::Open, false)),
                ];
                self.off = super::ends::off(show, (9.0, -41.0), t);
            }
            Do::Hurt | Do::Peek | Do::Topple => {
                // one shin in both hands, the other leg out
                let kick = if act.what == Do::Hurt {
                    5.0 * dmath::sin(t * 26.0)
                } else {
                    0.0
                };
                self.feet[1] = foot(40.0, -8.0, 60.0);
                self.feet[1].knee = Some((26.0, 14.0));
                self.feet[0] = foot(18.0 + kick, 34.0, 20.0);
                self.feet[0].back = true;
                self.hands = [
                    Some(((30.0, 4.0), Grip::Fist, false)),
                    Some(((35.0, -4.0), Grip::Fist, false)),
                ];
            }
            Do::Fine => {
                let v = (dt / 0.34).clamp(0.0, 1.0);
                if v < 1.0 {
                    self.feet[0] = foot(-12.0, 30.0, 40.0);
                    self.feet[1] = foot(10.0, 33.0, 30.0);
                } else {
                    // what? me?
                    let w = 3.0 * (dmath::sin(t * 12.0));
                    self.hands = [
                        Some(((-33.0, 2.0 + w), Grip::Open, true)),
                        Some(((33.0, 2.0 + w), Grip::Open, false)),
                    ];
                }
            }
            Do::Bicycle => {
                // scissors: one leg down, the other to the ball above it
                let near = (1.0 - ((u - BICYCLE) / 0.2).abs()).max(0.0);
                self.feet[0] = foot(-16.0 - 6.0 * near, 34.0, 30.0);
                let (free, hits) = (foot(6.0, 34.0, 0.0), self.strike(foe, dir));
                self.feet[1] = foot(0.0, 0.0, free.deg + (hits.deg - free.deg) * near);
                self.feet[1].at = lerp(free.at, hits.at, near);
                self.feet[1].hip = hits.hip.filter(|_| near > 0.5);
                self.feet[1].k = 1.0 + 0.45 * near;
                self.hands = [
                    Some(((-30.0, -6.0), Grip::Open, true)),
                    Some(((30.0, -10.0), Grip::Open, false)),
                ];
                if u > 0.92 {
                    self.feet = [foot(-9.0, sole, 0.0), foot(9.0, sole + 2.0, 0.0)];
                    self.hands = [None, None];
                }
            }
            Do::Stroll => {
                if going > 0.02 {
                    self.run(phase * 1.15, 12.0, 6.0, sole);
                }
            }
            Do::Tap => {
                let tap = dmath::sin(PI * ((dt / (0.5 * show.beat)).fract())).max(0.0);
                self.feet[1] = foot(13.0, sole + 2.0, -26.0 * tap);
                self.hands = [
                    Some(((-23.0, 7.0), Grip::Fist, true)),
                    Some(((23.0, 7.0), Grip::Fist, false)),
                ];
            }
            Do::Header => {
                if u < BOOM {
                    self.hands = [
                        Some(((-30.0, 6.0), Grip::Open, true)),
                        Some(((30.0, 6.0), Grip::Open, false)),
                    ];
                } else if u < BOOM + 0.3 {
                    self.feet[0] = foot(-10.0, sole + 2.0, 40.0);
                    self.feet[1] = foot(8.0, sole + 3.0, 40.0);
                }
            }
            Do::Stare => {
                self.feet[0] = foot(-2.0, sole, 0.0);
                self.feet[1] = foot(9.0, sole + 1.0, 0.0);
            }
        }
    }

    /// SUDDEN DEATH: the kicking boot at its size, from the first time it grows until they are gone.
    fn giant(&mut self, show: &Show, f: &FrameCtx<'_>, t: f64, dir: f64, way: P2, floor: f64) {
        let (k, gold) = spot::boot(show, t);
        if k <= 1.02 {
            return;
        }
        self.gold = gold;
        let Some(q) = show.penalty(t) else { return };
        let rest = foot(10.0 + 7.0 * k, floor - 12.0 * k, 0.0);
        let strike = self.strike_with(screen(f.cam, q.spot, R), dir, k, 130.0);
        let mut f = if t < q.plant {
            rest
        } else if t < q.kick {
            {
                let (dt, len) = (t - q.plant, (q.kick - q.plant).max(1e-6));
                let back = foot(-22.0 - 12.0 * k, 2.0 - 7.0 * way.1 * k, 78.0);
                let u = ss(0.0, 0.5, dt / len);
                let whip = ((dt - (len - WHIP)) / WHIP).clamp(0.0, 1.0);
                let low = (4.0, floor - 10.0 * k);
                if whip > 0.0 {
                    let mut f = foot(0.0, 0.0, back.deg + (strike.deg - back.deg) * whip);
                    f.at = lerp(lerp(back.at, low, whip), lerp(low, strike.at, whip), whip);
                    f.hip = strike.hip.filter(|_| whip > 0.6);
                    f
                } else {
                    let mut f = foot(0.0, 0.0, back.deg * u);
                    f.at = lerp(rest.at, back.at, u);
                    f.at.0 += 1.5 * dmath::sin(t * 55.0) * ss(0.4, 0.6, dt / len);
                    f
                }
            }
        } else {
            // at the ball; then it swings on after them as it gets small again
            let on = ss(0.0, 0.3, t - q.gone);
            let mut f = strike;
            f.at.1 -= 60.0 * on;
            f.deg -= 50.0 * on;
            f
        };
        f.k = k;
        self.feet[1] = f;
    }

    /// Feet that are told in the picture's own directions, not the leaning figure's: turned back.
    fn unturn(&mut self) {
        let b = Board::new((0.0, 0.0), 1.0, -self.deg, false);
        for f in &mut self.feet {
            f.at = b.at(f.at.0, f.at.1);
            f.knee = f.knee.map(|k| b.at(k.0, k.1));
            f.deg -= self.deg;
        }
    }

    /// On its seat, its legs out in front.
    fn sit(&mut self) {
        self.feet[0] = foot(27.0, 12.0, -62.0);
        self.feet[0].knee = Some((19.0, 6.0));
        self.feet[0].back = false;
        self.feet[1] = foot(23.0, 18.0, -58.0);
        self.feet[1].knee = Some((14.0, 11.0));
        self.hands = [Some(((-24.0, 14.0), Grip::Fist, true)), None];
    }

    /// The leg drawn back for a kick along `way` on the screen.
    fn drawn_back(&self, way: P2, dir: f64) -> Foot {
        let mut f = foot(-34.0 * (way.0 * dir).max(0.35) - 4.0, 12.0 - 16.0 * way.1, 88.0);
        f.at.1 = f.at.1.clamp(-4.0, 26.0);
        f
    }

    /// The boot at the ball `foe` (a point on the screen).
    fn strike(&self, foe: P2, dir: f64) -> Foot {
        self.strike_with(foe, dir, 1.45, 70.0)
    }

    /// The same with a boot `k` times as big, its ankle at most `most` pixels away.
    fn strike_with(&self, foe: P2, dir: f64, k: f64, most: f64) -> Foot {
        let d = ((foe.0 - self.c.0) / self.s, (foe.1 - self.c.1) / self.s);
        let n = dmath::hypot(d.0, d.1).max(1.0);
        let w = (d.0 / n, d.1 / n);
        // the toe is 17 pixels from the ankle (of a boot of the usual size), the ball's edge a radius from its middle
        let far = (n - RP - 17.3 * k).clamp(24.0, most);
        let mut f = foot(
            w.0 * dir * far,
            w.1 * far + 3.0,
            dmath::atan2(w.1, (w.0 * dir).max(0.05)) * 57.3 - 6.0,
        );
        f.k = k;
        let hip = (w.0 * dir * HIP, w.1 * HIP);
        // (told on the screen, not in the leaning figure)
        let b = Board::new((0.0, 0.0), 1.0, -self.deg, false);
        f.at = b.at(f.at.0, f.at.1);
        f.hip = Some(b.at(hip.0, hip.1));
        f.deg -= self.deg;
        f
    }

    /// The leg after a kick along `way`, `u` through its follow-through.
    fn follow(&self, way: P2, dir: f64, u: f64) -> Foot {
        let v = 1.0 - (1.0 - u) * (1.0 - u);
        let x = (way.0 * dir).max(0.05);
        let a = dmath::atan2(way.1, x) - 0.75 * v;
        let far = 48.0 - 8.0 * v;
        let mut f = foot(far * dmath::cos(a), far * dmath::sin(a) + 3.0, a * 57.3 - 6.0);
        f.k = 1.45 - 0.3 * v;
        let b = Board::new((0.0, 0.0), 1.0, -self.deg, false);
        f.hip = Some(b.at(HIP * dmath::cos(a), HIP * dmath::sin(a)));
        f.at = b.at(f.at.0, f.at.1);
        f.deg -= self.deg;
        f
    }

    fn board(&self) -> Board {
        Board::new(self.c, self.s, self.deg, self.flip)
    }

    /// Draws one leg on `l`.
    fn leg(&self, l: &mut Lay, i: usize) {
        let ft = &self.feet[i];
        let b = self.board();
        // (a kick that goes up the screen comes out from behind the ball)
        let hip = ft.hip.unwrap_or((if i == 0 { -6.5 } else { 6.5 }, 19.0));
        let knee = ft.knee.unwrap_or_else(|| bend(hip, ft.at));
        let pts = b.all(&[hip, knee, ft.at]);
        // (a giant boot has a giant's leg)
        let fat = if ft.k > 1.5 {
            0.6 + 0.58 * ft.k
        } else {
            0.8 + 0.2 * ft.k
        };
        let r = (60.0 + 40.0 * ft.k) * self.s;
        let mut s = Lay::round(self.c, r, r);
        sock(&mut s, &pts, 10.0 * self.s * fat, 7.0 * self.s * fat.max(1.0));
        l.lay(&s.ink(2));
        let mut at = pts[2];
        let mut a = Board::new(at, self.s * 0.92 * ft.k, self.deg + ft.deg, self.flip != ft.flip);
        if i == 1
            && let Some((q, deg)) = self.off
        {
            // a sock with a hole in it, and the boot beside it
            let mut s = Lay::round(at, 16.0 * self.s, 16.0 * self.s);
            let toe = b.at(ft.at.0 + 5.0, ft.at.1 + 5.0);
            s.line(&[at, toe], 8.0 * self.s, SOCK);
            let mut s = s.ink(2);
            s.disc(toe, 2.2 * self.s, [255, 190, 160]);
            l.lay(&s);
            at = (self.c.0 + q.0 * self.s, self.c.1 + q.1 * self.s);
            a = Board::new(at, self.s * 0.92, deg, self.flip);
        }
        let mut s = Lay::round(at, 34.0 * self.s * ft.k, 34.0 * self.s * ft.k);
        boot(&mut s, &a, if i == 1 { self.gold } else { 0.0 });
        l.lay(&s.ink(2));
    }

    fn hand(&self, l: &mut Lay, i: usize) {
        let Some((at, grip, left)) = self.hands[i] else { return };
        let b = self.board();
        let c = b.at(at.0, at.1);
        let mut s = Lay::round(c, 20.0 * self.s, 20.0 * self.s);
        glove(&mut s, c, self.s, grip, left != self.flip, self.deg);
        l.lay(&s.ink(2));
    }

    /// What of it is behind its ball (`back`) or in front.
    pub fn draw(&self, back: bool) -> Lay {
        let r = (60.0 + 60.0 * self.feet[1].k.max(self.feet[0].k)) * self.s;
        let mut l = Lay::round(self.c, r, r);
        for i in [0, 1] {
            if self.feet[i].back == back {
                self.leg(&mut l, i);
            }
        }
        if !back {
            for i in 0..2 {
                self.hand(&mut l, i);
            }
            if let Some(dt) = self.stars {
                self.draw_stars(&mut l, dt);
            }
        }
        l
    }

    /// Three little stars round its head.
    fn draw_stars(&self, l: &mut Lay, dt: f64) {
        for i in 0..3 {
            let a = dt * 7.0 + TAU * f64::from(i) / 3.0;
            let c = (
                self.c.0 + 25.0 * self.s * dmath::cos(a),
                self.c.1 - 25.0 * self.s + 8.0 * self.s * dmath::sin(a),
            );
            let mut s = Lay::round(c, 11.0, 11.0);
            s.poly(&star(c, 6.0 * self.s, 2.7 * self.s, 5, 0.2), STARS);
            l.lay(&s.ink(1));
        }
    }
}

/// The knee of a leg from `hip` to `ankle` (in the figure's own coordinates): it bends ahead.
fn bend(hip: P2, ankle: P2) -> P2 {
    const HALF: f64 = 10.0;
    let d = (ankle.0 - hip.0, ankle.1 - hip.1);
    let n = dmath::hypot(d.0, d.1).max(1e-6);
    let mid = lerp(hip, ankle, 0.5);
    let out = (HALF * HALF - 0.25 * n * n).max(0.0).sqrt();
    // to the side that is ahead
    let p = (d.1 / n, -d.0 / n);
    let p = if p.0 >= 0.0 { p } else { (-p.0, -p.1) };
    (mid.0 + p.0 * out, mid.1 + p.1 * out)
}

/// A sock with hoops along `p`, `w` wide, a hoop every `gap` pixels.
pub(super) fn sock(l: &mut Lay, p: &[P2], w: f64, gap: f64) {
    l.line(p, w, SOCK);
    let mut gone: f64 = 0.0;
    for q in p.windows(2) {
        let d = (q[1].0 - q[0].0, q[1].1 - q[0].1);
        let n = dmath::hypot(d.0, d.1);
        if n < 1e-6 {
            continue;
        }
        let u = (d.0 / n, d.1 / n);
        let mut x = (-gone).rem_euclid(gap);
        while x < n {
            let c = (q[0].0 + u.0 * x, q[0].1 + u.1 * x);
            let (h, t) = (0.5 * w, 0.24 * gap);
            l.poly(
                &[
                    (c.0 - u.1 * h - u.0 * t, c.1 + u.0 * h - u.1 * t),
                    (c.0 - u.1 * h + u.0 * t, c.1 + u.0 * h + u.1 * t),
                    (c.0 + u.1 * h + u.0 * t, c.1 - u.0 * h + u.1 * t),
                    (c.0 + u.1 * h - u.0 * t, c.1 - u.0 * h - u.1 * t),
                ],
                HOOP,
            );
            x += gap;
        }
        gone += n;
    }
}

/// A football boot with its ankle at the board's middle, its toe ahead; `gold` of the way from orange to gold.
pub(super) fn boot(l: &mut Lay, b: &Board, gold: f64) {
    let [mid, dark, light] = std::array::from_fn(|i| mix(ORANGE[i], GOLD[i], gold));
    let mut po = |p: &[P2], c: Rgb| l.poly(&b.all(p), c);
    for a in [-6.0, 1.0, 11.0, 17.0] {
        po(
            &[(a - 1.7, 13.0), (a + 1.7, 13.0), (a + 1.2, 17.0), (a - 1.2, 17.0)],
            STUD,
        );
    }
    po(
        &[
            (-8.0, 10.0),
            (20.0, 10.0),
            (22.0, 12.0),
            (20.0, 14.0),
            (-7.0, 14.0),
            (-9.0, 12.0),
        ],
        WHITE,
    );
    po(
        &[
            (-7.0, -4.0),
            (5.0, -4.0),
            (9.0, 1.0),
            (17.0, 4.0),
            (22.0, 8.0),
            (22.0, 11.0),
            (-9.0, 11.0),
            (-9.0, 3.0),
        ],
        dark,
    );
    po(
        &[
            (-7.0, -4.0),
            (5.0, -4.0),
            (9.0, 1.0),
            (17.0, 4.0),
            (21.0, 7.0),
            (20.0, 8.6),
            (6.0, 8.4),
            (-9.0, 8.0),
        ],
        mid,
    );
    po(
        &[(-7.0, -4.0), (-3.0, -4.0), (-4.0, 8.0), (-9.0, 8.0), (-9.0, 3.0)],
        dark,
    );
    po(&[(7.0, 0.0), (17.0, 4.4), (20.0, 6.8), (14.0, 5.6), (6.0, 2.4)], light);
    for (x, y) in [(5.0, 0.0), (8.4, 2.0), (12.0, 3.6)] {
        let p = b.all(&[(x - 1.4, y + 2.6), (x + 1.0, y - 0.6)]);
        let w = 1.8 * dmath::hypot(p[1].0 - p[0].0, p[1].1 - p[0].1) / 4.0;
        l.line(&p, w.max(1.4), WHITE);
    }
}

/// A white glove round `c`.
pub(super) fn glove(l: &mut Lay, c: P2, s: f64, grip: Grip, left: bool, deg: f64) {
    const FOLD: Rgb = [170, 172, 192];
    let b = Board::new(c, s, deg, left);
    match grip {
        Grip::Fist => {
            l.oval(c, 6.5 * s, 6.0 * s, 0.0, WHITE);
            for i in [-1.0, 1.0] {
                l.line(&b.all(&[(-1.0, 2.2 * i), (5.0, 2.2 * i)]), 1.2 * s, FOLD);
            }
        }
        Grip::Open => {
            l.disc(c, 5.6 * s, WHITE);
            for a in [-0.75, -0.2, 0.35] {
                l.line(
                    &b.all(&[(0.0, 0.0), (11.0 * dmath::sin(a), -11.0 * dmath::cos(a))]),
                    3.8 * s,
                    WHITE,
                );
            }
            l.line(&b.all(&[(0.0, 0.0), (9.5, 0.5)]), 3.6 * s, WHITE);
        }
    }
}

/// The face on the drum's head: its middle at `c`, `s` times as big as usual, turned by `deg`; `look` moves the eyes.
pub(super) fn face(l: &mut Lay, c: P2, s: f64, deg: f64, flip: bool, mood: Mood, look: P2) {
    let b = Board::new(c, s, deg, flip);
    let turn = b.turn();
    let f = if flip { -1.0 } else { 1.0 };
    let look = (look.0 * f, look.1);
    let eye = |sd: f64| (sd * 6.2 + look.0, -4.0 + look.1);
    let mouth = (look.0 * 0.6, 4.6 + look.1 * 0.6);
    let oval = |l: &mut Lay, at: P2, rx: f64, ry: f64, col: Rgb| l.oval(b.at(at.0, at.1), rx * s, ry * s, turn, col);
    let line = |l: &mut Lay, p: &[P2], w: f64, col: Rgb| l.line(&b.all(p), w * s, col);
    let open = |l: &mut Lay, sd: f64, ry: f64| {
        let e = eye(sd);
        oval(l, e, 2.9, ry, INK);
        oval(l, (e.0 - 1.0 * f, e.1 - 2.0), 1.1, 1.3, WHITE);
    };
    match mood {
        Mood::Plain | Mood::Up => {
            open(l, -1.0, 4.6);
            open(l, 1.0, 4.6);
        }
        Mood::Peek => {
            let e = eye(-1.0);
            line(l, &[(e.0 - 3.4, e.1 + 1.0), (e.0 + 3.4, e.1 + 1.0)], 2.0, INK);
            open(l, 1.0, 4.9);
        }
        Mood::Joy => {
            for sd in [-1.0, 1.0] {
                let e = eye(sd);
                line(
                    l,
                    &[(e.0 - 3.4, e.1 + 1.6), (e.0, e.1 - 1.8), (e.0 + 3.4, e.1 + 1.6)],
                    2.0,
                    INK,
                );
            }
            let m = mouth;
            l.poly(
                &b.all(&[
                    (m.0 - 6.5, m.1 - 3.0),
                    (m.0 + 6.5, m.1 - 3.0),
                    (m.0 + 4.0, m.1 + 2.6),
                    (m.0 - 4.0, m.1 + 2.6),
                ]),
                MOUTH,
            );
        }
        Mood::Ow => {
            for sd in [-1.0, 1.0] {
                let e = eye(sd);
                line(
                    l,
                    &[
                        (e.0 + 3.2 * sd, e.1 - 3.2),
                        (e.0 - 2.4 * sd, e.1),
                        (e.0 + 3.2 * sd, e.1 + 3.2),
                    ],
                    2.0,
                    INK,
                );
            }
            oval(l, (mouth.0, mouth.1 + 0.5), 4.2, 5.0, INK);
            oval(l, (mouth.0, mouth.1 + 1.0), 3.0, 3.6, MOUTH);
            for sd in [-1.0, 1.0] {
                oval(l, (sd * 12.0, 1.5), 1.6, 2.6, TEAR);
            }
        }
        Mood::Mad => {
            for sd in [-1.0, 1.0] {
                let e = eye(sd);
                oval(l, (e.0, e.1 + 1.0), 2.9, 4.0, INK);
                oval(l, (e.0 - 1.0 * f, e.1), 1.0, 1.1, WHITE);
                line(l, &[(e.0 - 3.4 * sd, e.1 - 2.6), (e.0 + 4.0 * sd, e.1 - 6.0)], 2.4, INK);
            }
        }
        Mood::Smug => {
            for sd in [-1.0, 1.0] {
                let e = eye(sd);
                oval(l, (e.0, e.1 + 1.0), 2.9, 3.6, INK);
                l.poly(
                    &b.all(&[
                        (e.0 - 4.0, e.1 - 4.0),
                        (e.0 + 4.0, e.1 - 4.0),
                        (e.0 + 4.0, e.1),
                        (e.0 - 4.0, e.1),
                    ]),
                    HEAD,
                );
                line(l, &[(e.0 - 3.6, e.1 - 0.4), (e.0 + 3.6, e.1 - 0.4)], 1.8, INK);
            }
            let m = mouth;
            line(
                l,
                &[(m.0 - 3.0, m.1 - 1.0), (m.0 + 3.0, m.1 - 2.0), (m.0 + 5.0, m.1 - 4.0)],
                1.7,
                INK,
            );
        }
        Mood::Oh => {
            for sd in [-1.0, 1.0] {
                let e = eye(sd);
                oval(l, e, 3.6, 5.0, INK);
                oval(l, e, 2.2, 3.6, WHITE);
                oval(l, e, 1.1, 1.5, INK);
            }
            oval(l, (mouth.0, mouth.1), 2.6, 3.4, INK);
        }
        Mood::Dizzy => {
            for sd in [-1.0, 1.0] {
                let e = eye(sd);
                for (a, c) in [(-1.0, 1.0), (1.0, 1.0)] {
                    line(
                        l,
                        &[(e.0 - 3.0 * a, e.1 - 3.0 * c), (e.0 + 3.0 * a, e.1 + 3.0 * c)],
                        2.0,
                        INK,
                    );
                }
            }
            let m = mouth;
            line(
                l,
                &[
                    (m.0 - 5.0, m.1),
                    (m.0 - 2.0, m.1 - 2.0),
                    (m.0 + 1.0, m.1),
                    (m.0 + 4.0, m.1 - 2.0),
                ],
                1.7,
                INK,
            );
        }
        Mood::Hurt => {
            for sd in [-1.0, 1.0] {
                let e = eye(sd);
                oval(l, (e.0, e.1), 1.6, 1.9, INK);
                line(l, &[(e.0 - 3.0 * sd, e.1 - 6.0), (e.0 + 3.0 * sd, e.1 - 4.2)], 1.5, INK);
            }
            oval(l, (mouth.0, mouth.1 + 0.5), 4.0, 4.6, INK);
        }
    }
}

/// The white of its head.
pub(super) const HEAD: Rgb = [240, 238, 230];
