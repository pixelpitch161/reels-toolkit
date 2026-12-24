//! The cow of HOLY COW: a costume of black and white hide round somebody's glass ball, which is her belly.

use super::super::prelude::*;

pub const HIDE: V3 = [250.0, 247.0, 242.0];
pub const BLACK: V3 = [46.0, 40.0, 56.0];
const PINK: V3 = [250.0, 160.0, 172.0];
const ROSE: V3 = [196.0, 92.0, 112.0];
const HORN: V3 = [250.0, 222.0, 158.0];
pub const BELL: V3 = [255.0, 204.0, 38.0];

/// How much higher than usual the ball hangs between her legs.
pub const LEGS: f64 = 34.0;

/// How she stands or trots.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Which way she looks over the floor ([`shows`]).
    pub way: f64,
    /// Her legs' run ([`Critter::legs`]).
    pub run: (f64, f64),
    /// How far she lowers her head: 0 straight, 1 to the ground.
    pub nod: f64,
    /// The point of the world she looks at.
    pub look: P3,
    /// How far her eyes are open (more than 1: wide).
    pub open: f64,
    /// All of her against her usual size.
    pub size: f64,
}

/// The way she shows for one over the floor: never straight away from us or at us, so that she is always a cow. `side` is
/// where she looks (-1 left, 1 right) when that goes straight up or down the stage.
pub fn shows(way: f64, side: f64) -> f64 {
    let (x, y) = (dmath::cos(way), dmath::sin(way));
    let side = if x.abs() > 0.25 { x.signum() } else { side };
    dmath::atan2((0.6 * y + 0.12).clamp(-0.42, 0.55), side * x.abs().max(0.62))
}

/// The cow round the ball whose middle is at `mid`.
pub fn cow(fx: &mut Fx, mid: P3, pose: &Pose, b: f64) {
    let k = pose.size;
    let foot = moved(mid, (0.0, 0.0, -k * (MID + LEGS)));
    let away = dmath::sin(pose.way) < -0.2;
    // behind the ball: her legs, her body and her tail
    let mut back = Critter::new(behind(foot, 34.0), pose.way, k);
    back.legs(&[(28.0, 20.0), (-32.0, 20.0)], 46.0, 8.6, pose.run, HIDE, BLACK)
        .limb((-28.0, 0.0, 80.0), (20.0, 0.0, 80.0), 53.0, 49.0, HIDE)
        .patch((-58.0, 10.0, 104.0), 21.0, BLACK)
        .patch((-10.0, 0.0, 128.0), 18.0, BLACK)
        .patch((38.0, 14.0, 116.0), 15.0, BLACK)
        .patch((-66.0, 16.0, 58.0), 14.0, BLACK)
        .patch((44.0, 20.0, 44.0), 16.0, BLACK);
    // before it: her head with the bell round her neck, and the udder
    let mut front = Critter::new(behind(foot, -44.0), pose.way, k);
    front
        .ball((-14.0, 8.0, 31.0), 13.0, PINK)
        .limb((-20.0, 12.0, 24.0), (-21.0, 12.0, 15.0), 4.4, 3.6, ROSE)
        .limb((-8.0, 12.0, 24.0), (-7.0, 12.0, 15.0), 4.4, 3.6, ROSE);
    tail(if away { &mut front } else { &mut back }, b, pose.run.1);
    head(if away { &mut back } else { &mut front }, pose, b);
    back.draw(fx);
    front.draw(fx);
}

fn tail(c: &mut Critter, b: f64, runs: f64) {
    let wag = 0.7 * wave(0.5 * b) + 0.3 * runs * wave(2.0 * b);
    c.tail((-76.0, 0.0, 100.0), 44.0, -0.75, wag, (4.6, 4.0), HIDE)
        .ball((-106.0, 31.0 * wag, 60.0), 9.5, BLACK);
}

fn head(c: &mut Critter, pose: &Pose, b: f64) {
    let low = pose.nod.clamp(0.0, 1.0);
    let at = (70.0 + 8.0 * low, 0.0, lerp(116.0, 66.0, low));
    // (she turns her face to us, less when she trots)
    let face = dmath::cos(pose.way).signum() * lerp(0.62, 0.35, pose.run.1);
    let swing = 5.0 * wave(b) * (0.5 + pose.run.1);
    c.limb((40.0, 0.0, 88.0), (at.0 - 8.0, 0.0, at.2 - 6.0), 22.0, 19.0, HIDE);
    // the bell hangs down from her neck
    let neck = (at.0 - 16.0, 0.0, at.2 - 26.0);
    let bell = |a: f64, h: f64| (neck.0 + a - 0.06 * swing * h, 6.0, neck.2 + h);
    c.ball(bell(swing, -31.0), 5.4, [186.0, 120.0, 20.0])
        .nearer(20.0)
        .plate(
            &[
                (-6.0, 6.0),
                (6.0, 6.0),
                (10.0, -10.0),
                (16.0, -25.0),
                (-16.0, -25.0),
                (-10.0, -10.0),
            ]
            .map(|(a, h)| bell(a, h)),
            BELL,
        )
        .nearer(24.0)
        .from(at, face, 0.7 * low)
        .ball((0.0, 0.0, 0.0), 27.0, HIDE)
        .patch((8.0, 15.0, 12.0), 16.0, BLACK)
        .limb((17.0, 0.0, -12.0), (29.0, 0.0, -14.0), 20.0, 18.0, PINK)
        .patch((46.0, 7.5, -8.0), 4.0, ROSE)
        .patch((46.0, -7.5, -8.0), 4.0, ROSE)
        .ears((-6.0, 23.0, 9.0), 21.0, (8.4, 5.4), 1.1, BLACK, PINK)
        .limb((-2.0, 14.0, 21.0), (2.0, 25.0, 44.0), 7.0, 3.2, HORN)
        .limb((-2.0, -14.0, 21.0), (2.0, -25.0, 44.0), 7.0, 3.2, HORN);
    let blinks = if (b + 1.1).rem_euclid(3.7) < 0.14 {
        0.0
    } else {
        pose.open.min(1.0)
    };
    let wide = 9.8 + 2.6 * (pose.open - 1.0).max(0.0);
    c.eyes_open((16.0, 12.5, 12.0), wide, pose.look, blinks);
}

/// The costume bursts round the ball at `mid`, `u` (0 to 1) of the way through that: scraps of hide, her horns and the bell.
pub fn bursts(fx: &mut Fx, mid: P3, u: f64, seed: u32) {
    let scrap = |i: u64, far: f64| {
        let a = (i as f64 + 0.7 * dice(seed, i)) * dmath::TAU / 9.0;
        let out = far * (0.75 + 0.5 * dice(seed, i + 20)) * eo(u);
        let (x, y) = polar((mid.0, mid.1), a, 26.0 + out);
        let h = mid.2 + (90.0 + 50.0 * dice(seed, i + 40)) * 4.0 * u * (0.62 - u) + 10.0;
        ((x, y, h.max(7.0)), (dice(seed, i + 60) - 0.5) * 14.0 * u)
    };
    let k = 1.0 - ei(seg(u, 0.55, 1.0));
    for i in 0..9 {
        let (at, roll) = scrap(i, 92.0);
        let mut hide = Tool::sized(Place::facing(at, roll), k);
        let (body, spot) = if i % 3 == 0 { (BLACK, HIDE) } else { (HIDE, BLACK) };
        hide.slab(
            &[
                (-20.0, -10.0),
                (-12.0, 13.0),
                (4.0, 9.0),
                (17.0, 15.0),
                (21.0, -6.0),
                (3.0, -14.0),
            ],
            body,
        )
        .dot((3.0, 1.0), 6.5, spot)
        .flat();
        fx.tool(hide);
    }
    let (at, roll) = scrap(10, 70.0);
    let mut bell = Tool::sized(Place::facing(at, 1.5 * roll), k);
    bell.taper(&[(0.0, 10.0), (0.0, -8.0)], 8.0, 15.0, BELL)
        .dot((0.0, -17.0), 5.0, [186.0, 120.0, 20.0]);
    fx.tool(bell);
    for (i, side) in [(11, -1.0), (12, 1.0)] {
        let (at, roll) = scrap(i, 80.0);
        let mut horn = Tool::sized(Place::facing(at, roll), k);
        horn.taper(
            &[(-12.0 * side, -8.0), (4.0 * side, -2.0), (10.0 * side, 14.0)],
            7.5,
            3.0,
            HORN,
        );
        fx.tool(horn);
    }
    cloud(fx, mid, 66.0, 6, [250.0, 246.0, 250.0], seg(u, 0.0, 0.5), seed);
}
