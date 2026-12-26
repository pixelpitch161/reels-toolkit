//! Mic, the diva: a mic on a rose cable that winds round you, the golden ball of a karaoke, a note that bursts your glass, and
//! the biggest mic there is, dropped.

mod drop;
mod note;

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => mic_swing(fx, s, p, b),
        Slot::Lv2 => {}
        Slot::Lv3 => note::high_note(fx, s, p, b),
        Slot::Low => drop::mic_drop(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "ball" {
        sing_along(fx, s, it, b);
    } else {
        note::pieces(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => swung(s, p, b, who),
        Slot::Lv2 => Body::SAME,
        Slot::Lv3 => note::sung_at(p, b, who),
        Slot::Low => drop::under_it(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.name == "ball" {
        bounced(it, b, who)
    } else {
        note::bare(s, it, b, who)
    }
}

/// Its own two colours, and what a mic is made of.
const ROSE: V3 = [255.0, 79.0, 139.0];
const BLUSH: V3 = [255.0, 211.0, 226.0];
const MESH: V3 = [88.0, 86.0, 116.0];
const COLLAR: V3 = [70.0, 44.0, 84.0];

/// So much of `p`.
fn times(p: P3, k: f64) -> P3 {
    (p.0 * k, p.1 * k, p.2 * k)
}

/// `p` as long as 1.
fn unit(p: P3) -> P3 {
    times(p, 1.0 / (p.0 * p.0 + p.1 * p.1 + p.2 * p.2).sqrt().max(1e-6))
}

/// A stage mic with a silver head and a rose handle. At size 1 its head is 60 across and all of it 140 long.
#[derive(Clone, Copy)]
struct Mic {
    /// The middle of its head.
    at: P3,
    /// Which way that points, seen from its tail.
    way: P3,
    size: f64,
    /// How far it has rolled about its own axis, radians.
    roll: f64,
}

impl Mic {
    fn new(at: P3, way: P3, size: f64) -> Mic {
        Mic {
            at,
            way: unit(way),
            size,
            roll: 0.4,
        }
    }

    /// The point `x` ahead of the middle of its head, at its size.
    fn on(&self, x: f64) -> P3 {
        moved(self.at, times(self.way, x * self.size))
    }

    /// Its tail, where the cable comes out.
    fn tail(&self) -> P3 {
        self.on(-112.0)
    }

    /// The handle on the page of a tool whose middle is `mid` behind that of the head.
    fn handle(&self, t: &mut Tool, mid: f64) {
        let x = |x: f64| x + mid;
        t.taper(&[(x(-112.0), 0.0), (x(-108.0), 0.0)], 9.0, 10.0, COLLAR).taper(
            &[(x(-106.0), 0.0), (x(-34.0), 0.0)],
            11.0,
            18.0,
            ROSE,
        );
        // a pale streak and its switch go round as it rolls
        for (from, wide, col) in [
            (0.0, 4.4, BLUSH),
            (2.4, 2.6, mix(ROSE, WHITE, 0.45)),
            (4.2, 2.6, [196.0, 40.0, 100.0]),
        ] {
            let up = self.roll + from;
            if dmath::cos(up) > 0.1 {
                let y = |r: f64| 0.8 * r * dmath::sin(up);
                t.taper(&[(x(-98.0), y(11.0)), (x(-46.0), y(17.0))], 0.7 * wide, wide, col)
                    .flat();
            }
        }
        t.taper(&[(x(-36.0), 0.0), (x(-24.0), 0.0)], 20.0, 23.0, COLLAR).rod(
            (x(-30.0), -20.0),
            (x(-30.0), 20.0),
            3.0,
            GOLD,
        );
    }

    /// The head on a page round its middle.
    fn head(&self, t: &mut Tool) {
        t.dot((0.0, 0.0), 30.0, [150.0, 154.0, 178.0])
            .oval((-2.0, 4.0), 25.5, 24.0, [184.0, 188.0, 208.0])
            .flat()
            .oval((-5.0, 9.0), 17.0, 14.0, [222.0, 225.0, 238.0])
            .flat();
        // the mesh: lines from pole to pole that go round with it, and some across
        let (many, across, thin): (u32, &[f64], f64) = if self.size > 1.4 {
            (12, &[-22.0, -11.0, 0.0, 11.0, 22.0], 0.95)
        } else {
            (8, &[-14.0, 0.0, 14.0], 1.3)
        };
        for i in 0..many {
            let up = self.roll + f64::from(i) * dmath::TAU / f64::from(many);
            if dmath::cos(up) > 0.12 {
                let line = [-27.0, -18.0, -9.0, 0.0, 9.0, 18.0, 27.0_f64].map(|x| {
                    (
                        x,
                        dmath::sin(up) * 28.0 * (1.0 - (x / 30.0) * (x / 30.0)).max(0.0).sqrt(),
                    )
                });
                t.taper(&line, thin, thin, MESH).flat();
            }
        }
        for &x in across {
            let high = 29.0 * (1.0 - (x / 30.0) * (x / 30.0)).max(0.0).sqrt();
            t.rod((x, -high), (x, high), thin, MESH).flat();
        }
        t.oval((-9.0, 16.0), 6.5, 4.5, WHITE).flat();
    }

    /// All of it as one thing.
    fn draw(&self, fx: &mut Fx) {
        if self.size < 0.04 {
            return;
        }
        let mut t = Tool::sized(Place::axis(self.at, self.way), self.size);
        self.handle(&mut t, 0.0);
        self.head(&mut t);
        fx.tool(t);
    }

    /// The same as big as a tree: the handle and the head each stand before or behind the others by themselves.
    fn draw_big(&self, fx: &mut Fx) {
        let mut t = Tool::sized(Place::axis(self.on(-68.0), self.way), self.size);
        self.handle(&mut t, 68.0);
        fx.tool(t);
        let mut t = Tool::sized(Place::axis(self.at, self.way), self.size);
        self.head(&mut t);
        fx.tool(t);
    }
}

/// How thick its cable is, and how much of that shines.
const CABLE: f64 = 6.6;

/// Its cable through these points.
fn cable(fx: &mut Fx, pts: &[P3]) {
    let pts: Vec<(P3, f64)> = pts.iter().map(|&p| (p, CABLE)).collect();
    fx.pipe(&pts, ROSE, 0.26);
}

// ---- Mic swing

/// When the mic flies off, when it goes round for the first time, when it hangs there, and when the cable is off.
const FLIES: f64 = -2.4;
const LOOPS: f64 = -2.0;
const HANGS: f64 = -0.5;
const YANK: f64 = 0.5;
const OFF: f64 = 0.8;
/// When it has its mic again.
const CATCH: f64 = 1.15;
/// How big the mic is.
const SWUNG: f64 = 0.95;
/// How far from the middle of a ball the cable lies round it.
const ROUND: f64 = 48.0;

/// The cable round the ball: how it is wound at some moment.
struct Wound {
    /// The ball's foot, and the angle at which the cable comes to it.
    foot: (f64, f64),
    from: f64,
    /// Which way round it goes: 1 or -1.
    round: f64,
    /// How far round it is, radians, and how much cable is still loose at the end of that.
    turns: f64,
    loose: f64,
}

impl Wound {
    /// The point of the cable after `turns` round the ball, on its skin.
    fn at(&self, turns: f64) -> P3 {
        let h = lerp(68.0, 28.0, turns / (6.0 * dmath::PI));
        // (tighter above and below its middle)
        let r = ROUND - 0.1 * (h - MID).abs();
        up(polar(self.foot, self.from + self.round * turns, r), h)
    }

    /// The mic at its end.
    fn mic(&self) -> Mic {
        let end = self.at(self.turns);
        let on = self.from + self.round * (self.turns + 0.5 * dmath::PI);
        let (c, s) = (dmath::cos(on), dmath::sin(on));
        let at = (end.0 + self.loose * c, end.1 + self.loose * s, end.2.max(34.0));
        Mic::new(at, (c, s, 0.05), SWUNG)
    }
}

/// How the cable is wound round `foe` at beat `b`, when `me` is where it is now.
fn wound(s: &Scene, me: usize, foe: usize, b: f64) -> Wound {
    let (mine, foot) = (s.foot(me), s.foot(foe));
    let round = if foot.0 >= mine.0 { 1.0 } else { -1.0 };
    let far = dist(mine, foot).max(60.0);
    let from = angle(foot, mine) + round * dmath::atan2((far * far - ROUND * ROUND).max(0.0).sqrt(), ROUND);
    // it hits the side that we see, away from where it came from
    let hits = dmath::PI / 2.0 - 0.75 * round;
    let last = (round * (hits - from) - 0.85).rem_euclid(dmath::TAU) + 2.0 * dmath::TAU;
    let hangs = last - 0.8;
    let turns = if b < YANK {
        let first = dmath::TAU * seg(b, LOOPS, -1.0);
        let more = (hangs - dmath::TAU) * eo(seg(b, -1.0, HANGS));
        first + more + 0.8 * ei(seg(b, -0.14, 0.0)) - 0.35 * eo(seg(b, 0.0, 0.3))
    } else {
        (last - 0.35) * (1.0 - ei(seg(b, YANK, OFF)))
    };
    let loose = if b < YANK {
        lerp(120.0, 96.0, seg(b, LOOPS, -1.0)) - 10.0 * seg(b, -1.0, HANGS) - 32.0 * ei(seg(b, -0.14, 0.0))
            + 26.0 * eo(seg(b, 0.0, 0.3))
    } else {
        lerp(80.0, 150.0, seg(b, YANK, OFF))
    };
    Wound {
        foot,
        from,
        round,
        turns: turns.max(0.0),
        loose,
    }
}

/// The mic on its way round over the head of `me`.
fn lasso(s: &Scene, me: usize, b: f64) -> Mic {
    let (x, y, h) = s.top(me);
    let side = if x < s.geo.side() / 2.0 { 1.0 } else { -1.0 };
    let a = side * (3.4 * b + 0.55 * b * b.abs()) * dmath::PI;
    let r = 74.0 * eo(seg(b, -3.7, -3.0));
    let (c, sn) = (dmath::cos(a), dmath::sin(a));
    let at = (x + r * c, y + 0.62 * r * sn, h + 34.0);
    Mic::new(at, (c, sn, 0.2), SWUNG * eo(seg(b, -3.8, -3.2)))
}

fn mic_swing(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("swing").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let me = p.who;
    let (mine, foot) = (s.mid(me), s.foot(foe));
    let way = angle(s.foot(me), foot);
    let hand = |h: f64| up(polar(s.foot(me), way, 36.0), h);
    let age = b * s.beat;
    if b < LOOPS {
        // the lasso, and off it flies
        let whirls = lasso(s, me, b);
        let u = seg(b, FLIES, LOOPS);
        let mic = if u > 0.0 {
            let there = wound(s, me, foe, LOOPS).mic();
            let k = eo(u);
            let at = between(whirls.at, there.at, k);
            Mic::new(
                moved(at, (0.0, 0.0, 26.0 * bump(u))),
                between(whirls.way, there.way, k),
                SWUNG,
            )
        } else {
            whirls
        };
        if mic.size < 0.1 {
            return;
        }
        let top = moved(s.top(me), (0.0, 0.0, 2.0));
        let tail = mic.tail();
        let pts: Vec<P3> = (0..=8)
            .map(|i| {
                let u = f64::from(i) / 8.0;
                moved(
                    between(top, tail, u),
                    (0.0, 0.0, 20.0 * bump(u) * (1.0 - seg(b, FLIES, LOOPS))),
                )
            })
            .collect();
        cable(fx, &pts);
        mic.draw(fx);
        if u <= 0.0 {
            let tr: Vec<P3> = (0..=7).map(|i| lasso(s, me, b - 0.03 * f64::from(7 - i)).at).collect();
            fx.trail(&tr, 22.0, BLUSH, 0.5 * seg(b, -3.4, -3.0));
        }
        return;
    }
    if b < OFF {
        let w = wound(s, me, foe, b);
        let mic = w.mic();
        let mut pts: Vec<P3> = Vec::with_capacity(70);
        let (a, z) = (hand(46.0), w.at(0.0));
        let slack =
            26.0 * (1.0 - seg(b, LOOPS, -1.2)) + 14.0 * wave(5.0 * b) * after(b, 0.0, 0.5).map_or(0.0, |u| 1.0 - u);
        for i in 0..8 {
            let u = f64::from(i) / 8.0;
            pts.push(moved(between(a, z, u), (0.0, 0.0, -slack * bump(u))));
        }
        let n = (w.turns / 0.42).ceil().max(1.0) as u32;
        pts.extend((0..=n).map(|i| w.at(w.turns * f64::from(i) / f64::from(n))));
        let (end, tail) = (w.at(w.turns), mic.on(-60.0));
        pts.push(between(end, tail, 0.5));
        pts.push(tail);
        cable(fx, &pts);
        // the wind of it, faster and faster
        if b < HANGS {
            let tr: Vec<P3> = (0..=8)
                .map(|i| wound(s, me, foe, (b - 0.035 * f64::from(8 - i)).max(LOOPS)).mic().at)
                .collect();
            fx.trail(&tr, 30.0, BLUSH, 0.55 + 0.3 * seg(b, -1.2, -0.7));
        }
        mic.draw(fx);
        if b >= 0.0 {
            let hit = wound(s, me, foe, 0.0).mic().at;
            fx.blow(hit, Some(angle((hit.0, hit.1), foot)), ROSE, 1.15, age, p.sn.into());
            if let Some(u) = after(b, 0.0, 0.5) {
                fx.ring3(up(foot, MID), 46.0 + 60.0 * eo(u), 9.0, BLUSH, 1.0 - u);
            }
        }
        return;
    }
    // back it flies, over its head, and is caught behind its back
    let from = wound(s, me, foe, OFF - 1e-6).mic();
    let hides = up(polar(s.foot(me), way, -58.0), 46.0);
    let u = seg(b, OFF, CATCH);
    let fly = Throw::new(from.at, hides, 74.0).in_view(s, 34.0);
    let gone = eo(seg(b, CATCH + 0.7, CATCH + 1.0));
    let turned = from.way;
    let home = (-dmath::cos(way), -dmath::sin(way), 0.5);
    let mic = Mic::new(fly.at(u), between(turned, home, eo(u)), SWUNG * (1.0 - gone));
    if u < 1.0 {
        fx.trail(&fly.trail(u, 0.35), 26.0, BLUSH, 0.6);
    } else if let Some(u) = after(b, CATCH, 0.45) {
        little_star(fx, moved(hides, (0.0, 0.0, 44.0)), 15.0 * bump(u), 0.5 * u, GOLD);
    }
    if gone < 1.0 {
        let tail = mic.tail();
        let sag = 40.0 * bump(u);
        let pts: Vec<P3> = (0..=8)
            .map(|i| {
                let v = f64::from(i) / 8.0;
                moved(between(mine, tail, v), (0.0, 0.0, -sag * bump(v)))
            })
            .collect();
        cable(fx, &pts);
        mic.draw(fx);
    }
    // stripes of wind round the one that spins like a top, slower and slower
    if let Some(u) = after(b, YANK, 1.6) {
        let at = s.mid(foe);
        for i in 0..3 {
            let a = -(9.0 * eo(u) + f64::from(i) * 2.1) * dmath::PI;
            let h = at.2 - 20.0 + 20.0 * f64::from(i);
            fx.arc3(
                (at.0, at.1, h),
                52.0 + 5.0 * f64::from(i % 2),
                a,
                a + 2.6,
                11.0,
                BLUSH,
                0.9 * (1.0 - u),
            );
        }
    }
}

/// What the cable does to its ball: it is squeezed, struck, and spins like a top, slower and slower, until it tips over.
fn swung(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("swing") else { return Body::SAME };
    let side = |to: f64| if to >= 0.0 { 1.0 } else { -1.0 };
    let (from, on) = (s.at(t.sq[0]), s.at(t.sq[1]));
    let right = side(on.0 - from.0);
    if who == p.who {
        // it leans into the swing, and back as it pulls
        let swings = 9.0 * wave(1.7 * b) * there(b, -3.6, -2.0, 0.4);
        let pulls = -16.0 * hop(b, YANK - 0.2, YANK + 0.5);
        return Body {
            roll: right * (swings + pulls),
            ..Body::SAME
        };
    }
    if t.who.first() != Some(&who) || b < -1.2 {
        return Body::SAME;
    }
    let tight = seg(b, -1.0, HANGS) * (1.0 - seg(b, YANK, OFF));
    let fear = 2.4 * wave(9.0 * b) * seg(b, HANGS, HANGS + 0.1) * (1.0 - seg(b, -0.05, 0.0));
    let struck = hop(b, 0.0, 0.4);
    let u = seg(b, YANK, YANK + 1.6);
    // (a top that runs down leans more and more, falls on its side, and rolls up again)
    let falls = seg(b, YANK + 1.15, YANK + 1.55);
    let lies = 74.0 * spring(falls) * (1.0 - eo(seg(b, YANK + 1.9, YANK + 2.4)));
    let leans = 17.0 * wave(2.3 * (b - YANK)) * seg(b, YANK + 0.3, YANK + 1.0) * (1.0 - falls);
    Body {
        by: (fear, 0.0, 0.0),
        turn: right * 360.0 * 5.0 * (1.0 - (1.0 - u) * (1.0 - u)),
        roll: right * (-14.0 * struck + leans + lies),
        squash: (1.0 - 0.13 * tight, 1.0 + 0.08 * tight),
        ..Body::SAME
    }
}

// ---- SING ALONG

/// Where the ball is, how it is pressed, and the way it has come through the air, `u` of it.
struct Bouncing {
    at: P3,
    squash: (f64, f64),
    way: Option<(Throw, f64)>,
}

/// How big the ball is: its radius.
const BALL: f64 = 37.0;
/// When it jumps off the wall, in beats after it came.
const JUMPS: f64 = 2.0;
/// How high over a head it waits.
const WAITS: f64 = 58.0;

/// The line to sing on the wall, word by word: from where to where each one goes. (Of all lengths, or they would be a bar that loads.)
const WORDS: [(f64, f64); 5] = [(-2.8, -1.35), (-1.17, -0.5), (-0.32, 0.85), (1.03, 1.5), (1.68, 2.8)];

/// The ball hops from the middle of a word to that of the next: where its own middle is at `b`.
fn on_the_wall(b: f64) -> (f64, f64) {
    let u = 2.0 * b.clamp(0.0, JUMPS);
    let (i, u) = (u.floor() as usize, u - u.floor());
    let mid = |i: usize| 0.5 * (WORDS[i.min(4)].0 + WORDS[i.min(4)].1);
    (lerp(mid(i), mid(i + 1), u), 0.42 * bump(u))
}

fn bouncing(s: &Scene, it: &Stay, b: f64) -> Option<Bouncing> {
    let rests = |who: usize, h: f64| moved(s.top(who), (0.0, 0.0, BALL - 6.0 + h));
    let next = it.next("lands", b);
    let last = it.last("lands", b);
    let on = |t: &Told| t.who.first().copied();
    let round = (1.0, 1.0);
    // on its way to the next one: over there, it waits over that head, and down
    if let Some((t, to)) = next.and_then(|t| Some((t, on(t)?))) {
        let Some(from) = last.and_then(on) else {
            // (out of the wall)
            if b < JUMPS {
                return None;
            }
            let u = seg(b, JUMPS, t.b);
            let door = (s.geo.side() * 0.72, -8.0, 74.0);
            let fly = Throw::new(door, rests(to, 0.0), 110.0).in_view(s, BALL);
            return Some(Bouncing {
                at: fly.at(u),
                squash: (1.0 - 0.1 * bump(u), 1.0 + 0.12 * bump(u)),
                way: Some((fly, u)),
            });
        };
        let (sets_off, there) = (t.b - 0.9, t.b - 0.42);
        if b >= sets_off {
            let falls = ei(seg(b, t.b - 0.16, t.b));
            let bobs = 4.0 * wave(2.5 * b);
            if b < there {
                let u = seg(b, sets_off, there);
                let fly = Throw::new(rests(from, 24.0), rests(to, WAITS), 46.0).in_view(s, BALL);
                return Some(Bouncing {
                    at: fly.at(eo(u)),
                    squash: round,
                    way: Some((fly, eo(u))),
                });
            }
            return Some(Bouncing {
                at: rests(to, (WAITS + bobs) * (1.0 - falls)),
                squash: (1.0 - 0.12 * falls, 1.0 + 0.14 * falls),
                way: None,
            });
        }
    }
    // on the head it has landed on: pressed flat, up again, and little hops on the beat over it
    let (t, who) = last.and_then(|t| Some((t, on(t)?)))?;
    let since = b - t.b;
    let flat = (1.0 - seg(since, 0.0, 0.14)).max(0.0);
    let hops = if since < 1.0 {
        lerp(52.0, 24.0, seg(since, 0.5, 1.0)) * bump((since / 1.0).min(0.5)).max(0.0)
    } else {
        24.0
    };
    let h = hops + 16.0 * bump(since.rem_euclid(1.0)) * seg(since, 1.0, 1.4);
    let gone = seg(b, it.goes, it.goes + 0.6);
    if gone > 0.0 {
        // home into its glass
        let home = s.mid(it.by);
        let fly = Throw::new(rests(who, h), home, 70.0).in_view(s, BALL);
        return (gone < 1.0).then(|| Bouncing {
            at: fly.at(gone),
            squash: (1.0 - 0.6 * ei(gone), 1.0 - 0.6 * ei(gone)),
            way: Some((fly, gone)),
        });
    }
    Some(Bouncing {
        at: rests(who, h - 10.0 * flat),
        squash: (1.0 + 0.35 * flat, 1.0 - 0.38 * flat),
        way: None,
    })
}

fn sing_along(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    // the line to sing on the wall: bars that fill with colour as the ball hops along them
    let on = there(b, -0.2, 3.0, 0.35);
    if on > 0.0 {
        let (x, y) = on_the_wall(b);
        let wall = fx.lamps();
        wall.fill([58.0, 10.0, 62.0], 0.92 * on);
        for (l, r) in WORDS {
            let bar = |z: f64| [(l, -0.9), (z, -0.9), (z, -0.4), (l, -0.4)];
            wall.slab(&bar(r), mix(BLUSH, [90.0, 40.0, 96.0], 0.2), on);
            let full = seg(x, l, r);
            if full > 0.0 {
                wall.slab(&bar(lerp(l, r, full)), ROSE, on);
            }
        }
        if b < JUMPS {
            wall.disc((x, y), 0.44, [150.0, 74.0, 0.0], on)
                .disc((x, y), 0.38, GOLD, on)
                .disc((x - 0.1, y + 0.13), 0.1, WHITE, on);
        }
    }
    for (i, t) in it.all("lands").enumerate() {
        let (Some(&who), Some(u)) = (t.who.first(), after(b, t.b, 0.8)) else {
            continue;
        };
        let (age, seed) = ((b - t.b) * s.beat, u64::from(it.id) * 7 + i as u64);
        let top = moved(s.top(who), (0.0, 0.0, 6.0));
        if t.n > 0.0 {
            fx.blow(top, None, GOLD, if i == 0 { 1.2 } else { 0.9 }, age, seed);
        } else {
            fx.sparks(top, GOLD, 10, age, seed);
        }
        fx.ring3(top, 30.0 + 62.0 * eo(u), 8.0, GOLD, 1.0 - u);
    }
    if let Some(ball) = bouncing(s, it, b) {
        if let Some((fly, u)) = ball.way {
            // the dots of its hop
            for i in 1..=5 {
                let v = u - 0.15 * f64::from(i);
                if v > 0.0 {
                    let mut dot = Tool::new(Place::facing(fly.at(v), 0.0));
                    dot.dot((0.0, 0.0), 7.6 - 0.6 * f64::from(i), GOLD).flat();
                    fx.tool(dot);
                }
            }
        }
        gold_ball(fx, ball.at, ball.squash);
        // its shadow on the head it is going to land on
        fx.pool((ball.at.0, ball.at.1), 60.0, GOLD, 0.35);
    }
}

/// The fat golden ball.
fn gold_ball(fx: &mut Fx, at: P3, (wide, high): (f64, f64)) {
    let (rx, ry) = (BALL * wide, BALL * high);
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.oval((0.0, 0.0), rx, ry, [214.0, 118.0, 14.0])
        .flat()
        .oval((-0.05 * rx, 0.1 * ry), 0.88 * rx, 0.86 * ry, [248.0, 178.0, 36.0])
        .flat()
        .oval((-0.13 * rx, 0.27 * ry), 0.6 * rx, 0.54 * ry, [255.0, 214.0, 92.0])
        .flat()
        .oval((-0.42 * rx, 0.5 * ry), 0.2 * rx, 0.14 * ry, WHITE)
        .flat();
    // the note on it: this is a ball to sing to
    let on = |x: f64, y: f64| (x * rx, y * ry);
    let plum = [128.0, 18.0, 84.0];
    t.oval(on(-0.17, -0.38), 0.29 * rx, 0.22 * ry, plum)
        .flat()
        .rod(on(0.06, -0.36), on(0.06, 0.5), 3.4, plum)
        .flat()
        .taper(&[on(0.06, 0.48), on(0.34, 0.24), on(0.46, -0.02)], 5.0, 2.6, plum)
        .flat();
    fx.tool(t);
    fx.glow(at, 58.0, GOLD, 0.12);
}

/// Whoever has it on its head: a pancake for a blink; one of its own side bounces for joy.
fn bounced(it: &Stay, b: f64, who: usize) -> Body {
    let mut body = Body::SAME;
    for t in it.all("lands").filter(|t| t.who.first() == Some(&who)) {
        let since = b - t.b;
        if !(0.0..1.2).contains(&since) {
            continue;
        }
        let much = if t.n >= 1.0 { 1.0 } else { 0.75 };
        body = body.and(if t.n > 0.0 {
            let flat = much * (1.0 - seg(since, 0.1, 0.2));
            let back = much * 0.2 * wave(1.6 * (since - 0.2)) * (1.0 - seg(since, 0.2, 1.1)) * seg(since, 0.2, 0.25);
            Body {
                squash: (1.0 + 0.4 * flat - back, 1.0 - 0.45 * flat + back),
                ..Body::SAME
            }
        } else {
            let dips = hop(since, 0.0, 0.16);
            Body {
                by: (0.0, 0.0, 34.0 * hop(since, 0.12, 0.6) + 18.0 * hop(since, 0.6, 1.0)),
                squash: (1.0 + 0.16 * dips, 1.0 - 0.2 * dips),
                ..Body::SAME
            }
        });
    }
    body
}
