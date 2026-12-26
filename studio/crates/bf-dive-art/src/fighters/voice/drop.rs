//! MIC DROP: the smallest gesture and the heaviest thing there is. It falls on its head, tips over and rolls round like a steamroller.

use super::*;

/// How big it is: its head is 130 across, all of it 300 long.
const BIG: f64 = 2.17;
/// The radius of its head.
const HEAD: f64 = 30.0 * BIG;
/// When it tips over and lies, when it starts to roll and has been all the way round (as the rules have them), and when it is gone.
const TIPS: f64 = 0.2;
const LIES: f64 = 0.62;
const STARTS: f64 = 0.45;
const ROUND: f64 = 1.5;
const SHRINKS: f64 = 1.72;
const GONE: f64 = 2.0;

/// What there is to know of a drop.
struct Drop {
    foe: usize,
    on: (f64, f64),
    /// About which point it rolls, how far from there its head is, and at which angle it starts.
    hub: (f64, f64),
    far: f64,
    from: f64,
}

impl Drop {
    fn of(s: &Scene, p: &Played) -> Option<Drop> {
        let t = p.told("mic")?;
        let (on, hub) = (s.at(*t.sq.get(1)?), s.at(*t.sq.get(2)?));
        Some(Drop {
            foe: *t.who.first()?,
            on,
            hub,
            far: dist(hub, on).max(60.0),
            from: angle(hub, on),
        })
    }

    /// How far it has rolled round at beat `b`, radians.
    fn turned(&self, b: f64) -> f64 {
        dmath::TAU * dmath::pow(seg(b, STARTS, ROUND), 1.5)
    }

    /// When it rolls over somebody at floor point `at`, or none if it doesn't reach there.
    fn over(&self, at: (f64, f64)) -> Option<f64> {
        let far = dist(self.hub, at);
        if !(20.0..self.far + HEAD + 36.0).contains(&far) {
            return None;
        }
        let u = (angle(self.hub, at) - self.from).rem_euclid(dmath::TAU) / dmath::TAU;
        Some(lerp(STARTS, ROUND, dmath::pow(u, 1.0 / 1.5)))
    }

    /// The mic at beat `b`, from when it can be seen that it falls.
    fn mic(&self, s: &Scene, p: &Played, b: f64) -> Mic {
        let falls = ei(seg(b, -0.42, 0.0));
        let tips = dmath::pow(seg(b, TIPS, LIES), 1.8);
        // it wobbles on its head before it goes over; then it lies on its head and on the end of its handle
        let sways = 0.09 * wave(3.4 * b) * seg(b, 0.0, 0.05) * (1.0 - tips);
        let slope = lerp(sways, dmath::PI / 2.0 + 0.17, tips);
        let at = self.from + self.turned(b);
        let (c, sn) = (dmath::cos(at), dmath::sin(at));
        let way = (c * dmath::sin(slope), sn * dmath::sin(slope), -dmath::cos(slope));
        // who is further away than its head gets pulls it out a bit
        let out: f64 = (p.all("rolls"))
            .filter(|t| t.b < ROUND - 0.01)
            .filter_map(|t| {
                let far = dist(self.hub, s.at(*t.sq.first()?));
                let k = 1.0 - ((b - t.b) / 0.3).abs();
                (k > 0.0).then(|| (far - self.far - 0.6 * HEAD).max(0.0) * eo(k))
            })
            .sum();
        // (and it keeps to the stage, as far as it can)
        let head = polar(self.hub, at, self.far + out);
        let near = |v: f64, long: f64| {
            let inside = v.clamp(0.0, long);
            inside + 0.35 * (v - inside)
        };
        let head = (near(head.0, s.geo.side()), near(head.1, s.geo.depth()));
        let bounces = 16.0 * hop(b, 0.02, TIPS + 0.05) + 7.0 * hop(b, LIES, LIES + 0.14);
        let h = 1.04 * HEAD + bounces + lerp(900.0, 0.0, falls);
        let shrinks = 1.0 - ei(seg(b, SHRINKS, GONE));
        Mic {
            roll: 0.4 + self.turned(b) * self.far / HEAD,
            ..Mic::new((head.0, head.1, h * (0.2 + 0.8 * shrinks)), way, BIG * shrinks)
        }
    }
}

pub(super) fn mic_drop(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(d) = Drop::of(s, p) else { return };
    let (age, seed) = (b * s.beat, p.sn);
    lets_go(fx, s, p, &d, b);
    // silence: every lamp stands still, and a round shadow grows
    if (-1.0..0.0).contains(&b) {
        fx.lights_stand(p.one - s.beat);
    }
    let near = seg(b, -1.0, 0.0);
    if near > 0.0 && b < STARTS {
        let r = lerp(16.0, 74.0, eo(near));
        for k in 0..3 {
            fx.floor().ellipse(
                d.on,
                r * (1.0 - 0.14 * f64::from(k)),
                r * (0.92 - 0.14 * f64::from(k)),
                [8.0, 4.0, 16.0],
                0.3,
            );
        }
    }
    if b < -0.42 || b >= GONE {
        puffs(fx, &d, b, seed);
        return;
    }
    let mic = d.mic(s, p, b);
    if b >= 0.0 {
        // the boards give way under it, and everything jumps
        let dips = 34.0 * dmath::exp(-4.2 * b) * dmath::cos(9.0 * b);
        let heavy = seg(b, 0.0, 0.3) * (1.0 - seg(b, SHRINKS - 0.1, GONE));
        let (cx, cy) = (s.geo.side() / 2.0, s.geo.depth() / 2.0);
        let lean = |v: f64, half: f64| 3.4 * heavy * (v / half).clamp(-1.0, 1.0);
        fx.stage(Moved {
            by: (0.0, 0.0, -dips),
            ..Moved::tipped(lean(mic.at.0 - cx, cx), lean(mic.at.1 - cy, cy))
        });
        broken_boards(fx, &d, b, seed);
        // (its star breaks out from under the head)
        let low = up((d.on.0, d.on.1 + 10.0), 18.0);
        fx.blow(low, None, ROSE, 2.0, age, seed.into());
        fx.shock(d.on, 230.0, seg(age, 0.0, 0.5), BLUSH);
        fx.dust(d.on, 128.0, seg(b, 0.0, 0.8), seed.into());
        fx.chips(low, None, age, 0.9, 12, 380.0, CRUMB, seed.into());
    }
    // its track, and the dust that it rolls up
    let turned = d.turned(b);
    if turned > 0.0 {
        let a = 1.0 - seg(b, SHRINKS, GONE + 0.8);
        let marks = dmath::TAU / 26.0;
        fx.floor().arc(
            d.hub,
            d.far,
            1.5 * HEAD,
            d.from,
            d.from + turned,
            [60.0, 26.0, 62.0],
            0.26 * a,
        );
        for i in 0..(turned / marks) as u32 {
            let at = d.from + f64::from(i) * marks;
            let (p, q) = (polar(d.hub, at, d.far - 34.0), polar(d.hub, at, d.far + 34.0));
            fx.floor().line(p, q, 6.0, [60.0, 26.0, 62.0], 0.4 * a);
        }
        for i in 0..7u32 {
            let back = 0.05 * f64::from(i);
            let then = b - back;
            let u = back / 0.36 + 0.1;
            if then > STARTS && then < ROUND {
                let at = polar(
                    d.hub,
                    d.from + d.turned(then) - 0.25,
                    d.far + 40.0 * (dice(seed, u64::from(i)) - 0.4),
                );
                fx.puff(up(at, 14.0 + 20.0 * u), 30.0, SMOKE, u, u64::from(seed) + u64::from(i));
            }
        }
    }
    if let Some(u) = after(b, LIES, 0.6) {
        // its handle hits the boards
        let tail = mic.tail();
        fx.dust((tail.0, tail.1), 70.0, u, u64::from(seed) + 5);
    }
    mic.draw_big(fx);
    for t in p.all("rolls") {
        let (Some(&who), Some(_)) = (t.who.first(), after(b, t.b, 0.5)) else {
            continue;
        };
        let foot = s.foot(who);
        let (since, seed) = ((b - t.b) * s.beat, seed + 3 * who as u32);
        fx.star(up((foot.0, foot.1 + 30.0), 16.0), 52.0, BLUSH, since, seed.into());
        fx.shock(foot, 96.0, seg(since, 0.0, 0.3), BLUSH);
    }
    puffs(fx, &d, b, seed);
}

/// It is gone with a puff, and leaves a dent.
fn puffs(fx: &mut Fx, d: &Drop, b: f64, seed: u32) {
    if let Some(u) = after(b, SHRINKS + 0.1, 0.9) {
        let mid = along(d.on, d.hub, 0.45);
        cloud(fx, up(d.on, 40.0), 84.0, 8, BLUSH, u, seed + 1);
        cloud(fx, up(mid, 24.0), 60.0, 6, BLUSH, u, seed + 2);
    }
}

/// Cracks in the boards round where it fell, as long as it is there and a while after.
fn broken_boards(fx: &mut Fx, d: &Drop, b: f64, seed: u32) {
    let a = 1.0 - seg(b, 1.6, 2.8);
    let runs = eo(seg(b, 0.0, 0.12));
    for i in 0..9u32 {
        let r = |k: u64| dice(seed, 60 + 9 * u64::from(i) + k);
        let way = (f64::from(i) + 0.5 * r(0)) * dmath::TAU / 9.0;
        let long = runs * lerp(90.0, 170.0, r(1));
        let mid = polar(d.on, way + 0.25 * (r(2) - 0.5), 0.55 * long);
        let end = polar(d.on, way + 0.5 * (r(3) - 0.5), long);
        for (w, col, k) in [(9.0, INK, 0.8), (4.0, [20.0, 6.0, 30.0], 1.0)] {
            fx.floor().line(d.on, mid, w, col, k * a);
            fx.floor().line(mid, end, 0.5 * w, col, k * a);
        }
    }
    fx.floor().ellipse(d.on, 62.0, 56.0, [30.0, 12.0, 40.0], 0.55 * a);
}

/// The small one: its arm comes out, holds a mic over the boards, and opens its hand. That mic lands with the big one.
fn lets_go(fx: &mut Fx, s: &Scene, p: &Played, d: &Drop, b: f64) {
    let out = eo(seg(b, -3.5, -2.9)) * (1.0 - eo(seg(b, -0.3, 0.3)));
    let (x, y, _) = s.mid(p.who);
    let side = if x < s.geo.side() * 0.5 || d.on.0 > x + 40.0 {
        1.0
    } else {
        -1.0
    };
    let shoulder = (x + 34.0 * side, y + 14.0, 50.0);
    let hand = (x + lerp(34.0, 88.0, out) * side, y + 20.0, lerp(50.0, 82.0, out));
    let open = seg(b, -1.06, -0.98);
    let small = 0.62;
    // the little mic hangs head down in its hand, falls for a whole beat, and lies there
    let h = lerp(hand.2 - 52.0, 20.0, dmath::pow(seg(b, -1.0, 0.0), 2.0)) + 16.0 * hop(b, 0.0, 0.3);
    let lies = eo(seg(b, 0.05, 0.4));
    let gone = 1.0 - seg(b, 2.2, 2.5);
    if out > 0.05 || b > -1.0 {
        let head = (x + 88.0 * side * if b < -1.0 { out } else { 1.0 }, y + 20.0, h);
        let way = (side * lies, 0.1, -1.0 + lies);
        Mic::new(head, way, small * gone * eo(seg(b, -3.4, -3.0))).draw(fx);
        if let Some(u) = after(b, 0.0, 0.5) {
            fx.dust((head.0, head.1), 44.0, u, u64::from(p.sn) + 8);
        }
    }
    if out > 0.05 {
        fx.pipe(
            &[
                (shoulder, 7.0),
                (moved(between(shoulder, hand, 0.5), (0.0, 0.0, 9.0 * out)), 7.0),
                (hand, 6.5),
            ],
            ROSE,
            0.2,
        );
        // a white glove: shut round the end of the handle, then its fingers spread
        let mut t = Tool::new(Place::facing(moved(hand, (0.0, 4.0, 0.0)), 0.0));
        t.dot((0.0, 0.0), 11.0, WHITE);
        for i in 0..4 {
            let a = -dmath::PI / 2.0 + side * (f64::from(i) - 1.2) * lerp(0.35, 0.75, open);
            let long = lerp(10.0, 19.0, open);
            t.rod(polar((0.0, 0.0), a, 6.0), polar((0.0, 0.0), a, long), 4.4, WHITE);
        }
        t.rod((-7.0 * side, 4.0), (-7.0 * side, -5.0), 3.0, BLUSH);
        fx.tool(t);
    }
}

/// Who is under it is flat as a coin and pops up again like toast; everybody else jumps with the thud, and over it when it comes.
pub(super) fn under_it(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(d) = Drop::of(s, p) else { return Body::SAME };
    let toast = |from: f64, up: f64| -> Body {
        // (flat from beat `from`, up again at `up`)
        let flat = seg(b, from - 0.04, from) * (1.0 - seg(b, up, up + 0.08));
        let pops = b - up;
        let long = 0.24 * hop(pops, 0.0, 0.3) - 0.1 * hop(pops, 0.42, 0.62);
        Body {
            by: (0.0, 0.0, 62.0 * hop(pops, 0.02, 0.45)),
            squash: (1.0 + 0.55 * flat - 0.7 * long, 1.0 - 0.84 * flat + long),
            roll: 10.0 * wave(2.0 * pops) * after(b, up + 0.3, 0.8).map_or(0.0, |u| 1.0 - u),
            ..Body::SAME
        }
    };
    let mut body = Body::SAME;
    if who == d.foe {
        // it looks up, trembles, and is gone under it
        let fear = seg(b, -1.0, -0.8) * (1.0 - seg(b, -0.04, 0.0));
        body = body.and(Body {
            by: (2.2 * fear * wave(8.0 * b), 0.0, 0.0),
            squash: (1.0 + 0.05 * fear, 1.0 - 0.08 * fear),
            ..Body::SAME
        });
        if b < 1.2 {
            return body.and(toast(0.0, 0.62));
        }
        return body.and(toast(ROUND, 1.82));
    }
    if let Some(t) = p.all("rolls").find(|t| t.who.first() == Some(&who)) {
        body = body.and(toast(t.b, t.b + 0.42));
    } else if let Some(over) = d.over(s.foot(who)) {
        // its own side hops over the handle, the diva too, and doesn't even look
        body = body.and(Body::up(96.0 * hop(b, over - 0.26, over + 0.26)));
    }
    if who == p.who {
        // it turns its back on all of it
        let back = eo(seg(b, -2.3, -2.0)) * (1.0 - eo(seg(b, 2.2, 2.7)));
        let side = if d.on.0 >= s.foot(who).0 { -1.0 } else { 1.0 };
        body = body.and(Body {
            turn: 180.0 * back,
            roll: 15.0 * side * back,
            ..Body::SAME
        });
    }
    // (the thud goes through everybody)
    body.and(Body::up(26.0 * hop(b, 0.05, 0.38)))
}
