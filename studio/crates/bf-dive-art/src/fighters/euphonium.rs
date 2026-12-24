//! Euphonium, the little army: small brass shells, a bandsman on his way, a bomb over its own head, and a wooden tuba full of
//! bandsmen.

use super::prelude::*;

pub static ART: Art = Art {
    play,
    stay: marcher,
    body,
    held: Art::NONE.held,
};

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => bell_mortar(fx, s, p, b),
        Slot::Lv2 => out_of_the_bell(fx, s, p, b),
        Slot::Lv3 => identity_crisis(fx, s, p, b),
        Slot::Low => not_a_tuba(fx, s, p, b),
    }
}

fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if who == p.who => SHOTS.iter().fold(Body::SAME, |all, &at| all.and(recoil(b - at, 0.13))),
        Slot::Lv2 if who == p.who => recoil(b - OUT, 0.16),
        Slot::Lv3 => switched(p, b, who),
        _ => Body::SAME,
    }
}

/// It fires out of its bell: pressed down, and up again, over the half beat after.
fn recoil(b: f64, much: f64) -> Body {
    let k = much * hop(b, -0.12, 0.42);
    Body {
        squash: (1.0 + 0.8 * k, 1.0 - 1.3 * k),
        ..Body::SAME
    }
}

/// Its bell at `beats` after the big beat of `p`: the top of its ball.
fn bell(s: &Scene, p: &Played, beats: f64) -> P3 {
    let (x, y, h) = s.mid_at(p.who, p.one + beats * s.beat);
    (x, y, h + MID)
}

/// What comes out of its bell with a shot, `b` beats after it.
fn muzzle(fx: &mut Fx, s: &Scene, at: P3, b: f64, size: f64, seed: u32) {
    let age = b * s.beat;
    fx.star(up((at.0, at.1), at.2 + 10.0), 26.0 * size, GOLD, age, seed.into());
    cloud(
        fx,
        up((at.0, at.1), at.2 + 8.0),
        34.0 * size,
        5,
        SMOKE,
        seg(b, 0.0, 0.8),
        seed,
    );
    fx.flash(at, GOLD, 1.1 * size, 90.0, age);
}

// ---- Bell mortar

/// When the three shells leave the bell; each flies a beat.
const SHOTS: [f64; 3] = [-3.0, -2.0, -1.0];

fn bell_mortar(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(on) = p.told("aim").and_then(|t| t.sq.get(1)).map(|&q| s.at(q)) else {
        return;
    };
    let Some(foe) = p.told("aim").and_then(|t| t.who.first().copied()) else {
        return;
    };
    for (i, shell) in p.all("shell").enumerate() {
        let seed = p.sn * 7 + i as u32;
        let (n, fired) = (shell.n as usize, shell.b - 1.0);
        let from = bell(s, p, fired);
        muzzle(fx, s, from, b - fired, 0.8, seed);
        // the ones beside it land on the boards, or fall into the gap there
        let to = match (n, shell.sq.first()) {
            (2, _) => s.top(foe),
            (_, Some(&q)) => up(s.at(q), 6.0),
            _ => {
                let me = p.told("aim").map_or(on, |t| s.at(t.sq[0]));
                let way = angle(on, me) + if n == 0 { 0.0 } else { dmath::PI };
                up(polar(on, way, Geo::SQ), -10.0)
            }
        };
        let fly = Throw::new(from, to, if n == 2 { 250.0 } else { 150.0 });
        let u = seg(b, fired, shell.b);
        if (0.0..1.0).contains(&u) && b >= fired {
            fx.trail(&fly.trail(u, 0.3), 15.0, SMOKE, 0.5);
            brass_shell(fx, fly.at(u), fly.way(u), 1.15);
        }
        let (age, land) = ((b - shell.b) * s.beat, b - shell.b);
        if land < 0.0 {
            continue;
        }
        if n == 2 {
            // the third one sits
            fx.blow(to, None, FIRE, 1.25, age, seed.into());
            ring_of_smoke(fx, (to.0, to.1), 88.0, seg(land, 0.0, 1.5), seed);
            fx.chips(to, None, age, 0.7, 8, 260.0, BRASS, seed.into());
        } else if shell.sq.is_empty() {
            // down into the gap, smaller and smaller
            let gone = seg(land, 0.0, 0.5);
            if gone < 1.0 {
                let at = up((to.0, to.1), to.2 - 90.0 * gone);
                brass_shell(fx, at, fly.way(1.0), 1.15 * (1.0 - gone));
            }
        } else {
            let foot = (to.0, to.1);
            fx.star(up(foot, 24.0), 34.0, GOLD, age, seed.into());
            cloud(
                fx,
                up(foot, 14.0),
                58.0,
                9,
                [250.0, 248.0, 252.0],
                seg(land, 0.0, 1.25),
                seed,
            );
            fx.shock(foot, 74.0, seg(age, 0.0, 0.35), SMOKE);
            fx.scorch(foot, 40.0, 0.8 * (1.0 - seg(land, 1.0, 2.6)), seed.into());
            fx.flash(up(foot, 30.0), GOLD, 1.0, 90.0, age);
        }
    }
}

/// A small brass shell at `at` that flies toward `way`.
fn brass_shell(fx: &mut Fx, at: P3, way: P3, size: f64) {
    let mut shell = Tool::sized(Place::axis(at, way), size);
    shell
        .slab(
            &[(-20.0, 11.0), (-9.0, 6.0), (-9.0, -6.0), (-20.0, -11.0)],
            [150.0, 70.0, 40.0],
        )
        .rod((-9.0, 0.0), (5.0, 0.0), 9.0, BRASS)
        .metal()
        .taper(&[(6.0, 0.0), (19.0, 0.0)], 8.5, 2.0, RED)
        .rod((-6.0, -8.0), (-6.0, 8.0), 1.8, [150.0, 90.0, 30.0]);
    fx.tool(shell);
}

/// A thick ring of smoke that rolls out over the boards round `at`.
fn ring_of_smoke(fx: &mut Fx, at: (f64, f64), r: f64, u: f64, seed: u32) {
    if !(0.0..1.0).contains(&u) || u <= 0.0 {
        return;
    }
    const N: u32 = 12;
    for i in 0..N {
        let d = |k: u64| dice(seed, 40 + 5 * u64::from(i) + k);
        let ang = (f64::from(i) + 0.5 * d(0)) * dmath::TAU / f64::from(N);
        let far = r * (0.5 + 0.5 * eo(u)) * (0.92 + 0.16 * d(1));
        let h = 14.0 + 26.0 * u * d(2);
        fx.puff(
            up(polar(at, ang, far), h),
            25.0 + 7.0 * d(3),
            SMOKE,
            u,
            u64::from(seed) + u64::from(i),
        );
    }
}

// ---- the bandsmen

/// One of the little army: an amber ball on two short legs with a white sash, a drum on his belly and a tall black hat.
struct Bandsman {
    /// What he stands on: a point of the floor and its height.
    at: P3,
    /// His size: at 1 he is about as high as a fighter's ball.
    size: f64,
    /// Which way he looks over the floor.
    way: f64,
    /// His feet and his sticks go by this, in beats: left on the beat, right on the half.
    beat: f64,
    /// How high he lifts his feet: 0 stands still.
    march: f64,
    /// How far his sticks are up, 0 to 1; by themselves they go with his feet.
    sticks: Option<f64>,
    /// How far his hand is at his hat.
    salute: f64,
}

/// What they are made of.
const AMBER: V3 = [246.0, 166.0, 40.0];
const HAT: V3 = [44.0, 40.0, 58.0];
const BOOT: V3 = [36.0, 32.0, 44.0];

impl Bandsman {
    /// One who marches on the spot.
    fn new(at: P3, way: f64, beat: f64) -> Bandsman {
        Bandsman {
            at,
            size: 1.0,
            way,
            beat,
            march: 1.0,
            sticks: None,
            salute: 0.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        let (side, near) = (dmath::cos(self.way), dmath::sin(self.way));
        let foot = |phase: f64| self.march * wave(self.beat + phase).max(0.0);
        let bob = 3.0 * self.march * wave(self.beat).abs();
        let mut t = Tool::sized(Place::facing(self.at, 0.05 * self.march * wave(self.beat)), self.size);
        // legs: left on the beat, right on the half
        for (x, up) in [(-7.0, foot(0.0)), (7.0, foot(0.5))] {
            let toe = (x + 6.0 * side * up, 3.0 + 10.0 * up);
            t.rod((x, 20.0 + bob), (toe.0, toe.1 + 5.0), 4.0, [246.0, 242.0, 236.0])
                .rod((toe.0 - 1.5, toe.1), (toe.0 + 3.0 + 3.0 * side, toe.1), 4.4, BOOT);
        }
        // (from behind his drum is behind him)
        let from_behind = near < -0.4;
        if from_behind {
            self.drum(&mut t, side, bob);
        }
        t.dot((0.0, 32.0 + bob), 19.0, AMBER)
            .dot((-6.0, 39.0 + bob), 4.6, mix(AMBER, WHITE, 0.72))
            .slab(
                &[
                    (-16.0, 40.0 + bob),
                    (-11.0, 46.0 + bob),
                    (17.0, 24.0 + bob),
                    (12.0, 18.0 + bob),
                ],
                WHITE,
            );
        if !from_behind {
            self.drum(&mut t, side, bob);
        }
        // his tall hat, its brim to the front, with its badge and its plume
        let (brim, lean) = (45.0 + bob, 1.5 * wave(self.beat + 0.1) * self.march);
        t.slab(
            &[
                (-12.0, brim),
                (-14.5 + lean, brim + 29.0),
                (14.5 + lean, brim + 29.0),
                (12.0, brim),
            ],
            HAT,
        )
        .rod((-13.0 + 5.0 * side, brim), (13.0 + 5.0 * side, brim), 2.8, BOOT)
        .rod((-12.0, brim + 5.0), (12.0, brim + 5.0), 1.6, GOLD);
        if !from_behind {
            t.dot((3.0 * side, brim + 16.0), 4.6, GOLD).metal();
        }
        t.taper(
            &[
                (lean, brim + 29.0),
                (1.6 * lean - 2.0 * side, brim + 39.0),
                (3.0 * lean - 7.0 * side, brim + 47.0),
            ],
            6.0,
            3.0,
            WHITE,
        );
        if self.salute > 0.0 {
            let k = self.salute;
            let hand = (lerp(17.0, 9.0, k), lerp(30.0, 48.0, k));
            t.taper(
                &[(14.0, 34.0), (lerp(19.0, 25.0, k), lerp(26.0, 38.0, k)), hand],
                3.4,
                3.0,
                AMBER,
            )
            .dot(hand, 4.2, WHITE);
        }
        fx.tool(t);
    }

    /// His drum with his arms and his sticks.
    fn drum(&self, t: &mut Tool, side: f64, bob: f64) {
        let c = (12.0 * side, 23.0 + bob);
        t.slab(
            &[
                (c.0 - 14.0, c.1 - 9.0),
                (c.0 - 14.0, c.1 + 8.0),
                (c.0 + 14.0, c.1 + 8.0),
                (c.0 + 14.0, c.1 - 9.0),
            ],
            RED,
        )
        .rod((c.0 - 9.0, c.1 - 7.0), (c.0, c.1 + 6.0), 1.0, WHITE)
        .rod((c.0, c.1 + 6.0), (c.0 + 9.0, c.1 - 7.0), 1.0, WHITE)
        .rod((c.0 - 14.0, c.1 - 9.0), (c.0 + 14.0, c.1 - 9.0), 2.0, WHITE)
        .oval((c.0, c.1 + 9.0), 14.5, 4.6, [252.0, 246.0, 232.0]);
        for (x, phase) in [(-1.0, 0.25), (1.0, 0.75)] {
            if x > 0.0 && self.salute > 0.0 {
                continue;
            }
            let up = self.sticks.unwrap_or(self.march * wave(self.beat + phase).max(0.0));
            let hand = (c.0 + 15.0 * x, c.1 + 11.0 + 9.0 * up);
            t.rod((17.0 * x, 32.0 + bob), hand, 3.2, AMBER).rod(
                hand,
                (c.0 + (3.0 + 9.0 * up) * x, c.1 + 11.0 + 24.0 * up),
                1.6,
                [252.0, 232.0, 190.0],
            );
        }
    }
}

// ---- MARCHING ORDERS

/// When the marcher leaves the bell, in the beats of the turn: he comes to stay then.
const OUT: f64 = -3.5;
/// He takes this much of a beat for a step.
const STEP: f64 = 0.5;

fn out_of_the_bell(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    muzzle(fx, s, bell(s, p, OUT), b - OUT, 0.9, p.sn);
}

/// How high he stands over square point `p`: on whoever is under him, or on the boards.
fn height_at(s: &Scene, p: (f64, f64)) -> f64 {
    let on = s.nearest(p, 0.8 * MID, |_| false).and_then(|f| s.ball(f));
    on.map_or(0.0, |((x, y, h), r)| {
        let d = dist((x, y), p);
        h + (r * r - d * d).max(0.0).sqrt() - 3.0
    })
}

/// Where he is and which way he looks, `b` beats after he came, before he is gone.
fn on_his_way(s: &Scene, it: &Stay, b: f64) -> (P3, f64) {
    let start = s.at(it.came.sq[0]);
    let last = it.last("step", b);
    let (here, mut way) = last.map_or((start, dmath::PI / 2.0), |t| {
        let (p, q) = (s.at(t.sq[0]), s.at(t.sq[1]));
        (q, if p == q { dmath::PI / 2.0 } else { angle(p, q) })
    });
    if let Some(next) = it.next("step", b).filter(|t| t.sq[0] != t.sq[1]) {
        let u = seg(b, next.b - STEP, next.b);
        if u > 0.0 {
            let to = s.at(next.sq[1]);
            way = angle(here, to);
            // over the boards a step, up on a head or down from one a jump
            let (h0, h1) = (height_at(s, here), height_at(s, to));
            let lift = 12.0 + 0.55 * (h0 - h1).abs();
            return (Throw::new(up(here, h0), up(to, h1), lift).at(u), way);
        }
    }
    (up(here, height_at(s, here)), way)
}

fn marcher(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    /// How long he flies out of the bell.
    const FLIES: f64 = 0.5;
    let beat = b + OUT;
    // he stamps on every head
    const SIZE: f64 = 1.2;
    for (i, on) in it.all("step").filter(|t| t.n == 1.0).enumerate() {
        let age = (b - on.b) * s.beat;
        if let (Some(&q), Some(_)) = (on.sq.get(1), on.who.first()) {
            let at = up(s.at(q), 2.0 * MID - 4.0);
            fx.blow(at, None, AMBER, 0.85, age, u64::from(it.id) * 5 + i as u64);
            if let Some(u) = after(b, on.b, 0.6) {
                fx.ring3(at, 26.0 + 60.0 * eo(u), 7.0, WHITE, 1.0 - u);
            }
        }
    }
    // a little dust with every step on the boards
    for (i, on) in it.all("step").filter(|t| t.n == 0.0).enumerate() {
        let u = seg(b, on.b, on.b + 0.7);
        if u > 0.0 && u < 1.0 {
            fx.puff(
                up(s.at(on.sq[1]), 5.0),
                17.0,
                [226.0, 214.0, 232.0],
                u,
                u64::from(it.id) + i as u64,
            );
        }
    }
    if b < FLIES {
        // out of the bell and right onto the square of his first step
        let from = up(s.foot_at(it.by, it.from), 2.0 * MID);
        let u = seg(b, 0.0, FLIES);
        let first = it.next("step", b).filter(|t| t.sq[0] != t.sq[1]);
        let to = first.map_or(s.at(it.came.sq[0]), |t| s.at(t.sq[1]));
        let at = Throw::new(from, up(to, height_at(s, to)), 80.0).at(u);
        let way = first.map_or(dmath::PI / 2.0, |t| angle(s.at(t.sq[0]), to));
        let mut he = Bandsman::new(at, way, beat);
        he.size = SIZE * (0.4 + 0.6 * eo(1.6 * u));
        he.draw(fx);
        return;
    }
    let gone = b - it.goes;
    if gone < 0.0 {
        let (at, way) = on_his_way(s, it, b);
        let he = Bandsman {
            size: SIZE,
            ..Bandsman::new(at, way, beat)
        };
        he.draw(fx);
        return;
    }
    // he salutes, and is gone
    let (at, way) = on_his_way(s, it, it.goes);
    let (at, seed) = (up((at.0, at.1), height_at(s, (at.0, at.1))), it.id * 11);
    if gone < 1.25 {
        let jump = seg(gone, 1.0, 1.25);
        let he = Bandsman {
            at: up((at.0, at.1), at.2 + 50.0 * jump),
            size: SIZE * (1.0 - 0.8 * ei(jump)),
            march: 0.0,
            salute: spring(seg(gone, 0.05, 0.45)),
            ..Bandsman::new(at, way, beat)
        };
        he.draw(fx);
    }
    let puff = seg(gone, 1.12, 1.9);
    cloud(
        fx,
        up((at.0, at.1), at.2 + 58.0),
        40.0,
        8,
        mix(AMBER, WHITE, 0.55),
        puff,
        seed,
    );
}

// ---- IDENTITY CRISIS

/// When the two change places.
const SWITCH: f64 = -0.5;

fn switched(p: &Played, b: f64, who: usize) -> Body {
    let foe = p.told("bomb").and_then(|t| t.who.first().copied());
    if who != p.who && Some(who) != foe {
        return Body::SAME;
    }
    let shot = if who == p.who { recoil(b + 3.0, 0.2) } else { Body::SAME };
    // it draws in, is somewhere else, and pops up there
    let k = if b < SWITCH {
        1.0 - ei(seg(b, SWITCH - 0.22, SWITCH))
    } else {
        spring(seg(b, SWITCH, SWITCH + 0.5))
    };
    let k = 0.15 + 0.85 * k;
    let turn = 420.0 * (eo(seg(b, SWITCH - 0.22, SWITCH + 0.5)) - seg(b, SWITCH + 0.5, SWITCH + 0.5001));
    shot.and(Body {
        scale: k,
        turn,
        ..Body::SAME
    })
}

fn identity_crisis(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(bomb) = p.told("bomb") else { return };
    let (Some(&q), Some(&foe)) = (bomb.sq.first(), bomb.who.first()) else {
        return;
    };
    let (here, age) = (s.at(q), b * s.beat);
    let from = up(here, 2.0 * MID);
    muzzle(fx, s, from, b + 3.0, 1.5, p.sn);
    if b < 0.0 {
        // a red ring glows under it, brighter on every beat
        let on = seg(b, -3.0, -2.6);
        let pulse = 1.0 - (b.rem_euclid(1.0));
        let r = 62.0;
        fx.floor().ring(here, r, 17.0, INK, 0.55 * on);
        fx.floor().ring(here, r, 11.0, RED, on);
        fx.light()
            .ring(here, r, 11.0, [255.0, 40.0, 40.0], on * (0.15 + 0.6 * pulse));
        fx.lit(up(here, 26.0), [255.0, 70.0, 50.0], on * (0.4 + 0.9 * pulse), 90.0);
        // the shadow of what comes grows
        let near = seg(b, -2.4, 0.0);
        for k in 0..4 {
            fx.floor().disc(
                here,
                (16.0 + 34.0 * near) * (1.0 - 0.17 * f64::from(k)),
                [10.0, 6.0, 16.0],
                0.16 * near,
            );
        }
    }
    // up out of the bell, high over it, and down again
    if (-3.0..0.0).contains(&b) {
        // (it hangs there for a while, under the ribbon with the name)
        let low = from.2 + 6.0;
        let top = (headroom(s, up(here, 0.0)) - 68.0).clamp(low + 60.0, low + 180.0);
        let high = |b: f64| {
            let hangs = 5.0 * wave(0.5 * b) * there(b, -2.3, -0.7, 0.4);
            low + (top - low + hangs) * eo(seg(b, -3.0, -2.2)) * (1.0 - ei(seg(b, -0.85, 0.0)))
        };
        let fast: Vec<P3> = (0..=6)
            .map(|i| up(here, high((b - 0.04 * (6.0 - f64::from(i))).max(-3.0))))
            .collect();
        fx.trail(&fast, 28.0, SMOKE, 0.5);
        round_bomb(fx, up(here, high(b)), 27.0, 1.3 * b, b);
    }
    // two brass puffs: they have changed places
    let other = p.told("blast").map_or(here, |_| s.foot(p.who));
    let u = seg(b, SWITCH - 0.1, SWITCH + 0.9);
    if u > 0.0 {
        for (i, at) in [here, other].into_iter().enumerate() {
            let seed = p.sn * 3 + i as u32;
            cloud(fx, up(at, 46.0), 70.0, 11, mix(BRASS, WHITE, 0.25), u, seed);
            let r = 30.0 + 60.0 * eo(seg(b, SWITCH, SWITCH + 0.6));
            fx.ring3(up(at, 40.0), r, 9.0, GOLD, 1.0 - seg(b, SWITCH + 0.1, SWITCH + 0.6));
            fx.sparks(up(at, 60.0), GOLD, 12, (b - SWITCH) * s.beat, seed.into());
        }
    }
    if b >= 0.0 {
        explosion(fx, up(here, s.mid(foe).2 + 26.0), 106.0, age, p.sn);
    }
}

/// A round black bomb with a white edge and a burning fuse at `at`, `r` in radius, turned by `roll`.
fn round_bomb(fx: &mut Fx, at: P3, r: f64, roll: f64, b: f64) {
    let mut bomb = Tool::sized(Place::facing(at, 0.35 * wave(0.25 * roll)), r / 20.0);
    bomb.dot((0.0, 0.0), 22.5, [246.0, 244.0, 250.0])
        .dot((0.0, 0.0), 19.5, [38.0, 34.0, 50.0])
        .oval((-7.0, 8.0), 5.5, 3.8, [168.0, 164.0, 186.0])
        .slab(
            &[(-6.0, 17.0), (-6.0, 25.0), (6.0, 25.0), (6.0, 17.0)],
            [150.0, 146.0, 164.0],
        )
        .metal()
        .taper(
            &[(0.0, 25.0), (3.0, 32.0), (10.0, 36.0)],
            2.2,
            2.0,
            [214.0, 188.0, 140.0],
        );
    let tip = bomb_tip(at, r);
    fx.tool(bomb);
    let flick = 0.75 + 0.25 * wave(7.3 * b);
    fx.glow(tip, 26.0 * flick, FIRE, 0.8);
    let mut spark = Tool::new(Place::facing(tip, b * 9.0));
    let rays: Vec<(f64, f64)> = (0..12)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * dmath::TAU / 12.0,
                if i % 2 == 0 { 12.0 * flick } else { 4.0 },
            )
        })
        .collect();
    spark.slab(&rays, GOLD).hot();
    fx.tool(spark);
}

/// Where the fuse of a bomb at `at` burns.
fn bomb_tip(at: P3, r: f64) -> P3 {
    Place::facing(at, 0.0).point((0.5 * r, 1.85 * r))
}

// ---- NOT A TUBA

/// When it has rolled up, when its flap is open, when all of them stand there, when they climb back in, and when it goes.
const STOPS: f64 = -2.1;
const OPENS: f64 = -1.9;
const STAND: f64 = -0.7;
const BACK: f64 = 1.1;
const LEAVES: f64 = 2.3;

fn not_a_tuba(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(tuba) = p.told("tuba") else { return };
    let Some((&stop, round)) = tuba.sq.split_first() else {
        return;
    };
    let foe = tuba.who.first().copied().unwrap_or(p.who);
    let (stop, on) = (s.at(stop), s.foot(foe));
    // it comes from the side it is nearer to, stops, and goes back there
    let off = if stop.0 < s.geo.tc(0.0, 0.0).0 * 0.5 + 0.5 * s.geo.x1() {
        -1.0
    } else {
        1.0
    };
    let from = (stop.0 + 620.0 * off, stop.1);
    let at = if b < STOPS {
        along(from, stop, eo(seg(b, -4.0, STOPS)))
    } else {
        along(stop, from, ei(seg(b, LEAVES, 4.0)))
    };
    let rolls = (at.0 - stop.0) / 26.0;
    let jolt = 0.09 * off * hop(b, STOPS - 0.05, STOPS + 0.4) - 0.05 * off * hop(b, LEAVES - 0.3, LEAVES + 0.3);
    let open = spring(seg(b, OPENS, OPENS + 0.5)) * (1.0 - seg(b, LEAVES - 0.35, LEAVES - 0.05));
    wooden_tuba(fx, at, off, rolls, jolt, open);
    if !(STOPS..LEAVES).contains(&b) {
        // squeaking along
        for i in 0..3u32 {
            let u = (2.2 * b + f64::from(i) / 3.0).rem_euclid(1.0);
            let x = at.0 + off * (if b < 0.0 { 1.0 } else { -1.0 }) * (52.0 + 50.0 * u);
            fx.puff(
                (x, at.1 + 12.0, 8.0 + 12.0 * u),
                17.0,
                [214.0, 204.0, 220.0],
                u,
                u64::from(p.sn + i),
            );
        }
    }
    // one after the other out of the flap, round it, and back again
    let door = (stop.0, stop.1 + 30.0);
    let many = round.len().max(1) as f64;
    for (i, &q) in round.iter().enumerate() {
        let (late, his) = (i as f64 / many, s.at(q));
        // (he stands on his square, and jumps up to its glass to hit it)
        let jump = 0.34 * (ei(seg(b, -0.3, 0.0)) - eo(seg(b, 0.25, 0.6)));
        let place = along(his, on, 0.06 + jump);
        let out = seg(b, OPENS + 0.25 + 0.45 * late, STAND - 0.25 + 0.25 * late);
        let home = seg(b, BACK + 0.35 * (1.0 - late), LEAVES - 0.35 + 0.1 * (1.0 - late));
        if out <= 0.0 || home >= 1.0 {
            continue;
        }
        let going = home > 0.0;
        let u = if going { 1.0 - home } else { out };
        // (round the one in the middle, not through it)
        let spot = |u: f64| round_the(on, door, place, u);
        let here = spot(u);
        let runs = u < 1.0;
        let way = if runs {
            let way = angle(spot(u - 0.03), spot(u + 0.03));
            if going { way + dmath::PI } else { way }
        } else {
            angle(place, on)
        };
        let up_now = if b < 0.0 {
            spring(seg(b, STAND, -0.25)) - ei(seg(b, -0.12, 0.0))
        } else {
            0.0
        };
        let he = Bandsman {
            size: (0.6 + 0.4 * eo(3.0 * u)) * 0.92,
            march: if runs { 1.0 } else { 0.0 },
            sticks: (!runs).then_some(up_now),
            salute: if runs { 0.0 } else { spring(seg(b, 0.45, 0.75)) },
            ..Bandsman::new(
                up(here, 34.0 * hop(b, -0.32, 0.55)),
                way,
                if runs { 2.0 * b + late } else { 0.0 },
            )
        };
        he.draw(fx);
        if b >= 0.0 {
            let ((x, y, h), way) = s.side(foe, place);
            let (at, age) = (up((x, y), h + 8.0), b * s.beat);
            let seed = u64::from(p.sn) * 9 + i as u64;
            fx.star(at, 40.0, GOLD, age, seed);
            fx.chips(
                at,
                Some(way + dmath::PI),
                age,
                0.7,
                5,
                260.0,
                [252.0, 232.0, 190.0],
                seed,
            );
            fx.embers(at, way + dmath::PI, age, 0.5, 5, 300.0, GOLD, seed);
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.shock(on, 210.0, seg(age, 0.0, 0.5), GOLD);
        fx.ring3(
            up(on, MID),
            50.0 + 120.0 * eo(seg(age, 0.0, 0.4)),
            13.0,
            WHITE,
            1.0 - seg(age, 0.08, 0.4),
        );
        fx.flash(up(on, 90.0), GOLD, 2.4, 190.0, age);
        fx.dust(on, 96.0, seg(age, 0.0, 0.7), u64::from(p.sn));
    }
}

/// The point `u` of a way from `from` to `to` that keeps off whoever stands at `mid`: round it at the shorter side.
fn round_the(mid: (f64, f64), from: (f64, f64), to: (f64, f64), u: f64) -> (f64, f64) {
    let (a0, a1) = (angle(mid, from), angle(mid, to));
    let mut by = (a1 - a0).rem_euclid(dmath::TAU);
    if by > dmath::PI {
        by -= dmath::TAU;
    }
    let u = u.clamp(0.0, 1.0);
    let far = lerp(dist(mid, from), dist(mid, to), u);
    polar(mid, a0 + by * u, far.max(66.0))
}

/// A tuba of planks painted gold, more than twice as high as a ball, on a cart with two wheels: standing at floor point `at`, its bell
/// leaning to the side `off`, `rolls` far along, tipped by `tip`, the flap in its belly `open` (0 to 1).
fn wooden_tuba(fx: &mut Fx, at: (f64, f64), off: f64, rolls: f64, tip: f64, open: f64) {
    const PAINT: V3 = [238.0, 184.0, 62.0];
    const SHADE: V3 = [198.0, 138.0, 40.0];
    const SEAM: V3 = [126.0, 78.0, 30.0];
    const PLANK: V3 = [168.0, 108.0, 58.0];
    let m = |x: f64| -off * x;
    let bob = 2.5 * wave(rolls * 0.5).abs() * f64::from(u8::from(rolls.abs() > 0.05));
    let mut t = Tool::sized(Place::facing(up((at.0, at.1 - 22.0), 6.0), tip), 0.8);
    // the bell, wide open at the top, its mouth and its rim
    t.slab(
        &[
            (m(-30.0), 120.0 + bob),
            (m(-26.0), 190.0 + bob),
            (m(-34.0), 226.0 + bob),
            (m(-62.0), 262.0 + bob),
            (m(66.0), 262.0 + bob),
            (m(40.0), 226.0 + bob),
            (m(32.0), 190.0 + bob),
            (m(30.0), 120.0 + bob),
        ],
        PAINT,
    )
    .oval((m(2.0), 262.0 + bob), 66.0, 21.0, SHADE)
    .oval((m(2.0), 262.0 + bob), 54.0, 15.0, [92.0, 54.0, 26.0]);
    // the big bow of its tube round the belly, and the smaller one inside
    let bow = |r: (f64, f64), c: (f64, f64)| -> Vec<(f64, f64)> {
        (0..=14)
            .map(|i| {
                let a = dmath::PI * (0.12 + 1.02 * f64::from(i) / 14.0);
                (m(c.0 + r.0 * dmath::cos(a)), c.1 - r.1 * dmath::sin(a) + bob)
            })
            .collect()
    };
    t.oval((m(2.0), 104.0 + bob), 74.0, 66.0, PAINT)
        .taper(&bow((66.0, 62.0), (2.0, 112.0)), 13.0, 15.0, mix(PAINT, WHITE, 0.12))
        .taper(
            &[
                (m(-62.0), 108.0 + bob),
                (m(-66.0), 150.0 + bob),
                (m(-58.0), 190.0 + bob),
            ],
            12.0,
            9.0,
            PAINT,
        )
        .taper(
            &[
                (m(-58.0), 190.0 + bob),
                (m(-72.0), 204.0 + bob),
                (m(-88.0), 200.0 + bob),
            ],
            7.0,
            8.0,
            mix(PAINT, WHITE, 0.3),
        );
    // the planks it is nailed together from
    for x in [-22.0, 0.0, 22.0] {
        t.rod((m(x - 2.0), 152.0 + bob), (m(x * 1.1), 224.0 + bob), 1.3, SEAM);
    }
    for (x, y) in [
        (-26.0, 158.0),
        (24.0, 158.0),
        (-28.0, 212.0),
        (30.0, 212.0),
        (50.0, 80.0),
        (-46.0, 80.0),
    ] {
        t.dot((m(x), y + bob), 3.0, SEAM);
    }
    // three wooden valves
    for i in 0..3 {
        let x = 40.0 + 15.0 * f64::from(i);
        t.rod((m(x), 118.0 + bob), (m(x), 160.0 + bob), 6.0, mix(PAINT, WHITE, 0.2))
            .dot((m(x), 166.0 + bob), 6.6, RED);
    }
    // the flap in its belly: dark inside, the plank hinged at its foot
    t.slab(
        &[
            (-27.0, 62.0 + bob),
            (-27.0, 122.0 + bob),
            (27.0, 122.0 + bob),
            (27.0, 62.0 + bob),
        ],
        [50.0, 30.0, 26.0],
    );
    let far = lerp(118.0, 14.0, open.clamp(0.0, 1.1)) + bob;
    let wide = 25.0 + 6.0 * open.clamp(0.0, 1.0);
    t.slab(
        &[(-25.0, 64.0 + bob), (-wide, far), (wide, far), (25.0, 64.0 + bob)],
        mix(PLANK, PAINT, 0.5),
    );
    for k in [0.33, 0.66] {
        let y = lerp(64.0 + bob, far, k);
        t.rod((-25.0, y), (25.0, y), 1.2, SEAM);
    }
    // the cart: a plank and two wheels with spokes
    t.slab(&[(-84.0, 34.0), (-84.0, 50.0), (84.0, 50.0), (84.0, 34.0)], PLANK)
        .rod((-84.0, 42.0), (84.0, 42.0), 1.2, SEAM);
    for x in [-58.0, 58.0] {
        let c = (x, 22.0);
        t.dot(c, 26.0, [112.0, 68.0, 38.0]).dot(c, 20.0, [196.0, 140.0, 84.0]);
        for i in 0..3 {
            let a = -rolls + f64::from(i) * dmath::PI / 3.0;
            t.rod(polar(c, a, 19.0), polar(c, a, -19.0), 2.4, [112.0, 68.0, 38.0]);
        }
        t.dot(c, 5.5, GOLD);
    }
    fx.tool(t);
}
