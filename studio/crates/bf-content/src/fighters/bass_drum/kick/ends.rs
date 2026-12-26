//! Before the bell and after the K.O. On the count the BASS DRUM falls over with nobody near it, lies there with one eye open, and is up again at FIGHT!
//! When it has won it does what a footballer does: it tears its shirt off (its skin), whirls it round, and has another one under it, with the referee on it in a big heart.
//! Then it falls over with nobody near it. When it has lost it is really hurt for once, lies on its back and says nothing at all; and the referee
//! comes up and books it for diving.

use bf_core::dmath::{self, PI, TAU};
use bf_core::show::HITSTOP;
use bf_picture::config::ease;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::body::{HEAD, Mood, RP, UP, face};
use super::foul::{FUR, LENS, PAW};
use super::lay::{Board, INK, Lay, P2, Rgb};
use super::show::{Act, Card, Dive, Do, Show, W2, ud};

/// How big its ball is as it shows what is under its shirt.
const BIG: f64 = 2.05;
/// How far toward the camera it comes for that: the words over the ring are the arena's.
const NEARER: f64 = 1.35;
/// How far a bigger ball is lifted off the floor for each time it is bigger, so that its soles stay where they were.
const RISES: f64 = 1.1;
/// Seconds it takes to the middle of the ring, and to get up at the end.
const WALK: f64 = 1.8;
const UP_IN: f64 = 0.34;
/// How far from the middle it lies at least when it has lost (the winner is there), and at most.
const CLEAR: f64 = 2.3;
const INSIDE: f64 = 2.45;

/// Its undershirt: yellow, as the card that a shirt off is worth.
const SHIRT: Rgb = [255, 222, 74];
const SHIRT_SHADE: Rgb = [214, 160, 28];
/// The heart on it.
const HEART: Rgb = [238, 44, 62];
const HEART_EDGE: Rgb = [130, 12, 36];

/// A fall that nobody had a part in: when it goes down, when it opens one eye, when it is up again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub down: f64,
    pub peek: f64,
    pub up: f64,
}

/// What it does when it has won, in the video's seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Won {
    /// It is in the middle of the ring.
    pub there: f64,
    /// It tears its skin off, lets go of it, and has it back on its head; nothing when there is no time for it.
    pub shirt: Option<[f64; 3]>,
    pub falls: Vec<Fall>,
}

/// What happens to it when it has lost, in the video's seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lost {
    /// The referee comes up, holds the card up, and brings it down.
    pub card: Option<[f64; 3]>,
    /// One of its boots falls off.
    pub boot: Option<f64>,
}

/// The falls before the bell: on the count's second word, one eye on its third, up for the FIGHT!
pub fn count_in(count: &[f64; 4]) -> Fall {
    Fall {
        down: count[1],
        peek: count[2] + 0.5 * (count[2] - count[1]),
        up: count[3] - UP_IN,
    }
}

/// The first beat at or after `t`.
fn beat_from(t: f64, beat: f64) -> f64 {
    (t / beat - 1e-6).ceil() * beat
}

/// When it has won with the hit-stop over at `t_hs`: `beat` is a beat's length, `t_glide` the time both leave for their corners.
pub fn won(t_hs: f64, beat: f64, t_glide: f64) -> Won {
    let there = beat_from(t_hs + WALK - 0.1, beat);
    let n = ((t_glide - 0.1 - there) / beat).floor();
    let at = |k: f64| there + k * beat;
    let mut w = Won {
        there,
        ..Won::default()
    };
    // one beat to get hold of it, `whirl` beats round, one to fall over, one until it is back
    let whirl = if n >= 10.0 { 4.0 } else { (n - 5.0).clamp(0.0, 4.0) };
    if whirl < 1.0 {
        return w;
    }
    w.shirt = Some([at(1.0), at(1.0 + whirl), at(3.0 + whirl)]);
    let mut fall = Fall {
        down: at(2.0 + whirl),
        peek: at(4.0 + whirl),
        up: t_glide,
    };
    // it stands about and falls over again, as long as there is time
    while fall.peek + 11.0 * beat <= t_glide {
        fall.up = fall.peek + 3.0 * beat;
        w.falls.push(fall);
        fall = Fall {
            down: fall.up + 4.0 * beat,
            peek: fall.up + 6.0 * beat,
            up: t_glide,
        };
    }
    w.falls.push(fall);
    w
}

/// When it has lost.
pub fn lost(t_hs: f64, beat: f64, t_glide: f64) -> Lost {
    let t = beat_from(t_hs + 2.0 * beat, beat);
    let fits = |k: f64| t + k * beat <= t_glide;
    Lost {
        card: fits(4.5).then_some([t, t + beat, t + 2.0 * beat]),
        boot: fits(7.0).then_some(t + 6.0 * beat),
    }
}

/// The shirt in the picture's clock: when it gets hold of it, tears it off, lets go, has it back.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shirt {
    pub grip: f64,
    pub rip: f64,
    pub toss: f64,
    pub back: f64,
}

/// What is left to say about the ends once the acts are in the show: all in the effects' clock.
#[derive(Clone, Debug, Default)]
pub(super) struct Ends {
    pub shirt: Option<Shirt>,
    /// Its ball is big from here to there.
    big: Option<(f64, f64)>,
    /// Where it lies when it has lost, and since when.
    lies: Option<(f64, W2, W2)>,
    pub boot: Option<f64>,
    /// Both leave for their corners.
    pub home: f64,
    /// The ways after the K.O.: from, to, how far, whether over the whole of it at once.
    ways: Vec<(f64, f64, f64)>,
}

impl Ends {
    /// How far it has gone since the K.O.
    pub fn mile(&self, t: f64) -> f64 {
        self.ways.iter().map(|&(a, b, far)| far * ease((t - a) / (b - a))).sum()
    }
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Puts what comes before the bell and after the K.O. into the show, as acts of its own.
pub(super) fn read(show: &mut Show, p: &PictureCtx) {
    let g = &p.show.grid;
    let k = show.k;
    let act = |what: Do, t0: f64, t1: f64, way: W2| Act { what, t0, t1, way };
    // the corner it stands in: its enemy is across
    let ahead = if k == 0 { ud(1.0, 0.0) } else { ud(-1.0, 0.0) };
    let count = g.count.map(|c| c.0);
    let f = count_in(&count);
    let mut before = vec![
        act(Do::Topple, f.down, f.peek, ahead),
        act(Do::Peek, f.peek, f.up, ahead),
        act(Do::Fine, f.up, f.up + 1.6 * UP_IN, ahead),
    ];
    // (the fight's own acts come after)
    before.append(&mut show.acts);
    show.acts = before;
    show.dives.insert(0, dive(f, 0));
    // the first goal is there on the 3
    if let Some(goal) = show.goals.first_mut() {
        goal.lands = count[0];
    }

    let fx = |t: f64| t - HITSTOP;
    let end = p.t_ko + 1e-3;
    let home = fx(g.t_glide);
    show.ends.home = home;
    for q in &mut show.pens {
        q.end = q.end.min(home);
    }
    let last = p.run.p(p.run.last(), k);
    let corner = p.corner0[k];
    let far = |a: W2, b: W2| dmath::hypot(a[0] - b[0], a[1] - b[1]);
    if p.win == k {
        let w = won(p.t_hs, g.beat, g.t_glide);
        let there = fx(w.there);
        let way = [-last[0], -last[1]];
        show.acts
            .push(act(Do::Fly, end, if w.shirt.is_some() { there } else { home }, way));
        show.ends.ways = vec![
            (p.t_ko, p.t_ko + WALK, far(last, [0.0; 2])),
            (home, fx(g.t_rev), far([0.0; 2], corner)),
        ];
        if let Some([rip, toss, back]) = w.shirt {
            show.ends.shirt = Some(Shirt {
                grip: there,
                rip: fx(rip),
                toss: fx(toss),
                back: fx(back),
            });
            show.ends.big = Some((there, home));
            show.acts.push(act(Do::Shirt, there, fx(w.falls[0].down), ud(1.0, 0.0)));
            for (i, q) in w.falls.iter().enumerate() {
                // now to one side, now to the other
                let way = if i % 2 == 0 { ud(1.0, 0.0) } else { ud(-1.0, 0.0) };
                if i > 0 {
                    show.acts.push(act(
                        Do::Fine,
                        fx(w.falls[i - 1].up),
                        fx(w.falls[i - 1].up + g.beat),
                        way,
                    ));
                    show.acts
                        .push(act(Do::Tap, fx(w.falls[i - 1].up + g.beat), fx(q.down), way));
                }
                show.acts.push(act(Do::Topple, fx(q.down), fx(q.peek), way));
                show.acts.push(act(Do::Peek, fx(q.peek), fx(q.up), way));
                let mut d = dive(*q, i as i32);
                (d.t, d.ow, d.lies) = (fx(d.t), fx(d.ow), fx(d.lies));
                show.dives.push(d);
            }
            show.acts.push(act(Do::Fine, home, home + UP_IN, ud(1.0, 0.0)));
        }
        return;
    }
    if p.looks.get(p.win).is_some_and(|l| l.takes_ko()) {
        return;
    }
    let w = lost(p.t_hs, g.beat, g.t_glide);
    let lies = lies_at(last, k);
    show.ends.lies = Some((p.t_ko, last, lies));
    show.ends.boot = w.boot.map(fx);
    show.ends.ways = vec![(home, fx(g.t_rev), far(lies, corner))];
    show.acts.push(act(Do::Beaten, end, home, ahead));
    show.acts.push(act(Do::Fine, home, home + UP_IN, ahead));
    if let Some([t, up, slap]) = w.card {
        show.cards.push(Card {
            t: fx(t),
            mole: beside(lies),
            foe: lies,
            up: fx(up),
            slap: fx(slap),
            red: false,
            gone: fx(slap) + 1.6 * g.beat,
            hit: true,
            mine: true,
        });
    }
}

/// The howl of a fall, louder each time.
fn dive(f: Fall, loud: i32) -> Dive {
    Dive {
        t: f.down,
        touched: false,
        ow: f.down + 0.05,
        lies: f.down + 0.06,
        loud: loud.min(2),
        once: true,
    }
}

/// Where the ball that lost comes to lie: out of the winner's way, inside the ropes.
fn lies_at(p: W2, k: usize) -> W2 {
    let n = dmath::hypot(p[0], p[1]);
    let way = if n > 0.3 {
        [p[0] / n, p[1] / n]
    } else {
        ud(if k == 0 { -0.8 } else { 0.8 }, 0.6)
    };
    let far = n.max(CLEAR);
    [
        (way[0] * far).clamp(-INSIDE, INSIDE),
        (way[1] * far).clamp(-INSIDE, INSIDE),
    ]
}

/// Where the referee comes up beside it: along the screen, on the side with more room.
fn beside(p: W2) -> W2 {
    let q = |s: f64| {
        let w = ud(1.75 * s, 0.1);
        [p[0] + w[0], p[1] + w[1]]
    };
    let out = |a: W2| a[0].abs().max(a[1].abs());
    let (l, r) = (q(-1.0), q(1.0));
    if out(l) < out(r) { l } else { r }
}

/// What it does to its own ball after the K.O. (`gl` is how far it is on its way home).
pub(super) fn state(show: &Show, st: &mut BallState, t: f64, gl: f64) {
    let e = &show.ends;
    if let Some((a, b)) = e.big {
        let k = 1.0 + (BIG - 1.0) * ss(a - 0.35, a, t) * (1.0 - ss(b, b + 0.45, t));
        st.scale = k;
        st.lift += RISES * (k - 1.0);
        let q = ud(0.0, NEARER * (k - 1.0) / (BIG - 1.0));
        st.p = [st.p[0] + q[0], st.p[1] + q[1]];
    }
    if let Some((t0, from, to)) = e.lies {
        st.shattered = false;
        st.vis = true;
        st.glow = 0.0;
        st.scale = 1.0;
        // the blow throws it there; it slides the last bit
        let u = ((t - t0) / 0.5).clamp(0.0, 1.0);
        let u = 1.0 - (1.0 - u) * (1.0 - u);
        for i in 0..2 {
            st.p[i] += (from[i] + (to[i] - from[i]) * u - from[i]) * (1.0 - gl);
        }
        st.lift += 1.1 * dmath::sin(PI * ((t - t0) / 0.42).clamp(0.0, 1.0));
    }
}

/// Whether its HP number would be in the way of what it shows.
pub(super) fn hides(show: &Show, t: f64) -> bool {
    let e = &show.ends;
    t < e.home && (e.shirt.is_some_and(|s| t >= s.grip - 0.35) || e.lies.is_some_and(|l| t > l.0 + 1e-3))
}

/// Whether its skin is off at `t`.
pub(super) fn bare(show: &Show, t: f64) -> bool {
    show.ends.shirt.is_some_and(|s| t >= s.rip && t < s.back)
}

/// What it has on under its skin, on the ball round `c` with the radii `rx` and `ry`, `s` times as big as in a fight, turned by `deg`.
#[allow(clippy::too_many_arguments)]
pub(super) fn undershirt(l: &mut Lay, c: P2, (rx, ry): P2, s: f64, deg: f64, flip: bool, t: f64) {
    l.oval(c, rx, ry, 0.0, SHIRT_SHADE);
    l.oval((c.0 - 1.0, c.1 - 1.0), rx - 2.0, ry - 2.0, 0.0, SHIRT);
    let b = Board::new(c, s, deg, flip);
    // two happy eyes over the picture
    for x in [-5.5, 5.5] {
        let y = -13.0 + 0.6 * dmath::sin(t * 9.0);
        l.line(
            &b.all(&[(x - 2.8, y + 1.3), (x, y - 1.5), (x + 2.8, y + 1.3)]),
            1.8 * s,
            INK,
        );
    }
    // a heart that beats, and in it the mole: thick glasses, a pink nose
    let beat = 1.0 + 0.07 * dmath::sin(t * 9.0);
    let heart = |k: f64| -> Vec<P2> {
        (0..40)
            .map(|i| {
                let a = TAU * f64::from(i) / 40.0;
                let sn = dmath::sin(a);
                let x = 16.0 * sn * sn * sn;
                let y =
                    13.0 * dmath::cos(a) - 5.0 * dmath::cos(2.0 * a) - 2.0 * dmath::cos(3.0 * a) - dmath::cos(4.0 * a);
                b.at(k * x, 6.0 - k * y)
            })
            .collect()
    };
    l.poly(&heart(0.92 * beat), HEART_EDGE);
    l.poly(&heart(0.82 * beat), HEART);
    let turn = b.turn();
    let oval = |l: &mut Lay, x: f64, y: f64, rx: f64, ry: f64, col: Rgb| l.oval(b.at(x, y), rx * s, ry * s, turn, col);
    oval(l, 0.0, 4.4, 8.0, 6.6, INK);
    oval(l, 0.0, 4.4, 7.2, 5.8, FUR);
    for x in [-3.4, 3.4] {
        oval(l, x, 3.2, 3.4, 3.4, INK);
        oval(l, x, 3.2, 2.5, 2.5, LENS);
        oval(l, x, 3.6, 0.8, 0.8, INK);
    }
    oval(l, 0.0, 7.8, 2.4, 1.8, INK);
    oval(l, 0.0, 7.8, 1.7, 1.2, PAW);
}

/// The skin while it is off: round over its head, then up, and down on it again. `c`, `s`: the middle and the size of its ball; `head` its head's
/// half-axes.
pub(super) fn skin(show: &Show, c: P2, s: f64, head: P2, t: f64) -> Option<Lay> {
    let q = show.ends.shirt?;
    if t < q.rip || t >= q.back {
        return None;
    }
    let (at, turn, flat, k) = if t < q.toss {
        let (h, a) = hand(show, t);
        // it hangs after the hand, flat as a plate
        let lag = a - 0.55;
        let at = (
            c.0 + s * (h.0 + 15.0 * dmath::cos(lag)),
            c.1 + s * (h.1 - 3.0 + 7.0 * dmath::sin(lag)),
        );
        let grow = ss(q.rip, q.rip + 0.12, t);
        (at, 0.35 * dmath::sin(a), 0.5, 0.7 + 0.3 * grow)
    } else {
        // up, over, and down on its head
        let u = (t - q.toss) / (q.back - q.toss);
        let from = (c.0, c.1 - 46.0 * s);
        let at = (
            from.0 + (c.0 - from.0) * u,
            from.1 + (c.1 - from.1) * u - 14.0 * s * dmath::sin(PI * u),
        );
        (
            at,
            0.5 * dmath::sin(u * 9.0),
            0.5 + 0.45 * dmath::sin(u * 14.0).abs(),
            1.0,
        )
    };
    let (rx, ry) = (0.92 * head.0 * k, 0.92 * head.1 * k * flat);
    let mut l = Lay::round(at, 1.4 * rx + 8.0, 1.4 * rx + 8.0);
    let (cs, sn) = (dmath::cos(turn), dmath::sin(turn));
    // a torn edge that flaps
    let edge = |far: f64| -> Vec<P2> {
        (0..22)
            .map(|i| {
                let a = TAU * f64::from(i) / 22.0;
                let r = far * (1.0 + 0.07 * dmath::sin(5.0 * a + t * 21.0) + if i % 2 == 0 { 0.05 } else { -0.03 });
                let (x, y) = (
                    rx * r * dmath::cos(a),
                    ry * r * dmath::sin(a) + 2.4 * dmath::sin(2.0 * a + t * 17.0),
                );
                (at.0 + x * cs - y * sn, at.1 + x * sn + y * cs)
            })
            .collect()
    };
    l.poly(&edge(1.0), [206, 200, 190]);
    let mut l = l.ink(2);
    l.poly(&edge(0.93), HEAD);
    // its face is still on it, and glad
    let mut f = Lay::round(at, rx, ry);
    face(
        &mut f,
        at,
        0.72 * s * flat.max(0.6),
        turn * 57.3,
        false,
        Mood::Joy,
        (0.0, 0.0),
    );
    l.lay(&f);
    Some(l)
}

/// The hand that whirls the skin: where it is (in the figure's own pixels), and the angle it is at. Once round a beat.
pub(super) fn hand(show: &Show, t: f64) -> (P2, f64) {
    let since = show.ends.shirt.map_or(0.0, |s| t - s.rip);
    let a = TAU * since / show.beat - 0.5 * PI;
    ((7.0 * dmath::cos(a), -36.0 + 2.5 * dmath::sin(a)), a)
}

/// The boot that has fallen off: where it lies from its ball's middle (in the figure's pixels, on the screen), how it is turned.
pub(super) fn off(show: &Show, foot: P2, t: f64) -> Option<(P2, f64)> {
    let dt = t - show.ends.boot?;
    if dt < 0.0 {
        return None;
    }
    // it tips off, falls, and rolls onto its side
    let u = (dt / 0.42).min(1.0);
    let floor = RP + 0.2 * UP;
    let y = foot.1 + (floor - foot.1) * u * u;
    let hop = if dt > 0.42 {
        5.0 * dmath::sin(PI * ((dt - 0.42) / 0.16).min(1.0))
    } else {
        0.0
    };
    Some(((foot.0 + 24.0 * u, y - hop), 180.0 + 110.0 * u))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_up_again_before_the_bell() {
        let f = count_in(&[1.7, 2.1, 2.5, 3.4]);
        assert!(f.down >= 2.1 && f.down < f.peek && f.peek < f.up && f.up < 3.4, "{f:?}");
    }

    #[test]
    fn whatever_is_left_of_the_video_the_ends_fit_into_it() {
        // from a K.O. two seconds before the end of the video to one in its first ten, at slow and quick tempos
        for bpm in [84.0, 120.0, 174.0] {
            let (beat, home) = (60.0 / bpm, 58.0);
            for i in 0..100 {
                let t = 10.0 + 0.48 * f64::from(i);
                let w = won(t, beat, home);
                let mut last = w.there;
                if let Some(s) = w.shirt {
                    assert!(
                        s[0] > w.there && s[0] < s[1] && s[1] < s[2] && s[2] < home,
                        "{t}: {s:?}"
                    );
                    last = s[1];
                } else {
                    assert!(w.falls.is_empty(), "it falls over once it has its shirt off");
                }
                for f in &w.falls {
                    assert!(
                        f.down > last && f.down < f.peek && f.peek < f.up && f.up <= home,
                        "{t}: {f:?}"
                    );
                    last = f.up;
                }
                let l = lost(t, beat, home);
                if let Some(c) = l.card {
                    assert!(c[0] > t && c[0] < c[1] && c[1] < c[2] && c[2] < home);
                }
                assert!(l.boot.is_none_or(|b| b > t && b < home && l.card.is_some()));
            }
        }
        assert!(won(40.0, 0.43, 58.0).falls.len() > 1, "it goes on falling over");
    }
}
