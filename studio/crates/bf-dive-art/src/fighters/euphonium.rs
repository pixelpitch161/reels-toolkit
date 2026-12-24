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
/// How big they are.
const SHELL: f64 = 1.15;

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
        let fly = Throw::new(from, to, if n == 2 { 250.0 } else { 150.0 }).in_view(s, 34.0);
        let u = seg(b, fired, shell.b);
        if (0.0..1.0).contains(&u) && b >= fired {
            if !shell.sq.is_empty() {
                target(fx, if n == 2 { s.foot(foe) } else { (to.0, to.1) }, u);
            }
            // (its smoke ends behind its fins)
            let long = dist((from.0, from.1), (to.0, to.1)) + 2.0 * fly.lift;
            fx.trail(
                &fly.trail((u - 40.0 / long.max(120.0)).max(0.0), 0.3),
                24.0,
                SMOKE,
                0.55,
            );
            brass_shell(fx, fly.at(u), fly.way(u), SHELL * (0.5 + 0.5 * eo(4.0 * u)));
        }
        let (age, land) = ((b - shell.b) * s.beat, b - shell.b);
        if land < 0.0 {
            continue;
        }
        if n == 2 {
            // the third one sits
            fx.blow(to, None, FIRE, 1.25, age, seed.into());
            ring_of_smoke(fx, (to.0, to.1), 88.0, SMOKE, seg(land, 0.0, 1.5), seed);
            fx.chips(to, None, age, 0.7, 8, 260.0, BRASS, seed.into());
        } else if shell.sq.is_empty() {
            // down into the gap, smaller and smaller
            let gone = seg(land, 0.0, 0.5);
            if gone < 1.0 {
                let at = up((to.0, to.1), to.2 - 90.0 * gone);
                brass_shell(fx, at, fly.way(1.0), SHELL * (1.0 - gone));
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

/// A fat brass shell with fins at `at` that flies toward `way`.
fn brass_shell(fx: &mut Fx, at: P3, way: P3, size: f64) {
    const FIN: V3 = [74.0, 60.0, 84.0];
    let mut shell = Tool::sized(Place::axis(at, way), size);
    for side in [-1.0, 1.0] {
        shell.slab(
            &[
                (-14.0, 6.0 * side),
                (-24.0, 19.0 * side),
                (-40.0, 21.0 * side),
                (-33.0, 5.0 * side),
            ],
            FIN,
        );
    }
    shell
        .taper(&[(-30.0, 0.0), (-14.0, 0.0), (2.0, 0.0)], 6.5, 17.5, BRASS)
        .taper(&[(2.0, 0.0), (14.0, 0.0)], 17.5, 13.5, BRASS)
        .taper(&[(14.0, 0.0), (26.0, 0.0)], 13.5, 4.5, BRASS)
        .rod((-37.0, 0.0), (-22.0, 0.0), 2.6, FIN)
        .slab(&[(0.0, 17.0), (0.0, -17.0), (7.0, -15.5), (7.0, 15.5)], FIN)
        .taper(&[(-12.0, 7.5), (-3.0, 10.0)], 2.2, 3.0, WHITE)
        .flat()
        .rod((12.0, 8.0), (17.0, 6.0), 2.6, WHITE)
        .flat();
    fx.tool(shell);
}

/// Where a shell is going to land: a dashed ring with a crosshair that closes in on `at` while `u` (0 to 1) of its flight goes by, and
/// turns red before it is there.
fn target(fx: &mut Fx, at: (f64, f64), u: f64) {
    if !(0.0..1.0).contains(&u) || u <= 0.0 {
        return;
    }
    let near = u > 0.6;
    let (r, a) = (lerp(84.0, 52.0, eo(u)), seg(u, 0.0, 0.12));
    let col = if near { [255.0, 52.0, 48.0] } else { GOLD };
    let step = dmath::TAU / 8.0;
    // (first the dark line under all of it, then its colour, and a little light of its own)
    for (wide, col, a) in [(17.0, INK, 0.75 * a), (9.0, col, a)] {
        for i in 0..8 {
            let from = f64::from(i) * step + 1.1 * u;
            let to = from + if near { step } else { 0.62 * step };
            fx.floor().arc(at, r, wide, from, to, col, a);
        }
        for i in 0..4 {
            let way = f64::from(i) * dmath::PI / 2.0;
            let long = if wide > 10.0 { 4.0 } else { 0.0 };
            let (p, q) = (polar(at, way, r - 20.0 - long), polar(at, way, r + 14.0 + long));
            fx.floor().line(p, q, wide, col, a);
        }
    }
    fx.light().ring(at, r, 9.0, col, 0.3 * a);
}

/// A thick ring of smoke of `col` that rolls out over the boards round `at`.
fn ring_of_smoke(fx: &mut Fx, at: (f64, f64), r: f64, col: V3, u: f64, seed: u32) {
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
            col,
            u,
            u64::from(seed) + u64::from(i),
        );
    }
}

// ---- the bandsmen

/// One of the little army: a toy soldier in an amber coat with white crossed belts, a round face with a moustache under a tall
/// black hat, and a drum on his belly.
struct Bandsman {
    /// What he stands on: a point of the floor and its height.
    at: P3,
    /// His size: at 1 he is about as high as a fighter's ball, without his plume.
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
const TROUSERS: V3 = [246.0, 242.0, 236.0];
const SKIN: V3 = [255.0, 214.0, 178.0];
const HAIR: V3 = [92.0, 46.0, 34.0];
/// How high his chin and the brim of his hat are.
const CHIN: f64 = 41.0;
const BRIM: f64 = 65.0;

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
        for (x, up) in [(-7.5, foot(0.0)), (7.5, foot(0.5))] {
            let toe = (x + 7.0 * side * up, 3.5 + 11.0 * up);
            t.rod((x, 18.0 + bob), (toe.0, toe.1 + 5.0), 4.6, TROUSERS).rod(
                (toe.0 - 1.5, toe.1),
                (toe.0 + 3.0 + 3.5 * side, toe.1),
                5.0,
                BOOT,
            );
        }
        // (from behind his drum and his face are behind him)
        let from_behind = near < -0.4;
        if from_behind {
            self.drum(&mut t, side, bob);
        }
        // his coat with the two white belts crossed over it
        t.oval((0.0, 29.0 + bob), 17.0, 16.0, AMBER);
        for x in [-1.0, 1.0] {
            t.rod((-11.0 * x, 40.0 + bob), (11.0 * x, 18.0 + bob), 2.4, WHITE);
        }
        self.head(&mut t, side, from_behind, bob);
        if !from_behind {
            self.drum(&mut t, side, bob);
        }
        if self.salute > 0.0 {
            let k = self.salute;
            let hand = (lerp(17.0, 13.0, k), lerp(28.0, BRIM + 1.0, k));
            t.taper(
                &[(14.0, 35.0), (lerp(20.0, 28.0, k), lerp(26.0, 46.0, k)), hand],
                4.0,
                3.6,
                AMBER,
            )
            .dot(hand, 5.0, WHITE);
        }
        fx.tool(t);
    }

    /// His head: a round face with two eyes and a moustache, and the tall black hat with its badge and its plume.
    fn head(&self, t: &mut Tool, side: f64, from_behind: bool, bob: f64) {
        let c = (1.5 * side, 0.5 * (CHIN + BRIM) + bob);
        t.dot(c, 14.5, SKIN);
        if from_behind {
            // (the back of his head: his hair)
            t.slab(
                &[
                    (c.0 - 13.5, c.1 - 3.0),
                    (c.0 - 13.5, c.1 + 12.0),
                    (c.0 + 13.5, c.1 + 12.0),
                    (c.0 + 13.5, c.1 - 3.0),
                ],
                HAIR,
            );
        } else {
            let look = c.0 + 5.0 * side;
            for x in [-5.6, 5.6] {
                t.oval((look + x, c.1 + 3.4), 4.3, 5.4, WHITE)
                    .flat()
                    .oval((look + x + 1.6 * side, c.1 + 2.8), 2.5, 3.5, BOOT)
                    .flat();
            }
            // (two ends turned up)
            for x in [-1.0, 1.0] {
                t.taper(
                    &[
                        (look, c.1 - 5.0),
                        (look + 5.0 * x, c.1 - 6.6),
                        (look + 9.5 * x, c.1 - 3.4),
                    ],
                    2.9,
                    1.6,
                    HAIR,
                );
            }
        }
        let (brim, lean) = (BRIM + bob, 1.5 * wave(self.beat + 0.1) * self.march);
        t.slab(
            &[
                (-13.5, brim),
                (-16.0 + lean, brim + 24.0),
                (16.0 + lean, brim + 24.0),
                (13.5, brim),
            ],
            HAT,
        )
        .rod((-13.5, brim + 4.5), (13.5, brim + 4.5), 2.0, GOLD)
        .rod(
            (-14.0 + 5.0 * side, brim - 0.5),
            (14.0 + 5.0 * side, brim - 0.5),
            2.8,
            BOOT,
        );
        if !from_behind {
            t.dot((3.0 * side, brim + 14.5), 5.2, GOLD).metal();
        }
        t.taper(
            &[
                (lean, brim + 24.0),
                (1.6 * lean - 2.0 * side, brim + 34.0),
                (3.0 * lean - 8.0 * side, brim + 42.0),
            ],
            6.5,
            3.4,
            WHITE,
        );
    }

    /// His drum with his arms and his sticks.
    fn drum(&self, t: &mut Tool, side: f64, bob: f64) {
        let c = (12.0 * side, 20.0 + bob);
        t.slab(
            &[
                (c.0 - 15.0, c.1 - 10.0),
                (c.0 - 15.0, c.1 + 8.0),
                (c.0 + 15.0, c.1 + 8.0),
                (c.0 + 15.0, c.1 - 10.0),
            ],
            RED,
        )
        .rod((c.0 - 10.0, c.1 - 8.0), (c.0, c.1 + 6.0), 1.2, WHITE)
        .rod((c.0, c.1 + 6.0), (c.0 + 10.0, c.1 - 8.0), 1.2, WHITE)
        .rod((c.0 - 15.0, c.1 - 10.0), (c.0 + 15.0, c.1 - 10.0), 2.2, GOLD)
        .oval((c.0, c.1 + 8.0), 16.0, 5.0, [252.0, 246.0, 232.0]);
        for (x, phase) in [(-1.0, 0.25), (1.0, 0.75)] {
            if x > 0.0 && self.salute > 0.0 {
                continue;
            }
            let up = self.sticks.unwrap_or(self.march * wave(self.beat + phase).max(0.0));
            let hand = (c.0 + 18.0 * x, c.1 + 12.0 + 9.0 * up);
            t.rod((17.0 * x, 33.0 + bob), hand, 3.8, AMBER)
                .rod(
                    hand,
                    (c.0 + (3.0 + 13.0 * up) * x, c.1 + 11.0 + 26.0 * up),
                    1.9,
                    [252.0, 232.0, 190.0],
                )
                .dot(hand, 3.6, WHITE);
        }
    }
}

// ---- MARCHING ORDERS

/// When the marcher leaves the bell, in the beats of the turn: he comes to stay then.
const OUT: f64 = -3.5;
/// How he marches: he turns on his heel.
const MARCH: Gait = Gait { turns: 0.0, ..STEPS };

fn out_of_the_bell(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    muzzle(fx, s, bell(s, p, OUT), b - OUT, 0.9, p.sn);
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
    steps_dust(fx, s, it.all("step").filter(|t| t.n == 0.0), b, it.id);
    if b < FLIES {
        // out of the bell and right onto the square of his first step
        let from = up(s.foot_at(it.by, it.from), 2.0 * MID);
        let u = seg(b, 0.0, FLIES);
        let first = it.next("step", b).filter(|t| t.sq[0] != t.sq[1]);
        let to = first.map_or(s.at(it.came.sq[0]), |t| s.at(t.sq[1]));
        let at = Throw::new(from, up(to, footing(s, to)), 80.0).at(u);
        let way = first.map_or(dmath::PI / 2.0, |t| angle(s.at(t.sq[0]), to));
        let mut he = Bandsman::new(at, way, beat);
        he.size = SIZE * (0.4 + 0.6 * eo(1.6 * u));
        he.draw(fx);
        return;
    }
    let gone = b - it.goes;
    let Walk { at, way, .. } = walks(s, &it.did, "step", it.came.sq[0], b.min(it.goes), &MARCH);
    if gone < 0.0 {
        let he = Bandsman {
            size: SIZE,
            ..Bandsman::new(at, way, beat)
        };
        he.draw(fx);
        return;
    }
    // he salutes, and is gone
    let (at, seed) = (up((at.0, at.1), footing(s, (at.0, at.1))), it.id * 11);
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
        let room = headroom(s, up(here, 0.0)) - 84.0;
        // (in the back row there is no room over it: there it hangs beside it)
        let beside = 1.0 - seg(room, low, low + 52.0);
        let top = room.clamp(low + lerp(52.0, -34.0, beside), low + 180.0);
        let hung = |b: f64| {
            let k = eo(seg(b, -3.0, -2.2)) * (1.0 - ei(seg(b, -0.85, 0.0)));
            let rocks = 5.0 * wave(0.5 * b) * there(b, -2.3, -0.7, 0.4);
            (here.0 + 84.0 * beside * k, here.1, low + (top - low + rocks) * k)
        };
        let fast: Vec<P3> = (0..=6)
            .map(|i| hung((b - 0.04 * (6.0 - f64::from(i))).max(-3.0)))
            .collect();
        fx.trail(&fast, 28.0, SMOKE, 0.5);
        round_bomb(fx, hung(b), 27.0, b);
    }
    // two arrows on the boards, each in the colour of the ring that is going to jump along it
    let other = if b < SWITCH { s.foot(foe) } else { s.foot(p.who) };
    let far = dist(here, other);
    if far > 1.0 {
        let (u, a) = (eo(seg(b, SWITCH - 0.75, SWITCH)), 1.0 - seg(b, 0.0, 0.5));
        swap_arrow(fx, (here, other), u, s.ring(p.who), a);
        swap_arrow(fx, (other, here), u, s.ring(foe), a);
    }
    // two rings of brass smoke at their feet: they have changed places
    let u = seg(b, SWITCH - 0.1, SWITCH + 0.9);
    if u > 0.0 {
        for (i, at) in [here, other].into_iter().enumerate() {
            let seed = p.sn * 3 + i as u32;
            ring_of_smoke(fx, at, 92.0, mix(BRASS, WHITE, 0.25), u, seed);
            let r = 30.0 + 60.0 * eo(seg(b, SWITCH, SWITCH + 0.6));
            fx.ring3(up(at, 40.0), r, 9.0, GOLD, 1.0 - seg(b, SWITCH + 0.1, SWITCH + 0.6));
            fx.sparks(up(at, 60.0), GOLD, 12, (b - SWITCH) * s.beat, seed.into());
        }
    }
    if b >= 0.0 {
        explosion(fx, up(here, s.mid(foe).2 + 26.0), 106.0, age, p.sn);
    }
}

/// An arrow on the boards from the ball at the first point to the one at the second, bent to its left, `u` of it there.
fn swap_arrow(fx: &mut Fx, (p, q): ((f64, f64), (f64, f64)), u: f64, col: V3, a: f64) {
    if u <= 0.02 || a <= 0.0 {
        return;
    }
    let (far, way) = (dist(p, q), angle(p, q));
    // it leaves a ball at its ring and ends at the other's
    let (from, to) = (62.0 / far, 1.0 - 66.0 / far);
    if to <= from {
        return;
    }
    let bend = (0.2 * far).clamp(34.0, 90.0);
    let on = |k: f64| polar(along(p, q, k), way - dmath::PI / 2.0, 4.0 * bend * k * (1.0 - k));
    let tip = lerp(from, to, u);
    let head = (46.0 / far).min(tip - from);
    let strip: Vec<(f64, f64)> = (0..=14)
        .map(|i| on(lerp(from, tip - head, f64::from(i) / 14.0)))
        .collect();
    let (neck, end) = (on(tip - head), on(tip));
    let ahead = angle(neck, end);
    for (wide, more, col) in [(29.0, 6.0, INK), (17.0, 0.0, col)] {
        for l in strip.windows(2) {
            fx.floor().line(l[0], l[1], wide, col, a);
        }
        let side = |k: f64| polar(neck, ahead + k * dmath::PI / 2.0, 27.0 + 1.6 * more);
        let back = |p: (f64, f64)| polar(p, ahead + dmath::PI, more);
        let point = polar(end, ahead, 1.8 * more);
        fx.floor().poly(&[back(side(-1.0)), point, back(side(1.0))], col, a);
    }
}

/// A round black bomb with a white edge at `at`, `r` in radius: it rocks, and its fuse burns at the side, not over it.
fn round_bomb(fx: &mut Fx, at: P3, r: f64, b: f64) {
    let page = Place::facing(at, 0.62 + 0.14 * wave(0.5 * b));
    let mut bomb = Tool::sized(page, r / 20.0);
    bomb.dot((0.0, 0.0), 22.5, [246.0, 244.0, 250.0])
        .dot((0.0, 0.0), 19.5, [38.0, 34.0, 50.0])
        .oval((-7.0, 8.0), 5.5, 3.8, [168.0, 164.0, 186.0])
        .slab(
            &[(-6.0, 17.0), (-6.0, 25.0), (6.0, 25.0), (6.0, 17.0)],
            [150.0, 146.0, 164.0],
        )
        .metal()
        .taper(
            &[(0.0, 25.0), (2.0, 32.0), (9.0, 36.0)],
            2.6,
            2.2,
            [214.0, 188.0, 140.0],
        );
    // (its page is moved, not its size: the spark sits on the fuse's end)
    let tip = page.point((0.5 * r, 1.82 * r));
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
    let on = s.foot(foe);
    let stop = beside(s, on, s.at(stop), round);
    // (in the back rows it is smaller, or the ribbon with the name would hide its bell)
    let size = ((headroom(s, up(stop, 0.0)) - 12.0) / TUBA_HIGH).clamp(0.62, 1.0);
    // it comes from the side it stands on, stops, and goes back there
    let off = match stop.0 - on.0 {
        x if x < -0.5 * Geo::SQ => -1.0,
        x if x > 0.5 * Geo::SQ => 1.0,
        _ if stop.0 < 0.5 * (s.geo.tc(0.0, 0.0).0 + s.geo.x1()) => -1.0,
        _ => 1.0,
    };
    let from = (stop.0 + 620.0 * off, stop.1);
    let at = if b < STOPS {
        along(from, stop, eo(seg(b, -4.0, STOPS)))
    } else {
        along(stop, from, ei(seg(b, LEAVES, 4.0)))
    };
    let rolls = (at.0 - stop.0) / (26.0 * size);
    let jolt = 0.09 * off * hop(b, STOPS - 0.05, STOPS + 0.4) - 0.05 * off * hop(b, LEAVES - 0.3, LEAVES + 0.3);
    let open = spring(seg(b, OPENS, OPENS + 0.5)) * (1.0 - seg(b, LEAVES - 0.35, LEAVES - 0.05));
    wooden_tuba(fx, at, size, off, rolls, jolt, open);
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
    let door = (stop.0 + DOOR * size * off, stop.1 + 30.0);
    let many = round.len().max(1) as f64;
    for (i, &q) in round.iter().enumerate() {
        let (late, his) = (i as f64 / many, s.at(q));
        // (he stands on his square, and jumps up to its glass to hit it; those before it keep low, so that it is seen)
        let low = if his.1 > on.1 + 30.0 { 0.35 } else { 1.0 };
        let jump = 0.34 * low * (ei(seg(b, -0.3, 0.0)) - eo(seg(b, 0.25, 0.6)));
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
                up(here, 34.0 * low * hop(b, -0.32, 0.55)),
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

/// Where the wooden tuba stops: on one of the free squares `round` the enemy at `on`, one where it hides nobody and is seen itself; or
/// else at `stop`.
fn beside(s: &Scene, on: (f64, f64), stop: (f64, f64), round: &[Sq]) -> (f64, f64) {
    let middle = 0.5 * (s.geo.tc(0.0, 0.0).0 + s.geo.x1());
    let free = |p: (f64, f64)| round.iter().any(|&q| dist(s.at(q), p) < 10.0);
    // (how bad that would be: right before it, it would hide it; at its side it is best, but for the ribbon with the name, which
    // hangs over the back; before its side it hides whoever may stand there)
    let bad = |p: (f64, f64)| {
        let (x, y) = ((p.0 - on.0).abs() / Geo::SQ, (p.1 - on.1) / Geo::SQ);
        let short = 1.0 - seg(headroom(s, up(p, 0.0)), 0.7 * TUBA_HIGH, 1.3 * TUBA_HIGH);
        let row = match y {
            y if y > 0.5 && x < 0.5 => 4.0,
            y if y > 0.5 => 0.5 + if free((p.0, on.1)) { 0.0 } else { 1.5 },
            y if y < -0.5 => 1.0 + short + if x < 0.5 { 2.0 } else { 0.0 },
            _ => short,
        };
        let under = if short > 0.9 { s.geo.x1() - p.0 } else { 0.0 };
        row + 0.001 * (dist(p, stop) + 0.5 * (p.0 - middle).abs() + under)
    };
    let all = round.iter().map(|&q| s.at(q));
    all.min_by(|&p, &q| bad(p).total_cmp(&bad(q))).unwrap_or(stop)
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

/// Where the door of the wooden tuba is: so far to the side of its bell. And how high it is.
const DOOR: f64 = 32.0;
const TUBA_HIGH: f64 = 232.0;

/// A tuba built of planks, more than twice as high as a ball at size 1, on a cart with two wheels: standing at floor point `at`, its
/// bell on the side `off`, `rolls` far along, tipped by `tip`, the door in its fat tube `open` (0 to 1).
fn wooden_tuba(fx: &mut Fx, at: (f64, f64), size: f64, off: f64, rolls: f64, tip: f64, open: f64) {
    const TIMBER: V3 = [214.0, 146.0, 76.0];
    const LIGHT: V3 = [244.0, 194.0, 122.0];
    const SEAM: V3 = [104.0, 58.0, 30.0];
    const PLANK: V3 = [150.0, 94.0, 52.0];
    let bob = 2.5 * wave(rolls * 0.5).abs() * f64::from(u8::from(rolls.abs() > 0.05));
    // (its bell is on the left as it is written here)
    let m = |(x, y): (f64, f64)| (-off * x, y + bob);
    let mut t = Tool::sized(Place::facing(up((at.0, at.1 - 22.0), 6.0), tip), 0.8 * size);
    // a tube with a dark line round it, light on its back
    let tube = |t: &mut Tool, pts: &[(f64, f64)], r0: f64, r1: f64, col: V3| {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&p| m(p)).collect();
        t.taper(&pts, r0 + 2.4, r1 + 2.4, SEAM).flat();
        t.taper(&pts, r0, r1, col);
    };
    // the cart: a plank and two wheels with spokes
    t.slab(&[(-88.0, 34.0), (-88.0, 50.0), (88.0, 50.0), (88.0, 34.0)], PLANK)
        .rod((-88.0, 42.0), (88.0, 42.0), 1.2, SEAM);
    for x in [-58.0, 58.0] {
        let c = (x, 22.0);
        t.dot(c, 26.0, SEAM).dot(c, 20.5, [206.0, 150.0, 92.0]);
        for i in 0..3 {
            let a = -rolls + f64::from(i) * dmath::PI / 3.0;
            t.rod(polar(c, a, 19.0), polar(c, a, -19.0), 2.4, SEAM);
        }
        t.dot(c, 5.5, GOLD);
    }
    // the mouthpiece on its thin tube, to the other side
    tube(&mut t, &[(62.0, 160.0), (78.0, 178.0), (94.0, 180.0)], 5.0, 5.0, LIGHT);
    t.slab(
        &[m((92.0, 173.0)), m((92.0, 187.0)), m((107.0, 194.0)), m((107.0, 166.0))],
        GOLD,
    )
    .metal();
    // the thin tubes between its valves and its bow
    for y in [112.0, 134.0] {
        tube(&mut t, &[(0.0, y), (62.0, y)], 4.2, 4.2, LIGHT);
    }
    // its big bow: down from the bell, round at the foot, up on the other side and back in at the top
    tube(
        &mut t,
        &[
            (-44.0, 124.0),
            (-40.0, 94.0),
            (-20.0, 76.0),
            (8.0, 71.0),
            (40.0, 78.0),
            (62.0, 100.0),
            (68.0, 134.0),
            (64.0, 168.0),
            (48.0, 190.0),
            (24.0, 196.0),
            (4.0, 186.0),
            (-4.0, 166.0),
        ],
        22.0,
        7.0,
        TIMBER,
    );
    // three valves
    for (x, up) in [(0.0, 0.0), (18.0, 6.0), (36.0, 2.0)] {
        tube(&mut t, &[(x, 100.0), (x, 146.0)], 5.4, 5.4, GOLD);
        t.rod(m((x, 148.0)), m((x, 156.0 + up)), 2.2, SEAM)
            .dot(m((x, 160.0 + up)), 6.0, RED);
    }
    // the fat tube with the bell, wide open at the top
    let bell = [
        (-70.0, 88.0),
        (-68.0, 180.0),
        (-72.0, 214.0),
        (-84.0, 240.0),
        (-108.0, 262.0),
        (20.0, 262.0),
        (-4.0, 240.0),
        (-16.0, 214.0),
        (-20.0, 180.0),
        (-18.0, 88.0),
    ];
    let bell = bell.map(m);
    for i in 0..bell.len() {
        t.rod(bell[i], bell[(i + 1) % bell.len()], 2.4, SEAM).flat();
    }
    t.slab(&bell, TIMBER);
    // (light from the left and the boards it is made of)
    t.slab(
        &[
            m((-66.0, 92.0)),
            m((-64.0, 180.0)),
            m((-68.0, 212.0)),
            m((-78.0, 236.0)),
            m((-98.0, 258.0)),
            m((-78.0, 258.0)),
            m((-62.0, 236.0)),
            m((-56.0, 212.0)),
            m((-54.0, 180.0)),
            m((-55.0, 92.0)),
        ],
        LIGHT,
    );
    for (a, b, c) in [(-44.0, -44.0, -44.0), (-31.0, -30.0, -12.0)] {
        t.rod(m((a, 146.0)), m((b, 208.0)), 1.3, SEAM)
            .rod(m((b, 208.0)), m((c, 254.0)), 1.3, SEAM);
    }
    // two iron hoops hold them together
    for (y, x0, x1) in [(150.0, -69.0, -19.0), (204.0, -70.5, -17.5)] {
        t.rod(m((x0, y)), m((x1, y)), 4.0, [92.0, 84.0, 104.0]);
        for x in [x0 + 10.0, x1 - 10.0] {
            t.dot(m((x, y)), 2.2, [214.0, 208.0, 226.0]).flat();
        }
    }
    t.oval(m((-44.0, 262.0)), 66.0, 20.0, SEAM)
        .flat()
        .oval(m((-44.0, 262.0)), 63.0, 17.5, LIGHT)
        .oval(m((-44.0, 262.0)), 50.0, 12.0, [70.0, 38.0, 26.0]);
    // the door in it: dark inside, and the boards of the door, hinged at its foot
    let door = |x: f64, y: f64| m((-44.0 + x, y));
    t.slab(
        &[
            door(-22.0, 64.0),
            door(-22.0, 124.0),
            door(-14.0, 136.0),
            door(14.0, 136.0),
            door(22.0, 124.0),
            door(22.0, 64.0),
        ],
        SEAM,
    )
    .flat()
    .slab(
        &[
            door(-18.0, 66.0),
            door(-18.0, 122.0),
            door(-12.0, 132.0),
            door(12.0, 132.0),
            door(18.0, 122.0),
            door(18.0, 66.0),
        ],
        [46.0, 26.0, 26.0],
    )
    .flat();
    let far = lerp(130.0, 18.0, open.clamp(0.0, 1.1));
    let wide = 18.0 + 6.0 * open.clamp(0.0, 1.0);
    let leaf = [door(-18.0, 66.0), door(-wide, far), door(wide, far), door(18.0, 66.0)];
    for i in 0..4 {
        t.rod(leaf[i], leaf[(i + 1) % 4], 1.8, SEAM).flat();
    }
    t.slab(&leaf, PLANK);
    for k in [0.33, 0.66] {
        let (y, w) = (lerp(66.0, far, k), lerp(18.0, wide, k));
        t.rod(door(-w, y), door(w, y), 1.2, SEAM);
    }
    // (its handle)
    t.dot(door(10.0, lerp(66.0, far, 0.78)), 2.8, GOLD).flat();
    fx.tool(t);
}
