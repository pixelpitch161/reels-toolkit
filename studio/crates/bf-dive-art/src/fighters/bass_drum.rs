//! Bass Drum, the footballer: its ball stands on two striped socks with orange boots while it plays. Somebody who is kicked
//! about, a mole with two cards, somebody flat on the glass, and a penalty with a golden boot.

use bf_picture::dive::air::Band;
use bf_picture::dive::tricks::{Card, Crack, Viewer};

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => kick_drum(fx, s, p, b),
        Slot::Lv2 => foul_play(fx, s, p, b),
        Slot::Lv3 => drum_head(fx, s, p, b),
        Slot::Low => sudden_death(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "card" {
        yellow_card(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let own = if who == p.who { on_its_legs(p, b) } else { Body::SAME };
    own.and(match p.slot {
        Slot::Ability => kicked(s, p, b, who),
        Slot::Lv2 => fouled(s, p, b, who),
        Slot::Lv3 => headed(s, p, b, who),
        Slot::Low => on_the_pitch(s, p, b, who),
    })
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.did.iter().find(|t| t.name == "red" && t.who.first() == Some(&who)) {
        Some(red) => slapped(s, red, b - red.b, who, 1.0),
        None => Body::SAME,
    }
}

// ---- the footballer

const SOCK: V3 = [240.0, 240.0, 244.0];
const HOOP: V3 = [40.0, 40.0, 58.0];
const STUD: V3 = [206.0, 208.0, 224.0];
const BLACK: V3 = [30.0, 26.0, 40.0];

/// What a boot is made of: its leather, that in the shade, and its stripe.
struct Leather(V3, V3, V3);

const ORANGE: Leather = Leather([255.0, 104.0, 40.0], [168.0, 48.0, 28.0], [255.0, 214.0, 150.0]);

/// How high its legs hold its ball.
const TALL: f64 = 76.0;

/// How far its legs are out: all the time from the start of its turn until beat `z`.
fn legs_out(b: f64, z: f64) -> f64 {
    spring(seg(b, -3.95, -3.35)) * (1.0 - ei(seg(b, z - 0.35, z)))
}

/// When its legs go in again after each of its moves.
fn sits_down(p: &Played) -> f64 {
    match p.slot {
        Slot::Ability => 1.85,
        _ => 1.7,
    }
}

/// It bobs from one leg to the other.
fn on_its_legs(p: &Played, b: f64) -> Body {
    let lies = if p.slot == Slot::Lv2 { on_the_floor(b) } else { 0.0 };
    let out = legs_out(b, sits_down(p)) * (1.0 - lies);
    Body {
        by: (0.0, 0.0, out * (TALL + 3.0 * wave(b).abs())),
        roll: 4.0 * out * wave(0.5 * b + 0.25),
        ..Body::SAME
    }
}

/// Where a point of the world is seen on the page that faces the camera at `on`.
fn page(on: P3, p: P3) -> (f64, f64) {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    (p.0 - on.0, H * ((p.2 - on.2) - (p.1 - on.1)))
}

/// A football boot on a page: its sole's middle at `at`, its toe to the right (`side` 1) or to the left (-1), tipped up by
/// `tip` radians, `k` times 58 units long.
fn boot(t: &mut Tool, at: (f64, f64), side: f64, tip: f64, k: f64, of: &Leather) {
    let (co, si) = (dmath::cos(tip), dmath::sin(tip));
    let p = |(x, y): (f64, f64)| {
        let (x, y) = (k * (x * co - y * si), k * (x * si + y * co));
        (at.0 + side * x, at.1 + y)
    };
    for x in [-20.0, 0.0, 18.0] {
        t.slab(
            &[(x - 4.0, 2.0), (x + 5.0, 2.0), (x + 3.0, -8.0), (x - 2.0, -8.0)].map(p),
            STUD,
        );
    }
    let upper = [
        (-26.0, 36.0),
        (-3.0, 37.0),
        (1.0, 23.0),
        (17.0, 19.0),
        (25.0, 15.0),
        (30.5, 9.0),
        (31.0, 3.0),
        (-27.0, 3.0),
        (-30.0, 14.0),
    ];
    t.slab(&upper.map(p), of.0);
    t.slab(&[(-29.0, 6.0), (32.0, 6.0), (29.0, -2.0), (-26.0, -2.0)].map(p), of.1);
    t.slab(&[(-17.0, 7.0), (-9.0, 7.0), (1.0, 21.0), (-5.0, 23.0)].map(p), of.2)
        .flat();
    t.slab(&[(-29.0, 33.0), (0.0, 34.0), (0.0, 42.0), (-29.0, 41.0)].map(p), SOCK);
}

/// A leg in a striped sock from `hip` by `knee` to `foot`, `r` in radius.
fn sock(t: &mut Tool, [hip, knee, foot]: [(f64, f64); 3], r: f64) {
    const N: u32 = 7;
    let at = |i: u32| {
        let u = f64::from(i) / f64::from(N);
        along(along(hip, knee, u), along(knee, foot, u), u)
    };
    for i in 0..N {
        t.rod(at(i), at(i + 1), r, if i % 2 == 0 { SOCK } else { HOOP });
    }
}

/// One of its boots: where its sole is in the world, how it is tipped and how big it is.
#[derive(Clone, Copy)]
struct Foot {
    at: P3,
    tip: f64,
    size: f64,
}

/// Its legs.
struct Legs {
    /// Whose they are.
    who: usize,
    /// How far they are out, and which way its toes point: 1 right, -1 left.
    out: f64,
    side: f64,
    /// The left one and the right one, and where each leg begins, from the middle of its ball.
    feet: [Foot; 2],
    hips: [P3; 2],
}

impl Legs {
    /// Standing, and walking on its steps.
    fn of(s: &Scene, p: &Played, b: f64, side: f64) -> Legs {
        let f = s.foot(p.who);
        let mut feet = [-1.0, 1.0].map(|way| Foot {
            at: (f.0 + 21.0 * way + 6.0 * side, f.1 + 6.0, 6.0),
            tip: 0.0,
            size: 0.82,
        });
        for (i, step) in p.steps.iter().enumerate() {
            let u = seg(b, step.0.0 - 0.1, step.0.1);
            let foot = &mut feet[i % 2];
            foot.at.2 += 26.0 * bump(u);
            foot.tip += 0.5 * bump(u);
        }
        Legs {
            who: p.who,
            out: legs_out(b, sits_down(p)),
            side,
            feet,
            hips: [-1.0, 1.0].map(|way| (15.0 * way, 0.0, -26.0)),
        }
    }

    /// `first`: only what is behind its ball, else only what is before it.
    fn draw(&self, fx: &mut Fx, s: &Scene, of: &Leather, first: bool) {
        if self.out < 0.05 {
            return;
        }
        let mid = s.mid(self.who);
        for (from, foot) in self.hips.into_iter().zip(self.feet) {
            let before = foot.at.2 > 40.0 && foot.at.1 > mid.1 - 20.0;
            if before == first {
                continue;
            }
            let on = if before {
                behind(mid, -40.0)
            } else {
                up(s.foot(self.who), 0.0)
            };
            let hip = page(on, moved(mid, from));
            let sole = page(on, foot.at);
            let sole = along(hip, sole, self.out);
            let k = foot.size * (0.4 + 0.6 * self.out);
            // (the ankle is at the back of the boot)
            let (co, si) = (dmath::cos(foot.tip), dmath::sin(foot.tip));
            let ankle = (
                sole.0 + self.side * k * (-15.0 * co - 34.0 * si),
                sole.1 + k * (-15.0 * si + 34.0 * co),
            );
            let bent = (0.5 * (hip.0 + ankle.0) + 9.0 * self.side, 0.5 * (hip.1 + ankle.1) + 3.0);
            let mut t = Tool::new(Place::facing(on, 0.0));
            sock(&mut t, [hip, bent, ankle], 8.0 * k.clamp(0.8, 1.5));
            boot(&mut t, sole, self.side, foot.tip, k, of);
            fx.tool(t);
        }
    }
}

// ---- Kick drum

/// Where a kick goes: from the square `home` to `end`, over the floor towards `way`; and what it hits there: 0 an edge, 1 a
/// thing, 2 somebody.
struct Kick {
    foe: usize,
    home: (f64, f64),
    end: (f64, f64),
    way: f64,
    wall: f64,
    head: Option<usize>,
}

impl Kick {
    fn of(s: &Scene, p: &Played) -> Option<Kick> {
        let kick = p.told("kick")?;
        let dir = Dir(kick.n as u8);
        let bonk = p.told("bonk");
        Some(Kick {
            foe: *kick.who.first()?,
            home: s.at(*kick.sq.first()?),
            end: s.at(*kick.sq.get(1)?),
            way: dmath::atan2(f64::from(dir.dr()), f64::from(dir.dc())),
            wall: bonk.map_or(-1.0, |t| t.n),
            head: bonk.and_then(|t| t.who.first().copied()),
        })
    }

    /// To which side of the screen it goes: 1 right, -1 left.
    fn side(&self) -> f64 {
        if dmath::cos(self.way) < -0.1 { -1.0 } else { 1.0 }
    }

    /// How far the ball has rolled towards `way`, in units.
    fn rolled(&self, b: f64) -> f64 {
        dist(self.home, self.end) * (seg(b, 0.0, 0.5) - seg(b, 0.5, 1.0)) + 16.0 * hop(b, 0.38, 0.64)
    }

    /// How much of a footballer's ball the enemy is.
    fn patched(b: f64) -> f64 {
        spring(seg(b, -1.15, -0.5)) * (1.0 - seg(b, 1.5, 1.8))
    }
}

fn kicked(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(kick) = Kick::of(s, p) else { return Body::SAME };
    let (co, si) = (dmath::cos(kick.way), dmath::sin(kick.way));
    if who == p.who {
        // it leans back, and into the kick
        let lean = -16.0 * there(b, -1.0, 0.05, 0.3) + 13.0 * hop(b, -0.12, 0.62);
        // (and steps aside, so that whoever stands right behind it can be seen)
        let hides = co.abs() < 0.3 && si < 0.0;
        let aside = if hides { -58.0 * there(b, -1.5, 1.85, 0.35) } else { 0.0 };
        return Body {
            by: (aside, 0.0, 0.0),
            roll: lean * kick.side(),
            ..Body::SAME
        };
    }
    if who == kick.foe {
        let on = 16.0 * hop(b, 0.38, 0.64);
        let flat = 0.3 * hop(b, -0.06, 0.14) + 0.34 * hop(b, 0.42, 0.66) + 0.16 * hop(b, 0.96, 1.2);
        let wide = if co.abs() > 0.5 && b < 0.9 { -flat } else { flat };
        let shakes = 3.0 * wave(5.0 * b) * there(b, -0.9, -0.05, 0.2);
        return Body {
            by: (on * co + shakes, on * si, 0.0),
            roll: kick.rolled(b) / (0.0174533 * 42.0) * co,
            squash: (1.0 + wide, 1.0 - 0.9 * wide),
            ..Body::SAME
        };
    }
    if kick.head == Some(who) {
        let hit = hop(b, 0.46, 0.8);
        return Body {
            by: (20.0 * hit * co, 20.0 * hit * si, 0.0),
            roll: kick.side() * (22.0 * hit + 9.0 * wave(2.0 * b) * there(b, 0.6, 1.6, 0.3)),
            squash: (1.0 + 0.16 * hit, 1.0 - 0.2 * hit),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// Makes a football of somebody, `k` of it: a white ball with black patches round its instrument and seams between them.
/// `body` is how its ball is held now, and it has rolled so many `units` towards `way`.
fn football(fx: &mut Fx, s: &Scene, who: usize, body: &Body, (way, units): (f64, f64), k: f64) {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    const PANEL: V3 = [250.0, 250.0, 255.0];
    const DIM: V3 = [196.0, 198.0, 222.0];
    const SEAM: V3 = [146.0, 146.0, 172.0];
    let Some((_, r)) = s.ball(who).filter(|_| k > 0.05) else {
        return;
    };
    // (the rim of its glass stays, and a ball that is pressed flat still stands on its foot)
    let (wide, high) = body.squash;
    let page = s.inside(who);
    let mid = page.point((0.0, -r * (1.0 - high)));
    let page = page.moved(behind(mid, -2.0));
    let r = 0.93 * r;
    let dot = |p: P3, q: P3| p.0 * q.0 + p.1 * q.1 + p.2 * q.2;
    let unit = |p: P3| {
        let l = dot(p, p).sqrt().max(1e-6);
        (p.0 / l, p.1 / l, p.2 / l)
    };
    // rolled about the way across `way`
    let (c, si) = (dmath::cos(units / MID), dmath::sin(units / MID));
    let across = (-dmath::sin(way), dmath::cos(way));
    let turned = |v: P3| {
        let along = (across.0 * v.0 + across.1 * v.1) * (1.0 - c);
        (
            v.0 * c + across.1 * v.2 * si + across.0 * along,
            v.1 * c - across.0 * v.2 * si + across.1 * along,
            v.2 * c + (across.0 * v.1 - across.1 * v.0) * si,
        )
    };
    // a point of the ball on the page, and how far on this side of its edge it is
    let near = |p: P3| H * (p.1 + p.2);
    let seen = |p: P3| {
        let n = near(p).min(0.0);
        let p = unit((p.0, p.1 - H * n, p.2 - H * n));
        (wide * r * p.0, high * r * H * (p.2 - p.1))
    };
    // its twelve patches: at rest one of them looks at us, and that one is left out for the instrument
    let mut tips: Vec<P3> = vec![(0.0, H, H)];
    for i in 0..5 {
        let a = dmath::PI * (0.5 + 0.4 * f64::from(i));
        let (x, y) = (0.894_427 * dmath::cos(a), 0.894_427 * dmath::sin(a));
        tips.push((x, H * (0.447_214 - y), H * (0.447_214 + y)));
    }
    let others: Vec<P3> = tips.iter().map(|p| (-p.0, -p.1, -p.2)).collect();
    tips.extend(others);
    let tips: Vec<P3> = tips.into_iter().map(turned).collect();
    let mut t = Tool::new(page);
    let full = k.min(1.0);
    t.oval((0.0, 0.0), full * wide * r, full * high * r, DIM).flat();
    t.oval(
        (-0.07 * r * full, 0.09 * r * full),
        0.93 * full * wide * r,
        0.91 * full * high * r,
        PANEL,
    )
    .flat();
    for (i, &c) in tips.iter().enumerate().filter(|(_, c)| near(**c) > -0.35) {
        let mut round: Vec<P3> = tips
            .iter()
            .copied()
            .filter(|&n| dot(c, n) > 0.2 && dot(c, n) < 0.9)
            .collect();
        // the five round it, in order
        let u = unit(moved(round[0], (-0.447 * c.0, -0.447 * c.1, -0.447 * c.2)));
        let v = (c.1 * u.2 - c.2 * u.1, c.2 * u.0 - c.0 * u.2, c.0 * u.1 - c.1 * u.0);
        let turn = |n: &P3| dmath::atan2(dot(*n, v), dot(*n, u));
        round.sort_by(|p, q| turn(p).total_cmp(&turn(q)));
        let corner = |n: P3, far: f64| unit(between(c, n, far));
        if k > 0.7 {
            for &n in &round {
                let (p, q) = (corner(n, 0.31), corner(n, 0.5));
                if near(p) > 0.0 && near(q) > 0.0 {
                    t.rod(seen(p), seen(q), 0.4, SEAM).flat();
                }
            }
        }
        let patch: Vec<(f64, f64)> = round.iter().map(|&n| seen(corner(n, 0.31 * k))).collect();
        if i == 0 {
            for (p, q) in patch.iter().zip(patch.iter().cycle().skip(1)) {
                t.rod(*p, *q, 0.4, SEAM).flat();
            }
        } else {
            t.slab(&patch, BLACK).flat();
        }
    }
    fx.tool(t);
    // (a tool lies 8 nearer than its place)
    fx.card(
        Card::instrument(who, page.moved(behind(mid, -16.0)))
            .roll(body.roll)
            .squash(wide, high),
    );
}

/// A red and white board that pops up out of the floor at `at`, across the way `way`, `k` of it.
fn board(fx: &mut Fx, at: (f64, f64), way: f64, k: f64, shakes: f64) {
    if k < 0.03 {
        return;
    }
    // (turned so that its broad side is seen)
    let across = polar((0.0, 0.0), 0.45 * dmath::cos(way), 1.0);
    let high = if dmath::sin(way) > 0.4 { 56.0 } else { 88.0 };
    let p = |(u, v): (f64, f64)| {
        let lean = 0.22 * shakes * v;
        (
            at.0 + 62.0 * u * across.0 + lean * 60.0 * dmath::cos(way),
            at.1 + 62.0 * u * across.1 + lean * 60.0 * dmath::sin(way),
            k * (12.0 + high * v),
        )
    };
    let mut t = Tool::new(Place::facing(up(at, 20.0), 0.0));
    for u in [-0.62, 0.62] {
        let foot = |u: f64, h: f64| (at.0 + 62.0 * u * across.0, at.1 + 62.0 * u * across.1, h * k);
        t.side(
            &[
                foot(u - 0.08, 0.0),
                foot(u + 0.08, 0.0),
                foot(u + 0.08, 20.0),
                foot(u - 0.08, 20.0),
            ],
            HOOP,
        );
    }
    t.side(&[(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].map(p), WHITE);
    for i in 0..4 {
        let u = -1.25 + 0.62 * f64::from(i);
        let cut = |u: f64| u.clamp(-1.0, 1.0);
        let stripe = [
            (cut(u), 0.0),
            (cut(u + 0.31), 0.0),
            (cut(u + 0.71), 1.0),
            (cut(u + 0.4), 1.0),
        ];
        t.side(&stripe.map(p), RED).flat();
    }
    fx.tool(t);
}

fn kick_drum(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(kick) = Kick::of(s, p) else { return };
    let (co, si) = (dmath::cos(kick.way), dmath::sin(kick.way));
    let one = u64::from(p.sn);
    let from = s.foot(p.who);
    let aim = angle(from, kick.home);
    let on = |far: f64, h: f64| up(polar(from, aim, far), h);
    // the boot that kicks: far back, right through the enemy, up behind it, and at last on top of it
    let gap = dist(from, kick.home);
    let mut legs = Legs::of(s, p, b, kick.side());
    let kicks = if kick.side() > 0.0 { 1 } else { 0 };
    let rest = legs.feet[kicks];
    let back = Foot {
        at: on(-74.0, 66.0),
        tip: -0.95,
        size: 1.7,
    };
    let hits = Foot {
        at: on(gap - 52.0, 22.0),
        tip: 0.1,
        size: 1.8,
    };
    let through = Foot {
        at: on(gap - 14.0, 104.0),
        tip: 1.0,
        size: 1.7,
    };
    let stops = Foot {
        at: (kick.home.0 - 18.0 * co, kick.home.1 - 18.0 * si, 92.0),
        tip: 0.12,
        size: 1.35,
    };
    let mix = |p: Foot, q: Foot, u: f64, lift: f64| Foot {
        at: moved(between(p.at, q.at, u), (0.0, 0.0, 4.0 * lift * u * (1.0 - u))),
        tip: lerp(p.tip, q.tip, u),
        size: lerp(p.size, q.size, u),
    };
    let flies = kick.wall >= 0.0;
    legs.feet[kicks] = if b < -0.2 {
        mix(rest, back, eo(seg(b, -1.15, -0.65)), 0.0)
    } else if b < 0.0 {
        mix(back, hits, ei(seg(b, -0.2, 0.0)), -26.0)
    } else if b < 0.55 || !flies {
        mix(
            mix(hits, through, eo(seg(b, 0.0, 0.16)), 0.0),
            rest,
            seg(b, 0.45, 0.8),
            0.0,
        )
    } else if b < 1.45 {
        mix(mix(hits, through, 1.0, 0.0), stops, seg(b, 0.6, 0.98), 10.0)
    } else {
        mix(stops, rest, eo(seg(b, 1.45, 1.75)), 0.0)
    };
    legs.draw(fx, s, &ORANGE, true);
    legs.draw(fx, s, &ORANGE, false);
    for step in &p.steps {
        fx.dust(s.at(step.1), 52.0, seg(b, step.0.1, step.0.1 + 0.7), one);
    }
    // whom it kicks is a football now
    if s.there(kick.foe) {
        let held = kicked(s, p, b, kick.foe);
        football(fx, s, kick.foe, &held, (kick.way, kick.rolled(b)), Kick::patched(b));
    }
    // BOOM, and off it flies with a white tail
    let age = b * s.beat;
    let at = (kick.home.0 - 34.0 * co, kick.home.1 - 34.0 * si, 40.0);
    if after(b, 0.0, 1.0).is_some() {
        fx.blow(at, Some(kick.way), ORANGE.0, 1.7, age, one);
        fx.shock(kick.home, 150.0, seg(b, 0.0, 0.6), WHITE);
        cloud(fx, at, 74.0, 7, WHITE, seg(b, 0.0, 0.9), p.sn);
    }
    if flies && (0.02..0.62).contains(&b) {
        let tail: Vec<P3> = (0..=8)
            .map(|i| s.mid_at(kick.foe, s.t - 0.034 * f64::from(8 - i)))
            .collect();
        fx.trail(&tail, 74.0, WHITE, 0.9 * (1.0 - seg(b, 0.45, 0.62)));
    }
    if !flies {
        return;
    }
    // bonk: against a board that pops up at the edge, or against somebody's head
    let struck = (kick.end.0 + 56.0 * co, kick.end.1 + 56.0 * si);
    if kick.wall < 0.5 {
        let k = spring(seg(b, 0.16, 0.42)) * (1.0 - ei(seg(b, 1.1, 1.4)));
        board(
            fx,
            struck,
            kick.way,
            k,
            wave(3.0 * (b - 0.5)) * there(b, 0.5, 1.1, 0.02),
        );
    }
    if let Some(u) = after(b, 0.5, 1.0) {
        fx.blow(
            up(struck, 52.0),
            Some(kick.way + dmath::PI),
            GOLD,
            1.3,
            u * s.beat,
            one + 1,
        );
    }
    if let Some(v) = kick.head {
        dizzy(fx, s.top(v), 1.2 * b, there(b, 0.6, 1.9, 0.2), GOLD);
    }
    // and back again, rolling, until the boot stops it dead
    fx.dust(kick.home, 70.0, seg(b, 1.0, 1.7), one + 2);
}

// ---- FOUL PLAY

const TEARS: V3 = [96.0, 190.0, 255.0];
const YELLOW: V3 = [255.0, 220.0, 40.0];
const EARTH: V3 = [150.0, 102.0, 66.0];
const FUR: V3 = [142.0, 104.0, 92.0];
const MUZZLE: V3 = [232.0, 204.0, 184.0];
const PINK: V3 = [255.0, 134.0, 164.0];
const CLAW: V3 = [255.0, 246.0, 226.0];
const LENS: V3 = [206.0, 240.0, 255.0];
const SHIRT: V3 = [48.0, 44.0, 66.0];

/// How much it lies on the floor in beat `b`: it drops two beats early, and is up again as if nothing had been.
fn on_the_floor(b: f64) -> f64 {
    ei(seg(b, -2.2, -1.95)) * (1.0 - spring(seg(b, 0.62, 1.1)))
}

/// To which side it falls: where there is more room.
fn falls_to(s: &Scene, p: &Played) -> f64 {
    if s.at(p.at).0 > 0.5 * s.geo.side() { -1.0 } else { 1.0 }
}

fn fouled(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let k = on_the_floor(b);
        let rocks = 13.0 * wave(b) + 5.0 * wave(3.0 * b);
        let thud = 0.26 * hop(b, -1.97, -1.75);
        return Body {
            roll: falls_to(s, p) * k * (78.0 + rocks),
            squash: (1.0 + thud, 1.0 - thud),
            by: (0.0, 0.0, 16.0 * hop(b, -1.8, -1.5) + 24.0 * hop(b, 0.65, 1.05)),
            ..Body::SAME
        };
    }
    match p.told("card") {
        Some(t) if t.who.first() == Some(&who) => slapped(s, t, b - t.b, who, 0.55),
        _ => Body::SAME,
    }
}

/// Somebody who has a card slapped onto it as `told`, `b` beats ago, so hard: it reels away from the mole.
fn slapped(s: &Scene, told: &Told, b: f64, who: usize, hard: f64) -> Body {
    let hill = told.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    let side = if s.foot(who).0 < hill.0 { -1.0 } else { 1.0 };
    let (reels, flat) = (hop(b, -0.02, 0.7), hop(b, -0.03, 0.3));
    Body {
        by: (side * 34.0 * hard * reels, 0.0, 0.0),
        roll: side * hard * (34.0 * reels + 14.0 * wave(1.5 * b) * there(b, 0.5, 1.6, 0.3)),
        squash: (1.0 - 0.4 * hard * flat, 1.0 + 0.3 * hard * flat),
        ..Body::SAME
    }
}

/// A referee's card with its middle at `at`, leaning by `roll` and turned by `turn`, `k` times 60 by 80 units.
fn card(fx: &mut Fx, at: P3, (roll, turn): (f64, f64), k: f64, col: V3) {
    if k < 0.05 {
        return;
    }
    let sheet = |w: f64, h: f64, r: f64| {
        let step = dmath::PI / 6.0;
        let round = |(x, y, a): (f64, f64, f64)| (0..4).map(move |i| polar((x, y), a + step * f64::from(i), r));
        let q = 0.5 * dmath::PI;
        let all = [(w, h, 0.0), (-w, h, q), (-w, -h, 2.0 * q), (w, -h, 3.0 * q)];
        all.into_iter().flat_map(round).collect::<Vec<(f64, f64)>>()
    };
    let mut t = Tool::sized(Place::facing(at, roll).turned(turn), k);
    t.slab(&sheet(22.0, 32.0, 8.0), mix(col, BLACK, 0.3))
        .slab(
            &sheet(20.0, 31.0, 6.0)
                .iter()
                .map(|q| (q.0, q.1 + 1.5))
                .collect::<Vec<_>>(),
            col,
        )
        .flat()
        .slab(
            &[(-20.0, 4.0), (-3.0, 33.0), (9.0, 33.0), (-20.0, -17.0)],
            mix(col, WHITE, 0.6),
        )
        .flat();
    fx.tool(t);
}

/// The referee, a mole that hardly sees anything, in its hill at `at`: `out` of it, looking to the side `side` (1 right). Its arm
/// is `swung`: -1 far back, 0 straight up, 1 right in front of it; it `blows` into its whistle. Where its hand is, and its whistle.
fn mole(fx: &mut Fx, at: (f64, f64), side: f64, out: f64, swung: f64, blows: f64) -> (P3, P3) {
    let k = 1.22 * out.max(0.0);
    let way = if side > 0.0 { 0.17 } else { 0.83 } * dmath::PI;
    let mut c = Critter::new(up(at, 0.0), way, k);
    // its arm swings over its head to the front
    let turn = 0.5 * dmath::PI * (1.0 - swung);
    let (co, si) = (dmath::cos(turn), dmath::sin(turn));
    let hand = (40.0 * co, side * 22.0, 44.0 + 52.0 * si);
    c.limb((0.0, 0.0, 2.0), (-2.0, 0.0, 34.0), 24.0, 19.0, SHIRT)
        .limb((-3.0, 0.0, 42.0), (-2.0, 0.0, 45.0), 16.0, 15.0, WHITE)
        .bend(
            &[
                (-8.0, side * 18.0, 36.0),
                (0.4 * hand.0 - 6.0, side * 31.0, 0.5 * (hand.2 + 36.0)),
                hand,
            ],
            7.5,
            6.5,
            SHIRT,
        );
    // a digger's hand: broad and pink, with long claws
    for i in 0..4 {
        let a = turn + 0.52 * (f64::from(i) - 1.5);
        let tip = |far: f64| (hand.0 + far * dmath::cos(a), hand.1, hand.2 + far * dmath::sin(a));
        c.limb(tip(9.0), tip(22.0), 3.2, 1.4, CLAW).nearer(-1.0);
    }
    c.ball(hand, 12.5, PINK);
    // its head runs out into a long snout with a big pink nose; ears it has none
    c.from((-6.0, 0.0, 69.0), side * 0.2, -0.06 - 0.12 * blows)
        .limb((-3.0, 0.0, 1.0), (30.0, 0.0, -9.0), 25.0, 10.5, FUR)
        .limb((28.0, 0.0, -11.0), (41.0, 0.0, -10.0), 9.5, 6.5, MUZZLE)
        .nearer(2.0)
        .ball((48.0, 0.0, -6.0), 8.5, PINK)
        .patch((50.0, side * 2.0, -2.0), 2.4, mix(PINK, WHITE, 0.7))
        .nearer(6.0);
    // its thick glasses, with a pinprick of an eye in each
    c.limb((8.0, side * 21.0, 8.0), (-10.0, side * 24.0, 7.0), 2.0, 2.0, BLACK)
        .nearer(9.0);
    for y in [-10.5, 10.5] {
        let face = (1.0, 0.04 * y, 0.3);
        c.disc((19.0, y, 7.0), face, 11.0, BLACK)
            .nearer(4.0)
            .disc((21.0, y, 7.4), face, 8.6, LENS)
            .nearer(4.0)
            .patch((25.0, y, 6.0), 2.8, BLACK)
            .nearer(4.0);
    }
    // the whistle in its mouth, on a red cord round its neck
    c.limb((27.0, 0.0, -19.0), (41.0, 0.0, -24.0), 3.6, 3.6, STUD)
        .nearer(4.0)
        .disc((41.0, side * 2.0, -30.0), (0.1, side, 0.3), 9.0 + blows, STUD)
        .nearer(5.0)
        .patch((36.0, side * 5.0, -23.0), 2.2, BLACK)
        .nearer(8.0)
        .limb((41.0, side * 6.0, -38.0), (8.0, side * 13.0, -31.0), 1.8, 1.8, RED)
        .nearer(6.0);
    let (hand, whistle) = {
        let mut body = c.clone();
        let whistle = body.spot((52.0, 0.0, -27.0));
        (body.from((0.0, 0.0, 0.0), 0.0, 0.0).spot(hand), whistle)
    };
    // its hill: a dark hole behind it, and the earth it has thrown up before it
    let e = out.clamp(0.0, 1.0);
    let (light, dark) = (mix(EARTH, WHITE, 0.2), mix(EARTH, BLACK, 0.34));
    fx.floor().disc(at, 40.0 * e, EARTH.map(|v| 0.45 * v), 1.0);
    let hill = |fx: &mut Fx, on: P3, rim: &[(f64, f64)], clods: &[(f64, f64, f64, V3)]| {
        let mut t = Tool::sized(Place::facing(on, 0.0), (HEAP / 60.0 * e).max(0.02));
        t.slab(rim, EARTH);
        for &(x, y, r, col) in clods {
            t.dot((x, y), r, col).flat();
        }
        fx.tool(t);
    };
    hill(
        fx,
        (at.0, at.1 - 20.0, 6.0),
        &[
            (-44.0, -10.0),
            (-36.0, 8.0),
            (-20.0, 14.0),
            (2.0, 11.0),
            (22.0, 15.0),
            (37.0, 7.0),
            (44.0, -10.0),
        ],
        &[(-28.0, 3.0, 5.0, dark), (24.0, 4.0, 5.0, dark)],
    );
    c.draw(fx);
    hill(
        fx,
        (at.0, at.1 + 26.0, 6.0),
        &[
            (-60.0, -13.0),
            (-52.0, 1.0),
            (-43.0, 11.0),
            (-31.0, 9.0),
            (-21.0, 15.0),
            (-8.0, 10.0),
            (6.0, 14.0),
            (18.0, 9.0),
            (31.0, 13.0),
            (43.0, 9.0),
            (52.0, 0.0),
            (60.0, -13.0),
            (38.0, -21.0),
            (0.0, -24.0),
            (-38.0, -21.0),
        ],
        &[
            (-40.0, 1.0, 4.5, light),
            (-26.0, 4.0, 5.5, light),
            (-31.0, -11.0, 4.5, dark),
            (-12.0, -5.0, 4.5, dark),
            (-3.0, 4.0, 5.0, light),
            (8.0, -14.0, 5.0, dark),
            (17.0, 1.0, 4.0, light),
            (28.0, -13.0, 4.5, dark),
            (43.0, -9.0, 4.0, dark),
        ],
    );
    // the other hand lies on the edge of the hole
    let mut paw = Tool::sized(Place::facing((at.0 + 28.0 * side, at.1 + 32.0, 13.0), 0.0), e.max(0.02));
    for i in 0..4 {
        let x = side * (-9.0 + 6.4 * f64::from(i));
        paw.taper(&[(x, -4.0), (1.35 * x, -17.0)], 4.0, 2.0, CLAW);
    }
    paw.oval((0.0, 2.0), 15.0, 9.5, PINK);
    fx.tool(paw);
    (hand, whistle)
}

/// Half as wide as its hill is.
const HEAP: f64 = 48.0;

/// Where the hill of the mole is that comes up beside `who`, as `told`, and to which side it looks from there.
fn hill(s: &Scene, told: &Told, who: usize) -> ((f64, f64), f64) {
    let q = told.sq.first().copied().unwrap_or(Sq { c: 0, r: 0 });
    let (to, on) = (s.at(q), s.foot(who));
    let side = if to.0 > on.0 + 1.0 { -1.0 } else { 1.0 };
    // (right beside it, a little in front; or before it, but not right in its way)
    let at = along(on, to, if to.1 > on.1 + 1.0 { 1.15 } else { 0.96 });
    let aside = 46.0 * (1.0 - seg((to.0 - on.0).abs(), 0.0, 60.0));
    let x = (at.0 - side * aside).clamp(HEAP, s.geo.side() - HEAP);
    ((x, at.1 + 14.0), side)
}

/// The mole comes with a card of the colour `col`, `size` times the usual, whistles, and slaps it onto `who` at beat 0 of `b`.
fn books(fx: &mut Fx, s: &Scene, told: &Told, who: usize, b: f64, (col, size): (V3, f64), seed: u64) {
    let (at, side) = hill(s, told, who);
    let out = spring(seg(b, -1.05, -0.65)) * (1.0 - ei(seg(b, 0.95, 1.25)));
    if b > -1.05 && b < 1.3 {
        // it winds up, and lets fly
        let swung = if b < 0.0 {
            lerp(lerp(-0.2, -0.75, eo(seg(b, -0.55, -0.2))), 1.0, ei(seg(b, -0.16, 0.0)))
        } else {
            lerp(1.0, 1.35, eo(seg(b, 0.3, 0.8)))
        };
        let blows = there(b, -0.72, -0.2, 0.08);
        let (hand, whistle) = mole(fx, at, side, out, swung, blows);
        if blows > 0.0 {
            for (i, r) in [16.0, 28.0].into_iter().enumerate() {
                let from = behind(whistle, -30.0);
                let way = if side > 0.0 { 0.0 } else { dmath::PI };
                let u = (6.0 * b + 0.5 * i as f64).rem_euclid(1.0);
                fx.arc3(from, r + 10.0 * u, way - 0.6, way + 0.6, 5.0, WHITE, blows * (1.0 - u));
            }
        }
        if b < 0.0 {
            let k = size * spring(seg(b, -0.62, -0.3));
            let lean = side * lerp(-0.5, 0.9, 0.5 + 0.5 * swung);
            let grip = Place::facing(hand, lean).point((0.0, 34.0 * k));
            card(fx, behind(grip, -8.0), (lean, 0.0), k, col);
        }
    }
    let pops = (b + 1.05) * s.beat;
    fx.chips(up(at, 14.0), None, pops, 0.6, 9, 240.0, EARTH, seed);
    fx.dust(at, 60.0, seg(b, -1.05, -0.4), seed);
    fx.dust(at, 50.0, seg(b, 1.0, 1.6), seed + 1);
}

/// SLAP: everything bursts in the card's colour.
fn slap(fx: &mut Fx, s: &Scene, told: &Told, who: usize, b: f64, (col, size): (V3, f64), seed: u64) {
    let (at, side) = hill(s, told, who);
    if after(b, 0.0, 1.0).is_none() {
        return;
    }
    let (on, _) = s.side(who, at);
    let way = if side > 0.0 { 0.0 } else { dmath::PI };
    fx.blow(behind(on, -30.0), Some(way), col, 1.5 * size, b * s.beat, seed);
    fx.shock(s.foot(who), 130.0 * size, seg(b, 0.0, 0.55), col);
}

fn foul_play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let side = falls_to(s, p);
    let mut legs = Legs::of(s, p, b, side);
    let k = on_the_floor(b);
    if k > 0.0 {
        // on its back: both legs in the air, one of them held by the shin
        let f = s.foot(p.who);
        let kicks = 7.0 * wave(2.0 * b);
        let up = [
            Foot {
                at: (f.0 + side * 58.0, f.1 + 14.0, 118.0 + kicks),
                tip: 1.1,
                size: 1.05,
            },
            Foot {
                at: (f.0 + side * 96.0, f.1 + 14.0, 66.0 - kicks),
                tip: 0.7,
                size: 1.05,
            },
        ];
        for (i, up) in up.into_iter().enumerate() {
            let foot = &mut legs.feet[i];
            *foot = Foot {
                at: between(foot.at, up.at, k),
                tip: lerp(foot.tip, up.tip, k),
                size: lerp(foot.size, up.size, k),
            };
            legs.hips[i] = between(
                legs.hips[i],
                (side * (20.0 + 8.0 * i as f64), 0.0, 24.0 - 26.0 * i as f64),
                k,
            );
        }
    }
    legs.draw(fx, s, &ORANGE, true);
    legs.draw(fx, s, &ORANGE, false);
    for step in &p.steps {
        fx.dust(s.at(step.1), 52.0, seg(b, step.0.1, step.0.1 + 0.7), p.sn.into());
    }
    let mid = s.mid(p.who);
    fx.dust(s.foot(p.who), 90.0, seg(b, -1.97, -1.2), u64::from(p.sn));
    // it holds its poor shin
    let hurts = there(b, -1.8, 0.62, 0.15);
    if hurts > 0.0 {
        let on = behind(mid, -46.0);
        let hip = page(on, moved(mid, legs.hips[0]));
        let shin = along(hip, page(on, legs.feet[0].at), 0.5);
        let mut t = Tool::new(Place::facing(on, 0.0));
        for (x, y) in [(-9.0, -5.0), (9.0, 6.0)] {
            t.dot((shin.0 + x, shin.1 + y), 11.0 * hurts, WHITE);
        }
        t.rod(
            (shin.0 - 6.0, shin.1 + 2.0),
            (shin.0 + 6.0, shin.1 + 8.0),
            4.5 * hurts,
            WHITE,
        );
        fx.tool(t);
        for i in 0..2 {
            let u = (2.0 * b + 0.5 * f64::from(i)).rem_euclid(1.0);
            let at = Place::facing(on, 0.0).point((shin.0 + side * (8.0 + 16.0 * u), shin.1 + 20.0 + 26.0 * u));
            little_star(fx, at, 13.0 * bump(u), side * u, RED);
        }
    }
    // and cries, two fountains of it
    let cries = there(b, -1.85, 0.62, 0.2);
    if cries > 0.0 {
        let on = behind(mid, -36.0);
        let high = (headroom(s, mid) - mid.2 - 30.0).clamp(30.0, 88.0);
        for way in [-1.0, 1.0] {
            let from = (11.0 * way, 20.0);
            let sway = 5.0 * wave(2.0 * b + 0.25 * way);
            let at = |u: f64| {
                let (x, y) = (
                    from.0 + way * (66.0 + sway) * u,
                    from.1 + 4.0 * high * u * (1.0 - u) - 74.0 * u * u,
                );
                (x, y)
            };
            let long = cries * 0.98;
            let line = |a: f64, z: f64| (0..=9).map(|i| at(lerp(a, z, f64::from(i) / 9.0))).collect::<Vec<_>>();
            let mut t = Tool::new(Place::facing(on, 0.0));
            t.taper(&line(0.0, long), 5.0, 11.0, TEARS);
            t.taper(&line(0.03, 0.9 * long), 1.6, 4.5, [226.0, 246.0, 255.0]).flat();
            for i in 0..4 {
                let u = (1.5 * b + 0.25 * f64::from(i)).rem_euclid(1.0) * long;
                let (x, y) = at(u);
                t.dot(
                    (x + 4.0 * way * wave(3.0 * u), y + 6.0),
                    7.5 * (0.5 + 0.5 * u),
                    [180.0, 228.0, 255.0],
                );
            }
            fx.tool(t);
            let puddle = (mid.0 + way * 80.0, mid.1 + 14.0);
            let r = 30.0 * seg(b, -1.6, -0.6) * (1.0 - seg(b, 1.0, 1.8));
            fx.floor().disc(puddle, r, [40.0, 120.0, 220.0], 0.75);
            fx.floor().ring(
                puddle,
                r * (0.4 + 0.5 * (2.0 * b).rem_euclid(1.0)),
                4.0,
                [200.0, 238.0, 255.0],
                0.8,
            );
        }
    }
    // meanwhile, at the other end of the stage
    if let Some(t) = p.told("card")
        && let Some(&foe) = t.who.first()
    {
        books(fx, s, t, foe, b - t.b, (YELLOW, 1.35), u64::from(p.sn));
        slap(fx, s, t, foe, b - t.b, (YELLOW, 1.0), u64::from(p.sn));
    }
}

/// How big the yellow card is that hangs on a ball.
const HANGS: f64 = 0.52;

/// The yellow card sticks on its ball, a little crooked, until it falls off, or the mole is back with the red one.
fn yellow_card(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let seed = u64::from(it.id) + 40;
    let red = it.did.iter().find(|t| t.name == "red");
    let (_, side) = hill(s, &it.came, on);
    // as big as it was slapped on, and then as big as it hangs there
    let k = lerp(1.35, HANGS, spring(seg(b, 0.12, 0.6)));
    let beat = 0.05 * bump(((b + 0.02).rem_euclid(1.0) / 0.3).min(1.0));
    let rest = (-21.0 * side, 15.0);
    let off = b - it.goes;
    if off < 0.0 {
        let lean = side * (0.22 + 0.07 * wave(0.5 * b));
        let at = Place::facing(behind(s.mid(on), -42.0), 0.0).point(rest);
        card(fx, at, (lean, 0.0), k * (1.0 + beat), YELLOW);
    } else if off < 1.3 {
        // down to the floor like a leaf, or knocked right off
        let from = Place::facing(behind(s.mid_at(on, s.t - off * s.beat), -42.0), 0.0).point(rest);
        let u = off / 1.3;
        let (at, lean, turn) = if red.is_some() {
            let fall = (from.0 + side * 150.0 * u, from.1 + 40.0 * u, 8.0);
            (Throw::new(from, fall, 90.0).at(u), side * 9.0 * u, 7.0 * u)
        } else {
            let down = (from.0 - side * 34.0, from.1 + 26.0, 5.0);
            let x = 24.0 * wave(1.5 * u) * (1.0 - u);
            (
                moved(between(from, down, ei(u) * 0.4 + 0.6 * u), (x, 0.0, 0.0)),
                side * 0.22 + 0.6 * wave(1.5 * u),
                1.1 * u,
            )
        };
        card(fx, at, (lean, turn), HANGS * (1.0 - seg(u, 0.8, 1.0)), YELLOW);
    }
    if let Some(red) = red {
        let b = b - red.b;
        books(fx, s, red, on, b, (RED, 2.1), seed);
        slap(fx, s, red, on, b, (RED, 1.3), seed);
        // the red one covers it all for a moment, and tips over
        if (0.0..0.9).contains(&b) {
            let (_, side) = hill(s, red, on);
            let u = ei(seg(b, 0.35, 0.9));
            let mid = behind(s.mid(on), -46.0);
            let at = (mid.0 + side * 70.0 * u, mid.1, mid.2 + 10.0 - 30.0 * u);
            card(
                fx,
                at,
                (side * (0.1 + 1.5 * u), 0.0),
                lerp(2.1, 1.7, spring(seg(b, 0.0, 0.3))) * (1.0 - seg(b, 0.7, 0.9)),
                RED,
            );
        }
    }
}

// ---- DRUM HEAD

/// When the boot chips somebody up, when its skin meets the ball, when that begins to slide down the glass, when it drops off,
/// and when it is down again.
const CHIPS: f64 = -1.0;
const BONKS: f64 = -0.3;
const SLIDES: f64 = 0.36;
const LETS_GO: f64 = 0.9;
const DOWN: f64 = 1.25;

/// Where the middle of its ball is as it heads.
fn head_at(s: &Scene, p: &Played) -> P3 {
    up(s.at(p.at), MID + TALL + 34.0)
}

/// Where the one who drops off the glass lands first: on somebody's head, or on its square. And the one below it.
fn lands_on(s: &Scene, drop: &Told) -> (P3, Option<usize>) {
    let own = drop.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    match drop.who.get(1).copied().zip(drop.sq.get(1)) {
        Some((v, &q)) => (up(s.at(q), 3.0 * MID - 12.0), Some(v)),
        None => (up(own, MID), None),
    }
}

fn headed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let foe = p.told("chip").and_then(|t| t.who.first().copied());
    if who == p.who {
        // down on its knees, and up
        let by = 34.0 * hop(b, -0.52, 0.12) - 34.0 * there(b, -0.95, -0.42, 0.22);
        let nods = -12.0 * there(b, -0.8, -0.3, 0.2) + 16.0 * hop(b, -0.34, 0.2);
        return Body {
            by: (0.0, 0.0, by),
            roll: nods,
            ..Body::SAME
        };
    }
    if foe == Some(who) {
        let (home, base) = (p.told("chip").and_then(|t| t.sq.first()).map(|&q| s.at(q)), s.mid(who));
        let Some(home) = home else { return Body::SAME };
        if (CHIPS..BONKS).contains(&b) {
            // out of the picture, and down onto its head
            let to = moved(head_at(s, p), (0.0, 6.0, 74.0));
            let u = seg(b, CHIPS, BONKS);
            let at = Throw::new(up(home, MID), to, 640.0).at(u);
            return Body {
                by: (at.0 - base.0, at.1 - base.1, at.2 - base.2),
                roll: 900.0 * u,
                ring: 1.0 - seg(u, 0.0, 0.3),
                ..Body::SAME
            };
        }
        if (BONKS..DOWN).contains(&b) && (b < 0.0 || p.told("drop").is_some()) {
            return Body {
                ring: 0.0,
                ..Body::HIDDEN
            };
        }
        let Some(drop) = p.told("drop") else { return Body::SAME };
        if b < DOWN {
            return Body::SAME;
        }
        // off the other one's head, and there it is again
        let (first, _) = lands_on(s, drop);
        let own = up(drop.sq.first().map_or((0.0, 0.0), |&q| s.at(q)), MID);
        let u = seg(b, DOWN, DOWN + 0.4);
        let at = Throw::new(first, own, 34.0).at(u);
        let flat = 1.0 - spring(seg(b, DOWN, DOWN + 0.6));
        return Body {
            by: (at.0 - own.0, at.1 - own.1, at.2 - own.2),
            squash: (1.0 + 0.45 * flat, 1.0 - 0.5 * flat),
            roll: 9.0 * wave(1.5 * b) * there(b, DOWN + 0.2, DOWN + 1.2, 0.2),
            ..Body::SAME
        };
    }
    if let Some(drop) = p.told("drop")
        && drop.who.get(1) == Some(&who)
    {
        let flat = hop(b, DOWN - 0.03, DOWN + 0.5);
        return Body {
            squash: (1.0 + 0.4 * flat, 1.0 - 0.42 * flat),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// The white skin of a drum on its head, with a hoop round it, `k` of it; it shakes when something hits it.
fn skin(fx: &mut Fx, at: P3, k: f64, hit: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, 0.06 * wave(6.0 * hit) * (1.0 - hit)), k);
    let dent = 9.0 * (1.0 - hit) * wave(3.0 * hit + 0.25);
    t.oval((0.0, -10.0), 54.0, 31.0, [150.0, 52.0, 34.0])
        .oval((0.0, 0.0), 54.0, 33.0, ORANGE.0)
        .oval((0.0, 1.0), 45.0, 26.0, WHITE)
        .oval((0.0, 1.0 - 0.4 * dent), 30.0, 16.0, [226.0, 226.0, 238.0])
        .flat()
        .oval((0.0, 1.0 - dent), 15.0, 8.0, WHITE)
        .flat();
    for i in 0..6 {
        let (x, y) = (dmath::TAU * (f64::from(i) + 0.5) / 6.0, 5.0);
        t.dot((50.0 * dmath::cos(x), 29.0 * dmath::sin(x) - 4.0), y, STUD);
    }
    fx.tool(t);
}

fn drum_head(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(chip) = p.told("chip") else { return };
    let (Some(&foe), Some(&q)) = (chip.who.first(), chip.sq.first()) else {
        return;
    };
    let (home, from, seed) = (s.at(q), s.foot(p.who), u64::from(p.sn));
    let side = if home.0 < from.0 - 1.0 { -1.0 } else { 1.0 };
    let aim = angle(from, home);
    let mut legs = Legs::of(s, p, b, side);
    // the boot goes under the enemy, and up
    let i = if side > 0.0 { 1 } else { 0 };
    let rest = legs.feet[i];
    let poses = [
        rest,
        Foot {
            at: up(polar(from, aim, -58.0), 42.0),
            tip: -0.7,
            size: 1.35,
        },
        Foot {
            at: up(polar(from, aim, dist(from, home) - 34.0), 12.0),
            tip: 0.2,
            size: 1.5,
        },
        Foot {
            at: up(polar(from, aim, 70.0), 128.0),
            tip: 1.15,
            size: 1.4,
        },
    ];
    let go = |i: usize, j: usize, u: f64| Foot {
        at: between(poses[i].at, poses[j].at, u),
        tip: lerp(poses[i].tip, poses[j].tip, u),
        size: lerp(poses[i].size, poses[j].size, u),
    };
    legs.feet[i] = if b < CHIPS - 0.14 {
        go(0, 1, eo(seg(b, CHIPS - 0.6, CHIPS - 0.2)))
    } else if b < CHIPS {
        go(1, 2, ei(seg(b, CHIPS - 0.14, CHIPS)))
    } else if b < CHIPS + 0.3 {
        go(2, 3, eo(seg(b, CHIPS, CHIPS + 0.14)))
    } else {
        go(3, 0, eo(seg(b, CHIPS + 0.3, CHIPS + 0.55)))
    };
    legs.draw(fx, s, &ORANGE, true);
    legs.draw(fx, s, &ORANGE, false);
    for step in &p.steps {
        fx.dust(s.at(step.1), 52.0, seg(b, step.0.1, step.0.1 + 0.7), seed);
    }
    if after(b, CHIPS, 0.8).is_some() {
        let age = (b - CHIPS) * s.beat;
        fx.blow(up(home, 26.0), Some(-0.5 * dmath::PI), ORANGE.0, 1.0, age, seed);
        cloud(fx, up(home, 10.0), 62.0, 6, WHITE, seg(b, CHIPS, CHIPS + 0.7), p.sn);
    }
    if (CHIPS..CHIPS + 0.5).contains(&b) {
        let tail: Vec<P3> = (0..=8)
            .map(|i| s.mid_at(foe, (s.t - 0.022 * f64::from(8 - i)).max(p.one + CHIPS * s.beat)))
            .collect();
        fx.trail(&tail, 70.0, WHITE, 0.85);
    }
    // its skin, and bonk
    let head = s.mid(p.who);
    let k = spring(seg(b, -0.85, -0.5)) * (1.0 - ei(seg(b, 0.75, 1.0)));
    skin(fx, (head.0, head.1 + 26.0, head.2 + 44.0), k, seg(b, BONKS, 0.6));
    let meets = moved(head_at(s, p), (0.0, 20.0, 40.0));
    if after(b, BONKS, 0.9).is_some() {
        let age = (b - BONKS) * s.beat;
        fx.star(meets, 92.0, GOLD, age, seed + 1);
        fx.flash(meets, WHITE, 2.0, 180.0, age);
        for i in 0..2 {
            let u = seg(b, BONKS + 0.1 * f64::from(i), BONKS + 0.5 + 0.1 * f64::from(i));
            fx.ring3(meets, 30.0 + 120.0 * eo(u), 9.0 * (1.0 - u), WHITE, 1.0 - u);
        }
        fx.chips(meets, None, age, 0.6, 9, 330.0, GOLD, seed + 1);
    }
    // it comes at us: splat, on the inside of the glass, slides down it, and drops off
    let drop = p.told("drop");
    let gone = if drop.is_some() { DOWN } else { 0.12 };
    if (BONKS..gone).contains(&b) {
        let slid = seg(b, SLIDES, LETS_GO + 0.1);
        let jerks = slid - 0.055 * wave(3.0 * slid);
        let lands = drop.map_or(up(home, MID), |t| lands_on(s, t).0);
        let hits = 1.0 - spring(seg(b, 0.0, 0.32));
        let off = seg(b, LETS_GO, DOWN);
        fx.viewer(Viewer {
            to: (0.5 + 0.012 * wave(2.0 * slid), lerp(0.43, 0.70, jerks)),
            r: 0.29,
            roll: 18.0 * slid + 240.0 * off * f64::from(u8::from(b > LETS_GO)),
            flat: if b < 0.0 {
                0.0
            } else {
                lerp(1.0, 0.8, slid) * (1.0 - seg(b, LETS_GO - 0.05, LETS_GO + 0.05))
            },
            squash: if b < 0.0 {
                (0.9, 1.1)
            } else {
                (
                    1.0 + 0.24 * hits - 0.05 * slid,
                    1.0 - 0.2 * hits + 0.12 * slid * (1.0 - off),
                )
            },
            ..Viewer::new(
                foe,
                if b < 0.0 { meets } else { lands },
                if b < 0.0 { seg(b, BONKS, 0.0) } else { 1.0 - off },
            )
        });
    }
    if b >= 0.0 {
        fx.crack(Crack {
            at: (0.5, 0.43),
            r: 0.56,
            u: seg(b, 0.0, 0.1),
            a: 1.0 - seg(b, 1.1, 1.6),
            seed: p.sn,
        });
    }
    if let Some(drop) = drop {
        let (at, under) = lands_on(s, drop);
        let foot = (at.0, at.1);
        if after(b, DOWN, 1.0).is_some() {
            let age = (b - DOWN) * s.beat;
            fx.blow(
                (at.0, at.1 + 20.0, at.2 - 24.0),
                None,
                GOLD,
                if under.is_some() { 1.5 } else { 1.0 },
                age,
                seed + 2,
            );
            fx.shock(foot, 130.0, seg(b, DOWN, DOWN + 0.6), WHITE);
        }
        for v in std::iter::once(foe).chain(under) {
            dizzy(fx, s.top(v), 1.2 * b, there(b, DOWN + 0.3, DOWN + 1.5, 0.2), GOLD);
        }
    }
}

// ---- SUDDEN DEATH

const GRASS: [V3; 2] = [[72.0, 158.0, 58.0], [44.0, 122.0, 48.0]];
/// When the ball is in the net, when that lets go of everybody, and when they are down.
const IN: f64 = 0.25;
const DROPS: f64 = 0.95;
const FELL: f64 = 1.3;

/// The pitch: where the goal is, where the spot, who is the ball, and who keeps goal.
struct Pitch {
    /// The floor point in the middle between the posts.
    goal: (f64, f64),
    /// How far each post is from there.
    wide: f64,
    /// How high the bar is.
    high: f64,
    spot: (f64, f64),
    ball: usize,
    keeper: Option<usize>,
}

impl Pitch {
    fn of(s: &Scene, p: &Played) -> Option<Pitch> {
        let told = p.told("pitch")?;
        let (goal, spot) = (s.at(*told.sq.first()?), s.at(*told.sq.get(1)?));
        let wide = (0.5 * s.geo.side() - 14.0).min(152.0);
        let x = goal.0.clamp(wide + 12.0, (s.geo.side() - wide - 12.0).max(wide + 12.0));
        let line = goal.1 + 46.0;
        Some(Pitch {
            goal: (x, line),
            wide,
            high: headroom(s, (x, line, 0.0)).clamp(110.0, 150.0) - 8.0,
            spot,
            ball: *told.who.first()?,
            keeper: told.who.get(1).copied(),
        })
    }

    /// Where the middle of who hangs in the net is: the ball, or the keeper.
    fn hangs(&self, who: usize) -> P3 {
        let side = match self.keeper {
            None => 0.0,
            Some(v) if v == who => 0.42,
            Some(_) => -0.42,
        };
        (self.goal.0 + side * self.wide, self.goal.1 - 52.0, 0.56 * self.high)
    }

    /// The net at `u` (-1 left to 1 right) and `v` (0 at the bar to 1 at the floor behind it), blown out as far as `out`.
    fn net(&self, u: f64, v: f64, up: f64, out: f64) -> P3 {
        let (y, h) = if v < 0.3 {
            (-34.0 * v / 0.3, lerp(1.0, 0.84, v / 0.3))
        } else {
            (lerp(-34.0, -46.0, (v - 0.3) / 0.7), 0.84 * (1.0 - (v - 0.3) / 0.7))
        };
        let mut far = 0.0;
        for x in if self.keeper.is_some() {
            vec![-0.42, 0.42]
        } else {
            vec![0.0]
        } {
            let d = (u - x) / 0.36;
            far += dmath::exp(-d * d) * bump(v.clamp(0.0, 1.0));
        }
        let far = far * out;
        (
            self.goal.0 + self.wide * u,
            self.goal.1 + y - 40.0 * far,
            up * (self.high * h + 34.0 * far),
        )
    }
}

/// How far the roll of grass has come: over the floor, `(from, to)`: all between these two lies there.
fn rolled(s: &Scene, b: f64) -> (f64, f64) {
    let front = s.geo.front();
    let out = front + 30.0 - (front + 60.0) * seg(b, -4.0, -2.95);
    let back = -30.0 + (front + 60.0) * eo(seg(b, 1.15, 1.85));
    (out.max(back), front + 30.0)
}

fn on_the_pitch(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(pitch) = Pitch::of(s, p) else {
        return Body::SAME;
    };
    let foot = s.foot(who);
    // (everybody hops over the roll as it comes by, and as it goes)
    let front = s.geo.front();
    let comes = -4.0 + 1.05 * (front + 30.0 - foot.1) / (front + 60.0);
    let mut all = Body::up(34.0 * hop(b, comes - 0.13, comes + 0.17));
    if who == p.who {
        let lean = 14.0 * there(b, -1.0, 0.02, 0.4) - 20.0 * hop(b, -0.1, 0.7);
        let side = if pitch.spot.0 < foot.0 { 1.0 } else { -1.0 };
        return all.and(Body {
            roll: side * lean,
            ..Body::SAME
        });
    }
    let is_ball = who == pitch.ball;
    if !is_ball && pitch.keeper != Some(who) {
        return all;
    }
    let plop = hop(b, -2.02, -1.7);
    all.squash = (1.0 + 0.3 * plop, 1.0 - 0.3 * plop);
    let base = s.mid(who);
    let hangs = pitch.hangs(who);
    let starts = if is_ball { 0.0 } else { IN };
    if b < starts {
        // it trembles, the one more than the other
        let much = if is_ball { 1.6 } else { 3.4 };
        all.by.0 += much * wave(7.0 * b) * there(b, -1.7, starts + 0.05, 0.3);
        if !is_ball {
            all.by.1 += (pitch.goal.1 - 10.0 - base.1) * eo(seg(b, -2.0, -1.6));
            all.by.0 += (pitch.goal.0 - base.0) * eo(seg(b, -2.0, -1.6));
        }
        return all;
    }
    if b < DROPS {
        let from = if is_ball {
            up(pitch.spot, MID)
        } else {
            (pitch.goal.0, pitch.goal.1 - 10.0, MID)
        };
        let u = eo(seg(b, starts, if is_ball { IN } else { IN + 0.12 }));
        let swings = 9.0 * wave(1.1 * (b - IN)) * (1.0 - 0.5 * seg(b, IN, DROPS)) * seg(b, IN, IN + 0.1);
        let sinks = 16.0 * spring(seg(b, IN + 0.05, DROPS)) - 22.0 * hop(b, IN, IN + 0.3);
        let at = moved(
            between(from, hangs, u),
            (swings, -18.0 * hop(b, IN, IN + 0.35), -sinks * seg(b, IN, IN + 0.1)),
        );
        let flat = 0.3 * hop(b, IN - 0.04, IN + 0.25);
        return Body {
            by: (at.0 - base.0, at.1 - base.1, at.2 - base.2),
            roll: if is_ball && b < IN { -700.0 * u } else { 1.6 * swings },
            squash: (1.0 + flat, 1.0 - flat),
            ring: 0.0,
            ..Body::SAME
        };
    }
    // the net lets go
    let was = s.mid_at(who, p.one + DROPS * s.beat);
    let u = seg(b, DROPS, FELL);
    let flat = hop(b, FELL - 0.03, FELL + 0.35);
    Body {
        by: (
            (hangs.0 - was.0) * (1.0 - u),
            (hangs.1 - was.1) * (1.0 - u),
            (hangs.2 - 16.0 - was.2) * (1.0 - u * u) + 14.0 * hop(b, FELL + 0.1, FELL + 0.4),
        ),
        ring: u,
        squash: (1.0 + 0.36 * flat, 1.0 - 0.36 * flat),
        ..Body::SAME
    }
}

/// Green grass in stripes, rolled out over the whole stage, with the lines of a pitch.
fn grass(fx: &mut Fx, s: &Scene, pitch: &Pitch, b: f64) {
    let (from, to) = rolled(s, b);
    let rows = 0..(s.geo.depth() / Geo::SQ).round() as i32;
    let runs = |r: i32| {
        // the squares of a row that hang together
        let mut runs: Vec<(i32, i32)> = Vec::new();
        for c in (0..(s.geo.side() / Geo::SQ).round() as i32).filter(|&c| s.geo.on(c, r)) {
            match runs.last_mut() {
                Some(run) if run.1 == c => run.1 = c + 1,
                _ => runs.push((c, c + 1)),
            }
        }
        runs
    };
    for r in rows.clone() {
        for (a, z) in runs(r) {
            let (x0, y, ..) = s.geo.sq_rect(f64::from(a), f64::from(r), 0.0);
            let x1 = x0 + Geo::SQ * f64::from(z - a);
            for half in 0..2 {
                let (y0, y1) = (y + 50.0 * f64::from(half), y + 50.0 * f64::from(half + 1));
                let y0 = y0.max(from);
                if y0 < y1.min(to) {
                    let col = GRASS[usize::from(half == 1)];
                    fx.floor().poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col, 0.96);
                }
            }
        }
    }
    // the lines: the box before the goal, and the spot
    let far = pitch.spot.1.min(pitch.goal.1 + 118.0);
    let (l, r) = (pitch.goal.0 - pitch.wide - 26.0, pitch.goal.0 + pitch.wide + 26.0);
    let line = |fx: &mut Fx, p: (f64, f64), q: (f64, f64)| {
        if p.1.min(q.1) > from {
            fx.floor().line(p, q, 7.0, WHITE, 0.95);
        }
    };
    line(
        fx,
        (l.max(4.0), pitch.goal.1),
        (r.min(s.geo.side() - 4.0), pitch.goal.1),
    );
    line(fx, (l.max(4.0), pitch.goal.1), (l.max(4.0), far));
    line(
        fx,
        (r.min(s.geo.side() - 4.0), pitch.goal.1),
        (r.min(s.geo.side() - 4.0), far),
    );
    if pitch.spot.1 > far {
        line(fx, (l.max(4.0), far), (r.min(s.geo.side() - 4.0), far));
    }
    if pitch.spot.1 > from {
        fx.floor().disc(pitch.spot, 60.0, GRASS[0], 0.9);
        fx.floor().ring(pitch.spot, 56.0, 7.0, WHITE, 0.95);
        fx.floor().disc(pitch.spot, 15.0, WHITE, 1.0);
    }
    // and the roll, that gets thinner on its way
    let y = from;
    if (-10.0..s.geo.front() + 20.0).contains(&y) && (b < -2.9 || b > 1.1) {
        let left = if b < 0.0 {
            (y + 30.0) / (s.geo.front() + 60.0)
        } else {
            1.0 - (y + 30.0) / (s.geo.front() + 60.0)
        };
        let r = 17.0 + 17.0 * if b < 0.0 { left } else { 1.0 - left };
        let row = ((y / Geo::SQ).floor() as i32).clamp(rows.start, rows.end - 1);
        for (a, z) in runs(row) {
            let (x0, ..) = s.geo.sq_rect(f64::from(a), f64::from(row), 0.0);
            let x1 = x0 + Geo::SQ * f64::from(z - a);
            let mid = 0.5 * (x0 + x1);
            let w = mid - x0;
            let mut t = Tool::new(Place::facing((mid, y, r), 0.0));
            t.rod((-w, 0.0), (w, 0.0), r, GRASS[1]);
            for i in 0..3 {
                let u = (f64::from(i) / 3.0 - 0.8 * b).rem_euclid(1.0);
                let h = r * dmath::cos(dmath::PI * u);
                t.rod((-w, h * 0.86), (w, h * 0.86), 3.0, GRASS[0]).flat();
            }
            for side in [-1.0, 1.0] {
                t.dot((side * w, 0.0), r, [122.0, 84.0, 56.0])
                    .dot((side * w, 0.0), 0.55 * r, GRASS[0]);
            }
            fx.tool(t);
        }
    }
}

/// The white goal, `k` of it up, its net blown out by `out`.
fn goal(fx: &mut Fx, pitch: &Pitch, k: f64, out: f64) {
    if k < 0.03 {
        return;
    }
    let thread = |fx: &mut Fx, pts: Vec<P3>, w: f64| {
        fx.band(
            Band {
                pts: pts.into_iter().map(|p| (p, w)).collect(),
                col: [214.0, 224.0, 244.0],
                core: 0.6,
                ink: false,
                a: 0.72,
            },
            2,
        );
    };
    for i in 0..=12 {
        let u = -1.0 + f64::from(i) / 6.0;
        thread(
            fx,
            (0..=8).map(|j| pitch.net(u, f64::from(j) / 8.0, k, out)).collect(),
            1.5,
        );
    }
    for v in [0.15, 0.3, 0.44, 0.58, 0.72, 0.86, 1.0] {
        thread(
            fx,
            (0..=14)
                .map(|i| pitch.net(-1.0 + f64::from(i) / 7.0, v, k, out))
                .collect(),
            1.5,
        );
    }
    let on = (pitch.goal.0, pitch.goal.1, 0.0);
    let high = pitch.high * k;
    let mut back = Tool::new(Place::facing(behind(on, 60.0), 0.0));
    for side in [-1.0, 1.0] {
        let x = pitch.goal.0 + side * pitch.wide;
        let p = |y: f64, h: f64| page(on, (x, pitch.goal.1 + y, h));
        back.taper(
            &[p(0.0, high), p(-34.0, 0.84 * high), p(-46.0, 0.0)],
            4.0,
            4.0,
            [170.0, 176.0, 200.0],
        );
    }
    fx.tool(back);
    let mut t = Tool::new(Place::facing(on, 0.0));
    let p = |x: f64, h: f64| page(on, (pitch.goal.0 + x * pitch.wide, pitch.goal.1, h));
    t.taper(
        &[p(-1.0, 0.0), p(-1.0, high), p(1.0, high), p(1.0, 0.0)],
        9.0,
        9.0,
        WHITE,
    );
    fx.tool(t);
}

/// The keeper's cap and huge white gloves, on somebody's ball.
fn keeper(fx: &mut Fx, s: &Scene, who: usize, k: f64, b: f64) {
    if k < 0.05 {
        return;
    }
    let mid = s.mid(who);
    let shakes = 5.0 * wave(7.0 * b + 0.3);
    for side in [-1.0, 1.0] {
        let at = Place::facing(behind(mid, -44.0), 0.0).point((side * 60.0 + 0.6 * shakes, 6.0 + side * shakes));
        let mut t = Tool::sized(Place::facing(at, side * 0.22), 1.25 * k);
        for (x, y) in [(-13.0, 22.0), (-4.0, 27.0), (6.0, 26.0), (15.0, 20.0)] {
            t.rod((0.6 * x, 4.0), (x, y), 6.2, WHITE);
        }
        t.rod((-side * 8.0, -2.0), (-side * 24.0, 8.0), 6.5, WHITE)
            .oval((0.0, 0.0), 17.0, 17.0, WHITE)
            .slab(&[(-13.0, -13.0), (13.0, -13.0), (15.0, -25.0), (-15.0, -25.0)], RED)
            .oval((0.0, 1.0), 9.0, 8.0, [214.0, 218.0, 234.0])
            .flat();
        fx.tool(t);
    }
}

/// The keeper's flat cap, at `at`.
fn cap(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    const TWEED: V3 = [58.0, 92.0, 170.0];
    let mut t = Tool::sized(Place::facing(at, roll), k);
    t.slab(
        &[
            (-30.0, 0.0),
            (-34.0, 10.0),
            (-22.0, 23.0),
            (4.0, 27.0),
            (26.0, 18.0),
            (32.0, 2.0),
        ],
        TWEED,
    )
    .slab(
        &[(-31.0, 5.0), (31.0, 5.0), (31.0, -5.0), (-30.0, -5.0)],
        mix(TWEED, BLACK, 0.45),
    )
    .slab(
        &[(2.0, 0.0), (33.0, 1.0), (50.0, -8.0), (45.0, -13.0), (6.0, -8.0)],
        mix(TWEED, BLACK, 0.25),
    )
    .dot((-2.0, 26.0), 5.5, GOLD);
    fx.tool(t);
}

/// What holds somebody in the net: threads round its ball that hang from the bar.
fn pouch(fx: &mut Fx, s: &Scene, who: usize, pitch: &Pitch, k: f64) {
    if k < 0.05 {
        return;
    }
    let (mid, on) = (s.mid(who), behind(s.mid(who), -44.0));
    let bar = page(mid, (mid.0 * 0.6 + 0.4 * pitch.goal.0, pitch.goal.1, pitch.high));
    let knot = (0.35 * bar.0, 62.0);
    let mut t = Tool::new(Place::facing(on, 0.0));
    let white = [236.0, 240.0, 250.0];
    for x in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        let line: Vec<(f64, f64)> = (0..=8)
            .map(|i| {
                let u = f64::from(i) / 8.0;
                let a = lerp(0.42, -0.5, u) * dmath::PI;
                along(
                    knot,
                    (46.0 * x * dmath::cos(a), 47.0 * dmath::sin(a)),
                    seg(u, 0.0, 0.16) * k,
                )
            })
            .collect();
        t.taper(&line, 1.7, 1.7, white).flat();
    }
    for h in [0.52, 0.08, -0.4] {
        let w = 46.0 * (1.0_f64 - h * h).sqrt();
        let line: Vec<(f64, f64)> = (0..=8)
            .map(|i| {
                let u = -1.0 + f64::from(i) / 4.0;
                (w * u * k, 46.0 * h - 9.0 * (1.0 - u * u))
            })
            .collect();
        t.taper(&line, 1.7, 1.7, white).flat();
    }
    t.rod(knot, bar, 3.0, white).dot(knot, 6.0, white);
    fx.tool(t);
}

/// The golden boot on a page as [`boot`] is, but as big as a stage: a round toe with a cap, laces with a bow, a white sole with
/// its studs. (So big a thing would be bleached by the light: all of it has its own light and shade.)
fn golden(t: &mut Tool, at: (f64, f64), tip: f64, k: f64) {
    const GOLD_OF: [V3; 5] = [
        [120.0, 62.0, 6.0],
        [196.0, 116.0, 8.0],
        [246.0, 172.0, 14.0],
        [255.0, 214.0, 70.0],
        [255.0, 246.0, 178.0],
    ];
    const SOLE: [V3; 2] = [[246.0, 244.0, 250.0], [176.0, 172.0, 200.0]];
    let (co, si) = (dmath::cos(tip), dmath::sin(tip));
    let p = |(x, y): (f64, f64)| {
        let (x, y) = (k * (x * co - y * si), k * (x * si + y * co));
        (at.0 - x, at.1 + y)
    };
    let mut piece = |pts: &[(f64, f64)], col: V3| {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&q| p(q)).collect();
        t.slab(&pts, col).flat();
    };
    // the studs, their far side in the shade
    for x in [-23.5, -13.0, 5.0, 14.5, 24.0] {
        piece(
            &[(x - 3.6, 0.0), (x + 3.6, 0.0), (x + 2.2, -9.0), (x - 2.2, -9.0)],
            STUD,
        );
        piece(
            &[(x - 3.6, 0.0), (x - 0.6, 0.0), (x - 0.4, -9.0), (x - 2.2, -9.0)],
            SOLE[1],
        );
        piece(
            &[(x - 2.3, -7.2), (x + 2.3, -7.2), (x + 2.0, -9.6), (x - 2.0, -9.6)],
            HOOP,
        );
    }
    // the leather: all of it, its foot and its heel in the shade, and the light on its toe
    let upper = [
        (-28.0, 38.0),
        (-21.0, 35.0),
        (-13.0, 34.5),
        (-6.0, 38.0),
        (0.0, 42.0),
        (1.5, 35.0),
        (5.0, 28.5),
        (11.0, 24.5),
        (18.0, 21.5),
        (24.0, 18.0),
        (28.5, 13.5),
        (31.0, 8.5),
        (31.0, 3.0),
        (-28.0, 3.0),
        (-30.5, 10.0),
        (-30.0, 22.0),
    ];
    piece(&upper, GOLD_OF[2]);
    piece(
        &[
            (-30.4, 14.0),
            (-14.0, 9.5),
            (4.0, 8.0),
            (20.0, 9.0),
            (30.6, 9.8),
            (31.0, 3.0),
            (-28.0, 3.0),
            (-30.5, 10.0),
        ],
        GOLD_OF[1],
    );
    piece(
        &[
            (-30.0, 24.0),
            (-23.0, 23.0),
            (-18.0, 14.0),
            (-17.0, 3.0),
            (-28.0, 3.0),
            (-30.5, 10.0),
        ],
        GOLD_OF[1],
    );
    piece(
        &[
            (13.0, 22.0),
            (18.0, 20.0),
            (23.5, 16.8),
            (27.0, 13.0),
            (23.0, 13.6),
            (17.0, 16.8),
            (12.0, 19.0),
        ],
        GOLD_OF[4],
    );
    // two bright bands down its side
    piece(&[(-15.0, 31.0), (-10.0, 31.0), (-1.0, 9.0), (-7.5, 9.5)], GOLD_OF[4]);
    piece(&[(-5.5, 29.0), (-1.5, 27.5), (6.0, 9.0), (1.0, 9.0)], GOLD_OF[4]);
    // the sole
    piece(
        &[
            (-29.0, 4.0),
            (-2.0, 4.6),
            (31.4, 4.6),
            (33.0, 2.5),
            (30.0, -1.4),
            (7.0, -1.4),
            (-2.0, 0.8),
            (-10.0, -1.4),
            (-28.0, -1.4),
            (-30.5, 1.0),
        ],
        SOLE[0],
    );
    piece(
        &[
            (-30.0, 1.0),
            (-2.0, 1.8),
            (32.0, 1.2),
            (30.0, -1.4),
            (7.0, -1.4),
            (-2.0, 0.8),
            (-10.0, -1.4),
            (-28.0, -1.4),
        ],
        SOLE[1],
    );
    let mut line = |pts: &[(f64, f64)], r: f64, col: V3| {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&q| p(q)).collect();
        t.taper(&pts, r * k, r * k, col).flat();
    };
    // the seam of the cap on its toe, and the one round its heel
    line(
        &[(17.5, 21.0), (20.0, 16.0), (20.5, 10.5), (19.0, 5.0)],
        0.45,
        GOLD_OF[0],
    );
    line(
        &[(-29.8, 24.0), (-23.0, 23.0), (-18.0, 14.0), (-17.0, 5.0)],
        0.45,
        GOLD_OF[0],
    );
    // dark under the laces, and the laces with their bow
    line(&[(1.0, 34.0), (4.5, 28.0), (10.0, 24.3), (15.5, 21.8)], 1.5, GOLD_OF[0]);
    for (x, y, dx, dy) in [
        (2.0, 32.5, 3.0, 1.0),
        (4.6, 28.2, 2.6, 2.0),
        (8.6, 25.0, 1.8, 2.8),
        (13.2, 22.6, 1.2, 3.0),
    ] {
        line(&[(x - dx, y - dy), (x + 0.5 * dx, y + 0.6 * dy)], 1.05, SOCK);
    }
    line(
        &[(1.5, 36.5), (8.0, 42.5), (13.0, 39.0), (8.0, 35.5), (1.5, 36.5)],
        0.95,
        SOCK,
    );
    line(
        &[(1.0, 36.5), (-5.0, 30.5), (-10.0, 32.0), (-6.5, 36.0), (1.0, 36.5)],
        0.95,
        SOCK,
    );
    line(&[(1.5, 36.5), (7.5, 32.0), (9.0, 28.5)], 0.8, SOCK);
}

/// The golden boot, as long as the stage: it hangs from somewhere far up on the right, `back` radians behind the ball at `spot`.
fn golden_boot(fx: &mut Fx, s: &Scene, spot: (f64, f64), back: f64) {
    let k = 0.60 * (s.geo.side() / 58.0).clamp(7.0, 11.0);
    let on = behind(up(spot, 44.0), -230.0);
    const TOE: f64 = 0.82;
    let (co, si) = (dmath::cos(TOE), dmath::sin(TOE));
    // where its sole is as it hits, and where its leg hangs from
    let sole = (
        26.0 + 32.0 * k * co - 8.0 * k * si,
        -20.0 - 32.0 * k * si - 8.0 * k * co,
    );
    let local = |x: f64, y: f64| (sole.0 - k * (x * co - y * si), sole.1 + k * (x * si + y * co));
    let (ankle, hip) = (local(-15.0, 36.0), local(-15.0, 130.0));
    let turned = |p: (f64, f64)| {
        let (c, z) = (dmath::cos(back), dmath::sin(back));
        let d = (p.0 - hip.0, p.1 - hip.1);
        (hip.0 + d.0 * c - d.1 * z, hip.1 + d.0 * z + d.1 * c)
    };
    let mut t = Tool::new(Place::facing(on, 0.0));
    let (a, h) = (turned(ankle), hip);
    for i in 0..7 {
        let p = |i: i32| along(a, h, f64::from(i) / 7.0);
        t.rod(p(i), p(i + 1), 11.5 * k, if i % 2 == 0 { SOCK } else { HOOP });
    }
    golden(&mut t, turned(sole), TOE - back, k);
    fx.tool(t);
    // it glints before it comes
    let toe = turned(local(20.0, 16.0));
    let place = Place::facing(behind(on, -30.0), 0.0);
    if back > 0.15 {
        let u = wave(4.0 * back).abs();
        little_star(fx, place.point(toe), 34.0 * u, 0.4 * u, WHITE);
    }
}

fn sudden_death(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(pitch) = Pitch::of(s, p) else { return };
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    if b < 1.9 {
        grass(fx, s, &pitch, b);
    }
    let k = spring(seg(b, -3.2, -2.55)) * (1.0 - ei(seg(b, 1.05, 1.4)));
    let blown = 0.6 * hop(b, IN - 0.04, IN + 0.22) + 0.55 * there(b, IN, DROPS + 0.15, 0.12);
    goal(fx, &pitch, k, blown);
    fx.dust(pitch.goal, 120.0, seg(b, -3.1, -2.4), seed);
    // its own little boot makes the same swing
    let foot = s.foot(p.who);
    let side = if pitch.spot.0 < foot.0 - 1.0 { -1.0 } else { 1.0 };
    let mut legs = Legs::of(s, p, b, side);
    let i = usize::from(side > 0.0);
    let swing = eo(seg(b, -1.5, -0.9)) * (1.0 - ei(seg(b, -0.2, 0.0)));
    let through = eo(seg(b, 0.0, 0.14)) * (1.0 - seg(b, 0.5, 0.9));
    legs.feet[i].at = moved(
        legs.feet[i].at,
        (
            side * (66.0 * through - 62.0 * swing),
            0.0,
            60.0 * swing + 84.0 * through,
        ),
    );
    legs.feet[i].tip += 1.0 * through - 0.9 * swing;
    legs.feet[i].size += 0.55 * swing.max(through);
    legs.draw(fx, s, &ORANGE, true);
    legs.draw(fx, s, &ORANGE, false);
    // who is the ball, and who keeps goal
    for (v, at) in [
        (Some(pitch.ball), pitch.spot),
        (pitch.keeper, (pitch.goal.0, pitch.goal.1 - 40.0)),
    ] {
        if v.is_some() {
            fx.dust(at, 80.0, seg(b, -2.02, -1.3), seed + 1);
        }
    }
    if s.there(pitch.ball) {
        let k = spring(seg(b, -1.95, -1.4)) * (1.0 - seg(b, IN + 0.05, IN + 0.25));
        let rolls = 260.0 * seg(b, 0.0, IN);
        let held = on_the_pitch(s, p, b, pitch.ball);
        football(fx, s, pitch.ball, &held, (-0.5 * dmath::PI, rolls), k);
    }
    if let Some(v) = pitch.keeper.filter(|&v| s.there(v)) {
        let k = spring(seg(b, -1.95, -1.45)) * (1.0 - seg(b, 1.2, 1.5));
        keeper(fx, s, v, k, if b < IN { b } else { 0.2 * b });
        let top = s.top(v);
        let on = behind((top.0, top.1, top.2 - 5.0), -30.0);
        if b < IN {
            let drop = 90.0 * (1.0 - ei(seg(b, -1.95, -1.65)));
            cap(
                fx,
                up((on.0, on.1), on.2 + drop),
                0.05 * wave(7.0 * b),
                seg(b, -1.95, -1.85) * 1.1,
            );
        } else if let Some(u) = after(b, IN, 1.1) {
            let from = (pitch.goal.0, pitch.goal.1 + 14.0, 2.0 * MID);
            let to = (pitch.goal.0 + 1.35 * pitch.wide, pitch.goal.1 + 120.0, 8.0);
            cap(
                fx,
                Throw::new(from, to, 120.0).in_view(s, 24.0).at(u),
                7.0 * u,
                1.1 * (1.0 - seg(u, 0.85, 1.0)),
            );
        }
    }
    // KICK
    if after(b, 0.0, 1.2).is_some() {
        let at = moved(up(pitch.spot, 30.0), (22.0, 24.0, 0.0));
        fx.blow(at, Some(-0.6 * dmath::PI), GOLD, 2.5, age, seed);
        fx.shock(pitch.spot, 330.0, seg(b, 0.0, 0.6), GOLD);
        fx.shock(pitch.spot, 210.0, seg(b, 0.05, 0.5), WHITE);
        cloud(fx, at, 110.0, 9, GRASS[0], seg(b, 0.0, 0.8), p.sn);
        fx.chips(at, Some(-0.5 * dmath::PI), age, 0.8, 16, 420.0, GRASS[1], seed);
    }
    if (0.0..IN + 0.2).contains(&b) && s.there(pitch.ball) {
        let tail: Vec<P3> = (0..=8)
            .map(|i| s.mid_at(pitch.ball, (s.t - 0.018 * f64::from(8 - i)).max(p.one)))
            .collect();
        fx.trail(&tail, 84.0, WHITE, 0.95 * (1.0 - seg(b, IN, IN + 0.2)));
    }
    // both in the net
    if let Some(u) = after(b, IN, 0.9) {
        let at = pitch.hangs(pitch.ball);
        let at = (pitch.goal.0, at.1 + 30.0, at.2);
        fx.blow(at, None, WHITE, 1.7, 0.9 * u * s.beat, seed + 3);
        fx.shock(pitch.goal, 170.0, u, WHITE);
    }
    let held = if b < DROPS { seg(b, IN + 0.02, IN + 0.1) } else { 0.0 };
    for v in std::iter::once(pitch.ball).chain(pitch.keeper).filter(|&v| s.there(v)) {
        pouch(fx, s, v, &pitch, held);
        fx.dust(s.foot(v), 70.0, seg(b, FELL, FELL + 0.7), seed + 5 + v as u64);
    }
    // the golden boot
    let back = if b < -0.2 {
        lerp(
            lerp(0.75, 0.14, eo(seg(b, -1.75, -1.15))),
            0.27,
            eo(seg(b, -1.05, -0.4)),
        )
    } else if b < 0.0 {
        lerp(0.27, 0.0, ei(seg(b, -0.2, 0.0)))
    } else {
        lerp(lerp(0.0, -0.05, eo(seg(b, 0.0, 0.1))), 0.75, ei(seg(b, 0.12, 0.6)))
    };
    if (-1.75..0.6).contains(&b) {
        golden_boot(fx, s, pitch.spot, back);
    }
}
